//! The second try `cargo xtask check --nightly` gives a test that failed.
//!
//! What a program's words come to is asked of `xtask::again`; the rest runs
//! the real tooling in a tree made for the test, with a stand-in for cargo
//! that writes down each time it is asked, and one for the test program it
//! says it built, which writes down what it was told and fails as many times
//! as the test says.

use xtask::again::{failed, tried};
use xtask::clock::Line;

fn lines(text: &str) -> Vec<Line> {
    text.lines().map(|line| (0, line.to_string())).collect()
}

fn names(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| name.to_string()).collect()
}

/// What a test program prints of three tests, two of which failed.
const TWO_FAILED: &str = "
running 3 tests
test a::first ... FAILED
test a::second - should panic ... FAILED
test a::third ... ok

failures:

---- a::first stdout ----
thread 'a::first' panicked at src/a.rs:1:1:
failures:

---- a::second stdout ----
note: test did not panic as expected

failures:
    a::first
    a::second

test result: FAILED. 1 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
";

#[test]
fn the_tests_that_failed_are_read_from_the_list_a_program_ends_with() {
    assert_eq!(failed(&lines(TWO_FAILED)), Some(names(&["a::first", "a::second"])));
}

#[test]
fn a_program_that_does_not_account_for_every_failure_names_nothing_to_run_again() {
    let stopped = "running 2 tests\ntest a::first ... FAILED\n";
    let short = TWO_FAILED.replace("    a::second\n", "");
    let passed = "running 1 test\ntest a::first ... ok\n\ntest result: ok. 1 passed; 0 failed; 0 ignored\n";
    for text in ["", stopped, &short, passed] {
        assert_eq!(failed(&lines(text)), None, "{text}");
    }
}

#[test]
fn a_second_try_passes_only_the_tests_the_program_accounts_for() {
    let tests = names(&["a::first", "a::second", "a::third"]);
    let (passed, again) = tried(&tests, false, &lines(TWO_FAILED));
    assert_eq!((passed, again), (names(&["a::third"]), names(&["a::first", "a::second"])));
    // Every one passed.
    let all = lines("test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 9 filtered out");
    assert_eq!(tried(&tests, true, &all), (tests.clone(), Vec::new()));
    // Ended well having run fewer than it was asked, or ended badly saying nothing.
    let fewer = lines("test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 12 filtered out");
    assert_eq!(tried(&tests, true, &fewer), (Vec::new(), tests.clone()));
    assert_eq!(tried(&tests, false, &[]), (Vec::new(), tests.clone()));
}

// Unix's: what stands in for cargo and for a test program is a file of its shell.
#[cfg(unix)]
mod checked {
    use std::fs;
    use std::path::PathBuf;
    use std::process::Command;
    use std::sync::atomic::{AtomicU32, Ordering};

    const XTASK: &str = env!("CARGO_BIN_EXE_xtask");
    /// Written out, and not read from the tooling: the hosted gate (`gate.yml`) looks for these very words, so
    /// they are changed in both places or the nightly names no test.
    const PASSED_AGAIN: &str = "failed first, passed when run once again, needs a card: ";

    struct Tree {
        root: PathBuf,
    }

    impl Drop for Tree {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    impl Tree {
        /// A repository with one crate, whose test program has two tests: `a::steady`, which passes, and
        /// `a::flaky`, which fails the first `fails` times it is run.
        fn new(krate: &str, fails: usize) -> Tree {
            static NEXT: AtomicU32 = AtomicU32::new(0);
            let unique =
                format!("xtask-again-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::SeqCst));
            let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(unique);
            let put = |path: &str, text: &str| {
                let path = root.join(path);
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                fs::write(path, text).unwrap();
            };
            put("brand.toml", "display = \"Sample\"\nid = \"sample\"\ncli = \"sm\"\n");
            put("Cargo.toml", "[workspace]\n");
            put("build-budget.toml", "api_test_peak_mb = 1000\n");
            put(".gitignore", "target/\n");
            put(&format!("crates/{krate}/Cargo.toml"), &format!("[package]\nname = \"{krate}\"\n"));
            let at = root.display();
            crate::program(
                &root.join("target/program"),
                &format!(
                    r#"#!/bin/sh
echo "$*" >> '{at}/target/told'
if test "$(wc -l < '{at}/target/told')" -gt {fails}; then
  printf 'running 1 test\ntest a::flaky ... ok\n\ntest result: ok. 1 passed; 0 failed; 0 ignored\n'
  exit 0
fi
case "$*" in *--exact*) steady=0 ;; *) steady=1; echo 'test a::steady ... ok' ;; esac
printf 'test a::flaky ... FAILED\n\nfailures:\n\n---- a::flaky stdout ----\n'
printf "thread 'a::flaky' panicked at src/a.rs:1:1:\nit was too slow\n\nfailures:\n    a::flaky\n\n"
echo "test result: FAILED. $steady passed; 1 failed; 0 ignored"
exit 101
"#
                ),
            );
            crate::program(
                &root.join("target/first/cargo"),
                &format!(
                    r#"#!/bin/sh
echo "$*" >> '{at}/target/asked'
test "$1" = test || exit 1
test -e '{at}/target/broken' && {{ echo 'error: it does not build' >&2; exit 101; }}
echo '{{"manifest_path":"{at}/crates/{krate}/Cargo.toml","target":{{"kind":["test"]}},"executable":"{at}/target/program"}}'
"#
                ),
            );
            let made = Command::new("git").args(["init", "--quiet"]).current_dir(&root).status().unwrap();
            assert!(made.success());
            Tree { root }
        }

