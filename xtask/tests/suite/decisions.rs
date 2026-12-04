//! The `decisions` gate: every entry of the ledger has the sections of
//! its template and a status it may have, a superseded one links an entry
//! that is there, and the README's index lists every entry as it is.

use crate::general::gate_said;

const README: &str = "docs/decisions/README.md";
const TEMPLATE: &str = "docs/decisions/template.md";

const HEAD: &str =
    "# Architectural decisions\n\n## Index\n\n| Number | Title | Status | Date |\n|---|---|---|---|\n";

/// An entry with every section, its status and date as given.
fn entry(status: &str, date: &str) -> String {
    format!(
        "# An entry\n\n## Status\n\n{status}\n\n## Date\n\n{date}\n\n## Context\n\nWhat was so.\n\n\
         ## Decision\n\nWhat was decided.\n\n## Reasons\n\nWhy.\n\n## Alternatives considered\n\n- Another. It lost.\n\n\
         ## Consequences\n\nWhat follows.\n\n## Where it lives\n\n`xtask`.\n"
    )
}

/// The template as it ships: every section, nothing filled in.
fn template() -> String {
    entry("proposed", "YYYY-MM-DD")
}

/// A README whose index has these rows.
fn readme(rows: &[&str]) -> String {
    let mut text = HEAD.to_string();
    for row in rows {
        text.push_str(row);
        text.push('\n');
    }
    text
}

/// What the gate says of a ledger with the template and these files.
fn gate(files: &[(&str, &str)]) -> (bool, String) {
    let template = template();
    let mut all: Vec<(&str, &str)> = vec![(TEMPLATE, &template)];
    all.retain(|(path, _)| !files.iter().any(|(other, _)| other == path));
    all.extend(files.iter().copied());
    gate_said("decisions", &all)
}

/// The gate fails on `files`, saying `what`.
fn refused(files: &[(&str, &str)], what: &str) {
    let (passed, told) = gate(files);
    assert!(!passed && told.contains(what), "{files:?} was to be refused, saying `{what}`: {told}");
}

#[test]
fn an_empty_ledger_with_its_readme_and_template_passes() {
    let (passed, told) = gate(&[(README, &readme(&[]))]);
    assert!(passed, "{told}");
    assert!(told.contains("0 decisions"), "{told}");
}

#[test]
fn a_ledger_with_no_readme_or_no_template_is_refused() {
    refused(&[], "docs/decisions/README.md is not there");
    let blank = "# Template\n\n## Status\n\nproposed\n";
    refused(
        &[(README, &readme(&[])), (TEMPLATE, blank)],
        "docs/decisions/template.md: has no `## Reasons` section",
    );
}

#[test]
fn an_entry_listed_as_it_is_passes() {
    let one = entry("accepted", "2026-12-04");
    let index = readme(&["| [0001](0001-one-journal.md) | One journal | accepted | 2026-12-04 |"]);
    let (passed, told) = gate(&[(README, &index), ("docs/decisions/0001-one-journal.md", &one)]);
    assert!(passed, "{told}");
    assert!(told.contains("1 decisions, 0 superseded"), "{told}");
}

#[test]
fn an_entry_missing_a_section_or_saying_nothing_in_one_is_refused() {
    let index = readme(&["| [0001](0001-one.md) | One | accepted | 2026-12-04 |"]);
    let missing =
        entry("accepted", "2026-12-04").replace("## Alternatives considered\n\n- Another. It lost.\n\n", "");
    refused(
        &[(README, &index), ("docs/decisions/0001-one.md", &missing)],
        "docs/decisions/0001-one.md: has no `## Alternatives considered` section",
    );
    let empty = entry("accepted", "2026-12-04").replace("Why.", "");
    refused(
        &[(README, &index), ("docs/decisions/0001-one.md", &empty)],
        "docs/decisions/0001-one.md: its `## Reasons` section says nothing",
    );
    let swapped = entry("accepted", "2026-12-04").replace(
        "## Context\n\nWhat was so.\n\n## Decision\n\nWhat was decided.",
        "## Decision\n\nWhat was decided.\n\n## Context\n\nWhat was so.",
    );
    refused(
        &[(README, &index), ("docs/decisions/0001-one.md", &swapped)],
        "its sections are to be in the order",
    );
}

