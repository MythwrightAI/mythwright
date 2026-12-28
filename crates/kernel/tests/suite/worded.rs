//! A line of a record's history as it is read: what a behaviour's step did
//! is said as the factory's bot is called now, with whose work it was done
//! from after the sentence; anybody else's as it was written.

use kernel::Event;
use kernel::worded::{
    DID, PASSED, Rule, SENT_BACK, as_called, bare, credit, credited, from_what, replied, said, said_beside,
    through,
};
use serde_json::{Value, json};

/// Who a line says did it, what it says, what its event said, what the bot
/// is called now, and who and what it comes to.
type Case<'a> = (&'a str, &'a str, &'a Value, &'a str, (&'a str, &'a str));

#[test]
fn what_a_blueprints_step_did_is_said_as_the_bot_is_called_now_and_anybody_elses_as_it_was_written() {
    let moved = json!({ "through": "std/lane-round", "from": "ready", "to": "doing" });
    let planned = json!({ "through": "std/plan", "wrote": "agent:shop-architect-1" });
    let filled = json!({ "through": "std/fill", "credit": "Build times" });
    let cases: &[Case] = &[
        // Written as the bot is called now: as it was.
        (
            "conductor",
            "conductor moved it from ready to doing",
            &moved,
            "conductor",
            ("conductor", "conductor moved it from ready to doing"),
        ),
        // The bot called something else since: its new name.
        (
            "conductor",
            "conductor moved it from ready to doing",
            &moved,
            "foreman",
            ("foreman", "foreman moved it from ready to doing"),
        ),
        // A line from before, which said the blueprint as who did it.
        (
            "std/lane-round",
            "std/lane-round moved it from ready to doing",
            &moved,
            "conductor",
            ("conductor", "conductor moved it from ready to doing"),
        ),
        // Whose work it was done from, after the sentence, and once.
        (
            "conductor",
            "conductor added it to draft from what shop-architect-1 wrote",
            &planned,
            "foreman",
            ("foreman", "foreman added it to draft from what shop-architect-1 wrote"),
        ),
        (
            "conductor",
            "conductor added it to draft",
            &planned,
            "conductor",
            ("conductor", "conductor added it to draft from what shop-architect-1 wrote"),
        ),
        // From before, where it was said with the blueprint.
        (
            "std/plan (from what shop-architect-1 wrote)",
            "std/plan (from what shop-architect-1 wrote) added it to draft",
            &planned,
            "conductor",
            ("conductor", "conductor added it to draft from what shop-architect-1 wrote"),
        ),
        // A person's is theirs, whatever the bot is called.
        (
            "Ada",
            "Ada moved it from ready to doing",
            &json!({ "from": "ready" }),
            "foreman",
            ("Ada", "Ada moved it from ready to doing"),
        ),
        ("Ada", "Ada moved it", &json!({ "through": "" }), "foreman", ("Ada", "Ada moved it")),
        // What it was done for, after the bot: a pipeline's row, written under whoever applied it.
        (
            "Ada",
            "Ada added it",
            &filled,
            "conductor",
            ("conductor (Build times)", "conductor (Build times) added it"),
        ),
        // And as the daemon hands it, the bot called something else since.
        (
            "conductor (Build times)",
            "conductor (Build times) added it",
            &filled,
            "foreman",
            ("foreman (Build times)", "foreman (Build times) added it"),
        ),
    ];
    for (who, said, data, bot, (was, says)) in cases {
        assert_eq!(
            as_called(who, said, data, bot),
            (was.to_string(), says.to_string()),
            "{who}: {said} as {bot}"
        );
    }
    assert_eq!((through(&moved), through(&json!({ "through": "" }))), (Some("std/lane-round"), None));
    // A behaviour that stands in for a text is said by its name alone, as the text was.
    let named: Vec<&str> =
        ["std/feature@6", "std/feature", "council@4a1c", "@6", "std/x@"].map(bare).to_vec();
    assert_eq!(named, ["std/feature", "std/feature", "council", "@6", "std/x@"]);
    assert_eq!(
        from_what(&json!({ "through": "std/plan", "wrote": "user:ada" })),
        "",
        "only an agent is said to have written it"
    );
}

#[test]
fn the_usual_words_leave_out_which_blueprint_did_it_and_from_whose_work_which_are_said_after_the_line() {
    let rule = Rule { topic: "record.created".into(), says: None };
    let data =
        json!({ "id": "shop-notes-1", "collection": "notes", "through": "std/plan", "wrote": "agent:a" });
    let event = Event {
        seq: 1,
        ts: 0,
        topic: "record.created".into(),
        source: kernel::Source::actor("user:ada"),
        data,
    };
    assert_eq!(said(&rule, &event, "conductor"), "conductor: created (collection notes)");
}

