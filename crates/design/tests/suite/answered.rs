//! What a designer's answer holds (`design::answered`).

use design::answered::{Held, files_in, held_in, held_over, held_text, shown_again, words_of};

#[test]
fn an_answer_s_files_are_its_json_blocks_with_a_path_of_the_design_in_order_the_last_said_of_a_path_kept() {
    let cases: &[(&str, &[(&str, &str)])] = &[
        ("Here.\n```json design/screens/a.json\n{\"a\":1}\n```\n", &[("design/screens/a.json", "{\"a\":1}")]),
        (
            "```json design/screens/a.json\n{}\n```\nand\n```json design/canvas.json  (the canvas)\n[1]\n\n```",
            &[("design/screens/a.json", "{}"), ("design/canvas.json", "[1]")],
        ),
        (
            "```json design/screens/a.json\n{\"v\":1}\n```\n```json design/screens/b.json\n{}\n```\n```json design/screens/a.json\n{\"v\":2}\n```",
            &[("design/screens/b.json", "{}"), ("design/screens/a.json", "{\"v\":2}")],
        ),
        ("```json\n{}\n```\n```js design/x.js\n1\n```\n```json notes/a.json\n{}\n```", &[]),
        ("No files at all.", &[]),
    ];
    for (reply, files) in cases {
        let found = files_in(reply);
        let found: Vec<(&str, &str)> =
            found.iter().map(|(path, text)| (path.as_str(), text.as_str())).collect();
        assert_eq!(found, *files, "{reply}");
    }
}

#[test]
fn what_an_answer_says_beside_its_files_is_its_words_without_the_code_at_most_two_thousand_characters() {
    assert_eq!(words_of("Here it is.\n```json design/screens/a.json\n{}\n```\n"), "Here it is.");
    assert_eq!(words_of("One.\n\n\n\n```json design/a.json\n{}\n```\n\n\n\nTwo."), "One.\n\nTwo.");
    let long = "é".repeat(2500);
    let said = words_of(&long);
    assert_eq!(said.chars().count(), 2000);
    assert!(said.ends_with('…'));
}

fn held(path: &str, before: Option<&str>, after: &str) -> Held {
    Held { path: path.into(), before: before.map(str::to_string), after: after.into() }
}

#[test]
fn the_files_a_card_holds_are_read_back_as_they_were_written_and_nothing_where_it_holds_none() {
    let files = vec![
        held("design/screens/a.json", None, "{\"a\":1}"),
        held("design/canvas.json", Some("{}"), "{\"pages\":[]}"),
    ];
    assert_eq!(held_in(&held_text(&files)), files);
    // As the blueprint wrote them before it was given them (`JSON.stringify`), and as nothing.
    let written = r#"[{"path":"design/screens/a.json","before":null,"after":"{}"}]"#;
    assert_eq!(held_in(written), [held("design/screens/a.json", None, "{}")]);
    for nothing in ["", "[]", "not JSON", "{\"path\":\"a\"}", r#"[{"before":"{}"}]"#] {
        assert_eq!(held_in(nothing), [], "{nothing}");
    }
}

#[test]
fn files_made_again_for_changes_keep_what_each_was_when_the_designer_was_first_asked() {
    let earlier =
        [held("design/screens/a.json", Some("first"), "made"), held("design/screens/b.json", None, "made")];
    let checked = vec![
        held("design/screens/a.json", Some("now"), "made again"),
        held("design/screens/b.json", Some("made"), "made again"),
        held("design/screens/c.json", None, "new"),
    ];
    assert_eq!(
        held_over(checked, &earlier),
        [
            held("design/screens/a.json", Some("first"), "made again"),
            held("design/screens/b.json", None, "made again"),
            held("design/screens/c.json", None, "new"),
        ]
    );
}

#[test]
fn the_files_asked_to_be_changed_are_shown_again_as_the_designer_answered_them() {
    let earlier = [held("design/screens/a.json", None, "{}"), held("design/canvas.json", Some("[]"), "[1]")];
    assert_eq!(
        shown_again(&earlier),
        "```json design/screens/a.json\n{}\n```\n\n```json design/canvas.json\n[1]\n```"
    );
    assert_eq!(shown_again(&[]), "");
}
