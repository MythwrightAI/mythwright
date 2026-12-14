//! The commands that write a kept file again, as the guides for agents name
//! them (`WRITE_<NAME>=1 cargo test -p <crate> <filter>`): each names a
//! variable the crate's suite reads and a filter that matches one of its
//! tests, so that one cannot go stale unnoticed again (card 1350).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use xtask::written::{Named, Suite, named, stale};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()
}

/// A suite of one file, `kept.rs`, that reads `WRITE_KEPT` in its test `the_kept_file_is_what_is_made`.
fn kept_suite() -> BTreeMap<String, Suite> {
    let text = "#[test]\nfn the_kept_file_is_what_is_made() {\n    std::env::var_os(\"WRITE_KEPT\");\n}\n\n\
                #[tokio::test(flavor = \"multi_thread\")]\nasync fn another() {}\n";
    BTreeMap::from([("api".to_string(), Suite::of(&[("kept.rs".to_string(), text.to_string())]))])
}

#[test]
fn a_command_is_read_out_of_a_span_of_code_that_goes_on_over_lines() {
    let text = "- **Kept**: the file (`WRITE_KEPT=1 cargo\n  test -p api the_kept`), and\n  `WRITE_OTHER=1` alone.\n";
    let found = named("AGENTS.md", text);
    assert_eq!(
        found,
        [
            Named {
                file: "AGENTS.md".into(),
                line: 1,
                var: "WRITE_KEPT".into(),
                krate: Some("api".into()),
                filter: Some("the_kept".into()),
            },
            Named { file: "AGENTS.md".into(), line: 3, var: "WRITE_OTHER".into(), krate: None, filter: None },
        ]
    );
    // One with no filter names only its crate; one in a fenced block ends with its line.
    let fenced = named("x.md", "```sh\nWRITE_KEPT=1 cargo test -p api\n```\n");
    assert_eq!((fenced[0].krate.as_deref(), fenced[0].filter.as_deref()), (Some("api"), None));
}

#[test]
fn a_tests_name_is_known_by_its_module_as_cargo_filters_it() {
    let suite = kept_suite();
    assert_eq!(suite["api"].tests, ["kept::the_kept_file_is_what_is_made", "kept::another"]);
    assert!(suite["api"].reads("WRITE_KEPT") && !suite["api"].reads("WRITE_GONE"));
}

#[test]
fn a_variable_no_suite_reads_a_crate_there_is_not_or_a_filter_that_matches_no_test_is_stale() {
    let suites = kept_suite();
    let said = |text: &str| stale(&named("AGENTS.md", text), &suites, &BTreeSet::new());
    assert!(said("`WRITE_KEPT=1 cargo test -p api the_kept`, by module too: `WRITE_KEPT=1 cargo test -p api kept::`").is_empty());
    assert_eq!(
        said("`WRITE_SCHEMA=1 cargo test -p api the_schema_kept`"),
        ["AGENTS.md:1: `WRITE_SCHEMA` is read by no suite: say what writes that file now"]
    );
    assert_eq!(
        said("`WRITE_KEPT=1 cargo test -p api the_schema_kept`"),
        ["AGENTS.md:1: `the_schema_kept` matches no test of the `api` suite"]
    );
    assert_eq!(
        said("`WRITE_KEPT=1 cargo test -p conductor`"),
        ["AGENTS.md:1: `cargo test -p conductor` names no crate with a suite"]
    );
    // A variable a script of the client reads is no suite's, and is not stale.
    let elsewhere = BTreeSet::from(["WRITE_README".to_string()]);
    assert!(stale(&named("x.md", "`WRITE_README=1`"), &suites, &elsewhere).is_empty());
}

/// Every Rust file under `dir`, by where it is in it.
fn rust_files(dir: &Path, under: &str, into: &mut Vec<(String, String)>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        let place = if under.is_empty() { name.clone() } else { format!("{under}/{name}") };
        if path.is_dir() {
            rust_files(&path, &place, into);
        } else if name.ends_with(".rs") {
            into.push((place, std::fs::read_to_string(&path).unwrap()));
        }
    }
}

/// Each crate's suite, by the crate's name.
fn suites(top: &Path) -> BTreeMap<String, Suite> {
    let mut suites = BTreeMap::new();
    for folder in ["crates", ""] {
        let Ok(entries) = std::fs::read_dir(top.join(folder)) else { continue };
        for entry in entries.flatten() {
            let dir = entry.path();
            let Ok(manifest) = std::fs::read_to_string(dir.join("Cargo.toml")) else { continue };
            let Some(name) = manifest.lines().find_map(|line| {
                line.strip_prefix("name = \"").and_then(|rest| rest.strip_suffix('"')).map(str::to_string)
            }) else {
                continue;
            };
            let mut files = Vec::new();
            rust_files(&dir.join("tests/suite"), "", &mut files);
            if !files.is_empty() {
                suites.insert(name, Suite::of(&files));
            }
        }
    }
    suites
}

#[test]
fn every_command_the_guides_for_agents_name_to_write_a_kept_file_matches_the_suites_as_they_are() {
    let top = repo();
    let mut guides = vec!["AGENTS.md".to_string(), "CONTRIBUTING.md".to_string()];
    let mut topics: Vec<String> = std::fs::read_dir(top.join("docs/working"))
        .unwrap()
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".md"))
        .map(|name| format!("docs/working/{name}"))
        .collect();
    topics.sort();
    guides.extend(topics);
    let mut found = Vec::new();
    for guide in &guides {
        found.extend(named(guide, &std::fs::read_to_string(top.join(guide)).unwrap()));
    }
    // The rule itself names its commands, or this holds nothing.
    assert!(
        found.iter().filter(|one| one.file == "AGENTS.md" && one.krate.is_some()).count() >= 3,
        "{found:#?}"
    );
    // What the client's scripts read (`process.env.WRITE_…`).
    let mut elsewhere = BTreeSet::new();
    for entry in std::fs::read_dir(top.join("ui/scripts")).unwrap().flatten() {
        let text = std::fs::read_to_string(entry.path()).unwrap_or_default();
        for (at, _) in text.match_indices("process.env.WRITE_") {
            let var: String = text[at + "process.env.".len()..]
                .chars()
                .take_while(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || *c == '_')
                .collect();
            elsewhere.insert(var);
        }
    }
    let problems = stale(&found, &suites(&top), &elsewhere);
    assert!(problems.is_empty(), "say what writes each kept file now:\n{}", problems.join("\n"));
}