#[test]
fn a_row_the_factory_wrote_for_something_is_stamped_as_its_own_for_that_and_nothing_else_is() {
    let filled = json!({ "through": "std/fill", "credit": "Build times" });
    assert_eq!(credited(&filled).as_deref(), Some("system:Build times"));
    assert_eq!(credit(&filled), Some("Build times"));
    for unsaid in [json!({ "through": "std/plan" }), json!({ "credit": "" }), json!({})] {
        assert_eq!(credited(&unsaid), None, "{unsaid}");
    }
    // The usual words say nothing of it, as they say nothing of which blueprint did it.
    let rule = Rule { topic: "record.created".into(), says: None };
    let mut data = filled.clone();
    data["collection"] = json!("build-times");
    let event = Event {
        seq: 1,
        ts: 0,
        topic: "record.created".into(),
        source: kernel::Source::actor("user:ada"),
        data,
    };
    assert_eq!(said(&rule, &event, "conductor"), "conductor: created (collection build-times)");
}

/// What a sentence of `card.left` comes to for what its event said.
fn left(data: Value) -> String {
    let rule = Rule {
        topic: "card.left".into(),
        says: Some("it was left for a person[, having been sent back {rounds} times][: {why}]".into()),
    };
    let event =
        Event { seq: 1, ts: 0, topic: "card.left".into(), source: kernel::Source::actor("user:ada"), data };
    said(&rule, &event, "conductor")
}

#[test]
fn each_part_in_square_brackets_is_said_only_where_every_name_in_it_says_something_each_decided_by_itself() {
    let why = "none of its 2 contenders' work could be kept (otter unkept, slate unkept)";
    let cases = [
        // No rounds and a why: the first part left out, the second said.
        (json!({ "why": why, "as": "" }), format!("it was left for a person: {why}")),
        (json!({ "why": why, "rounds": "" }), format!("it was left for a person: {why}")),
        (json!({ "why": why, "rounds": null }), format!("it was left for a person: {why}")),
        // Rounds and no why, or a why that says nothing.
        (json!({ "rounds": 2 }), "it was left for a person, having been sent back 2 times".to_string()),
        (
            json!({ "rounds": 2, "why": "" }),
            "it was left for a person, having been sent back 2 times".to_string(),
        ),
        (
            json!({ "rounds": 2, "why": "Wrong." }),
            "it was left for a person, having been sent back 2 times: Wrong.".to_string(),
        ),
        // Neither: the sentence alone.
        (json!({}), "it was left for a person".to_string()),
        (json!({ "rounds": "", "why": "" }), "it was left for a person".to_string()),
    ];
    for (data, says) in cases {
        assert_eq!(left(data.clone()), says, "{data}");
    }
    // A part of two names is said only where both say something, and with
    // a bracket in what is said, only the sentence's brackets are parts.
    let rule = Rule {
        topic: "x.y".into(),
        says: Some("{actor} did it[ from {from} to {to}][, saying {why}]".into()),
    };
    let event = |data: Value| Event {
        seq: 1,
        ts: 0,
        topic: "x.y".into(),
        source: kernel::Source::actor("user:ada"),
        data,
    };
    assert_eq!(
        said(&rule, &event(json!({ "from": "a", "why": "[x] y" })), "Ada"),
        "Ada did it, saying [x] y"
    );
    assert_eq!(said(&rule, &event(json!({ "from": "a", "to": "b" })), "Ada"), "Ada did it from a to b");
}

#[test]
fn a_reply_is_said_as_replied_to_whoever_said_what_it_answers() {
    let cases: [(&str, Option<&str>, &str); 4] = [
        ("Bob said: yes", Some("Ada"), "Bob replied to Ada: yes"),
        ("Bob said: yes", None, "Bob replied: yes"),
        ("Bob noted: yes", Some("Ada"), "Bob noted: yes (replying to Ada)"),
        ("Bob noted: yes", None, "Bob noted: yes (a reply)"),
    ];
    for (line, to, comes) in cases {
        assert_eq!(replied(line, "Bob", to), comes, "{line} to {to:?}");
    }
}

