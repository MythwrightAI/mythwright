//! The card's round (`std/lane-round`, `std/work`, `std/turn`,
//! `std/keep`, `std/send`, `std/run`), case by case: what each decides for
//! each view, and that every answer is one the runner can read.

use behaviour::{Behaviour, Behaviours, Done, DoneStatus, View, read};
use serde_json::{Map, Value, json};

/// What the behaviour `name` is shown: its settings as its meta fills
/// them, with `over` said, and what was done so far.
fn view(name: &str, over: Value, done: Vec<Done>) -> (std::sync::Arc<dyn Behaviour>, View) {
    let found = behaviours::shipped().find(name, None).unwrap();
    let mut about = Map::new();
    for setting in &found.meta().takes {
        about.insert(setting.name.clone(), setting.default.clone().unwrap_or(Value::Null));
    }
    about.extend(json!({ "project": "shop", "item": "shop-1" }).as_object().cloned().unwrap());
    about.extend(over.as_object().cloned().unwrap_or_default());
    let instance = json!({ "id": "inst-1", "key": "k", "project": "shop" }).as_object().cloned().unwrap();
    (found, View { about, done, instance, ..View::default() })
}

fn ended(key: &str, does: &str, output: Value) -> Done {
    Done {
        key: key.into(),
        does: does.into(),
        status: DoneStatus::Ended,
        output,
        why: None,
        attempts: 0,
        duration_ms: None,
    }
}

fn failed(key: &str, does: &str, why: &str, output: Value) -> Done {
    Done {
        key: key.into(),
        does: does.into(),
        status: DoneStatus::Failed,
        output,
        why: Some(why.into()),
        attempts: 0,
        duration_ms: None,
    }
}

/// What `name` answers, read as the runner reads it: the keys and actions
/// it decides, in order, or how it ends.
fn answered(name: &str, over: Value, done: Vec<Done>) -> (Vec<String>, Value) {
    let (found, view) = view(name, over, done);
    let answer = found.next(&view.to_value()).unwrap();
    read(found.meta(), &view, &answer).unwrap_or_else(|why| panic!("{name}: {why}"));
    let decided = match answer.get("end") {
        Some(outcome) => vec![format!("end {}", outcome.as_str().unwrap())],
        None => answer["do"]
            .as_array()
            .unwrap()
            .iter()
            .map(|one| format!("{} {}", one["key"].as_str().unwrap(), one["do"].as_str().unwrap()))
            .collect(),
    };
    (decided, answer)
}

fn card(status: &str) -> Value {
    json!({ "id": "shop-1", "title": "Add a cart", "body": "A cart.", "status": status, "moved": [], "more": {} })
}

#[test]
fn each_of_the_round_is_found_by_its_name_and_the_version_after_its_texts_last() {
    let shipped = behaviours::shipped();
    for (name, version) in [
        ("std/lane-round", "16"),
        ("std/lane-round", "17"),
        ("std/lane-round", "18"),
        ("std/work", "12"),
        ("std/work", "13"),
        ("std/turn", "9"),
        ("std/turn", "10"),
        ("std/turn", "11"),
        ("std/keep", "3"),
        ("std/send", "3"),
        ("std/run", "9"),
    ] {
        let found = shipped.find(name, Some(version)).unwrap();
        assert_eq!(found.meta().named(), format!("{name}@{version}"));
    }
}

#[test]
fn a_branch_sent_is_said_of_the_card_and_where_the_work_is_reported_and_one_not_sent_says_why() {
    let place = || ended("where", "place.changed", json!({ "dir": ".lanes/shop-1" }));
    let cases: Vec<(Value, Vec<Done>, Vec<&str>)> = vec![
        (json!({}), vec![], vec!["where place.changed"]),
        (
            json!({ "channel": "shop" }),
            vec![place(), ended("publish", "place.send", json!({}))],
            vec!["where place.changed", "publish place.send", "pushed emit"],
        ),
        (
            json!({ "channel": "shop" }),
            vec![place(), ended("publish", "place.send", json!({})), ended("pushed", "emit", json!({}))],
            vec!["where place.changed", "publish place.send", "pushed emit", "sent channel.post"],
        ),
        (
            json!({ "channel": "shop" }),
            vec![place(), failed("publish", "place.send", "no remote", Value::Null)],
            vec!["where place.changed", "publish place.send", "unsent channel.post"],
        ),
        (json!({}), vec![place(), failed("publish", "place.send", "no remote", Value::Null)], vec!["end on"]),
    ];
    for (over, done, meant) in cases {
        assert_eq!(answered("std/send", over, done).0, meant);
    }
    let (_, answer) = answered("std/send", json!({ "key": "bot" }), vec![place()]);
    assert_eq!(answer["do"][1]["env"], json!({ "FACTORY_REMOTE_KEY": { "secret": "bot" } }));
}

