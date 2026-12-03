//! The `unsafe` gate: the workspace forbids `unsafe_code`, every crate
//! takes that but the one listed, that one is small and says the
//! workspace's lints otherwise as they are, and the word is on no line of
//! Rust anywhere else. It is held to what comes in unnoticed, not to what
//! somebody sets out to hide.

use crate::general::gate_said;

const ROOT: &str = "[workspace]\n\n[workspace.lints.rust]\nunsafe_code = \"forbid\"\nunused_must_use = \"deny\"\n\n\
                    [workspace.lints.clippy]\nall = { level = \"deny\", priority = -1 }\n";
const LISTED: &str = "crates/precompiled/Cargo.toml";
const OWN: &str = "[package]\nname = \"precompiled\"\n\n[lints.rust]\nunsafe_code = \"deny\"\nunused_must_use = \"deny\"\n\n\
                   [lints.clippy]\nall = { level = \"deny\", priority = -1 }\n";
const MEMBER: &str = "crates/studio/Cargo.toml";
const TAKES: &str = "[package]\nname = \"studio\"\n\n[lints]\nworkspace = true\n";
const SOURCE: &str = "crates/precompiled/src/lib.rs";
/// The listed crate's source, which says the word on one line, the load.
const LOADS: &str = "//! The one `unsafe`.\npub fn built() -> u8 {\n    // SAFETY: it is a sample.\n    \
                     #[expect(unsafe_code, reason = \"a sample\")]\n    unsafe { 0 }\n}\n";

/// What the gate says of a tree as it is to be, with `files` in place of
/// those of the same name, or beside them.
fn gate(files: &[(&str, &str)]) -> (bool, String) {
    let mut all = vec![
        ("Cargo.toml", ROOT),
        (LISTED, OWN),
        ("crates/precompiled/build.rs", "fn main() {}\n"),
        (SOURCE, LOADS),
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
    refused(&[(SOURCE, &format!("{LOADS}{}", "// more\n".repeat(55)))], "src/lib.rs: 61 lines, where 60");
    refused(&[("crates/precompiled/build.rs", &"// more\n".repeat(81))], "build.rs: 81 lines, where 80");
    // Gone, it is let through no more.
    let moved = OWN.replace("precompiled", "elsewhere");
    refused(
        &[(LISTED, "[workspace]\n"), ("crates/elsewhere/Cargo.toml", &moved)],
        "is not here; take it off",
    );
}

#[test]
fn the_word_is_refused_in_any_other_crate_so_that_an_exported_macro_brings_none_in() {
    // Another crate's macro is another crate's code, which the lint passes
    // over where it is used.
    let exported =
        "#[macro_export]\nmacro_rules! peek {\n    ($p:expr) => {\n        unsafe { *$p }\n    };\n}\n";
    refused(&[("crates/studio/src/lib.rs", exported)], "crates/studio/src/lib.rs:4: ");
    refused(
        &[("crates/studio/tests/suite/main.rs", "unsafe fn f() {}\n")],
        "crates/studio/tests/suite/main.rs:1: ",
    );
    // A comment, a page's policy and a longer word are not it.
    let words = "//! Nothing unsafe.\n// unsafe { it would be }\n\
                 const POLICY: &str = \"style-src 'unsafe-inline'\";\nconst LINT: &str = \"unsafe_code\";\n";
    let (passed, told) = gate(&[("crates/served/src/lib.rs", words)]);
    assert!(passed, "{told}");
}

#[test]
fn a_manifest_that_is_not_read_as_a_crates_is_refused() {
    for header in ["[package] # x", "[ package ]"] {
        let manifest = TAKES.replace("[package]", header);
        refused(&[(MEMBER, &manifest)], "crates/studio/Cargo.toml: no package is read in it");
    }
}

#[test]
fn a_crate_says_it_takes_the_workspaces_lints_first_thing_under_lints() {
    // Cargo takes this with a warning, and the crate has no such lint.
    let spread = "[package]\nname = \"studio\"\n\n[lints]\nrust = {\n\"unsafe\\u005fcode\" = \"allow\",\n\
                  unused = { level = \"allow\",\nworkspace = true\n},\n}\n";
    refused(&[(MEMBER, spread)], "crates/studio/Cargo.toml: a crate takes the workspace's lints");
}

#[test]
fn cargos_configuration_hands_the_compiler_no_flags() {
    let caps = "[build]\nrustflags = [\"--cap-lints\", \"allow\"]\n";
    refused(&[(".cargo/config.toml", caps)], ".cargo/config.toml: hands the compiler flags");
    let (passed, told) = gate(&[(".cargo/config.toml", "[env]\nLIBSQLITE3_FLAGS = \"-DX\"\n")]);
    assert!(passed, "{told}");
}

#[test]
fn the_listed_crate_says_the_word_on_one_line_of_its_source_and_on_none_of_its_build_script() {
    let twice = format!("{LOADS}pub fn again() -> u8 {{\n    unsafe {{ 1 }}\n}}\n");
    refused(
        &[(SOURCE, &twice)],
        "crates/precompiled/src/lib.rs: says `unsafe` outside a comment on lines 5, 8, where it is let through on \
         one, the load",
    );
    refused(
        &[("crates/precompiled/build.rs", "fn main() {\n    let _ = unsafe { 0 };\n}\n")],
        "crates/precompiled/build.rs: says `unsafe` outside a comment on line 2, where it is let through on none",
    );
    // With the load gone, the crate needs letting through no more.
    refused(&[(SOURCE, "pub fn built() {}\n")], "on no line, so nothing is let through any more");
    // Said in comments, and as the lint's name, it is not said.
    let remarked =
        "//! Not `unsafe`.\nfn main() {\n    // unsafe { it would be }\n    let _ = \"unsafe_code\";\n}\n";
    let (passed, told) = gate(&[("crates/precompiled/build.rs", remarked)]);
    assert!(passed, "{told}");
}

#[test]
fn the_workspaces_manifest_says_each_of_its_texts_on_one_line_too() {
    // Read a line at a time, a forbid in a text is taken for one in a table.
    let hidden = "[workspace]\n\n[workspace.package]\ndescription = \"\"\"\n[workspace.lints.rust]\n\
                  unsafe_code = \"forbid\"\n\"\"\"\n";
    refused(&[("Cargo.toml", hidden)], "Cargo.toml: a manifest says each of its texts on one line");
}

#[test]
fn a_fixture_or_template_manifest_is_told_to_go_by_another_name() {
    let fixture = "crates/studio/tests/fixture/Cargo.toml";
    refused(&[(fixture, "[workspace]\n")], "kept under another name (`Cargo.toml.in`, say)");
    refused(&[(fixture, "[package]\nname = \"sample\"\n")], "kept under another name (`Cargo.toml.in`, say)");
    let (passed, told) =
        gate(&[("crates/studio/tests/fixture/Cargo.toml.in", "[package]\nname = \"sample\"\n")]);
    assert!(passed, "{told}");
}
