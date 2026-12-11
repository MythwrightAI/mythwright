//! Whether a measured build began warm or cold (card 1095): read from what
//! cargo says of each thing it builds, written on the history's line, and
//! the budget gate setting a line beside the last one alike.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

use xtask::warmth::{Found, Warmth, alike, found, grown};

const XTASK: &str = env!("CARGO_BIN_EXE_xtask");

/// A line cargo prints for a thing it built, fresh where it was found built before.
fn artifact(name: &str, fresh: bool) -> String {
    format!(
        r#"{{"reason":"compiler-artifact","package_id":"path+file:///x/{name}#0.1.0","target":{{"name":"{name}"}},"filenames":["/x/target/debug/lib{name}.rlib"],"fresh":{fresh}}}"#
    )
}

#[test]
fn a_build_that_found_anything_built_before_was_warm_and_one_that_built_everything_was_cold() {
    let warm = [artifact("kernel", true), artifact("serde", true), artifact("cli", false)].join("\n");
    assert_eq!(found(&warm), Found { fresh: 2, built: 1 });
    assert_eq!(found(&warm).warmth(), Some(Warmth::Warm));

    // Everything built: what a `target/` emptied, or never there, gives.
    let cold = [artifact("kernel", false), artifact("serde", false)].join("\n");
    assert_eq!(found(&cold).warmth(), Some(Warmth::Cold));

    // What is no artifact of cargo's (a build script's words, a finished build, a line that is no JSON) counts for nothing.
    let mixed = format!(
        "{}\nwarning: unused\n{{\"reason\":\"build-finished\",\"success\":true}}\n{{\"reason\":\"compiler-message\",\"fresh\":false}}\n{{not json",
        artifact("kernel", true)
    );
    assert_eq!(found(&mixed), Found { fresh: 1, built: 0 });

    // Nothing said of anything built says neither.
    assert_eq!(found("").warmth(), None);
}

#[test]
fn a_line_is_set_beside_the_last_one_alike_and_a_line_that_says_nothing_beside_none() {
    let (w, c) = (Some(Warmth::Warm), Some(Warmth::Cold));
    assert_eq!(alike(&[w, c, w, c]), Some(1));
    assert_eq!(alike(&[w, c, c, w]), Some(0));
    assert_eq!(alike(&[None, None, c]), None, "lines from before say nothing, and are alike to none");
    assert_eq!(alike(&[w, w, None]), None, "a last line that says nothing is set beside nothing");
    assert_eq!(alike(&[]), None);
    assert_eq!((Warmth::read(" warm "), Warmth::read("cold"), Warmth::read("")), (w, c, None));
    assert_eq!((grown(110.0, 100.0), grown(90.0, 100.0), grown(5.0, 0.0)), (Some(10), Some(-10), None));
}

/// A repository with the budget, a crate of `lines` lines of Rust and a history of `history`'s lines.
fn tree(name: &str, lines: usize, history: &[&str]) -> PathBuf {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let unique = format!("xtask-{name}-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::SeqCst));
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(unique);
    let put = |path: &str, text: &str| {
        let path = root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    };
    put("brand.toml", "display = \"Sample\"\nid = \"sample\"\ncli = \"sm\"\n");
    put("Cargo.toml", "[workspace]\n");
    put("crates/low/Cargo.toml", "[package]\nname = \"low\"\n");
    put("crates/low/src/lib.rs", &"pub fn low() {}\n".repeat(lines));
    put(
        "build-budget.toml",
        "rebuild_bottom_s = 30\nrebuild_top_s = 10\nclean_dev_s = 300\ntest_run_s = 600\npackages = 10\nremeasure_after_growth_percent = 10\n",
    );
    let columns = "date,rust_lines,test_lines,packages,rebuild_bottom_ms,rebuild_top_ms,test_binaries_ms,clean_dev_s,jobs,tests_ms,tests_by_crate_ms,rebuild_runner_ms,warmth";
    put("docs/build-history.csv", &format!("{columns}\n{}\n", history.join("\n")));
    git(&root, &["init", "--quiet"]);
    git(&root, &["add", "."]);
    git(&root, &["commit", "--quiet", "-m", "as it began"]);
    root
}

fn git(root: &Path, args: &[&str]) {
    let done = Command::new("git")
        .args(["-c", "user.name=test", "-c", "user.email=test@example.invalid"])
        .args(["-c", "core.hooksPath=/dev/null", "-c", "commit.gpgsign=false"])
        .args(args)
        .current_dir(root)
        .output()
        .unwrap();
    assert!(done.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&done.stderr));
}

/// What the budget gate says of the tree.
fn budget(root: &Path) -> String {
    let done = Command::new(XTASK).args(["check", "--only", "budget"]).current_dir(root).output().unwrap();
    format!("{}{}", String::from_utf8_lossy(&done.stdout), String::from_utf8_lossy(&done.stderr))
}

#[test]
fn the_budget_gate_says_how_the_last_build_began_and_sets_it_beside_the_last_measured_alike() {
    // Old lines, with no warmth, are read as they always were; a warm line is set beside the warm one before,
    // not the cold one between.
    let root = tree(
        "warmth-alike",
        100,
        &[
            "2026-11-11,100,10,0,1000,500,900,45,8",
            "2026-12-01,100,10,0,2000,500,900,,all,100000,api:90000,700,warm",
            "2026-12-02,100,10,0,9000,500,900,148,all,300000,api:90000,700,cold",
            "2026-12-05,100,10,0,2200,500,900,,all,90000,api:80000,700,warm",
        ],
    );
    let said = budget(&root);
    assert!(
        said.contains(
            "measured 2026-12-05 at 100 lines from a warm target/, beside the last warm line (2026-12-01): a rebuild from the bottom 10% more, every test 10% less"
        ),
        "{said}"
    );

    // A first line measured so says that it is.
    let root =
        tree("warmth-first", 100, &["2026-12-01,100,10,0,2000,500,900,,all,100000,api:90000,700,cold"]);
    assert!(said_ok(&budget(&root)).contains("from a cold target/, the first line measured so"));

    // A last line from before says nothing of it, and passes as it did.
    let root = tree("warmth-none", 100, &["2026-12-01,100,10,0,2000,500,900,,all,100000,api:90000,700"]);
    let said = budget(&root);
    assert!(said_ok(&said).contains("measured 2026-12-01 at 100 lines; 0 of 10 packages"), "{said}");

    // Grown past what it may, the line it was measured from is named with how it began.
    let root =
        tree("warmth-grown", 150, &["2026-12-01,100,10,0,2000,500,900,,all,100000,api:90000,700,warm"]);
    let said = budget(&root);
    assert!(
        said.contains("50% more than when a build was last measured (2026-12-01, 100 lines, warm)"),
        "{said}"
    );
}

/// What the gate said, where it passed.
fn said_ok(said: &str) -> &str {
    assert!(!said.contains("FAIL") && said.contains("budget"), "{said}");
    said
}
