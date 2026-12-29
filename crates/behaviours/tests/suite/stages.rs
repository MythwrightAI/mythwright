//! The three stages (`std/working`, `std/reviewing`, `std/planning`),
//! case by case: what each decides for what it heard and what was done so
//! far, and that every answer is one the runner can read.

use behaviour::{Behaviour, Behaviours, Done, DoneStatus, View, read};
use serde_json::{Map, Value, json};

/// A role emptied and filled again, faster than its stage takes it in.
mod emptied;

/// A card worked here before that is given again, with nobody to take it.
mod given_again;

/// The row a stage is handed, as the fleet hands it.
fn row(does: &str) -> Value {
    let column = if does == "review" { "review" } else { "ready" };
    json!({
        "id": "row-1", "title": does, "column": column, "does": does, "role": "worker", "agents": 1,
        "pass": "review", "hands_to": "review", "fail": "doing", "rounds": 2, "next_after": "handed",
        "picks": "first", "after_restart": "again", "restarts": 3, "push": false, "fetch": false,
        "base": "", "remote": "origin", "key": "", "most": 6, "review": "std/review", "seats": 0,
        "needed": 0, "merge": true, "in_flight": "finish", "begins": "std/proposal", "by_hand": "merge",
    })
}

struct Asked {
    name: &'static str,
    by: &'static str,
    heard: Value,
    over: Value,
    kept: Value,
    done: Vec<Done>,
    /// The version asked; the latest, where none is said.
    version: Option<&'static str>,
}

fn asked(name: &'static str, by: &'static str, heard: Value) -> Asked {
    Asked { name, by, heard, over: json!({}), kept: json!({}), done: Vec::new(), version: None }
}

impl Asked {
    fn at(mut self, version: &'static str) -> Asked {
        self.version = Some(version);
        self
    }

    fn with(mut self, over: Value) -> Asked {
        self.over = over;
        self
    }

    fn kept(mut self, kept: Value) -> Asked {
        self.kept = kept;
        self
    }

    fn done(mut self, done: Vec<Done>) -> Asked {
        self.done = done;
        self
    }

    fn view(&self) -> (std::sync::Arc<dyn Behaviour>, View) {
        let found = behaviours::shipped().find(self.name, self.version).unwrap();
        let mut about = Map::new();
        for setting in &found.meta().takes {
            about.insert(setting.name.clone(), setting.default.clone().unwrap_or(Value::Null));
        }
        let does = match self.name {
            "std/reviewing" => "review",
            "std/planning" => "plan",
            _ => "work",
        };
        about.insert("project".into(), json!("shop"));
        about.insert("channel".into(), json!("shop"));
        about.insert("row".into(), row(does));
        for (key, value) in self.over.as_object().cloned().unwrap_or_default() {
            match (key.as_str(), value) {
                ("row", Value::Object(cells)) => {
                    about["row"].as_object_mut().unwrap().extend(cells);
                }
                (_, value) => drop(about.insert(key, value)),
            }
        }
        let instance = json!({ "id": "stage-1", "key": "working-row-1", "project": "shop" });
        let view = View {
            about,
            heard: self.heard.clone(),
            kept: self.kept.as_object().cloned().unwrap_or_default(),
            done: self.done.clone(),
            instance: instance.as_object().cloned().unwrap(),
            by: self.by.into(),
            ..View::default()
        };
        (found, view)
    }

