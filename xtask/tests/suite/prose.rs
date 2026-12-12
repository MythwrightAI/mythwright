//! The `prose` gate: no new paragraph or list item of 150 words or more in
//! the public guides and the index of the documents, and a file's room for
//! the walls it had only goes down.

use crate::general::gate_said;
use xtask::prose::{LIMIT, judged, public, walls};

/// A sentence of ten words.
const TEN: &str = "One plain sentence that says what is true, and stops.";

/// `sentences` of [`TEN`] on lines of their own, one block.
fn block(sentences: usize) -> String {
    vec![TEN; sentences].join("\n")
}

fn files(all: &[(&str, &str)]) -> Vec<(String, String)> {
    all.iter().map(|(path, text)| (path.to_string(), text.to_string())).collect()
}

#[test]
fn a_paragraph_of_the_limit_or_more_is_a_wall_and_one_under_it_is_not() {
    assert_eq!(LIMIT, 150);
    let text = format!("# A guide\n\n{}\n\n{}\n", block(15), block(14));
    assert_eq!(walls(&text), [(3, 150)]);
}

#[test]
fn a_list_item_with_its_lines_is_one_block_and_the_next_item_begins_another() {
    let long = format!("- {}\n  {}", block(8).replace('\n', " "), block(8).replace('\n', "\n  "));
    let text = format!("Some items:\n\n{long}\n- {TEN}\n1. {}\n", block(15).replace('\n', " "));
    assert_eq!(walls(&text), [(3, 160), (13, 150)]);
}

#[test]
fn code_tables_headings_comments_and_front_matter_are_no_prose() {
    let many = block(20);
    let one = many.replace('\n', " ");
    let text = format!(
        "---\npublic: true\ntitle: {one}\n---\n\n<!--\n{many}\n-->\n\n```sh\n{many}\n```\n\n| {one} |\n|---|\n\n# {one}\n"
    );
    assert!(walls(&text).is_empty(), "{:?}", walls(&text));
}

#[test]
fn a_span_of_code_is_one_word_and_a_link_is_its_words() {
    let line = "Run `mw help up --all of it` as [the guide](first-run.md#a-long-anchor-here) says.";
    let text = vec![line; 30].join("\n");
    // Run, code, as, the, guide, says: six words a line.
    assert_eq!(walls(&text), [(1, 180)]);
}

#[test]
fn a_guide_is_public_by_its_mark_or_its_front_matter() {
    assert!(public("<!-- public -->\n\n# A guide\n"));
    assert!(public("---\npublic: true\n---\n# A guide\n"));
    assert!(!public("# A design record\n\n<!-- public -->\n"));
}

#[test]
fn a_file_may_keep_the_walls_its_room_gives_it_and_no_more() {
    let two = format!("{}\n\n{}\n", block(16), block(16));
    let room = [("docs/old.md", 2)];
    assert!(judged(&files(&[("docs/old.md", &two)]), &room).is_ok());
    let three = format!("{two}\n{}\n", block(20));
    let refused = judged(&files(&[("docs/old.md", &three)]), &room).unwrap_err();
    assert!(
        refused[0].contains("docs/old.md: 3 unbroken blocks") && refused[0].contains("line 35 (200 words)"),
        "{refused:?}"
    );
    let refused = judged(&files(&[("docs/new.md", &block(15))]), &room).unwrap_err();
    assert!(refused[0].contains("its room is 0"), "{refused:?}");
}

#[test]
fn a_file_with_fewer_walls_than_its_room_is_told_to_lower_it() {
    let refused = judged(&files(&[("docs/old.md", &block(15))]), &[("docs/old.md", 3)]).unwrap_err();
    assert!(refused[0].contains("lower its room") && refused[0].contains("to 1"), "{refused:?}");
}

#[test]
fn the_gate_holds_the_index_and_public_guides_and_leaves_other_documents_alone() {
    let wall = block(15);
    let (passed, told) =
        gate_said("prose", &[("docs/design-record.md", &wall), ("docs/working/notes.md", &wall)]);
    assert!(passed, "{told}");
    let guide = format!("<!-- public -->\n\n# A guide\n\n{wall}\n");
    let (passed, told) = gate_said("prose", &[("docs/README.md", &wall), ("docs/guide.md", &guide)]);
    assert!(!passed, "{told}");
    assert!(
        told.contains("docs/README.md: 1 unbroken blocks") && told.contains("docs/guide.md: 1 unbroken"),
        "{told}"
    );
    assert!(told.contains("skimmed past"), "the gate says why it exists: {told}");
}