#[test]
fn work_that_cannot_be_kept_is_said_of_the_card_and_what_becomes_of_it_is_what_it_gives() {
    let place = || ended("where", "place.changed", json!({ "dir": ".lanes/shop-1" }));
    let unkept = || ended("keep", "place.keep", json!({ "unkept": "a hook said no", "said": "all of it" }));
    let (decided, _) = answered("std/keep", json!({ "channel": "shop" }), vec![place(), unkept()]);
    assert_eq!(decided, ["where place.changed", "keep place.keep", "unkept emit"]);
    let next =
        ended("next", "place.unkept", json!({ "ends": "back", "again": true, "says": "It goes back." }));
    let done = vec![place(), unkept(), ended("unkept", "emit", json!({})), next.clone()];
    let (decided, answer) = answered("std/keep", json!({ "channel": "shop" }), done.clone());
    assert_eq!(decided.last().unwrap(), "uncommitted channel.post");
    let body = answer["do"][4]["with"]["body"].as_str().unwrap();
    assert!(body.ends_with("still in .lanes/shop-1: a hook said no. It goes back."), "{body}");
    let mut all = done;
    all.push(ended("uncommitted", "channel.post", json!({})));
    let (decided, answer) = answered("std/keep", json!({ "channel": "shop" }), all);
    assert_eq!(decided, ["end on"]);
    assert_eq!(answer["said"], json!({ "came": "back", "why": "all of it", "unkept": true }));
    // Kept, it goes on.
    let kept = ended("keep", "place.keep", json!({ "unkept": "" }));
    let (_, answer) = answered("std/keep", json!({}), vec![place(), kept]);
    assert_eq!(answer["said"], json!({ "came": "on", "why": "", "unkept": false }));
}

#[test]
fn a_command_is_run_where_its_card_was_worked_watched_past_its_time_and_comes_to_what_it_printed() {
    let place = || ended("where", "place.changed", json!({ "dir": ".lanes/shop-1", "there": true }));
    let at = || ended("at", "segments.where", json!({ "runs": true, "dir": "/p/.lanes/shop-1", "why": "" }));
    let over = json!({ "command": "make test", "warn_after": "20m", "asking": "7" });
    let (decided, answer) = answered("std/run", over.clone(), vec![place(), at()]);
    assert_eq!(decided, ["where place.changed", "at segments.where", "ran shell"]);
    let ran = &answer["do"][2];
    assert_eq!(ran["with"]["env"]["CARD"], "shop-1");
    assert_eq!(ran["watch"][0]["after"], "20m");
    assert_eq!(ran["watch"][0]["emit"]["running_ms"], "${self.duration_ms}");
    // One that did not pass is shown what it printed.
    let printed = json!({ "code": 2, "stdout": "1 failed", "stderr": "", "duration_ms": 40 });
    let done = vec![place(), at(), failed("ran", "shell", "exited with code 2: 1 failed", printed)];
    let (decided, answer) = answered("std/run", over, done);
    assert_eq!(decided.last().unwrap(), "comes segments.ran");
    assert_eq!(answer["do"][3]["with"]["printed"], "1 failed");
    assert_eq!(answer["do"][3]["with"]["ok"], false);
    // With nothing to run, no command is run and none is watched.
    let nothing = ended("at", "segments.where", json!({ "runs": false, "dir": "", "why": "no command" }));
    let (decided, _) = answered("std/run", json!({}), vec![place(), nothing]);
    assert_eq!(decided, ["where place.changed", "at segments.where", "comes segments.ran"]);
}

