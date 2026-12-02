//! The `unsafe` gate: the workspace forbids `unsafe_code`, every crate
//! takes that but the one listed, and that one is small and says the
//! workspace's lints otherwise as they are. What is written in a crate
//! that forbids it is the compiler's to refuse, and no test of this gate's.

use crate::general::gate_said;

const ROOT: &str = "[workspace]\n\n[workspace.lints.rust]\nunsafe_code = \"forbid\"\nunused_must_use = \"deny\"\n\n\
                    [workspace.lints.clippy]\nall = { level = \"deny\", priority = -1 }\n";
const LISTED: &str = "crates/precompiled/Cargo.toml";
const OWN: &str = "[package]\nname = \"precompiled\"\n\n[lints.rust]\nunsafe_code = \"deny\"\nunused_must_use = \"deny\"\n\n\
                   [lints.clippy]\nall = { level = \"deny\", priority = -1 }\n";
const MEMBER: &str = "crates/studio/Cargo.toml";
const TAKES: &str = "[package]\nname = \"studio\"\n\n[lints]\nworkspace = true\n";

/// What the gate says of a tree as it is to be, with `files` in place of
/// those of the same name, or beside them.
fn gate(files: &[(&str, &str)]) -> (bool, String) {
    let mut all = vec![
        ("Cargo.toml", ROOT),
        (LISTED, OWN),
        ("crates/precompiled/build.rs", "fn main() {}\n"),
        ("crates/precompiled/src/lib.rs", "pub fn built() {}\n"),
        (MEMBER, TAKES),
    ];
    all.retain(|(path, _)| !files.iter().any(|(other, _)| other == path));
    all.extend(files.iter().copied());
    gate_said("unsafe", &all)
}

/// The gate fails on `files`, saying `what`.
fn refused(files: &[(&str, &str)], what: &str) {
    let (passed, told) = gate(files);
    assert!(!passed && told.contains(what), "{files:?} was to be refused, saying `{what}`: {told}");
}

#[test]
fn every_crate_forbids_unsafe_code_but_the_one_listed() {
    let (passed, told) = gate(&[]);
    assert!(passed, "{told}");
    assert!(told.contains("crates/precompiled, let through with its reason"), "{told}");
}

#[test]
fn the_workspace_forbids_unsafe_code_and_no_less() {
    let denies = ROOT.replace("forbid", "deny");
    refused(&[("Cargo.toml", &denies)], "Cargo.toml: the workspace's lints say `unsafe_code = \"forbid\"`");
    refused(&[("Cargo.toml", "[workspace]\n")], "Cargo.toml: the workspace's lints say");
    // Said in a comment it is not said.
    let remarked = ROOT.replace("unsafe_code", "# unsafe_code");
    refused(&[("Cargo.toml", &remarked)], "Cargo.toml: the workspace's lints say");
}

#[test]
fn a_crate_that_says_lints_of_its_own_or_takes_none_is_refused() {
    let name = "[package]\nname = \"studio\"\n";
    for manifest in [
        // None at all, which is no lints.
        name.to_string(),
        // The listed crate's own, in a second crate.
        OWN.replace("precompiled", "studio"),
        format!("{name}\n[lints.rust]\nunsafe_code = \"allow\"\n"),
        format!("{name}\n[lints]\nrust.unsafe_code = \"allow\"\n"),
        // The workspace's and one of its own beside it.
        format!("{TAKES}\n[lints.rust]\nunused_must_use = \"allow\"\n"),
        format!("{TAKES}\n[lints.rust] # said so\nunsafe_code = \"allow\"\n"),
        format!("{name}\n[lints]\nworkspace = false\n"),
        format!("{name}\n# [lints]\n# workspace = true\n"),
    ] {
        refused(&[(MEMBER, &manifest)], "crates/studio/Cargo.toml: a crate takes the workspace's lints");
    }
    // A table in a text is none.
    let hidden = format!("{name}description = \"\"\"\n[lints]\nworkspace = true\n\"\"\"\n");
    refused(&[(MEMBER, &hidden)], "crates/studio/Cargo.toml: a manifest says each of its texts on one line");
    // Wherever the crate is.
    refused(
        &[("examples/one/Cargo.toml", name)],
        "examples/one/Cargo.toml: a crate takes the workspace's lints",
    );
}

#[test]
fn the_listed_crate_says_the_workspaces_lints_otherwise_as_they_are() {
    for manifest in [
        OWN.replace("\"deny\"\nunused", "\"allow\"\nunused"),
        OWN.replace("unused_must_use = \"deny\"\n", ""),
        OWN.replace("level = \"deny\"", "level = \"warn\""),
        format!("{OWN}too_many_arguments = \"allow\"\n"),
        TAKES.replace("studio", "precompiled"),
    ] {
        refused(&[(LISTED, &manifest)], "crates/precompiled/Cargo.toml: says the workspace's lints again");
    }
}

#[test]
fn the_listed_crate_is_a_build_script_and_one_file_small_enough_to_be_read_whole() {
    refused(
        &[("crates/precompiled/src/more.rs", "pub fn more() {}\n")],
        "crates/precompiled/src/more.rs: crates/precompiled is its build script and one file of source",
    );
    refused(&[("crates/precompiled/src/lib.rs", &"// more\n".repeat(61))], "src/lib.rs: 61 lines, where 60");
    refused(&[("crates/precompiled/build.rs", &"// more\n".repeat(81))], "build.rs: 81 lines, where 80");
    // Gone, it is let through no more.
    let moved = OWN.replace("precompiled", "elsewhere");
    refused(
        &[(LISTED, "[workspace]\n"), ("crates/elsewhere/Cargo.toml", &moved)],
        "is not here; take it off",
    );
}