#[test]
fn a_card_approved_or_sent_back_is_said_so_and_not_as_a_move_whatever_its_board_was_declared_with() {
    let rule = Rule {
        topic: "board.item.moved".into(),
        says: Some(
            "{actor} moved it from {from} to {to}[ as {closed}][, saying: {note}][, giving it more rounds: {given}]".into(),
        ),
    };
    let cases = [
        (json!({ "to": "done" }), "Ada moved it from review to done"),
        (json!({ "to": "done", DID: PASSED }), "Ada approved it, and it went to done"),
        (
            json!({ "to": "done", DID: PASSED, "closed": "completed" }),
            "Ada approved it, and it went to done as completed",
        ),
        (
            json!({ "to": "doing", DID: SENT_BACK, "note": "Count it." }),
            "Ada sent it back to doing, saying: Count it.",
        ),
        (json!({ "to": "doing", DID: "another" }), "Ada moved it from review to doing"),
        // The rounds it was given are said where it went, and the words said with it end the line as they were ended.
        (
            json!({ "to": "doing", DID: SENT_BACK, "note": "Weigh it in kilos.", "given": 1 }),
            "Ada sent it back to doing with 1 more round, saying: Weigh it in kilos.",
        ),
        (json!({ "to": "doing", "given": 2 }), "Ada moved it from review to doing with 2 more rounds"),
    ];
    for (mut data, words) in cases {
        data["from"] = json!("review");
        let event: Event = serde_json::from_value(json!({
            "seq": 1, "ts": 0, "topic": "board.item.moved", "source": {}, "data": data,
        }))
        .unwrap();
        assert_eq!(said(&rule, &event, "Ada"), words);
    }
}

#[test]
fn a_turn_begun_again_says_whether_its_file_was_being_written_or_was_taken_away() {
    let says = "{actor}'s program met {file} as it was being written, and was tried again a moment later";
    let rule = Rule { topic: "agent.turn.again".into(), says: Some(says.into()) };
    let cases = [
        (
            json!({ "file": ".flaky.json" }),
            "Bob's program met .flaky.json as it was being written, and was tried again a moment later",
        ),
        (
            json!({ "file": "/shop/.git/worktrees/shop-2", "gone": true }),
            "Bob's program was not started, since /shop/.git/worktrees/shop-2 was taken away just then, and was \
             started again at once",
        ),
    ];
    for (data, words) in cases {
        let event: Event = serde_json::from_value(json!({
            "seq": 1, "ts": 0, "topic": "agent.turn.again", "source": {}, "data": data,
        }))
        .unwrap();
        assert_eq!(said(&rule, &event, "Bob"), words);
    }
}

#[test]
fn an_approval_with_nothing_to_follow_says_where_the_card_stays() {
    let rule = Rule { topic: "card.approved".into(), says: Some("{by} approved it[: {words}]".into()) };
    let cases = [
        (json!({ "by": "Ada", "stays": "review" }), "Ada approved it, and it stays in review"),
        (
            json!({ "by": "Ada", "stays": "review", "words": "Neat." }),
            "Ada approved it, and it stays in review: Neat.",
        ),
        (json!({ "by": "shop-reviewer-1", "words": "It holds." }), "shop-reviewer-1 approved it: It holds."),
    ];
    for (data, words) in cases {
        let event: Event = serde_json::from_value(json!({
            "seq": 1, "ts": 0, "topic": "card.approved", "source": {}, "data": data,
        }))
        .unwrap();
        assert_eq!(said(&rule, &event, "Ada"), words);
    }
}

/// The lines of a history, each its topic and what its event said, and whether each says what a line beside it does.
type Beside<'a> = (&'a [(&'a str, &'a Value)], &'a [bool]);

#[test]
fn an_approval_said_in_its_move_and_a_card_come_where_its_move_says_are_said_once() {
    let (passed, moved) = (json!({ "to": "done", DID: PASSED }), json!({ "to": "done" }));
    let (approval, done, other) =
        (json!({ "by": "Ada" }), json!({ "stage": "done" }), json!({ "stage": "review" }));
    let cases: &[Beside] = &[
        (
            &[
                ("card.approved", &json!({"by":"first"})),
                ("card.approved", &approval),
                ("board.item.moved", &passed),
            ],
            &[false, true, false],
        ),
        // Approved where its stage hands it on: one line for one act.
        (
            &[("card.approved", &approval), ("board.item.moved", &passed), ("card.finished", &done)],
            &[true, false, true],
        ),
        // Moved by hand, the approval another act; it came where the move says.
        (
            &[("card.approved", &approval), ("board.item.moved", &moved), ("card.finished", &done)],
            &[false, false, true],
        ),
        // Approved where it stays.
        (&[("board.item.moved", &moved), ("card.approved", &approval)], &[false, false]),
        // Come to a column its last move did not say, or with no move before it.
        (&[("board.item.moved", &moved), ("card.finished", &other)], &[false, false]),
        (&[("card.finished", &done)], &[false]),
    ];
    for (lines, beside) in cases {
        let found: Vec<bool> = (0..lines.len()).map(|at| said_beside(lines, at)).collect();
        assert_eq!(&found, beside, "{lines:?}");
    }
    assert!(!said_beside(&[], 0));
}