#[test]
fn a_turn_asks_its_agent_by_the_word_it_was_given_and_once_more_where_its_time_ran_out() {
    let words =
        json!({ "asking": "round-7", "options": ["done", "ask"], "cut": "round-7-cut", "after": "Sum up." });
    let first = || {
        vec![
            ended("card", "board.get", card("doing")),
            ended("words", "turn.came", words.clone()),
            ended("asks", "text.put", json!({ "text": "Do it." })),
        ]
    };
    let (decided, answer) = answered("std/turn", json!({ "thread": "lane", "way": "b" }), first());
    assert_eq!(decided.last().unwrap(), "turn agent.task");
    let turn = &answer["do"][3]["with"];
    assert_eq!(
        (&turn["asking"], &turn["thread"], &turn["prompt"]),
        (&json!("round-7"), &json!("lane:shop-1:b"), &json!("Do it."))
    );
    let mut done = first();
    done.push(ended(
        "turn",
        "agent.task",
        json!({ "cut": true, "slot": "shop-worker-1", "available": true }),
    ));
    let (decided, answer) = answered("std/turn", json!({ "lasts": "45m" }), done.clone());
    assert_eq!(decided.last().unwrap(), "summed agent.task");
    assert_eq!(answer["do"][4]["with"]["asking"], "round-7-cut");
    done.push(ended("summed", "agent.task", json!({ "decision": "done", "reply": "Half of it." })));
    let (_, answer) = answered("std/turn", json!({ "lasts": "45m" }), done.clone());
    assert_eq!(
        (&answer["do"][5]["key"], &answer["do"][5]["with"]["reply"]),
        (&json!("comes"), &json!("Half of it."))
    );
    // Nearly done, it is given once more to the same agent, as itself.
    done.push(ended(
        "comes",
        "work.worked",
        json!({ "came": "on", "nearly": true, "why": "Tests are left." }),
    ));
    let (decided, answer) = answered("std/turn", json!({ "lasts": "45m" }), done);
    assert_eq!(decided.last().unwrap(), "again call");
    let again = &answer["do"][6]["with"];
    assert_eq!(again["blueprint"], "std/turn");
    assert_eq!((&again["with"]["agent"], &again["with"]["given"]), (&json!("shop-worker-1"), &json!(1)));
}

#[test]
fn a_turn_looked_at_by_several_may_seat_an_external_agent_and_one_agents_turn_never_does() {
    let words = json!({ "asking": "round-7", "options": ["approve", "send_back"] });
    let done = || {
        vec![
            ended("card", "board.get", card("review")),
            ended("words", "turn.came", words.clone()),
            ended("asks", "text.put", json!({ "text": "Look at it." })),
        ]
    };
    // A council of a row of `segments` (card 1345): its seats may be external agents, waited for as long as the row
    // says, and a day where it says nothing (`agent.task` reads none as a day).
    let (_, answer) = answered("std/turn", json!({ "seats": 2, "seat_waits": "4h" }), done());
    let turn = &answer["do"][3]["with"];
    assert_eq!((&turn["external"], &turn["waits"], &turn["seats"]), (&json!(true), &json!("4h"), &json!(2)));
    assert!(turn.get("program_apart").is_none(), "it keeps out no program it was not told to: {turn}");
    let (_, answer) = answered("std/turn", json!({ "seats": 2 }), done());
    let turn = &answer["do"][3]["with"];
    assert_eq!((&turn["external"], turn.get("waits")), (&json!(true), None));
    // One agent's turn is work, which an external agent is never given.
    let (_, answer) = answered("std/turn", json!({ "seat_waits": "4h" }), done());
    let turn = &answer["do"][3]["with"];
    assert_eq!((turn.get("external"), turn.get("waits")), (None, None), "{turn}");
}

#[test]
fn a_card_whose_place_cannot_be_made_is_not_worked_and_its_run_fails_saying_why() {
    let done = vec![
        ended("card", "board.get", card("doing")),
        failed("made", "place.make", "git said no", Value::Null),
    ];
    let (decided, answer) = answered("std/work", json!({}), done);
    // Decided as the text's step that fails it, so the run says what the text's says.
    assert_eq!(decided, ["card board.get", "made place.make", "unplaced fail"]);
    let message = answer["do"][2]["with"]["message"].as_str().unwrap();
    assert!(message.starts_with("shop-1 was not worked: git said no. It stays in doing."), "{message}");
}

