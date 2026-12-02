//! A file of a crate's suite that no `mod` line reaches is never compiled:
//! the `manifests` gate names it (`xtask::reached`).

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

use xtask::reached::unreached;

const XTASK: &str = env!("CARGO_BIN_EXE_xtask");

/// What no suite reaches among these files.
fn left_out(files: &[(&str, &str)]) -> Vec<String> {
    let texts: BTreeMap<String, String> =
        files.iter().map(|(path, text)| (path.to_string(), text.to_string())).collect();
    let paths: Vec<String> = texts.keys().cloned().collect();
    unreached(&paths, |path| texts.get(path).cloned())
}

#[test]
fn a_file_beside_a_suites_main_that_no_mod_line_names_is_left_out_and_nothing_else_is() {
    let left = left_out(&[
        ("crates/low/tests/suite/main.rs", "//! The suite.\n\nmod held;\n// mod commented;\n"),
        ("crates/low/tests/suite/held.rs", "#[test]\nfn holds() {}\n"),
        ("crates/low/tests/suite/commented.rs", "#[test]\nfn never_runs() {}\n"),
        ("crates/low/tests/suite/forgotten.rs", "#[test]\nfn never_runs() {}\n"),
        ("crates/low/src/lib.rs", "pub fn low() {}\n"),
    ]);
    assert_eq!(left, ["crates/low/tests/suite/commented.rs", "crates/low/tests/suite/forgotten.rs"]);
}

#[test]
fn modules_are_found_where_the_compiler_finds_them() {
    let main = "\
#[cfg(unix)]
mod unixy;
pub(crate) mod shared;
mod folder;
mod nested;
/// Under a name that comes first.
#[path = \".\"]
mod first {
    mod inline;
    pub mod public;
}
/// A file of another crate's suite.
#[path = \"../../../high/tests/suite/plan.rs\"]
mod plan;
";
    let left = left_out(&[
        ("crates/low/tests/suite/main.rs", main),
        ("crates/low/tests/suite/unixy.rs", ""),
        ("crates/low/tests/suite/shared.rs", ""),
        ("crates/low/tests/suite/folder/mod.rs", "mod inside;\n"),
        ("crates/low/tests/suite/folder/inside.rs", ""),
        // A module that is not a `mod.rs` has its own in a folder of its name,
        // and a `#[path]` in it is from its own folder.
        (
            "crates/low/tests/suite/nested.rs",
            "mod deeper;\n\n/// Beside it.\n#[path = \"beside.rs\"]\nmod beside;\n",
        ),
        ("crates/low/tests/suite/nested/deeper.rs", ""),
        ("crates/low/tests/suite/beside.rs", ""),
        ("crates/low/tests/suite/inline.rs", ""),
        ("crates/low/tests/suite/public.rs", ""),
        ("crates/high/tests/suite/main.rs", ""),
        ("crates/high/tests/suite/plan.rs", ""),
        // Not in a folder where the compiler would look for `deeper`.
        ("crates/low/tests/suite/deeper.rs", ""),
    ]);
    assert_eq!(left, ["crates/low/tests/suite/deeper.rs"]);
}

/// What the `manifests` gate says of a repository with a crate whose suite
/// has these files beside `main.rs`, and `main.rs` as given.
fn gate_says(main: &str) -> (bool, String) {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let unique = format!("xtask-reached-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::SeqCst));
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(unique);
    let put = |path: &str, text: &str| {
        let path = root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    };
    put("brand.toml", "display = \"Sample\"\nid = \"sample\"\ncli = \"sm\"\n");
    put("Cargo.toml", "[workspace]\n");
    put(".gitignore", "target/\n");
    put("crates/low/Cargo.toml", "[package]\nname = \"low\"\n\n[lib]\ntest = false\ndoctest = false\n");
    put("crates/low/src/lib.rs", "pub fn low() {}\n");
    put("crates/low/tests/suite/main.rs", main);
    put("crates/low/tests/suite/held.rs", "#[test]\nfn holds() {}\n");
    put("crates/low/tests/suite/forgotten.rs", "#[test]\nfn never_runs() {}\n");
    let done = Command::new("git").args(["init", "--quiet"]).current_dir(&root).output().unwrap();
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    let done = Command::new(XTASK).args(["check", "--fast"]).current_dir(&root).output().unwrap();
    let all = String::from_utf8_lossy(&done.stdout).into_owned();
    let _ = fs::remove_dir_all(&root);
    let mut lines = all.lines().skip_while(|line| !line.contains(" manifests "));
    let first = lines.next().unwrap_or_else(|| panic!("the gate said nothing:\n{all}")).to_string();
    let under: Vec<&str> = lines.take_while(|line| line.starts_with("     ")).collect();
    (first.trim_start().starts_with("ok"), format!("{first}\n{}", under.join("\n")))
}

#[test]
fn the_manifests_gate_fails_naming_a_suites_file_that_no_module_declares() {
    let (passed, told) = gate_says("mod held;\n");
    assert!(!passed, "{told}");
    assert!(
        told.contains("crates/low/tests/suite/forgotten.rs: no test program compiles this file"),
        "{told}"
    );
    assert!(!told.contains("held.rs"), "{told}");

    let (passed, told) = gate_says("mod forgotten;\nmod held;\n");
    assert!(passed, "{told}");
}
