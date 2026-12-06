//! The `glossary` gate: each word people read in `docs/glossary.md` is in the
//! client or in what `mw` says of itself, each code word in backticks is in
//! the sources (a route by what follows `/api`), each place is there, and a
//! row is split `on purpose` or not at all.

use crate::general::gate_said;

const GLOSSARY: &str = "docs/glossary.md";

/// A glossary of these rows, each `| people | code | where | meaning | split |`.
fn glossary(rows: &[&str]) -> String {
    let mut text = "# Glossary\n\n## Words\n\n| People read | Code says | Where | Meaning | Split |\n|---|---|---|---|---|\n"
        .to_string();
    for row in rows {
        text.push_str(row);
        text.push('\n');
    }
    text
}

/// A client that says process and card, help that says channel, and code that says what the code says.
const CLIENT: (&str, &str) =
    ("ui/src/views/processes.tsx", "export const heading = 'Processes of a card';\n");
const HELP: (&str, &str) = ("crates/manual/src/help.rs", "pub const SAID: &str = \"a channel, read\";\n");
const CODE: (&str, &str) =
    ("crates/runs/src/store.rs", "pub struct InstanceInfo;\npub fn routes() { route(\"/processes\"); }\n");

/// What the gate says of the sources above and this glossary.
fn gate(text: &str) -> (bool, String) {
    gate_said("glossary", &[CLIENT, HELP, CODE, (GLOSSARY, text)])
}

const PROCESS: &str = "| process | `InstanceInfo`, `/api/processes` (route) | `crates/runs/src/store.rs` | What runs a blueprint. | on purpose |";

#[test]
fn a_glossary_whose_words_are_read_and_written_passes_and_counts_its_split_pairs() {
    let channel = "| channel | same | `ui/src/views` | Where people talk. | |";
    let (passed, told) = gate(&glossary(&[PROCESS, channel]));
    assert!(passed, "{told}");
    assert!(told.contains("2 words people read, 1 split from the code's on purpose"), "{told}");
}

#[test]
fn a_word_people_no_longer_read_is_refused_naming_its_row() {
    let (passed, told) = gate(&glossary(&[&PROCESS.replace("| process |", "| job |")]));
    assert!(
        !passed && told.contains("docs/glossary.md:7: job") && told.contains("neither the client"),
        "{told}"
    );
}

#[test]
fn a_code_word_no_source_says_is_refused_as_a_rename_the_glossary_missed() {
    let (passed, told) = gate(&glossary(&[&PROCESS.replace("`InstanceInfo`", "`ProcessInfo`")]));
    assert!(!passed && told.contains("`ProcessInfo`, which no source does"), "{told}");
}

#[test]
fn a_place_that_is_not_there_and_a_split_said_otherwise_are_refused() {
    let gone = PROCESS.replace("`crates/runs/src/store.rs`", "`crates/runs/src/gone.rs`");
    let (passed, told) = gate(&glossary(&[&gone]));
    assert!(!passed && told.contains("`crates/runs/src/gone.rs` is said to be where it lives"), "{told}");
    let (passed, told) = gate(&glossary(&[&PROCESS.replace("on purpose", "maybe")]));
    assert!(!passed && told.contains("says `maybe`"), "{told}");
}

#[test]
fn no_glossary_is_refused() {
    let (passed, told) = gate_said("glossary", &[CLIENT, HELP, CODE]);
    assert!(!passed && told.contains("docs/glossary.md is not there"), "{told}");
}