#[test]
fn work_gives_its_card_to_the_turn_that_stands_in_for_the_text_and_says_who_worked_it() {
    let done = vec![
        ended("card", "board.get", card("doing")),
        ended("made", "place.make", json!({ "dir": ".lanes/shop-1", "unasked": "" })),
        ended("discussed", "record.said", json!({ "text": "" })),
        ended("asks", "text.put", json!({ "text": "Work it." })),
    ];
    let (decided, answer) = answered("std/work", json!({ "place": "shop-pool" }), done.clone());
    assert_eq!(decided.last().unwrap(), "work call");
    let work = &answer["do"][4]["with"];
    assert_eq!((&work["blueprint"], &work["as"]), (&json!("std/turn"), &json!("turn-shop-1")));
    let mut done = done;
    done.push(ended(
        "work",
        "call",
        json!({ "came": "on", "slot": "shop-worker-1", "there": true, "restarted": 1 }),
    ));
    // One after another, as the text's steps go.
    for (key, next) in [("given_back", "worked emit"), ("worked", "went_on emit")] {
        assert_eq!(
            answered("std/work", json!({ "place": "shop-pool" }), done.clone()).0.len(),
            done.len() + 1
        );
        done.push(ended(key, "emit", json!({})));
        let (decided, _) = answered("std/work", json!({ "place": "shop-pool" }), done.clone());
        assert_eq!(decided.last().unwrap(), next);
    }
}

#[test]
fn a_round_goes_through_its_list_a_thing_at_a_time_under_the_names_the_text_calls_them_by() {
    let got = |status: &str| ended("card", "board.get", card(status));
    let begun = || {
        vec![
            ended("planned", "board.get", card("ready")),
            got("ready"),
            ended("still", "work.held", json!({ "came": "take" })),
            ended("claim", "board.move", json!({})),
        ]
    };
    let (decided, answer) = answered("std/lane-round", json!({}), begun());
    assert_eq!(decided.last().unwrap(), "first segments.next");
    assert_eq!(answer["do"][4]["with"]["usual"][0]["does"], "std/work");
    let next = |name: &str, nth: i64| json!({ "calls": true, "name": name, "nth": nth, "with": { "role": "worker" } });
    let mut done = begun();
    done.push(ended("first", "segments.next", next("std/work@12", 1)));
    let (_, answer) = answered("std/lane-round", json!({}), done.clone());
    let one = &answer["do"][5];
    assert_eq!((&one["key"], &one["with"]["as"]), (&json!("one"), &json!("segment-shop-1-1")));
    assert_eq!(one["with"]["with"], json!({ "project": "shop", "item": "shop-1", "role": "worker" }));
    done.push(ended("one", "call", json!({ "came": "on" })));
    done.push(ended("second", "segments.next", next("std/keep@3", 2)));
    done.push(ended("segment-2", "call", json!({ "came": "on" })));
    done.push(ended("after-2", "segments.next", next("std/send@3", 3)));
    let (decided, _) = answered("std/lane-round", json!({}), done.clone());
    assert_eq!(decided.last().unwrap(), "segment-3 call");
    done.push(ended("segment-3", "call", json!({ "came": "on" })));
    let on = json!({ "calls": false, "came": "on", "nth": 3, "journey": { "available": true } });
    done.push(ended("after-3", "segments.next", on.clone()));
    done.push(ended("last", "segments.next", on));
    done.push(ended("now", "board.get", card("doing")));
    done.push(ended("mine", "work.held", json!({ "came": "mine" })));
    let (decided, _) = answered("std/lane-round", json!({}), done.clone());
    assert_eq!(decided.last().unwrap(), "review board.move");
    done.push(ended("review", "board.move", json!({})));
    let (_, answer) = answered("std/lane-round", json!({}), done);
    assert_eq!(answer["said"]["available"], true);
    assert_eq!((&answer["said"]["again"], &answer["said"]["left"]), (&json!(false), &json!(false)));
}