        /// Runs `cargo xtask check` with these words, and says whether it passed and what it said.
        fn check(&self, words: &[&str]) -> (bool, String) {
            let rest = std::env::var_os("PATH").unwrap_or_default();
            let all = std::iter::once(self.root.join("target/first")).chain(std::env::split_paths(&rest));
            let done = Command::new(XTASK)
                .arg("check")
                .args(words)
                .current_dir(&self.root)
                .env("PATH", std::env::join_paths(all).unwrap())
                // One process for the program on any machine, so what it was told is one line a run.
                .env("RUST_TEST_THREADS", "2")
                .output()
                .unwrap();
            (done.status.success(), String::from_utf8_lossy(&done.stdout).into_owned())
        }

        /// What the program, or cargo, was told each time it was started.
        fn told(&self, file: &str) -> Vec<String> {
            let text = fs::read_to_string(self.root.join("target").join(file)).unwrap_or_default();
            text.lines().map(str::to_string).collect()
        }
    }

    #[test]
    fn a_test_that_failed_and_then_passed_does_not_hold_a_nightly_and_is_named_at_its_end() {
        // Once by the `test` gate, and once by `offline`, whose runner is a command of its own.
        for (krate, gate) in [("low", "test"), ("api", "offline")] {
            let tree = Tree::new(krate, 1);
            let (ok, said) = tree.check(&["--nightly", "--only", gate]);
            assert!(ok, "{said}");
            assert_eq!(
                tree.told("told"),
                ["--test-threads=2", "--test-threads=2 --exact a::flaky"],
                "only what failed is run again"
            );
            let last: Vec<&str> = said.lines().rev().take(2).collect();
            let named = format!("{PASSED_AGAIN}{krate} a::flaky");
            assert_eq!(last, ["every gate a nightly needs passed", &named], "{said}");
            assert!(said.contains("it was too slow"), "what it said as it failed is kept: {said}");
        }
    }

    #[test]
    fn a_test_that_fails_twice_fails_the_nightly() {
        for (krate, gate) in [("low", "test"), ("api", "offline")] {
            let tree = Tree::new(krate, 2);
            let (ok, said) = tree.check(&["--nightly", "--only", gate]);
            assert!(!ok, "{said}");
            assert_eq!(tree.told("told").len(), 2, "it is run once more and no more");
            assert!(said.contains("run once more by name, these failed again: a::flaky"), "{said}");
            assert!(said.contains(&format!("failed: {gate}")) && !said.contains(PASSED_AGAIN), "{said}");
        }
    }

    #[test]
    fn a_check_that_is_not_a_nightlys_gives_no_second_try() {
        let tree = Tree::new("low", 1);
        let (ok, said) = tree.check(&["--only", "test"]);
        assert!(!ok && !said.contains(PASSED_AGAIN), "{said}");
        assert_eq!(tree.told("told"), ["--test-threads=2"]);
    }

    #[test]
    fn a_static_gate_or_a_build_that_fails_is_not_tried_again() {
        let tree = Tree::new("low", 0);
        let (ok, said) = tree.check(&["--nightly", "--only", "fmt"]);
        assert!(!ok && said.contains("failed: fmt"), "{said}");
        assert_eq!(tree.told("asked"), ["fmt --all --check"]);

        let tree = Tree::new("low", 0);
        fs::write(tree.root.join("target/broken"), "").unwrap();
        let (ok, said) = tree.check(&["--nightly", "--only", "test"]);
        assert!(!ok && said.contains("it does not build"), "{said}");
        assert_eq!(tree.told("asked").len(), 1, "{:?}", tree.told("asked"));
        assert!(tree.told("told").is_empty(), "no test was run");
    }
}
