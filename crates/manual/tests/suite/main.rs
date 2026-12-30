//! Keep the argument parser in step with the commands that use it.

use manual::args::Args;
use std::{collections::BTreeSet, fs, path::Path};

mod written;

#[test]
fn a_flag_keeps_the_same_value_after_a_space_or_an_equals_sign() {
    for name in ["brief", "blueprint", "give", "branch", "seconds", "banner"] {
        for raw in [vec![format!("--{name}"), "two words".into()], vec![format!("--{name}=two words")]] {
            let args = Args::parse(raw.into_iter().chain(["next".into()])).unwrap();
            assert_eq!(args.value(name), Some("two words"), "--{name}");
            assert_eq!(args.words_from(0), ["next"], "--{name}");
        }
    }
}

fn reads(dir: &Path, names: &mut BTreeSet<String>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            reads(&path, names);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            let source = fs::read_to_string(path).unwrap();
            for call in ["value(", "values("] {
                for (at, _) in source.match_indices(call) {
                    if source[..at].ends_with(|ch: char| ch.is_alphanumeric() || ch == '_') {
                        continue;
                    }
                    let after = &source[at + call.len()..];
                    if let Some(literal) = after.trim_start().strip_prefix('"') {
                        names.insert(literal.split_once('"').unwrap().0.to_owned());
                    }
                }
            }
        }
    }
}

#[test]
fn every_flag_read_for_a_value_takes_the_next_word() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut names = BTreeSet::new();
    for package in ["cli", "commanded", "catalogue"] {
        reads(&crates.join(package).join("src"), &mut names);
    }
    assert!(names.contains("url"));
    let mut errors = Vec::new();
    for name in names {
        if name.starts_with('-') {
            errors.push(format!("read {name} without leading dashes"));
            continue;
        }
        let switch = matches!(
            name.as_str(),
            "link" // open takes a switch. After device and desktop it takes a value, by BY_COMMAND.
            | "kinds" // events --kinds [topic] leaves the optional topic as a word.
            | "put" // project outline --put <thing>... leaves the things as words, and takes one after =.
            | "older" // Only read to refuse an inline value.
        );
        let args = Args::parse([format!("--{name}"), "next".into()]).unwrap();
        if switch && args.word(0) != Some("next") {
            errors.push(format!("--{name} must stay a switch"));
        } else if !switch && args.value(&name) != Some("next") {
            errors.push(format!("add --{name} to TAKES_VALUE"));
        }
    }
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}

#[test]
fn what_is_done_here_with_no_daemon_asked_is_held_from_an_agent_and_its_help_is_not() {
    let held = |said: &str| manual::held::held(&Args::parse(said.split(' ').map(String::from)).unwrap());
    for (said, is) in [
        ("site serve . --listen 0.0.0.0:80", Some("site")),
        ("docs export pages", Some("docs")),
        ("repack --look", Some("repack")),
        ("mcp --as ada", Some("mcp")),
        ("profile reset try", Some("profile reset")),
        ("issuers sign --from key", Some("issuers sign")),
        ("agent place status --app one", Some("agent place --app")),
        ("resource x --open", Some("resource --open")),
        ("open page x", Some("open")),
        ("up --help", Some("up")),
        // These ask the daemon, or print.
        ("profile set name value", None),
        ("issuer list", None),
        ("agent join mw-invite", None),
        ("resource x", None),
        ("open --link", None),
        ("site --help", None),
        ("profiles", None),
        ("measure x -- make", None),
        ("board shop", None),
    ] {
        assert_eq!(held(said), is, "{said}");
    }
}