#[test]
fn a_round_whose_thing_failed_leaves_its_card_for_a_person_and_fails_with_the_steps_it_came_up_through() {
    let done = vec![
        ended("planned", "board.get", card("doing")),
        ended("card", "board.get", card("doing")),
        ended("still", "work.held", json!({ "came": "mine" })),
        ended("first", "segments.next", json!({ "calls": true, "name": "std/work", "nth": 1 })),
    ];
    // What it calls may not fail: the runner fails the round with it, as
    // the text's, with the step's name before what the thing said.
    let (_, answer) = answered("std/lane-round", json!({}), done);
    assert_eq!((&answer["do"][4]["key"], &answer["do"][4]["must"]), (&json!("one"), &json!(true)));
    // And as it fails the card is left, as the text's `on_fail` leaves it.
    let found = behaviours::shipped().find("std/lane-round", None).unwrap();
    let on_fail = &found.meta().on_fail;
    assert_eq!(on_fail[0]["do"], "board.update");
    assert_eq!(
        on_fail[0]["with"]["fields"]["again"],
        json!(["left", "${ run.error ?? 'its round failed' }"])
    );
}

#[test]
fn a_card_moved_away_before_its_turn_is_not_taken_and_the_round_gives_what_the_text_gives() {
    let done =
        vec![ended("planned", "board.get", card("backlog")), ended("card", "board.get", card("backlog"))];
    let (decided, answer) = answered("std/lane-round", json!({}), done);
    assert_eq!(decided, ["end on"]);
    let said = json!({
        "available": null, "asked": false, "asker": "", "question": "", "again": false, "why": "",
        "back": false, "left": false, "leaves": "", "left_as": "", "says": "", "by": "", "reply": "", "reported": [],
    });
    assert_eq!(answer["said"], said);
}

#[test]
fn a_round_waits_for_the_cards_it_is_after_and_for_its_place_before_it_takes_its_card() {
    let mut after = card("ready");
    after["more"]["after"] = json!(["shop-0"]);
    let (decided, answer) =
        answered("std/lane-round", json!({ "pool": "p" }), vec![ended("planned", "board.get", after)]);
    assert_eq!(decided, ["planned board.get", "due wait"]);
    assert_eq!(answer["do"][1]["with"]["where"], "event.data.card == \"shop-1\"");
    let done = vec![ended("planned", "board.get", card("ready"))];
    let (decided, answer) = answered("std/lane-round", json!({ "pool": "p" }), done);
    assert_eq!(decided, ["planned board.get", "place wait"]);
    assert_eq!(
        answer["do"][1]["with"]["say"],
        json!({ "topic": "pool.asked", "pool": "p", "about": "shop-1" })
    );
}

/// What a card's worker asks or reports for a person (`std/asks`), as its
/// stage starts it, with `over` said.
fn asks(over: Value, done: Vec<Done>) -> (Vec<String>, Value) {
    let mut said =
        json!({ "by": "shop-worker-1", "says": "I changed a file.", "channel": "shop", "asking": "7" });
    said.as_object_mut().unwrap().extend(over.as_object().cloned().unwrap_or_default());
    answered("std/asks", said, done)
}