    /// What it answers, read as the runner reads it: the keys and actions
    /// it decides, in order, or how it ends; and the answer whole.
    fn answer(&self) -> (Vec<String>, Value) {
        let (found, view) = self.view();
        let answer = found.next(&view.to_value()).unwrap();
        read(found.meta(), &view, &answer).unwrap_or_else(|why| panic!("{}: {why}", self.name));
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

    fn decides(&self) -> Vec<String> {
        self.answer().0
    }

    /// Asked again and again, each thing it decides ending as soon as it is
    /// decided, giving nothing: every decision until it ends, in order, each
    /// with what it was decided with.
    fn played(mut self) -> Vec<(String, Value)> {
        let mut all = Vec::new();
        loop {
            let (_, answer) = self.answer();
            let Some(decided) = answer["do"].as_array() else { return all };
            let fresh: Vec<&Value> =
                decided.iter().filter(|one| !self.done.iter().any(|done| done.key == one["key"])).collect();
            assert!(!fresh.is_empty(), "{}: it waits for nothing", self.name);
            for one in fresh {
                let key = one["key"].as_str().unwrap().to_string();
                all.push((format!("{key} {}", one["do"].as_str().unwrap()), one["with"].clone()));
                self.done.push(ended(&key, one["do"].as_str().unwrap(), json!({})));
            }
        }
    }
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

fn failed(key: &str, does: &str, why: &str) -> Done {
    Done {
        key: key.into(),
        does: does.into(),
        status: DoneStatus::Failed,
        output: Value::Null,
        why: Some(why.into()),
        attempts: 0,
        duration_ms: None,
    }
}

fn event(topic: &str, data: Value) -> Value {
    json!({ "topic": topic, "seq": 41, "data": data, "source": { "instance": "elsewhere" } })
}

fn its_own(topic: &str) -> Value {
    json!({ "topic": topic, "seq": 7, "data": {}, "source": { "instance": "stage-1" } })
}

fn card(status: &str, more: Value) -> Value {
    json!({ "id": "shop-1", "title": "Add a cart", "status": status, "moved": [], "more": more })
}

#[test]
fn each_stage_is_found_by_its_name_and_the_version_after_its_texts_last_and_hears_as_its_text_did() {
    let shipped = behaviours::shipped();
    for (name, version, first, last) in [
        ("std/working", "27", "updated", "departed"),
        ("std/reviewing", "24", "updated", "marked"),
        ("std/planning", "10", "updated", "taken_off"),
    ] {
        let found = shipped.find(name, None).unwrap();
        let meta = found.meta();
        assert_eq!(meta.named(), format!("{name}@{version}"));
        assert!(meta.one_at_a_time && meta.carried && !meta.keeps_nothing, "{name}");
        let named: Vec<&str> = meta.hears.iter().filter_map(|one| one.name.as_deref()).collect();
        assert_eq!((named.first(), named.last()), (Some(&first), Some(&last)), "{name}: {named:?}");
        assert_eq!(named.len(), meta.hears.len(), "{name}: every one is named");
    }
}

#[test]
fn a_stage_begins_keeping_its_row_and_whether_its_column_is_to_be_looked_at() {
    let begun = asked("std/working", "", Value::Null).answer().1;
    assert_eq!(begun["do"][0]["with"]["catch_up"], true);
    assert_eq!(begun["do"][0]["with"]["anew"], true);
    assert_eq!(begun["do"][0]["with"]["row"]["column"], "ready");
    let nobody = asked("std/planning", "", Value::Null).with(json!({ "row": { "agents": 0 } })).answer().1;
    assert_eq!(nobody["do"][0]["with"]["catch_up"], false);
    let reviews = asked("std/reviewing", "", Value::Null).answer().1;
    assert_eq!(reviews["do"][0]["with"]["catch_up"], true);
}

#[test]
fn what_only_its_text_would_have_begun_a_run_for_ends_at_once_having_decided_nothing() {
    let elsewhere = event("instance.active", json!({}));
    for (name, by, heard) in [
        ("std/working", "first", elsewhere.clone()),
        ("std/working", "looked", elsewhere.clone()),
        ("std/working", "took", its_own("instance.active")),
        ("std/working", "go", event("pool.granted", json!({ "as": "" }))),
        ("std/working", "pressed", event("board.item.pressed", json!({ "id": "shop-1", "released": false }))),
        ("std/working", "away", event("board.item.moved", json!({ "id": "shop-1", "through": "std/x" }))),
        (
            "std/reviewing",
            "came",
            event("board.item.moved", json!({ "id": "shop-1", "from": "a", "to": "b" })),
        ),
        ("std/reviewing", "decided", event("review.asked", json!({ "card": "shop-1" }))),
        ("std/reviewing", "ended", event("instance.finished", json!({ "key": "look" }))),
        ("std/planning", "after", event("stage.came", json!({ "card": "shop-1", "hands": false }))),
        ("std/planning", "updated", its_own("instance.active")),
    ] {
        let kept = json!({ "row": row(if name == "std/working" { "work" } else { "plan" }) });
        let kept = if name == "std/reviewing" { json!({ "row": row("review") }) } else { kept };
        assert_eq!(asked(name, by, heard).kept(kept).decides(), ["end on"], "{name} {by}");
    }
}

#[test]
fn a_card_due_where_cards_are_worked_asks_for_its_turn_waits_on_others_or_is_held() {
    let due =
        || asked("std/working", "begun", event("stage.due", json!({ "card": "shop-1", "stage": "ready" })));
    assert_eq!(due().decides(), ["card board.get"]);
    let turn = due().with(json!({ "pool": "shop/ready" })).done(vec![ended(
        "card",
        "board.get",
        card("ready", json!({})),
    )]);
    let (decided, answer) = turn.answer();
    assert_eq!(decided, ["card board.get", "turn emit"]);
    assert_eq!(answer["do"][1]["with"]["topic"], "pool.asked");
    assert_eq!(answer["do"][1]["with"]["priority"], 0);
    // With no pool, its turn has come.
    let at_once = due().done(vec![ended("card", "board.get", card("ready", json!({})))]).answer().1;
    assert_eq!(at_once["do"][1]["with"]["to"], "key:shop-1");
    assert_eq!(at_once["do"][1]["with"]["for"], "stage-1", "it gives the place to itself");
    // One that waits on another asks whether it is done.
    let after = card("ready", json!({ "after": ["shop-9"] }));
    assert_eq!(
        due().done(vec![ended("card", "board.get", after)]).decides(),
        ["card board.get", "held emit"]
    );
    // One moved on since it was said to be due has nothing done.
    let gone = card("done", json!({}));
    assert_eq!(due().done(vec![ended("card", "board.get", gone)]).decides(), ["end on"]);
}

#[test]
fn a_cards_turn_begins_its_round_and_what_the_round_came_to_is_done_here() {
    let go = || {
        asked("std/working", "go", event("pool.granted", json!({ "as": "shop-1", "pool": "" }))).done(vec![
            ended("card", "board.get", card("ready", json!({}))),
            ended("mine", "board.update", json!({})),
            ended("given", "agent.assign", json!({ "came": "role", "agent": "shop-worker-1", "given": true, "meant": true, "role": "worker" })),
        ])
    };
    // The rule takes it, and the bot gives it to an agent before its round asks anybody.
    let given = asked("std/working", "go", event("pool.granted", json!({ "as": "shop-1", "pool": "" })))
        .done(vec![
            ended("card", "board.get", card("ready", json!({}))),
            ended("mine", "board.update", json!({})),
        ]);
    let (decided, answer) = given.answer();
    assert_eq!(decided, ["card board.get", "mine board.update", "given agent.assign"]);
    assert_eq!(
        (&answer["do"][2]["with"]["id"], &answer["do"][2]["with"]["column"]),
        (&json!("shop-1"), &json!("ready"))
    );
    let (decided, answer) = go().answer();
    assert_eq!(decided, ["card board.get", "mine board.update", "given agent.assign", "round call"]);
    let round = &answer["do"][3]["with"];
    assert_eq!((&round["blueprint"], &round["as"]), (&json!("std/lane-round"), &json!("round-shop-1")));
    assert_eq!(round["with"]["from"], "ready");
    assert_eq!(round["with"]["asking"], "41", "{round}");
    // Its agent asked: that is said of the card, here and once.
    let asks = json!({ "available": true, "asked": true, "asker": "shop-worker-1", "question": "Which?" });
    let mut done = go().done;
    done.extend([
        ended("round", "call", asks),
        ended("unasked", "agent.let_go", json!({})),
        ended("now", "board.get", card("doing", json!({}))),
    ]);
    let (decided, answer) = go().done(done).answer();
    assert_eq!(decided.last().unwrap(), "asked emit", "{decided:?}");
    assert_eq!(answer["do"].as_array().unwrap().last().unwrap()["with"]["question"], "Which?");
}

#[test]
fn a_row_that_leaves_how_an_agent_is_chosen_empty_begins_a_round_that_takes_it_so() {
    // An older project's row has no such cell, and a person may empty one:
    // what is handed on is empty, which a round has always taken as the usual.
    let mut bare = row("work");
    for cell in ["picks", "after_restart"] {
        bare[cell] = Value::Null;
    }
    let answer = asked("std/working", "go", event("pool.granted", json!({ "as": "shop-1", "pool": "" })))
        .with(json!({ "row": bare }))
        .done(vec![
            ended("card", "board.get", card("ready", json!({}))),
            ended("mine", "board.update", json!({})),
            ended("given", "agent.assign", json!({ "came": "role", "agent": "shop-worker-1", "given": true, "meant": true, "role": "worker" })),
        ])
        .answer()
        .1;
    let round = &answer["do"][3]["with"];
    assert_eq!((&round["blueprint"], &round["with"]["picks"]), (&json!("std/lane-round"), &json!("")));
    let shipped = behaviours::shipped();
    for name in ["std/lane-round", "std/work", "std/turn", "std/seat", "std/review"] {
        let found = shipped.find(name, None).unwrap();
        for cell in ["picks", "after_restart"] {
            let setting = found.meta().takes.iter().find(|one| one.name == cell).unwrap();
            assert!(setting.choices.contains(&round["with"][cell]), "`{name}` refuses an empty `{cell}`");
        }
    }
}

#[test]
fn a_card_moved_out_of_doing_has_its_round_stopped_unless_that_round_began_since_and_is_kept_so_where_it_is_as_read()
 {
    // The card's fourth move, while a round told of its second has it.
    let moved = json!({ "id": "shop-1", "from": "doing", "to": "ready", "moves": 4 });
    let away = || asked("std/working", "away", event("board.item.moved", moved.clone()));
    let read = card("doing", json!({ "taken": "ready", "again": ["heard", "2"] }));
    let (decided, answer) = away().done(vec![ended("card", "board.get", read.clone())]).answer();
    assert_eq!(decided, ["card board.get", "kept board.update"]);
    let kept = &answer["do"][1]["with"];
    assert_eq!(kept["fields"]["again"], json!(["away", "ready"]), "{kept}");
    // Written only over the card as it was read: a round that ended or
    // began since keeps what it wrote.
    assert_eq!(kept["was"], json!({ "again": ["heard", "2"] }), "{kept}");
    let done =
        vec![ended("card", "board.get", read), ended("kept", "board.update", json!({ "unchanged": true }))];
    let (decided, answer) = away().done(done).answer();
    assert_eq!(decided, ["card board.get", "kept board.update", "stopped stop"]);
    // And the round under the card's name is stopped as it is found,
    // unless it was told of this move or a later one: begun after it.
    let stop = &answer["do"][2]["with"];
    assert_eq!(
        stop,
        &json!({ "instance": "round-shop-1", "missing_ok": true, "unless": { "param": "heard", "at_least": 4 } })
    );
}

#[test]
fn the_look_at_a_column_says_each_card_due_as_one_decision_over_the_column() {
    // As a stage begins, which keeps both.
    let begins = json!({ "catch_up": true, "anew": true });
    let first = || asked("std/working", "first", its_own("instance.active")).kept(begins.clone());
    assert_eq!(first().decides(), ["taken set"]);
    let ids: Vec<String> = (1..=1000).map(|n| format!("shop-{n}")).collect();
    let looked =
        vec![ended("taken", "set", json!({})), ended("look-waiting", "board.list", json!({ "ids": ids }))];
    let (decided, answer) = first().done(looked.clone()).answer();
    assert_eq!(decided, ["taken set", "look-waiting board.list", "look-each emit"]);
    let each = &answer["do"][2];
    assert_eq!(each["with"]["topic"], "stage.due");
    assert_eq!(each["each"].as_array().map(Vec::len), Some(1000));
    assert_eq!(each["each"][999], json!({ "card": "shop-1000" }));
    // An empty column is looked at, nothing is said, and the run is over.
    let empty =
        vec![ended("taken", "set", json!({})), ended("look-waiting", "board.list", json!({ "ids": [] }))];
    assert_eq!(first().done(empty).decides(), ["end on"]);
    // Asked again once the set is done, with nothing more to catch up on,
    // it goes on with what it began.
    let taken = vec![ended("taken", "set", json!({}))];
    let again = asked("std/working", "first", its_own("instance.active")).done(taken);
    assert_eq!(again.decides(), ["taken set", "look-waiting board.list"]);
}

#[test]
fn a_row_changed_where_it_is_is_taken_in_as_the_texts_on_update_took_it() {
    let was = row("review");
    let mut now = was.clone();
    now["seats"] = json!(3);
    let (decided, answer) = asked("std/reviewing", "updated", its_own("instance.active"))
        .with(json!({ "row": { "seats": 3 } }))
        .kept(json!({ "row": was }))
        .answer();
    assert_eq!(decided, ["row-taken emit"]);
    assert_eq!(answer["do"][0]["with"]["was"], "std/review/0/0");
    assert_eq!(answer["do"][0]["with"]["now"], "std/review/3/0");
    let played = asked("std/reviewing", "updated", its_own("instance.active"))
        .with(json!({ "row": { "seats": 3 } }))
        .kept(json!({ "row": row("review"), "catch_up": true }))
        .played();
    let keys: Vec<&str> = played.iter().map(|(key, _)| key.as_str()).collect();
    let taken =
        ["row-taken emit", "row-arranged emit", "row-told channel.post", "row-person drop", "row set"];
    // The look it owes since it was given the row is made once that is taken in.
    assert_eq!((&keys[..5], &keys[5..]), (&taken[..], &["taken set", "look-waiting board.list"][..]));
    assert_eq!(played[4].1, json!({ "catch_up": true, "row": now }));
    // A stage taken over from its text, which kept no row, keeps it.
    let kept = asked("std/working", "updated", its_own("instance.active")).decides();
    assert_eq!(kept, ["row-kept set"]);
}

#[test]
fn a_card_due_a_review_is_kept_before_its_review_is_begun_and_one_sent_back_too_often_is_left() {
    let due =
        || asked("std/reviewing", "due", event("review.due", json!({ "card": "shop-1", "stage": "review" })));
    let card = ended("card", "board.get", card("review", json!({})));
    let owed = |came: &str| {
        ended("owed", "review.owed", json!({ "came": came, "with": { "seats": 1 }, "row": "", "order": 10 }))
    };
    let decided = due().done(vec![card.clone(), owed("review")]).decides();
    assert_eq!(decided, ["card board.get", "owed review.owed", "begun keep"]);
    let begun = ended("begun", "keep", json!({}));
    let (decided, answer) = due().done(vec![card.clone(), owed("review"), begun]).answer();
    assert_eq!(decided.last().unwrap(), "review start");
    let review = &answer["do"][3]["with"];
    assert_eq!((&review["blueprint"], &review["as"]), (&json!("std/review"), &json!("review-shop-1-41")));
    assert_eq!(
        (&review["with"]["seats"], &review["with"]["arranged"]),
        (&json!(1), &json!("std/review/0/0"))
    );
    let left = due().done(vec![card, owed("left")]).decides();
    assert_eq!(left, ["card board.get", "owed review.owed", "enough channel.post"]);
}

#[test]
fn what_a_review_came_to_moves_the_card_on_or_back_where_the_stage_says() {
    let passed = || {
        asked(
            "std/reviewing",
            "decided",
            event("review.passed", json!({ "card": "shop-1", "review": "review-shop-1-3" })),
        )
    };
    let card = ended("card", "board.get", card("review", json!({})));
    let comes = |came: &str| {
        ended("comes", "review.decided", json!({ "came": came, "says": "Fine.", "merges": false }))
    };
    let on =
        vec![card.clone(), comes("on"), ended("over", "drop", json!({})), ended("closed", "stop", json!({}))];
    let (decided, answer) = passed().done(on).answer();
    assert_eq!(decided.last().unwrap(), "onward board.move");
    assert_eq!(answer["do"].as_array().unwrap().last().unwrap()["with"]["to"], "review");
    let back =
        vec![card, comes("back"), ended("over", "drop", json!({})), ended("closed", "stop", json!({}))];
    let decided = passed().done(back).decides();
    assert_eq!(decided[decided.len() - 1], "counted_back keep");
}

#[test]
fn a_going_through_that_fails_after_a_review_fails_the_run_as_its_text_did() {
    let passed = asked("std/reviewing", "decided", event("review.passed", json!({ "card": "shop-1" })));
    let done = vec![
        ended("card", "board.get", card("review", json!({}))),
        ended("comes", "review.decided", json!({ "came": "on", "lists": true, "row": "", "order": 10 })),
        ended("over", "drop", json!({})),
        ended("after-card", "board.get", card("review", json!({}))),
        failed("after-first", "segments.next", "no such row"),
    ];
    let answer = passed.done(done).answer().1;
    let last = answer["do"].as_array().unwrap().last().unwrap().clone();
    assert_eq!((&last["key"], &last["do"]), (&json!("listed"), &json!("fail")));
    assert_eq!(last["with"]["message"], "step `first` failed: no such row");
}

#[test]
fn a_card_moved_out_of_review_is_taken_off_what_is_kept_whatever_was_kept_as_the_move_was_heard() {
    let moved = json!({ "id": "shop-1", "from": "review", "to": "done" });
    let came = || asked("std/reviewing", "came", event("board.item.moved", moved.clone()));
    // Weighed as the move is heard, with nothing kept yet, it still has a
    // run: what is kept by its turn is taken off then.
    assert_eq!(came().decides(), ["left drop"]);
    let kept = json!({ "reviewing": [{ "card": "shop-1" }] });
    assert_eq!(came().kept(kept.clone()).decides(), ["left drop"]);
    let after = came().kept(kept).done(vec![ended("left", "drop", json!({}))]);
    assert_eq!(after.decides(), ["end on"]);
}

#[test]
fn a_persons_pass_hands_on_the_commit_they_looked_at_and_one_that_cannot_be_held_to_it_comes_back() {
    const SEEN: &str = "1111111111111111111111111111111111111111";
    let came = |seen: Value, done: Vec<Done>| {
        let mut moved =
            json!({ "id": "shop-1", "from": "review", "to": "done", "title": "Add a cart", "moves": 3 });
        if !seen.is_null() {
            moved["seen"] = seen;
        }
        let row = json!({ "column": "review", "pass": "done", "fail": "doing", "by_hand": "merge", "hands": "std/merge-each" });
        let done = [vec![ended("left", "drop", json!({}))], done].concat();
        asked("std/reviewing", "came", event("board.item.moved", moved))
            .with(json!({ "row": row }))
            .done(done)
    };
    let called = |seen: Value| came(seen, vec![]).answer().1["do"][1]["with"].clone();
    let (named, unnamed) = (called(json!(SEEN)), called(Value::Null));
    assert_eq!((&named["blueprint"], &named["with"]["seen"]), (&json!("std/merge-each"), &json!(SEEN)));
    // With none named, what merges is asked what it always was.
    assert_eq!(unnamed["with"].get("seen"), None, "{unnamed}");
    let mut same = named.clone();
    same["with"].as_object_mut().unwrap().remove("seen");
    assert_eq!(same, unnamed);

    // What merges here takes no commit: the card is back where it was passed from, with why.
    let refused = || failed("pass", "call", "`ours` has no param `seen`; it takes: project, item");
    let (decided, answer) = came(json!(SEEN), vec![refused()]).answer();
    assert_eq!(decided, ["left drop", "pass call", "not-passed board.move"]);
    let back = &answer["do"][2]["with"];
    assert_eq!((&back["to"], &back["had"], &back["uncounted"]), (&json!("review"), &json!(3), &json!(true)));
    let note = back["note"].as_str().unwrap();
    assert!(note.contains("as of 1111111111") && note.contains("no param `seen`"), "{note}");
    // One that failed with none named is as it was.
    assert_eq!(came(Value::Null, vec![refused()]).decides(), ["end on"]);
    // A stage begun under the version before is found still.
    assert!(behaviours::shipped().find("std/reviewing", Some("22")).is_ok());
}

#[test]
fn a_card_due_where_it_is_planned_is_put_to_an_agent_and_handed_on_after() {
    let due =
        || asked("std/planning", "begun", event("stage.due", json!({ "card": "shop-1", "stage": "ready" })));
    let owed = json!({ "came": "begin", "at": "2", "begins": true, "with": { "role": "worker", "picks": "first" }, "most": 8 });
    let done = vec![
        ended("card", "board.get", card("ready", json!({}))),
        ended("owed", "work.owed", owed),
        ended("taken_up", "keep", json!({})),
    ];
    let (decided, answer) = due().done(done).answer();
    assert_eq!(decided.last().unwrap(), "proposal start");
    let started = &answer["do"][3]["with"];
    assert_eq!((&started["blueprint"], &started["as"]), (&json!("std/proposal"), &json!("proposal-shop-1")));
    assert_eq!((&started["with"]["role"], &started["with"]["rounds"]), (&json!("worker"), &json!(8)));
    // What was started hands the card back: it goes on, as `std/onward` did.
    let hands = json!({ "card": "shop-1", "stage": "ready", "hands": true, "segment": "", "came": "on", "says": "Planned." });
    let after = asked("std/planning", "after", event("stage.came", hands)).done(vec![
        ended("card", "board.get", card("ready", json!({}))),
        ended("on-card", "board.get", card("ready", json!({}))),
    ]);
    let (decided, answer) = after.answer();
    assert_eq!(decided.last().unwrap(), "on board.move");
    assert_eq!(answer["do"][2]["with"]["note"], "Planned.");
}

#[test]
fn what_a_pool_says_to_the_stage_it_gives_places_for_is_heard_only_from_the_stages_own_tree() {
    // A place given, and a pool come back to listening: the stage acts on both, with what whoever applied the
    // fleet holds. Each is the pool's word, or the stage's own where it has no pool, and both are of its tree:
    // held to the topic alone, a key that may say `pool.granted` and nothing else had the stage take a card the
    // pool never gave a place (card 1645).
    let shipped = behaviours::shipped();
    let mut heard = Vec::new();
    for one in shipped.all() {
        for hears in &one.meta().hears {
            if hears.on == "pool.granted" {
                assert_eq!(
                    hears.scope.as_deref(),
                    Some("tree"),
                    "{} hears a place given",
                    one.meta().named()
                );
                assert!(!hears.outside, "{}", one.meta().named());
                heard.push(one.meta().named());
            }
        }
    }
    // Every version of the stage that is still found, and not only the one that ships now.
    for version in ["18", "19", "20", "21", "22", "23", "24", "25", "26", behaviours::working::VERSION] {
        assert!(heard.contains(&format!("std/working@{version}")), "{version}: {heard:?}");
    }
    let working = shipped.find("std/working", None).unwrap();
    let listening = working.meta().hears.iter().find(|hears| hears.on == "pool.listening").unwrap();
    assert_eq!(listening.scope.as_deref(), Some("tree"));
}

#[test]
fn a_place_its_pool_gives_another_that_asked_by_a_cards_name_is_not_taken_by_the_stage() {
    // A place held by a card's name is whoever asked for it (card 1645): the stage's own word, or what it
    // started, gives it back, and the grant says whose it is. One given to another, who asked by the name of a
    // card here before the stage did, is that other's: the stage does not set the card to work with it.
    let given = |to: &str| {
        let data =
            json!({ "as": "shop-1", "pool": "shop/ready", "to": "key:shop-1", "waited": false, "for": to });
        asked("std/working", "go", event("pool.granted", data)).with(json!({ "pool": "shop/ready" }))
    };
    assert_eq!(given("stage-9").decides(), ["end on"]);
    assert_eq!(given("stage-1").decides(), ["card board.get"]);
    // A grant that says nobody, as a pool said it before it kept who asked, is taken as it was.
    let before = json!({ "as": "shop-1", "pool": "shop/ready", "to": "key:shop-1", "waited": false });
    assert_eq!(asked("std/working", "go", event("pool.granted", before)).decides(), ["card board.get"]);
}

#[test]
fn a_cards_name_its_pool_says_is_free_again_is_asked_for_again_by_the_stage_it_was_refused_to_and_no_other() {
    let free = |to: &str| {
        let data = json!({ "pool": "shop/ready", "to": to, "as": "shop-1" });
        asked("std/working", "freed", event("pool.freed", data)).with(json!({ "pool": "shop/ready" }))
    };
    assert_eq!(free("stage-9").decides(), ["end on"]);
    // As a card due here: read, and its turn asked for once.
    assert_eq!(free("stage-1").decides(), ["card board.get"]);
    let (decided, answer) =
        free("stage-1").done(vec![ended("card", "board.get", card("ready", json!({})))]).answer();
    assert_eq!(decided, ["card board.get", "turn emit"]);
    assert_eq!(
        (&answer["do"][1]["with"]["topic"], &answer["do"][1]["with"]["as"]),
        (&json!("pool.asked"), &json!("shop-1"))
    );
}

#[test]
fn removal_stops_the_round_without_tidying_its_place_only_in_the_new_version() {
    let removed = event("board.item.removed", json!({ "id": "shop-1", "project": "shop" }));
    let stage = asked("std/working", "unboarded", removed);
    let (_, view) = stage.view();
    let previous = behaviours::shipped().find("std/working", Some("23")).unwrap();
    let before = previous.next(&view.to_value()).unwrap();
    assert!(before.get("end").is_some(), "{before}");
    let (decided, answer) = stage.answer();
    assert_eq!(decided, ["over stop"]);
    assert_eq!(answer["do"][0]["with"], json!({ "instance": "round-shop-1", "missing_ok": true }));
    assert_eq!(stage.done(vec![ended("over", "stop", json!({}))]).decides(), ["end on"]);
}

#[test]
fn queued_dependencies_are_checked_again_at_every_grant_even_on_replay() {
    for (pool, status, again, next) in [
        ("shop/ready", "ready", "", "handed"),
        ("", "ready", "", "handed"),
        ("shop/ready", "doing", "given", "handed"),
        ("shop/ready", "doing", "resumed", "handed"),
        ("shop/ready", "ready", "", "merged"),
    ] {
        let go = || {
            asked("std/working", "go", event("pool.granted", json!({"as":"shop-6","waited":true})))
                .with(json!({"pool":pool,"row":{"next_after":next}}))
        };
        let mut done = vec![ended(
            "card",
            "board.get",
            card(status, json!({"after":["shop-20"], "taken":"ready","again":[again,""]})),
        )];
        assert_eq!(go().done(done.clone()).decides().last().unwrap(), "after board.after");
        done.push(ended("after", "board.after", json!({"came":"waits","left":[]})));
        if !pool.is_empty() {
            let release = go().done(done.clone()).answer().1;
            assert_eq!(release["do"][2]["with"], json!({"topic":"pool.released","pool":pool,"as":"shop-6"}));
            done.push(ended("gone", "emit", json!({})));
        }
        let replay = go().done(done).answer().1;
        assert_eq!(replay["do"].as_array().unwrap().last().unwrap()["with"]["topic"], "after.asked");
    }
}

#[test]
fn queued_cards_withdraw_when_they_leave_or_acquire_an_unfinished_dependency() {
    for (by, topic) in [("departed", "board.item.moved"), ("assigned", "board.item.updated")] {
        let change = asked("std/working", by, event(topic, json!({"id":"shop-6","changed":["after"]})))
            .with(json!({"pool":"shop/ready"}));
        let done = if by == "assigned" {
            vec![ended("after", "board.after", json!({"came":"waits"}))]
        } else {
            vec![]
        };
        let answer = change.done(done).answer().1;
        assert_eq!(
            answer["do"].as_array().unwrap().last().unwrap()["with"],
            json!({"topic":"pool.released","pool":"shop/ready","withdraw":"shop-6"})
        );
    }
}

#[test]
fn queued_retries_in_hand_ask_again_when_the_dependency_clears() {
    let due = asked("std/working", "begun", event("stage.due", json!({"card":"shop-1","clear":true})))
        .with(json!({"pool":"shop/ready"}));
    let more = json!({"taken":"ready","again":["resumed",""]});
    let answer = due.done(vec![ended("card", "board.get", card("doing", more))]).answer().1;
    assert_eq!(answer["do"][1]["with"]["topic"], "pool.asked");
}

#[test]
fn queued_three_cards_start_only_as_their_dependencies_finish() {
    use kernel::pool::{Came, Order, turn};

    // One place, paused while the cards arrive. The last card waits
    // from the start, the middle card only after asking.
    let due = |id: &str, after: &[&str], clear: bool| {
        let event = event("stage.due", json!({ "card": id, "clear": clear }));
        let mut found = card("ready", json!({ "after": after }));
        found["id"] = json!(id);
        let answer = asked("std/working", "begun", event)
            .with(json!({ "pool": "shop/ready" }))
            .done(vec![ended("card", "board.get", found)])
            .answer()
            .1;
        answer["do"][1]["with"].clone()
    };
    let mut waiting = Vec::new();
    let queue = |waiting, request: Value| {
        assert_eq!(request["topic"], "pool.asked");
        let who = kernel::pool::who(None, request["as"].as_str()).unwrap();
        turn(vec![], waiting, Came::Asked(&who), 1, false, Order::First).1
    };
    waiting = queue(waiting, due("shop-2", &[], false));
    assert_eq!(due("shop-3", &["shop-2"], false)["topic"], "after.asked");
    waiting = queue(waiting, due("shop-1", &[], false));

    let grant = |id: &str, after: &[&str], clear: bool| {
        let event = event("pool.granted", json!({ "as": id, "waited": true }));
        let mut found = card("ready", json!({ "after": after }));
        found["id"] = json!(id);
        let mut done = vec![ended("card", "board.get", found)];
        if !after.is_empty() {
            let came = if clear { "clear" } else { "waits" };
            done.push(ended("after", "board.after", json!({ "came": came })));
        }
        let asked = asked("std/working", "go", event).with(json!({ "pool": "shop/ready" })).done(done);
        if !clear {
            // Compare the two versions on the same grant. The former
            // stage would already tell the board it took the card.
            let (_, mut view) = asked.view();
            view.done.truncate(1);
            let old = behaviours::shipped().find("std/working", Some("24")).unwrap();
            let before = old.next(&view.to_value()).unwrap();
            assert_eq!(before["do"][1]["with"]["topic"], "card.taken");
        }
        let answer = asked.answer().1;
        answer["do"].as_array().unwrap().last().unwrap()["with"].clone()
    };
    // A grant overtakes the withdrawal. The stage must give it back.
    let (held, waiting, given) = turn(vec![], waiting, Came::Nothing, 1, true, Order::First);
    assert_eq!(given, ["key:shop-2"]);
    let release = grant("shop-2", &["shop-1"], false);
    assert_eq!(release["topic"], "pool.released");
    let who = kernel::pool::who(None, release["as"].as_str()).unwrap();
    let (_, waiting, given) = turn(held, waiting, Came::GaveBack(&who), 1, true, Order::First);
    assert_eq!(given, ["key:shop-1"]);
    assert!(waiting.is_empty());
    assert_eq!(grant("shop-1", &[], true)["topic"], "card.taken");
    for (id, predecessor) in [("shop-2", "shop-1"), ("shop-3", "shop-2")] {
        let waiting = queue(vec![], due(id, &[predecessor], true));
        let (_, _, given) = turn(vec![], waiting, Came::Nothing, 1, true, Order::First);
        assert_eq!(given, [format!("key:{id}")]);
        assert_eq!(grant(id, &[predecessor], true)["topic"], "card.taken");
    }
}

#[test]
fn a_departing_workers_cards_are_checked_only_from_version_26() {
    let stage = asked("std/working", "short", event("agent.slot.stopped", json!({"slot":"shop-worker-1"})));
    let (_, view) = stage.view();
    let old = behaviours::shipped().find("std/working", Some("25")).unwrap();
    assert!(old.next(&view.to_value()).unwrap().get("end").is_some());
    assert_eq!(stage.decides(), ["doing board.list"]);
}

#[test]
fn lost_assignments_wait_for_a_worker_and_only_then_request_a_grant() {
    let again = json!(["left", "The roof is half done"]);
    let taken = json!({"status":"doing","assignee":"agent:old","more":{"taken":"ready","again":again}});
    for (staffed, marker) in [(false, "released"), (true, "resumed")] {
        let check = || {
            asked(
                "std/working",
                "resumed",
                event("stage.resumed", json!({"card":"shop-1","check":true,"assignee":"agent:old"})),
            )
        };
        let mut done = vec![
            ended("card", "board.get", taken.clone()),
            ended(
                "worker",
                "agent.released",
                json!({"assignee":"agent:old","released":true,"staffed":staffed}),
            ),
        ];
        let (next, answer) = check().done(done.clone()).answer();
        assert_eq!(next, ["card board.get", "worker agent.released", "released board.update"]);
        let with = &answer["do"][2]["with"];
        assert_eq!(with["was"]["assignee"], "agent:old");
        assert_eq!(with["was"]["again"], again);
        assert_eq!(with["assignee"], "");
        assert_eq!(with["fields"]["again"][0], marker);
        assert!(with["fields"]["again"][1].as_str().unwrap().contains("half done"));
        done.push(ended("released", "board.update", json!({"unchanged":true})));
        assert_eq!(check().done(done.clone()).decides(), ["end on"]);
        done.pop();
        done.push(ended("released", "board.update", json!({})));
        assert_eq!(
            check().done(done).decides().last().unwrap(),
            if staffed { "again emit" } else { "end on" }
        );
    }
}

#[test]
fn a_worker_who_keeps_the_card_is_never_replaced_by_a_late_notice() {
    let check = || {
        asked(
            "std/working",
            "resumed",
            event("stage.resumed", json!({"card":"shop-1","check":true,"assignee":"agent:old"})),
        )
    };
    for name in ["agent:old", "agent:new", "user:ada"] {
        let taken = json!({"status":"doing","assignee":name,"more":{"taken":"ready","again":["heard","2"]}});
        let mut done = vec![ended("card", "board.get", taken)];
        if name == "agent:old" {
            done.push(ended(
                "worker",
                "agent.released",
                json!({"assignee":name,"stopped":true,"released":false,"staffed":true}),
            ));
        }
        assert_eq!(check().done(done).decides(), ["end on"]);
    }
}

#[test]
fn a_role_that_loses_its_last_worker_before_a_grant_keeps_the_handoff() {
    let grant = || {
        asked("std/working", "go", event("pool.granted", json!({"as":"shop-1"})))
            .with(json!({"pool":"shop/ready","row":{"gives_to":["roof=old"]}}))
    };
    let mut done = vec![
        ended("card", "board.get", card("doing", json!({"taken":"ready","again":["resumed","Half done"]}))),
        ended("told", "board.update", json!({})),
        ended("given", "agent.assign", json!({"came":"nobody","given":false})),
    ];
    let (next, answer) = grant().done(done.clone()).answer();
    assert_eq!(next.last().unwrap(), "pending board.update");
    let pending = answer["do"].as_array().unwrap().last().unwrap();
    assert_eq!(pending["with"]["fields"]["again"], json!(["released", "Half done"]));
    done.push(ended("pending", "board.update", json!({})));
    assert_eq!(grant().done(done.clone()).decides().last().unwrap(), "returned emit");
    done.truncate(2);
    done.push(ended("given", "agent.assign", json!({"came":"role","given":true,"agent":"new"})));
    let (_, answer) = grant().done(done).answer();
    assert_eq!(answer["do"][2]["with"]["gives_to"], json!([]));
    let round = &answer["do"][3]["with"]["with"];
    assert_eq!(round["note"], "Half done");
    assert_eq!(round["resumed"], true);
}

#[test]
fn a_stage_that_takes_its_row_after_the_arrangement_also_checks_doing() {
    let mut before = row("work");
    before["agents"] = json!(0);
    let check =
        asked("std/working", "updated", its_own("instance.active")).kept(json!({"row": before})).done(vec![
            ended("row", "set", json!({})),
            ended("taken", "set", json!({})),
            ended("look-waiting", "board.list", json!({"ids":[]})),
        ]);
    assert_eq!(check.decides().last().unwrap(), "doing board.list");
}

fn failed_release_check(check: bool, pending: bool) -> Asked {
    let mut data = json!({"card":"shop-1","moved":[]});
    if check {
        data["check"] = json!(true);
        data["assignee"] = json!("agent:old");
    }
    let (who, again) = if pending {
        (Value::Null, json!(["released", "Half done"]))
    } else {
        (json!("agent:old"), json!(["heard", "2"]))
    };
    let mut item = card("doing", json!({"taken":"ready","again":again}));
    item["assignee"] = who;
    asked("std/working", "resumed", event("stage.resumed", data)).with(json!({"pool":"shop/ready"})).done(
        vec![ended("card", "board.get", item), failed("worker", "agent.released", "missing agents:read")],
    )
}

#[test]
fn failed_release_check_resumes_an_interrupted_round_as_in_version_25() {
    let stage = failed_release_check(false, false);
    let old = behaviours::shipped().find("std/working", Some("25")).unwrap();
    let (_, mut view) = stage.view();
    view.done.pop();
    let decisions = stage.played();
    assert_eq!(decisions.len(), 3);
    for (action, with) in decisions {
        let answer = old.next(&view.to_value()).unwrap();
        let step = answer["do"].as_array().unwrap().last().unwrap();
        let (key, does) = action.split_once(' ').unwrap();
        assert_eq!(step["key"], key);
        assert_eq!(step["do"], does);
        assert_eq!(step["with"], with);
        view.done.push(ended(key, does, json!({})));
    }
    assert_eq!(old.next(&view.to_value()).unwrap()["end"], "on");
}

#[test]
fn failed_release_check_leaves_an_explicit_check_alone() {
    assert!(failed_release_check(true, false).played().is_empty());
}

#[test]
fn failed_release_check_leaves_a_released_card_alone() {
    assert!(failed_release_check(false, true).played().is_empty());
}
