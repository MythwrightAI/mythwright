//! A page's `decide` blocks as plain text (card 1237), held to the cases the client reads too
//! (`ui/src/decidecases.json`): each block's id, question, choices and who may answer it.

use kernel::topics::decide::{self, Decide};
use serde_json::{Value, json};

fn cases() -> Value {
    let path = format!("{}/../../ui/src/decidecases.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn shown(block: &Decide) -> Value {
    let mut said = json!({
        "id": block.id, "question": block.question, "choices": block.choices, "asks": block.asks, "who": block.who,
    });
    if block.wrong.is_some() {
        said["wrong"] = json!(true);
    }
    said
}

#[test]
fn every_decide_block_is_read_as_the_client_reads_it() {
    for case in cases()["decides"].as_array().unwrap() {
        let body = case["body"].as_str().unwrap();
        let read: Vec<Value> = decide::decides(body).iter().map(shown).collect();
        assert_eq!(Value::Array(read), case["blocks"], "{}", case["says"]);
    }
}

#[test]
fn a_blocks_id_stays_as_text_is_written_above_and_below_it() {
    let body = "Ship it?\n\n```decide\nYes | No\n```\n";
    let id = decide::decides(body)[0].id.clone();
    let above =
        format!("# A heading\n\nA paragraph written later.\n\n```decide\nOne | Two\n```\n\n{body}\nMore.\n");
    let blocks = decide::decides(&above);
    assert_eq!(blocks.len(), 2);
    assert_eq!(blocks[1].id, id);
    assert_eq!(blocks[0].id, "a-paragraph-written-later");
}

#[test]
fn a_choice_is_named_by_its_words_whatever_their_capitals_or_by_its_number() {
    let block = &decide::decides("Go?\n\n```decide\nMake the change | Restarting is fine\n```\n")[0];
    assert_eq!(block.choice("make the change").unwrap(), "Make the change");
    assert_eq!(block.choice("2").unwrap(), "Restarting is fine");
    let refused = block.choice("Maybe").unwrap_err();
    assert!(refused.contains("`Make the change`, `Restarting is fine`"), "{refused}");
    assert!(block.choice("3").is_err() && block.choice("0").is_err());
}

#[test]
fn a_block_not_on_the_page_is_refused_naming_those_that_are() {
    let body = "Go?\n\n```decide\nYes | No\n```\n";
    assert_eq!(decide::decide_of(body, "go").unwrap().id, "go");
    let refused = decide::decide_of(body, "stay").unwrap_err();
    assert!(refused.contains("`go`"), "{refused}");
    assert!(decide::decide_of("No blocks.", "go").unwrap_err().contains("no `decide` block"));
}

#[test]
fn a_name_that_is_not_letters_digits_and_dashes_is_not_taken() {
    let block = &decide::decides("Go?\n\n```decide\nname: two words\nYes | No\n```\n")[0];
    assert_eq!(block.id, "go");
    assert!(decide::name_ok("restart_2-b") && !decide::name_ok("") && !decide::name_ok("a b"));
}

#[test]
fn who_is_people_unless_the_block_says_and_a_word_it_does_not_know_is_wrong() {
    let block = &decide::decides("Go?\n\n```decide\nYes | No\nwho: robots\n```\n")[0];
    assert!(block.wrong.as_deref().unwrap().contains("people, agents, anyone"));
}

#[test]
fn an_answer_is_said_with_who_gave_it_its_question_and_its_page() {
    assert_eq!(
        decide::said("Ada", Some("Yes"), None, "Ship it?", "Plans"),
        "Ada chose Yes on “Ship it?” in Plans"
    );
    assert_eq!(
        decide::said("Ada", None, Some("Not before May."), "", "Plans"),
        "Ada commented on a question in Plans: Not before May."
    );
}

#[test]
fn a_quoted_block_and_a_tilde_fence_are_blocks_too() {
    let body = "> Keep it?\n>\n> ```decide\n> Yes | No\n> ```\n\nAnd this?\n\n~~~decide\nA | B\n~~~\n";
    let ids: Vec<String> = decide::decides(body).into_iter().map(|one| one.id).collect();
    assert_eq!(ids, ["keep-it", "and-this"]);
}

#[test]
fn a_question_in_a_tab_is_found_in_the_pages_order_and_none_is_read_across_the_tabs_edge() {
    let body = "Ship it?\n\n```decide\nYes | No\n```\n\n````tabs\n## Notes\nShip it?\n\n```decide\nYes | No\n```\n\
                ## Vote\n```decide\nname: vote\nUp | Down\n```\n````\n```decide\nA | B\n```\n";
    let read: Vec<(String, String)> =
        decide::decides(body).into_iter().map(|one| (one.id, one.question)).collect();
    let said = |id: &str, question: &str| (id.to_string(), question.to_string());
    assert_eq!(
        read,
        [
            said("ship-it", "Ship it?"),
            said("ship-it-2", "Ship it?"),
            said("vote", "Vote"),
            said("decide", "")
        ]
    );
    assert_eq!(decide::decide_of(body, "vote").unwrap().choices, ["Up", "Down"]);
}