#[test]
fn a_workers_report_is_said_on_the_card_naming_its_lead_and_waits_there_an_hour_before_the_channel() {
    let (decided, answer) = asks(json!({ "lead": "assistant" }), vec![]);
    assert_eq!(decided, ["said record.ask"]);
    let asked = &answer["do"][0]["with"];
    assert_eq!(
        (&asked["asker"], &asked["naming"], &asked["once"]),
        (&json!("shop-worker-1"), &json!(["assistant"]), &json!("asks 7"))
    );
    let said = ended("said", "record.ask", json!({ "at": 41 }));
    let (decided, _) = asks(json!({ "lead": "assistant" }), vec![said.clone()]);
    assert_eq!(decided.last().unwrap(), "now board.get");
    // Moved on already since it was begun, it was acted on, and nothing waits.
    let moved = ended("now", "board.get", json!({ "moved": ["ready", "behaviour", "", "3"] }));
    let (decided, _) = asks(json!({ "lead": "assistant" }), vec![said.clone(), moved]);
    assert_eq!(decided, ["end on"]);
    let now = ended("now", "board.get", json!({ "moved": [] }));
    let said = vec![said, now];
    let (decided, answer) = asks(json!({ "lead": "assistant" }), said.clone());
    assert_eq!(decided.last().unwrap(), "answered wait");
    let wait = &answer["do"][2]["with"];
    assert_eq!(
        (&wait["event"], &wait["after"], &wait["timeout"]),
        (&json!("record.commented,board.item.moved"), &json!(41), &json!("1h"))
    );
    assert!(wait["where"].as_str().unwrap().contains("!= \"agent:shop-worker-1\""), "{wait}");

    // Answered on the card, nothing more.
    let heard = ended("answered", "wait", json!({ "timed_out": false, "event": {} }));
    let (decided, _) = asks(json!({ "lead": "assistant" }), [said.clone(), vec![heard]].concat());
    assert_eq!(decided, ["end on"]);
    // Nobody answered: said where the fleet reports, naming the lead, with a link to the card.
    let quiet = ended("answered", "wait", json!({ "timed_out": true, "event": null }));
    let (decided, answer) =
        asks(json!({ "lead": "assistant" }), [said.clone(), vec![quiet.clone()]].concat());
    assert_eq!(decided.last().unwrap(), "told channel.post");
    assert_eq!(
        answer["do"][3]["with"]["body"],
        "@assistant shop-worker-1 reported on [shop-1](/shop/board#shop-1) (on the card, where nobody has answered in 1h):\n\nI changed a file."
    );
    // Or nowhere more.
    let (decided, _) = asks(json!({ "then": "nowhere" }), [said, vec![quiet]].concat());
    assert_eq!(decided, ["end on"]);
}

#[test]
fn a_question_said_on_the_card_already_is_waited_on_from_where_it_was_asked_and_one_for_the_channel_goes_there_at_once()
 {
    let now = ended("now", "board.get", json!({ "moved": [] }));
    let (decided, answer) = asks(json!({ "kind": "asked", "posted": true, "after": 40 }), vec![now]);
    assert_eq!(decided, ["now board.get", "answered wait"]);
    assert_eq!(answer["do"][1]["with"]["after"], 40);
    let (decided, answer) = asks(json!({ "first": "channel", "lead": "assistant" }), vec![]);
    assert_eq!(decided, ["told channel.post"]);
    assert_eq!(
        answer["do"][0]["with"]["body"],
        "@assistant shop-worker-1 reported on [shop-1](/shop/board#shop-1), as said here."
    );
    // Waiting for good, it is said on the card and nothing waits.
    let said = ended("said", "record.ask", json!({ "at": 41 }));
    let (decided, _) = asks(json!({ "wait": "" }), vec![said]);
    assert_eq!(decided, ["end on"]);
}

#[test]
fn a_round_started_under_a_stage_takes_its_place_only_from_its_own_tree_and_one_applied_on_its_own_as_it_did()
{
    let planned = ended("planned", "board.get", card("ready"));
    let (found, mut view) = view("std/lane-round", json!({ "pool": "shop/ready" }), vec![planned]);
    let place = |view: &View| {
        let answer = found.next(&view.to_value()).unwrap();
        read(found.meta(), view, &answer).unwrap_or_else(|why| panic!("{why}: {answer}"));
        let all = answer["do"].as_array().unwrap();
        all.iter().find(|one| one["key"] == "place").unwrap_or_else(|| panic!("{answer}"))["with"].clone()
    };
    // Applied on its own, it names a pool by what it is called, which may be another tree's.
    let asked = json!({ "topic": "pool.asked", "pool": "shop/ready", "about": "shop-1" });
    let alone = json!({ "event": "pool.granted", "where": "event.data.to == instance.id", "say": asked });
    assert_eq!(place(&view), alone);
    // Started under a stage, the place is its stage's pool's to give, which is of its tree: said from outside,
    // or by a step of something applied apart, that one was given is not taken (card 1645).
    view.instance.insert("parent".into(), json!("stage-1"));
    let mut under = alone.clone();
    under["scope"] = json!("tree");
    assert_eq!(place(&view), under);
}