#[test]
fn a_status_or_date_it_may_not_have_is_refused() {
    let index = readme(&["| [0001](0001-one.md) | One | accepted | 2026-12-04 |"]);
    refused(
        &[(README, &index), ("docs/decisions/0001-one.md", &entry("done", "2026-12-04"))],
        "docs/decisions/0001-one.md: its status is `done`",
    );
    // Superseded says by which, as a link.
    refused(
        &[(README, &index), ("docs/decisions/0001-one.md", &entry("superseded by 0002", "2026-12-04"))],
        "its status is `superseded by 0002`",
    );
    refused(
        &[(README, &index), ("docs/decisions/0001-one.md", &entry("accepted", "4 December 2026"))],
        "its date is `4 December 2026`; write it YYYY-MM-DD",
    );
}

#[test]
fn a_superseded_entry_links_one_that_is_there() {
    let old = entry("superseded by [0002](0002-two.md)", "2026-12-01");
    let new = entry("accepted", "2026-12-04");
    let both = readme(&[
        "| [0001](0001-one.md) | One | superseded by [0002](0002-two.md) | 2026-12-01 |",
        "| [0002](0002-two.md) | Two | accepted | 2026-12-04 |",
    ]);
    let (passed, told) =
        gate(&[(README, &both), ("docs/decisions/0001-one.md", &old), ("docs/decisions/0002-two.md", &new)]);
    assert!(passed, "{told}");
    assert!(told.contains("2 decisions, 1 superseded"), "{told}");

    let alone = readme(&["| [0001](0001-one.md) | One | superseded by [0002](0002-two.md) | 2026-12-01 |"]);
    refused(
        &[(README, &alone), ("docs/decisions/0001-one.md", &old)],
        "docs/decisions/0001-one.md: is superseded by 0002, and docs/decisions/0002-two.md is not there",
    );
}

#[test]
fn the_index_lists_every_entry_with_its_status_and_date_and_nothing_else() {
    let one = entry("accepted", "2026-12-04");
    refused(
        &[(README, &readme(&[])), ("docs/decisions/0001-one.md", &one)],
        "docs/decisions/0001-one.md: is not in the index",
    );
    refused(
        &[(README, &readme(&["| [0001](0001-one.md) | One | accepted | 2026-12-04 |"]))],
        "lists 0001-one.md, which is not in docs/decisions/; an entry is never deleted",
    );
    refused(
        &[
            (README, &readme(&["| [0001](0001-one.md) | One | proposed | 2026-12-04 |"])),
            ("docs/decisions/0001-one.md", &one),
        ],
        "says 0001-one.md is `proposed`, and the entry says it is accepted",
    );
    refused(
        &[
            (README, &readme(&["| [0001](0001-one.md) | One | accepted | 2026-12-03 |"])),
            ("docs/decisions/0001-one.md", &one),
        ],
        "dates 0001-one.md 2026-12-03, and the entry says 2026-12-04",
    );
    refused(&[(README, "# Architectural decisions\n")], "has no `## Index` section");
}

#[test]
fn a_file_of_the_ledger_not_named_as_an_entry_is_refused() {
    let one = entry("accepted", "2026-12-04");
    for name in ["docs/decisions/1-one.md", "docs/decisions/0001_One.md", "docs/decisions/notes.txt"] {
        refused(&[(README, &readme(&[])), (name, &one)], &format!("{name}: an entry is named NNNN-name.md"));
    }
    let index = readme(&[
        "| [0001](0001-one.md) | One | accepted | 2026-12-04 |",
        "| [0001](0001-two.md) | Two | accepted | 2026-12-04 |",
    ]);
    refused(
        &[(README, &index), ("docs/decisions/0001-one.md", &one), ("docs/decisions/0001-two.md", &one)],
        "docs/decisions/0001-two.md: has the number 0001, which docs/decisions/0001-one.md has already",
    );
}
