//! A page's `decide` blocks as plain text (card 1237), held to the cases the client reads too
//! (`crates/kernel/tests/cases/decidecases.json`): each block's id, question, choices and who may answer it.

use kernel::topics::decide::{self, Decide};
use serde_json::{Value, json};

fn cases() -> Value {
    let path = format!("{}/tests/cases/decidecases.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn shown(block: &Decide) -> Value {
    let mut said = json!({
        "id": block.id, "question": block.question, "choices": block.choices, "asks": block.asks, "who": block.who,
    });
    if block.many {
        said["many"] = json!(true);
    }
    if !block.groups.is_empty() {
        let groups: Vec<Value> =
            block.groups.iter().map(|one| json!({ "name": one.name, "choices": one.choices })).collect();
        said["groups"] = json!(groups);
    }
    if block.wrong.is_some() {
        said["wrong"] = json!(true);
    }
    said
}

#[test]
fn every_decide_block_is_read_as_the_client_reads_it() {
    for case in cases()["decides"].as_array().unwrap() {
        let body = case["body"].as_str().unwrap();
        // A case may say what the factory's `decide.most` is; else it is its default.
        let most = case["most"].as_u64().map_or(decide::Limits::default().most, |most| most as usize);
        let read: Vec<Value> = decide::decides_within(body, most).iter().map(shown).collect();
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

#[test]
fn several_choices_are_one_answer_only_where_the_block_says_many_kept_in_its_order() {
    let blocks =
        decide::decides("Which?\n\n```decide\nA | B | C\nmany: yes\n```\n\nOne?\n\n```decide\nA | B\n```\n");
    let asked = |words: &[&str]| words.iter().map(|one| one.to_string()).collect::<Vec<_>>();
    assert_eq!(blocks[0].chosen(&asked(&["c", "1"])).unwrap(), ["A", "C"]);
    assert_eq!(blocks[0].chosen(&asked(&["B | 3 | b"])).unwrap(), ["B", "C"]);
    assert_eq!(decide::kept_as(&["A".into(), "C".into()]), "A | C");
    assert_eq!(blocks[0].still("A | C"), Some(vec!["A".to_string(), "C".to_string()]));
    assert_eq!(blocks[0].still("A | D"), None, "an answer of a choice no longer there is none");
    assert!(blocks[1].chosen(&asked(&["A", "B"])).unwrap_err().contains("takes one choice"));
    assert_eq!(blocks[1].chosen(&asked(&["2"])).unwrap(), ["B"]);
    assert!(blocks[1].chosen(&[]).is_err());
}

#[test]
fn whom_a_block_is_for_is_asked_of_people_agents_and_anyone_alike_and_words_alone_are_anyones() {
    let block =
        |who: &str| decide::decides(&format!("Go?\n\n```decide\nYes | No\nwho: {who}\n```\n"))[0].clone();
    // (person, agent, choosing)
    assert!(
        decide::refused(&block("people"), false, true, true).unwrap().contains("never answers for a person")
    );
    assert!(decide::refused(&block("people"), false, true, false).is_none(), "an agent replies with words");
    assert!(decide::refused(&block("people"), false, false, false).is_some(), "a key is neither");
    assert!(decide::refused(&block("agents"), true, false, true).is_some());
    assert!(decide::refused(&block("anyone"), false, true, true).is_none());
    assert_eq!(decide::asked(false, Some("  ")), Err("Say a `choice`, a `comment`, or both.".to_string()));
    assert_eq!(decide::asked(true, Some(" Fine. ")), Ok(Some("Fine.".to_string())));
}

#[test]
fn a_block_held_to_sixteen_takes_sixteen_choices_one_a_line_or_split_and_several_of_them_where_it_says_many()
{
    let letters: Vec<String> = (b'A'..=b'Q').map(|one| char::from(one).to_string()).collect();
    let body = format!(
        "Which?\n\n```decide\n{}\nmany: yes\n```\n\nToo many?\n\n```decide\n{}\n```\n",
        letters[..16].join("\n"),
        letters.join(" | ")
    );
    let blocks = decide::decides_within(&body, 16);
    assert_eq!((blocks[0].choices.len(), &blocks[0].wrong), (16, &None));
    let asked: Vec<String> = ["16", "10", "a"].iter().map(|one| one.to_string()).collect();
    assert_eq!(blocks[0].chosen(&asked).unwrap(), ["A", "J", "P"]);
    assert!(blocks[1].wrong.as_deref().is_some_and(|wrong| wrong.contains("offers 2 to 16 choices")));
}

#[test]
fn a_block_offers_as_many_choices_as_the_factory_says_a_hundred_where_nobody_says() {
    let of = |count: usize| {
        let choices: Vec<String> = (1..=count).map(|nth| format!("Choice {nth}")).collect();
        format!("Which?\n\n```decide\n{}\n```\n", choices.join("\n"))
    };
    assert_eq!(decide::Limits::default(), decide::Limits { most: 100, find_after: 12, group_after: 10 });
    assert!(decide::decides(&of(100))[0].wrong.is_none());
    let refused = decide::decides(&of(101))[0].wrong.clone().unwrap();
    assert!(refused.contains("offers 2 to 100 choices") && refused.contains("`decide.most`"), "{refused}");
    assert!(decide::decides_within(&of(101), 150)[0].wrong.is_none());
    assert!(decide::decides_within(&of(17), 16)[0].wrong.is_some());
}

#[test]
fn a_choice_is_named_by_its_group_and_its_words_and_a_choice_offered_twice_is_wrong() {
    let body = "Which?\n\n```decide\nNone\ngroup: Colour\nRed | Blue\ngroup: Size\nSmall\nLarge\n```\n";
    let block = &decide::decides(body)[0];
    assert_eq!(block.choices, ["None", "Red", "Blue", "Small", "Large"]);
    assert_eq!(block.groups.len(), 2);
    assert_eq!(block.choice("colour/blue").unwrap(), "Blue");
    assert_eq!(block.choice("Size / Large").unwrap(), "Large");
    assert_eq!(block.choice("large").unwrap(), "Large");
    assert!(block.choice("Size/Red").is_err());
    let twice = &decide::decides("Which?\n\n```decide\ngroup: A\nRed | Blue\ngroup: B\nred\n```\n")[0];
    assert!(twice.wrong.as_deref().unwrap().contains("offered twice"), "{twice:?}");
    let empty = &decide::decides("Which?\n\n```decide\nRed | Blue\ngroup: B\n```\n")[0];
    assert!(empty.wrong.as_deref().unwrap().contains("offers no choices"), "{empty:?}");
}

#[test]
fn the_settings_of_the_factorys_questions_are_read_held_to_their_bounds_and_changed_by_name() {
    let said = |value: Value| value.as_object().unwrap().clone();
    assert_eq!(decide::Limits::read(&said(json!({ "most": 40 }))).unwrap().most, 40);
    assert!(decide::Limits::read(&said(json!({ "most": 1 }))).unwrap_err().contains("from 2 to 1000"));
    assert!(decide::Limits::read(&said(json!({ "fewest": 3 }))).unwrap_err().contains("`decide.most`"));
    let now =
        decide::Limits::changed(&said(json!({ "most": 40 })), &said(json!({ "decide.find_after": "5" })))
            .unwrap();
    assert_eq!(
        decide::Limits::read(&now).unwrap(),
        decide::Limits { most: 40, find_after: 5, group_after: 10 }
    );
    let back = decide::Limits::changed(&now, &said(json!({ "most": null }))).unwrap();
    assert_eq!(decide::Limits::read(&back).unwrap().most, 100);
}
