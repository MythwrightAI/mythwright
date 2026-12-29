//! A project's board and fleet (`std/board`, `std/cards`, `std/fleet`,
//! `std/arrangement`, `std/pool`, `std/role`, `std/agent`, `std/project`),
//! case by case: what each decides for what it heard and what was done so
//! far, and that every answer is one the runner can read.

use behaviour::{Behaviour, Behaviours, Done, DoneStatus, View, read};
use serde_json::{Map, Value, json};

struct Asked {
    name: &'static str,
    by: &'static str,
    heard: Value,
    over: Value,
    kept: Value,
    done: Vec<Done>,
}

fn asked(name: &'static str, by: &'static str, heard: Value) -> Asked {
    Asked { name, by, heard, over: json!({}), kept: json!({}), done: Vec::new() }
}

impl Asked {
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
        let found = behaviours::shipped().find(self.name, None).unwrap();
        let mut about = Map::new();
        for setting in &found.meta().takes {
            about.insert(setting.name.clone(), setting.default.clone().unwrap_or(Value::Null));
        }
        for (name, value) in
            [("project", json!("shop")), ("name", json!("shop/ready")), ("role", json!("worker"))]
        {
            if about.get(name).is_some_and(Value::is_null) {
                about.insert(name.into(), value);
            }
        }
        about.extend(self.over.as_object().cloned().unwrap_or_default());
        let instance = json!({ "id": "me", "key": "it", "project": "shop" });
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

    /// What it answers, read as the runner reads it.
    fn answer(&self) -> Value {
        let (found, view) = self.view();
        let answer = found.next(&view.to_value()).unwrap();
        read(found.meta(), &view, &answer).unwrap_or_else(|why| panic!("{}: {why}", self.name));
        answer
    }

    /// The keys and actions it decides, in order, or how it ends.
    fn decides(&self) -> Vec<String> {
        let answer = self.answer();
        match answer.get("end") {
            Some(outcome) => vec![format!("end {}", outcome.as_str().unwrap())],
            None => answer["do"]
                .as_array()
                .unwrap()
                .iter()
                .map(|one| format!("{} {}", one["key"].as_str().unwrap(), one["do"].as_str().unwrap()))
                .collect(),
        }
    }

    /// Asked again and again, each thing it decides ending as soon as it is
    /// decided, giving what `gives` says of its key (nothing, otherwise):
    /// every decision until it ends, in order, with what it was decided
    /// with, and what it said as it ended.
    fn played(mut self, gives: &[(&str, Value)]) -> (Vec<(String, Value)>, Value) {
        let mut all = Vec::new();
        loop {
            let answer = self.answer();
            let Some(decided) = answer["do"].as_array() else { return (all, answer) };
            let fresh: Vec<&Value> =
                decided.iter().filter(|one| !self.done.iter().any(|done| done.key == one["key"])).collect();
            assert!(!fresh.is_empty(), "{}: it waits for nothing: {answer}", self.name);
            for one in fresh {
                let key = one["key"].as_str().unwrap().to_string();
                let output =
                    gives.iter().find(|(of, _)| *of == key).map_or(json!({}), |(_, out)| out.clone());
                all.push((format!("{key} {}", one["do"].as_str().unwrap()), one["with"].clone()));
                self.done.push(ended(&key, one["do"].as_str().unwrap(), output));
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
    json!({ "topic": topic, "seq": 7, "data": {}, "source": { "instance": "me" } })
}

fn keys(played: &[(String, Value)]) -> Vec<&str> {
    played.iter().map(|(key, _)| key.as_str()).collect()
}

#[test]
fn each_is_found_by_its_name_and_the_version_after_its_texts_last() {
    let shipped = behaviours::shipped();
    for (name, version, stands) in [
        ("std/board", "29", false),
        ("std/cards", "10", true),
        ("std/fleet", "40", false),
        ("std/arrangement", "24", false),
        ("std/pool", "11", true),
        ("std/role", "7", false),
        ("std/agent", "3", false),
        ("std/project", "6", false),
    ] {
        let found = shipped.find(name, None).unwrap();
        let meta = found.meta();
        assert_eq!(meta.named(), format!("{name}@{version}"));
        // Taken over where it is, as a text that says `on_update`.
        assert_eq!(meta.carried, stands, "{name}");
        // Kept as it goes, as each text was.
        assert!(!meta.keeps_nothing, "{name}");
        assert_eq!(meta.hears.iter().filter(|one| one.name.is_none()).count(), 0, "{name}");
    }
    let fleet = shipped.find("std/fleet", None).unwrap();
    let attached: Vec<&str> = fleet.meta().uses.iter().map(|one| one.behaviour.as_str()).collect();
    assert_eq!(attached, ["std/told", "std/chain"]);
    // The versions before stay found, for what was applied under them.
    for (name, version) in [
        ("std/fleet", "34"),
        ("std/fleet", "35"),
        ("std/fleet", "36"),
        ("std/fleet", "37"),
        ("std/fleet", "38"),
        ("std/fleet", "39"),
        ("std/project", "5"),
        ("std/project", "4"),
        ("std/arrangement", "22"),
        ("std/arrangement", "23"),
        ("std/cards", "9"),
        ("std/cards", "8"),
    ] {
        assert_eq!(shipped.find(name, Some(version)).unwrap().meta().named(), format!("{name}@{version}"));
    }
}

/// What a declaration lets a part say is a grant, so all there are is written here (decision 0060): one more is
/// looked at as a grant is.
#[test]
fn the_boards_part_alone_says_events_by_its_own_word_and_each_it_is_written_to_say_is_declared() {
    let shipped = behaviours::shipped();
    for one in shipped.all() {
        let meta = one.meta();
        let (says, starts): (&[&str], &[&str]) = match meta.name.as_str() {
            "std/cards" => (&behaviours::cards::SAYS, &[]),
            "std/board" => (&[], &["std/cards"]),
            _ => (&[], &[]),
        };
        // Every version, so that a board begun under an earlier one speaks.
        assert_eq!(
            (&meta.says[..], &meta.starts[..]),
            (&strings(says)[..], &strings(starts)[..]),
            "{}",
            meta.named()
        );
    }
    let text = include_str!("../../src/cards.rs");
    let mut written: Vec<&str> = text
        .split("\"topic\": \"")
        .chain(text.split("[\"topic\"] = json!(\""))
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .filter(|topic| behaviour::is_topic(topic) && topic.contains('.'))
        .collect();
    written.sort_unstable();
    written.dedup();
    let mut declared = behaviours::cards::SAYS.to_vec();
    declared.sort_unstable();
    assert_eq!(written, declared);
    let own = |topic: &&str| !behaviour::RESERVED_TOPICS.contains(&topic.split('.').next().unwrap());
    assert!(declared.iter().all(own), "none is the system's alone");
}

fn strings(all: &[&str]) -> Vec<String> {
    all.iter().map(|one| one.to_string()).collect()
}

#[test]
fn a_pool_gives_a_place_to_whoever_asks_keeps_what_came_of_it_and_tells_whoever_waits() {
    let heard = event("pool.asked", json!({ "pool": "shop/ready", "as": "shop-1", "about": "shop-1" }));
    let turned = json!({
        "held": ["key:shop-1"], "waiting": ["key:shop-2"], "abouts": {}, "priorities": {},
        "granted": [{ "to": "elsewhere", "as": "shop-1", "waited": false }], "waits": true,
        "who": "key:shop-2", "about": "shop-2",
    });
    let (played, end) = asked("std/pool", "asked", heard).played(&[("turn", turned)]);
    assert_eq!(keys(&played), ["turn pool.turn", "kept set", "granted emit", "told emit"]);
    assert_eq!(played[0].1["asks"], "elsewhere");
    assert_eq!(played[0].1["asks_as"], "shop-1");
    assert_eq!(played[0].1["held"], json!([]), "what it keeps before anything is kept");
    assert_eq!(played[1].1["held"], json!(["key:shop-1"]));
    assert_eq!(played[2].1, json!({ "topic": "pool.granted", "pool": "shop/ready" }));
    assert_eq!(played[3].1["to"], "key:shop-2");
    assert_eq!(played[3].1["limit"], 1);
    assert_eq!(end["end"], "on");
}

#[test]
fn what_a_pool_is_not_asked_by_or_does_not_hold_ends_at_once() {
    let nobody = json!({ "topic": "pool.asked", "data": { "pool": "shop/ready" }, "source": {} });
    assert_eq!(asked("std/pool", "asked", nobody).decides(), ["end on"]);
    let gone = event("instance.finished", json!({}));
    assert_eq!(asked("std/pool", "ended", gone.clone()).decides(), ["end on"]);
    let held = asked("std/pool", "ended", gone).kept(json!({ "held": ["elsewhere"] }));
    assert_eq!(held.decides(), ["turn pool.turn"]);
    assert_eq!(asked("std/pool", "listening", event("instance.active", json!({}))).decides(), ["end on"]);
}

#[test]
fn a_pool_applied_again_with_another_limit_says_so_where_it_gives_places_and_fills_them() {
    let changed = asked("std/pool", "changed", its_own("instance.updated")).with(json!({ "limit": 3 }));
    let (played, _) = changed.kept(json!({ "limit": 1 })).played(&[]);
    assert_eq!(keys(&played), ["open emit", "limit set", "changed emit"]);
    assert_eq!(played[0].1, json!({ "topic": "pool.open", "pool": "shop/ready", "limit": 3 }));
    let same = asked("std/pool", "changed", its_own("instance.updated")).kept(json!({ "limit": 1 }));
    assert_eq!(keys(&same.played(&[]).0), ["limit set", "changed emit"]);
    let paused = asked("std/pool", "changed", its_own("instance.updated")).with(json!({ "limit": 2 }));
    let paused = paused.kept(json!({ "limit": 1, "paused": "the bill" }));
    assert_eq!(keys(&paused.played(&[]).0), ["limit set", "changed emit"]);
}

#[test]
fn a_pool_paused_with_nothing_said_of_why_says_that_it_was_and_tells_each_that_waits() {
    let heard = event("pool.pause", json!({ "pool": "shop/ready" }));
    let turned = json!({ "waiters": [{ "to": "key:shop-2", "about": "shop-2" }] });
    let (played, _) = asked("std/pool", "pause", heard).played(&[("turn", turned)]);
    assert_eq!(keys(&played), ["hold set", "turn pool.turn", "say emit", "everyone emit"]);
    assert_eq!(played[0].1, json!({ "paused": "it was paused" }));
}

/// What a pool's decision `key` says for each of its items, by its answer.
fn said_for_each(answer: &Value, key: &str) -> Vec<Value> {
    let decided = answer["do"].as_array().unwrap().iter().find(|one| one["key"] == key).unwrap();
    let decision: behaviour::Decision = serde_json::from_value(decided.clone()).unwrap();
    behaviour::each::items(&decision).unwrap()
}

#[test]
fn a_pool_paused_with_three_hundred_waiting_tells_each_of_them_in_one_decision() {
    let heard = event("pool.pause", json!({ "pool": "shop/ready", "why": "the bill" }));
    let waiters: Vec<Value> =
        (0..300).map(|n| json!({ "to": format!("key:shop-{n}"), "about": format!("shop-{n}") })).collect();
    let turned = json!({ "waiters": waiters });
    let pause = asked("std/pool", "pause", heard)
        .kept(json!({ "paused": "the bill" }))
        .done(vec![ended("hold", "set", json!({})), ended("turn", "pool.turn", turned)]);
    assert_eq!(pause.decides(), ["hold set", "turn pool.turn", "say emit"]);
    let said = said_for_each(&pause.answer(), "say");
    assert_eq!(said.len(), 300);
    assert_eq!(
        said[299],
        json!({
            "topic": "pool.waiting", "pool": "shop/ready", "project": "", "to": "key:shop-299",
            "about": "shop-299", "limit": 1, "why": "the bill",
        })
    );
}

#[test]
fn a_pool_that_gives_three_hundred_places_at_once_tells_each_in_one_decision_and_then_who_still_waits() {
    let granted: Vec<Value> =
        (0..300).map(|n| json!({ "to": "elsewhere", "as": format!("shop-{n}"), "waited": true })).collect();
    let turned = json!({ "granted": granted, "waiters": [{ "to": "key:shop-300", "about": "shop-300" }] });
    let fill = || asked("std/pool", "fill", event("pool.fill", json!({ "pool": "shop/ready" })));
    let (played, end) = fill().played(&[("turn", turned.clone())]);
    assert_eq!(keys(&played), ["turn pool.turn", "kept set", "granted emit", "still emit"]);
    assert_eq!(end["end"], "on");
    let telling = fill().done(vec![ended("turn", "pool.turn", turned), ended("kept", "set", json!({}))]);
    let said = said_for_each(&telling.answer(), "granted");
    assert_eq!(said.len(), 300);
    assert_eq!(
        said[7],
        json!({ "topic": "pool.granted", "pool": "shop/ready", "to": "elsewhere", "as": "shop-7", "waited": true })
    );
}

#[test]
fn a_pool_run_begun_where_each_was_told_in_a_decision_of_its_own_goes_on_so_and_tells_none_twice() {
    // Begun under the version before, which said each given a place as
    // `granted-<n>`, and taken up under this one.
    let gone = event("instance.finished", json!({}));
    let turned = json!({
        "held": ["one", "two"],
        "granted": [{ "to": "one", "as": "", "waited": true }, { "to": "two", "as": "", "waited": true }],
    });
    let begun = asked("std/pool", "ended", gone).kept(json!({ "held": ["one", "two"] })).done(vec![
        ended("turn", "pool.turn", turned),
        ended("kept", "set", json!({})),
        ended("granted-0", "emit", json!({})),
    ]);
    assert_eq!(begun.decides(), ["turn pool.turn", "kept set", "granted-0 emit", "granted-1 emit"]);
    assert_eq!(behaviours::shipped().find("std/pool", Some("9")).unwrap().meta().named(), "std/pool@9");
}

#[test]
fn a_card_moved_by_something_other_than_a_person_where_nothing_is_to_be_done_is_passed_by() {
    let by_round = event(
        "board.item.moved",
        json!({ "id": "shop-1", "from": "ready", "to": "doing", "through": "std/x" }),
    );
    assert_eq!(asked("std/cards", "moved", by_round).decides(), ["what board.came"]);
    let elsewhere = event(
        "board.item.moved",
        json!({ "id": "shop-1", "from": "doing", "to": "review", "through": "std/x" }),
    );
    assert_eq!(asked("std/cards", "moved", elsewhere).decides(), ["end on"]);
}

#[test]
fn a_card_finished_says_so_rests_and_has_each_that_waits_on_it_looked_at_again() {
    let heard = event("board.item.moved", json!({ "id": "shop-1", "from": "review", "to": "done" }));
    let came = json!({ "came": "finished", "settles": true, "rests": true, "holds": ["shop-2", "shop-3"] });
    let (played, _) = asked("std/cards", "moved", heard).played(&[("what", came)]);
    assert_eq!(
        keys(&played),
        [
            "what board.came",
            "settled board.update",
            "finished emit",
            // What it came to, said once as it is done (card 915).
            "measures board.measures",
            "measured emit",
            "rested board.update",
            "asks-0 emit",
            "asks-1 emit"
        ]
    );
    assert_eq!(played[0].1["by_hand"], true);
    assert_eq!(
        played[2].1,
        json!({ "topic": "card.finished", "card": "shop-1", "project": "shop", "stage": "done" })
    );
}

#[test]
fn an_event_the_boards_part_may_not_say_is_said_on_each_card_it_matters_to_once_with_what_mends_it_and_fails()
{
    let heard = event("board.item.moved", json!({ "id": "shop-1", "from": "review", "to": "done" }));
    let came = json!({ "came": "finished", "settles": false, "rests": false, "holds": ["shop-2"] });
    let why = behaviour::topics::unsaid("cf", "card.finished");
    let refused = || vec![ended("what", "board.came", came.clone()), failed("finished", "emit", &why)];
    // The cards of this board alone: one of another project's is not written on.
    let begun = asked("std/cards", "moved", heard.clone()).done(refused());
    assert_eq!(begun.decides(), ["what board.came", "finished emit", "finished-whose board.list"]);
    assert_eq!(begun.answer()["do"][2]["with"], json!({ "project": "shop", "ids": ["shop-1", "shop-2"] }));

    // On each, one after another, and then the run fails.
    let mut so_far = refused();
    so_far.push(ended("finished-whose", "board.list", json!({ "ids": ["shop-1", "shop-2"] })));
    let mut body = String::new();
    for (nth, card) in ["shop-1", "shop-2"].iter().enumerate() {
        so_far.push(ended(&format!("finished-there-{nth}"), "record.said", json!({ "text": "" })));
        let answer = asked("std/cards", "moved", heard.clone()).done(so_far.clone()).answer();
        let last = answer["do"].as_array().unwrap().last().unwrap().clone();
        assert_eq!((&last["do"], &last["with"]["id"]), (&json!("record.comment"), &json!(card)), "{answer}");
        body = last["with"]["body"].as_str().unwrap().to_string();
        assert!(body.contains(&why) && body.contains("apply --process me --force"), "{body}");
        so_far.push(ended(&format!("finished-told-{nth}"), "record.comment", json!({})));
    }
    let over = asked("std/cards", "moved", heard.clone()).done(so_far);
    assert_eq!(over.decides().last().unwrap(), "finished-refused fail");

    // Said there already, it is not said again.
    let there = json!({ "text": format!("- the bot: {body}") });
    let twice = asked("std/cards", "moved", heard.clone()).done(
        [
            refused(),
            vec![
                ended("finished-whose", "board.list", json!({ "ids": ["shop-1"] })),
                ended("finished-there-0", "record.said", there),
            ],
        ]
        .concat(),
    );
    assert_eq!(twice.decides().last().unwrap(), "finished-refused fail");
    assert!(!twice.decides().iter().any(|one| one.contains("told")), "{:?}", twice.decides());

    // Any other failing is no such refusal, and neither is what a second board beside the project's own is told, whose
    // first one says it: the run fails with it, and nothing is said on a card.
    for other in ["the disk is full", &behaviour::topics::beside("std/cards", "card.finished")] {
        let other = vec![ended("what", "board.came", came.clone()), failed("finished", "emit", other)];
        let other = asked("std/cards", "moved", heard.clone()).done(other);
        assert_eq!(other.decides(), ["what board.came", "finished emit", "finished-refused fail"]);
    }
}

#[test]
fn a_card_keeps_what_it_says_it_waits_for_until_it_is_said_to_be_free() {
    // Refused, it is still found by what it waits for once somebody who may say so has the board.
    let again = event("after.again", json!({ "card": "shop-2", "project": "shop" }));
    let free = json!({ "lifts": true, "news": false, "answers": true });
    let (played, _) = asked("std/cards", "due", again.clone()).played(&[("what", free.clone())]);
    assert_eq!(keys(&played), ["what board.after", "freed emit", "lifted board.update", "clear emit"]);
    let why = behaviour::topics::unsaid("cf", "card.freed");
    let refused = vec![ended("what", "board.after", free), failed("freed", "emit", &why)];
    let refused = asked("std/cards", "due", again).done(refused);
    assert_eq!(refused.decides(), ["what board.after", "freed emit", "freed-whose board.list"]);
}

#[test]
fn what_somebody_says_on_a_card_that_asked_is_its_answer_and_a_blueprints_own_words_are_not() {
    let said = event("record.commented", json!({ "id": "shop-1", "by": "user:ada", "body": "Red." }));
    let (played, _) =
        asked("std/cards", "said", said).played(&[("what", json!({ "came": "answer", "asker": "agent:w" }))]);
    assert_eq!(keys(&played), ["what board.said", "answer-answered emit", "answer-taken board.update"]);
    assert_eq!(played[1].1["body"], "Red.");
    let own = event("record.commented", json!({ "id": "shop-1", "by": "x", "through": "std/x" }));
    assert_eq!(asked("std/cards", "said", own).decides(), ["end on"]);
}

#[test]
fn a_role_brings_up_each_it_counts_has_those_no_longer_counted_leave_and_keeps_how_many() {
    let role = asked("std/role", "", Value::Null)
        .with(json!({ "name": "shop-reviewer", "count": 1, "instructions": "You look.\n\n\n" }))
        .kept(json!({ "count": 2, "named": "shop-reviewer" }));
    let (played, end) = role.played(&[("told", json!({ "text": "You look." }))]);
    assert_eq!(
        keys(&played),
        ["told text.put", "each-0 call", "past-0 call", "released-0 agent.stop", "kept set"]
    );
    assert_eq!(played[1].1["as"], "shop-reviewer-1");
    assert_eq!(played[1].1["with"]["instructions"], "You look.");
    assert_eq!(played[2].1["with"], json!({ "name": "shop-reviewer-2", "leave": "finish" }));
    assert_eq!(played[3].1, json!({ "name": "shop-reviewer-2", "idle": true }));
    assert_eq!(played[4].1, json!({ "count": 1, "named": "shop-reviewer" }));
    assert_eq!(end["said"], json!({ "role": "worker", "agents": 1 }));
}

#[test]
fn a_role_of_fewer_than_none_fails_as_its_text_did() {
    let answer = asked("std/role", "", Value::Null).with(json!({ "count": -1 })).answer();
    assert_eq!(answer["do"][0]["key"], "some");
    assert_eq!(answer["do"][0]["do"], "fail");
    let why = answer["do"][0]["with"]["message"].as_str().unwrap();
    assert!(why.contains("is not less than none; it is -1."), "{why}");
}

#[test]
fn an_agent_is_brought_in_with_its_slots_settings_or_leaves_as_it_is_told() {
    let (played, end) = asked("std/agent", "", Value::Null)
        .with(json!({ "name": "helper", "permission": "read" }))
        .played(&[]);
    assert_eq!(keys(&played), ["agent agent.ensure"]);
    assert_eq!(played[0].1["permission_mode"], "read");
    assert_eq!(end["said"], json!({ "name": "helper" }));
    let leaves = asked("std/agent", "", Value::Null).with(json!({ "name": "helper", "leave": "now" }));
    let (played, _) = leaves.played(&[]);
    assert_eq!(played, [("left agent.stop".to_string(), json!({ "name": "helper", "idle": false }))]);
}

#[test]
fn the_arrangement_brings_up_a_role_for_each_row_a_pool_and_a_stage_for_each_stage_and_says_so() {
    let agents = json!({
        "rows": [{
            "id": "shop-agents-1", "role": "worker", "known": "worker", "brings": 1, "told": "You work.", "also": "",
            "on_stop": "hand-on", "order": "cards-first", "signins": ["paid", "key"], "environment": "dev",
        }],
        "again": [], "gone": ["shop-agents-9"], "sum": 1, "ids": ["shop-agents-1"],
        "gathered": { "planning": [] },
    });
    let stages = json!({
        "rows": [{ "id": "shop-stages-1", "column": "ready", "at_once": 1, "next": "first", "runs": "std/working", "called": "working", "not": "reviewing", "nor": "planning", "title": "work" }],
        "chosen": [], "again": [], "gone": [], "went": 0, "count": 1, "ids": ["shop-stages-1"],
        "gathered": { "merged_by_hand": [], "working": ["worker"] },
    });
    let (played, end) = asked("std/arrangement", "", Value::Null)
        .with(json!({ "channel": "ch-1" }))
        .played(&[("agents", agents), ("stages", stages), ("segments", json!({ "rows": [] }))]);
    assert_eq!(
        keys(&played),
        [
            "agents rows.read",
            "actions rows.read",
            "outside agent.outside",
            "stages rows.read",
            "roles-0 call",
            "gone-0 call",
            "segments rows.read",
            "pools-0 start",
            "other-0 stop",
            "another-0 stop",
            "staged-0 start",
            "said emit",
            "kept set",
        ]
    );
    assert_eq!(played[4].1["as"], "role-shop-agents-1");
    assert_eq!(played[4].1["with"]["name"], "shop-worker");
    assert_eq!(played[4].1["with"]["instructions"], "You work.\n\n\n");
    assert_eq!(played[4].1["with"]["reports"], "ch-1");
    let role = &played[4].1["with"];
    assert_eq!(role["on_stop"], "hand_on");
    assert_eq!(role["order"], "cards_first");
    assert_eq!(role["signins"], json!(["paid", "key"]));
    assert_eq!(role["environment"], "dev");
    assert_eq!(
        played[7].1["with"],
        json!({ "name": "shop/ready", "project": "shop", "limit": 1, "order": "first" })
    );
    assert_eq!(played[8].1, json!({ "instance": "reviewing-shop-stages-1", "missing_ok": true }));
    assert_eq!(played[10].1["blueprint"], "std/working");
    assert_eq!(played[10].1["as"], "working-shop-stages-1");
    assert_eq!(end["said"]["working"], json!(["worker"]));
}

#[test]
fn a_fleets_first_rows_of_what_a_card_must_have_are_laid_once_and_are_no_reason_to_leave_its_gate_out() {
    let asks = behaviours::tables::first_segments();
    let rows = |of: &Value| {
        let rows = of.as_array().unwrap().iter();
        rows.map(|row| row["title"].as_str().unwrap_or_default().to_string()).collect::<Vec<_>>()
    };
    // What the fleet is handed, whether it was up before, how many rows `segments` has and which, and the rows laid.
    let gate = json!({ "id": "shop-segments-1", "title": "Lint", "stage": "work" });
    let cases = [
        (json!({ "segments": asks }), false, 0, json!([]), vec!["Details", "Finish epics"]),
        (
            json!({ "segments": asks, "tests": "cargo test" }),
            false,
            0,
            json!([]),
            vec!["Details", "Finish epics", "Tests"],
        ),
        // Applied again, what was taken away is not laid again, and what is there stands.
        (json!({ "segments": asks }), true, 0, json!([]), vec![]),
        (json!({ "segments": asks }), false, 1, json!([gate]), vec![]),
        // Naming its tests later, the gate is laid beside a row of no stage, and never over a stage's own.
        (json!({ "segments": asks, "tests": "cargo test" }), true, 1, asks.clone(), vec!["Tests"]),
        (json!({ "segments": asks, "tests": "cargo test" }), true, 1, json!([gate]), vec![]),
    ];
    for (over, seeded, records, there, laid) in cases {
        let gives = [
            ("check", json!({ "ok": true })),
            ("segments", json!({ "records": records })),
            ("laid", json!({ "rows": there })),
        ];
        let mut asked = asked("std/fleet", "", Value::Null).kept(json!({ "seeded": seeded }));
        asked.over = over.clone();
        let (played, _) = asked.played(&gives);
        let given: Vec<String> = played
            .iter()
            .filter(|(key, with)| key.ends_with("rows.start") && with["collection"] == "segments")
            .flat_map(|(_, with)| rows(&with["rows"]))
            .collect();
        assert_eq!(given, laid, "{over} over {there}");
    }
    // A project set up as the usual hands its fleet that row.
    let usual = behaviours::project::rows();
    let fleet = usual.as_array().unwrap().iter().find(|row| row["name"] == "fleet").unwrap();
    assert_eq!(fleet["with"]["segments"], asks);
}

#[test]
fn a_new_fleet_is_given_its_tables_and_first_rows_brought_up_and_said_to_be_up_once() {
    let there = json!({ "came": "both", "first": "@shop-architect-1", "count": 1, "alone": true });
    let gives = [
        ("check", json!({ "ok": true })),
        ("channel", json!({ "id": "ch-1", "speaker": "factory" })),
        ("agents", json!({ "records": 0 })),
        ("stages", json!({ "records": 0 })),
        ("there", there),
    ];
    let (played, _) = asked("std/fleet", "", Value::Null).played(&gives);
    assert_eq!(
        keys(&played),
        [
            "check system.check",
            "channel channel.ensure",
            "agents collection.ensure",
            "stages collection.ensure",
            "segments collection.ensure",
            "actions collection.ensure",
            "first_agents rows.start",
            "first_stages rows.start",
            "arranged call",
            "there agent.present",
            "up channel.post",
            "kept set",
        ]
    );
    let up = played[10].1["body"].as_str().unwrap();
    assert!(up.starts_with("The fleet for shop is up. @shop-architect-1 is here to talk a change over with, and one agent works cards.\n\nSay what you want changed"), "{up}");
    assert!(up.ends_with("Write `@factory help` here for what I take as a command."), "{up}");
    assert_eq!(played[8].1["as"], "arrangement");
    assert_eq!(played[8].1["with"]["asked"], "apply");
    // Applied again, it is up already: nothing is said and no row added.
    let again = asked("std/fleet", "", Value::Null).kept(json!({ "seeded": true }));
    let (played, _) = again.played(&gives);
    assert!(
        !keys(&played).iter().any(|key| key.starts_with("up") || key.starts_with("first_")),
        "{played:?}"
    );
}

#[test]
fn a_fleet_applied_again_with_another_channel_says_so_there_and_where_it_was_and_keeps_the_new_one() {
    let there = json!({ "came": "both", "first": "physics-architect-1", "heard": ["physics-architect-1"], "count": 1 });
    let gives = [
        ("check", json!({ "ok": true })),
        ("channel", json!({ "id": "ch-2", "name": "self-education", "speaker": "factory" })),
        ("agents", json!({ "records": 1 })),
        ("stages", json!({ "records": 1 })),
        ("there_now", there),
    ];
    let moved = asked("std/fleet", "", Value::Null).with(json!({ "project": "physics", "channel": "ch-2" }));
    let (played, _) = moved.kept(json!({ "seeded": true, "channel": "ch-1" })).played(&gives);
    let tail: Vec<&str> = keys(&played).into_iter().skip_while(|key| *key != "arranged call").collect();
    assert_eq!(
        tail,
        [
            "arranged call",
            "there_now agent.present",
            "moved channel.post",
            "moved_from channel.post",
            "kept set"
        ]
    );
    assert_eq!(played.iter().find(|(key, _)| key == "arranged call").unwrap().1["with"]["channel"], "ch-2");
    let (here, away) = (&played[played.len() - 3].1, &played[played.len() - 2].1);
    assert_eq!(here["channel"], "ch-2");
    let body = here["body"].as_str().unwrap();
    assert!(body.starts_with("The fleet for physics reports here now"), "{body}");
    assert!(body.ends_with("Begin what you write here with `@physics-architect-1`, or name physics, and physics-architect-1 answers for physics."), "{body}");
    assert_eq!(away["channel"], "ch-1");
    assert!(
        away["body"].as_str().unwrap().starts_with("The fleet for physics reports in #self-education now")
    );
    assert_eq!(played.last().unwrap().1["channel"], "ch-2");
    // Applied again where it was, by its id or by its name as a version before kept it, nothing is said.
    for was in ["ch-2", "self-education"] {
        let again = asked("std/fleet", "", Value::Null).kept(json!({ "seeded": true, "channel": was }));
        let (played, _) = again.played(&gives);
        assert!(!keys(&played).iter().any(|key| key.starts_with("moved")), "{played:?}");
    }
}

#[test]
fn an_external_agent_of_the_project_in_a_role_is_counted_among_who_reviews_and_never_among_who_works() {
    let agents = json!({
        "rows": [{ "id": "shop-agents-1", "role": "worker", "known": "worker", "brings": 1, "told": "", "also": "" }],
        "again": [], "gone": [], "sum": 1, "ids": ["shop-agents-1"], "gathered": { "planning": [] },
    });
    let outside = json!({ "agents": [{ "name": "walls", "role": "reviewer" }] });
    let (played, _) = asked("std/arrangement", "", Value::Null).played(&[
        ("agents", agents),
        ("outside", outside),
        ("segments", json!({ "rows": [] })),
    ]);
    let (_, asked_of) = played.iter().find(|(key, _)| key == "outside agent.outside").unwrap();
    assert_eq!(asked_of, &json!({ "project": "shop" }));
    // Counted for a stage that reviews in its role, by `for`: a stage that works in that role counts it not.
    let (_, stages) = played.iter().find(|(key, _)| key == "stages rows.read").unwrap();
    let counting = &stages["counting"]["agents"];
    assert_eq!(counting["for"], "does");
    assert_eq!(
        counting["of"],
        json!([
            { "id": "shop-agents-1", "role": "worker", "known": "worker", "brings": 1, "told": "", "also": "" },
            { "role": "reviewer", "count": 1, "does": "review" },
        ])
    );
}

#[test]
fn the_fleet_is_arranged_again_as_an_external_agent_of_its_project_comes_takes_a_role_or_goes() {
    for (by, topic) in [
        ("outside", "agent.slot.created"),
        ("seated", "agent.slot.updated"),
        ("stood", "agent.slot.stopped"),
        ("gone", "agent.slot.removed"),
    ] {
        let heard = event(topic, json!({ "slot": "walls", "adapter": "external", "project": "shop" }));
        let fleet = asked("std/fleet", by, heard).kept(json!({ "channel": "ch-1" }));
        let (played, end) = fleet.played(&[]);
        assert_eq!(keys(&played), ["again call"], "{topic}");
        assert_eq!(played[0].1["blueprint"], "std/arrangement");
        assert_eq!(played[0].1["with"]["asked"], "agent walls");
        assert_eq!(end["end"], "on");
    }
    // Heard only of an external agent of the project: the handler's filter says so.
    let fleet = behaviours::shipped().find("std/fleet", None).unwrap();
    let outside: Vec<Value> = fleet
        .meta()
        .hears
        .iter()
        .filter(|one| one.on.starts_with("agent.slot."))
        .map(|one| Value::Object(one.matches.clone()))
        .collect();
    assert_eq!(outside.len(), 4);
    for filter in outside {
        assert_eq!(filter, json!({ "project": "${params.project}", "adapter": "external" }));
    }
}

#[test]
fn a_row_the_fleet_could_not_take_is_said_where_it_reports_with_which_row_it_was() {
    let heard = event(
        "record.updated",
        json!({ "collection": "agents", "id": "shop-agents-1", "changed": ["count"] }),
    );
    let failed_again = failed("again", "call", "step `roles` failed: `count` is how many agents there are");
    let changed =
        asked("std/fleet", "changed", heard).kept(json!({ "channel": "ch-1" })).done(vec![failed_again]);
    let (played, _) = changed.played(&[("row", json!({ "says": "the change to the row worker" }))]);
    assert_eq!(keys(&played), ["row record.change", "refused channel.post"]);
    let body = played[1].1["body"].as_str().unwrap();
    assert!(
        body.starts_with("The fleet did not take the change to the row worker: `count` is how many"),
        "{body}"
    );
    let other = event("record.updated", json!({ "collection": "board", "id": "shop-1" }));
    assert_eq!(asked("std/fleet", "changed", other).decides(), ["end on"]);
}

#[test]
fn a_board_is_its_table_its_kinds_its_releases_and_one_thing_that_looks_after_its_cards() {
    let (played, end) =
        asked("std/board", "", Value::Null).played(&[("board", json!({ "store": "local", "at": "" }))]);
    assert_eq!(
        keys(&played),
        [
            "kinds collection.ensure",
            "releases collection.ensure",
            "board collection.ensure",
            "kinds_given rows.defaults",
            "cards start"
        ]
    );
    // The kinds first, beside the board, since a card's kind names one of them.
    assert_eq!((&played[0].1["name"], &played[0].1["beside"]), (&json!("kinds"), &json!("board")));
    // Then its releases, beside it too, given none: a board's people make them.
    assert_eq!((&played[1].1["name"], &played[1].1["beside"]), (&json!("releases"), &json!("board")));
    assert_eq!(played[1].1["fields"]["state"]["of"], json!(["planned", "staging", "released"]));
    assert!(played.iter().all(|(_, args)| args["collection"] != "releases"), "{played:?}");
    assert_eq!(played[2].1["fields"]["status"]["of"], json!(["backlog", "ready", "doing", "review", "done"]));
    assert_eq!(played[2].1["fields"]["kind"], json!({ "type": "record", "of": "kinds" }));
    assert_eq!(played[2].1["fields"]["part_of"], json!({ "type": "record", "of": "board" }));
    // At most one release a card: a relation to one row of them.
    assert_eq!(played[2].1["fields"]["release"], json!({ "type": "record", "of": "releases" }));
    // Given the kinds that ship, each known by the word it ships as.
    let given: Vec<&str> =
        played[3].1["rows"].as_array().unwrap().iter().map(|row| row["shipped"].as_str().unwrap()).collect();
    assert_eq!(given, ["feature", "task", "bug", "issue"]);
    assert_eq!(played[3].1["collection"], "kinds");
    assert_eq!(
        played[4].1,
        json!({ "blueprint": "std/cards", "as": "cards", "with": { "project": "shop" } })
    );
    assert_eq!(end["said"]["store"], "local");
}

#[test]
fn a_project_is_set_up_with_the_rows_that_ship_whose_fleet_is_the_fleet_that_ships() {
    let (played, _) = asked("std/project", "", Value::Null).played(&[]);
    assert_eq!(keys(&played), ["given project.set_up"]);
    let rows = played[0].1["rows"].as_array().unwrap();
    let fleet = rows.iter().find(|row| row["name"] == "fleet").unwrap();
    assert_eq!(fleet["blueprint"], "std/fleet");
    assert_eq!(fleet["told"], json!(["project", "channel"]));
    let on: Vec<&str> =
        rows.iter().filter(|row| row["on"] != false).filter_map(|row| row["name"].as_str()).collect();
    assert_eq!(on, ["board", "fleet", "docs"]);
}

#[test]
fn a_pool_whose_holder_ended_gives_its_place_on_though_what_it_keeps_no_longer_has_the_holder() {
    // What came of it is kept before the next is told: asked again then,
    // the run goes on to tell it, as the text's `when` was weighed once.
    let gone = event("instance.finished", json!({}));
    let turned = json!({ "held": ["next"], "granted": [{ "to": "next", "as": "", "waited": true }] });
    let after = asked("std/pool", "ended", gone)
        .kept(json!({ "held": ["next"] }))
        .done(vec![ended("turn", "pool.turn", turned), ended("kept", "set", json!({}))]);
    assert_eq!(after.decides(), ["turn pool.turn", "kept set", "granted emit"]);
}

#[test]
fn a_setting_its_text_held_to_a_few_values_is_held_to_them() {
    let shipped = behaviours::shipped();
    let choices = |name: &str, setting: &str| -> Vec<Value> {
        let found = shipped.find(name, None).unwrap();
        found.meta().takes.iter().find(|one| one.name == setting).unwrap().choices.clone()
    };
    assert_eq!(choices("std/board", "store"), [json!("local"), json!("files"), json!("service")]);
    assert_eq!(choices("std/agent", "leave"), [json!(""), json!("finish"), json!("now")]);
    assert_eq!(choices("std/pool", "order").len(), 3);
    assert_eq!(choices("std/fleet", "planned"), [json!("backlog"), json!("ready")]);
}

#[test]
fn a_place_said_to_be_given_back_by_no_instance_is_not_heard_as_an_ask_by_none_never_was() {
    // Said from outside, which no instance said, by whoever may say the topic: one topic over from what a stage
    // takes as a place given (card 1645), it would free a card's place and give it to the next.
    let held =
        json!({ "held": ["key:shop-1"], "waiting": ["key:shop-2"], "owners": { "key:shop-1": "elsewhere" } });
    let nobody =
        json!({ "topic": "pool.released", "data": { "pool": "shop/ready", "as": "shop-1" }, "source": {} });
    assert_eq!(asked("std/pool", "released", nobody).kept(held.clone()).decides(), ["end on"]);
    // Said by an instance, it is worked out by `pool.turn`, which is handed who said it and who asked for each.
    let by = event("pool.released", json!({ "pool": "shop/ready", "as": "shop-1" }));
    let (played, _) = asked("std/pool", "released", by).kept(held).played(&[]);
    assert_eq!(played[0].0, "turn pool.turn");
    assert_eq!(
        (&played[0].1["gives_back"], &played[0].1["gives_back_as"]),
        (&json!("elsewhere"), &json!("shop-1"))
    );
    assert_eq!(played[0].1["owners"], json!({ "key:shop-1": "elsewhere" }));
}

#[test]
fn a_pool_keeps_who_asked_for_each_name_and_says_in_each_place_it_gives_whose_it_is() {
    let heard = event("pool.asked", json!({ "pool": "shop/ready", "as": "shop-1", "about": "shop-1" }));
    let turned = json!({
        "held": ["key:shop-1"], "waiting": [], "abouts": {}, "priorities": {},
        "owners": { "key:shop-1": "elsewhere" },
        "granted": [{ "to": "key:shop-1", "as": "shop-1", "waited": false, "for": "elsewhere" }],
    });
    let (played, _) = asked("std/pool", "asked", heard.clone()).played(&[("turn", turned.clone())]);
    assert_eq!(played[0].1["owners"], json!({}), "what it keeps before anything is kept");
    assert_eq!(played[1].1["owners"], json!({ "key:shop-1": "elsewhere" }));
    let telling = asked("std/pool", "asked", heard)
        .done(vec![ended("turn", "pool.turn", turned), ended("kept", "set", json!({}))]);
    let said = said_for_each(&telling.answer(), "granted");
    assert_eq!(
        said[0],
        json!({ "topic": "pool.granted", "pool": "shop/ready", "to": "key:shop-1", "as": "shop-1", "waited": false, "for": "elsewhere" })
    );
}

#[test]
fn a_pool_kept_from_before_it_kept_who_asked_hands_pool_turn_nobody_for_its_names() {
    // A pool begun before it kept who asked for each name keeps none: `pool.turn` takes a name nobody is known
    // to have asked for as it did, until its place has been given back.
    let before = json!({ "held": ["key:shop-1"], "waiting": ["key:shop-2"], "abouts": {}, "priorities": {} });
    let by = event("pool.released", json!({ "pool": "shop/ready", "as": "shop-1" }));
    let (played, _) = asked("std/pool", "released", by).kept(before).played(&[]);
    assert_eq!(played[0].1["owners"], json!({}));
    assert_eq!(played[0].1["held"], json!(["key:shop-1"]));
}

#[test]
fn a_pool_hears_that_whoever_asked_for_a_name_it_keeps_has_ended() {
    // What asked by a name is gone: the place the name holds is free, and nothing else would give it back.
    let gone = event("instance.finished", json!({}));
    let owned = json!({ "held": ["key:shop-1"], "owners": { "key:shop-1": "elsewhere" } });
    assert_eq!(asked("std/pool", "ended", gone.clone()).kept(owned).decides(), ["turn pool.turn"]);
    let others = json!({ "held": ["key:shop-1"], "owners": { "key:shop-1": "another" } });
    assert_eq!(asked("std/pool", "ended", gone).kept(others).decides(), ["end on"]);
}

#[test]
fn an_ask_for_a_name_another_holds_is_said_refused_to_whoever_asked_naming_who_holds_it() {
    let heard = event("pool.asked", json!({ "pool": "shop/ready", "as": "shop-1", "about": "shop-1" }));
    let turned = json!({
        "held": ["key:shop-1"], "waiting": [], "abouts": {}, "priorities": {},
        "owners": { "key:shop-1": "apart" }, "refused": { "key:shop-1": ["elsewhere"] },
        "turned_down": { "to": "elsewhere", "as": "shop-1", "held_by": "apart" },
    });
    let (played, _) = asked("std/pool", "asked", heard).played(&[("turn", turned)]);
    assert_eq!(keys(&played), ["turn pool.turn", "kept set", "turned_down emit"]);
    assert_eq!(played[1].1["refused"], json!({ "key:shop-1": ["elsewhere"] }));
    assert_eq!(
        played[2].1,
        json!({ "topic": "pool.refused", "pool": "shop/ready", "to": "elsewhere", "as": "shop-1", "held_by": "apart" })
    );
}

#[test]
fn a_name_freed_is_said_to_each_that_was_refused_it_and_to_nobody_else() {
    // Freed by whoever held it giving it back while it stands, or by its ending: either way each refused it
    // is told once, and asks again itself; nothing is handed to it.
    let freed = json!({ "held": [], "freed": [{ "to": "stage", "as": "shop-1" }] });
    for (by, heard) in [
        ("released", event("pool.released", json!({ "pool": "shop/ready", "as": "shop-1" }))),
        ("ended", event("instance.finished", json!({}))),
    ] {
        let kept = json!({ "held": ["key:shop-1"], "owners": { "key:shop-1": "elsewhere" } });
        let (played, _) =
            asked("std/pool", by, heard.clone()).kept(kept.clone()).played(&[("turn", freed.clone())]);
        assert_eq!(keys(&played), ["turn pool.turn", "kept set", "freed emit"], "{by}");
        let telling = asked("std/pool", by, heard)
            .kept(kept)
            .done(vec![ended("turn", "pool.turn", freed.clone()), ended("kept", "set", json!({}))]);
        let said = said_for_each(&telling.answer(), "freed");
        assert_eq!(
            said,
            [json!({ "topic": "pool.freed", "pool": "shop/ready", "to": "stage", "as": "shop-1" })]
        );
    }
}

#[test]
fn a_stage_carries_its_segments_without_the_boards_rule_for_finishing_parents() {
    let stages = json!({ "rows": [{ "id": "work", "runs": "std/working", "column": "ready" }] });
    let segments = json!({ "rows": [
        { "stage": "", "finish_parts": "Epic" },
        { "stage": "work", "finish_parts": "", "does": "std/tests" }
    ] });
    let (played, _) =
        asked("std/arrangement", "", Value::Null).played(&[("stages", stages), ("segments", segments)]);
    let (_, stage) = played.iter().find(|(key, _)| key == "staged-0 start").unwrap();
    assert_eq!(stage["with"]["segments"], json!([{ "stage": "work", "does": "std/tests" }]));
}

#[test]
fn a_pool_hears_the_end_of_an_instance_it_only_refused() {
    let gone = event("instance.finished", json!({}));
    let kept = json!({ "held": ["key:x"], "owners": {"key:x":"other"}, "refused": {"key:x":["elsewhere"]} });
    assert_eq!(asked("std/pool", "ended", gone).kept(kept).decides(), ["turn pool.turn"]);
}

#[test]
fn queued_withdrawals_keep_the_owner_check_and_only_cancel_the_wait() {
    let by = event("pool.released", json!({"pool":"shop/ready","withdraw":"shop-6"}));
    let pool = asked("std/pool", "released", by).kept(json!({"waiting":["key:shop-6","key:shop-7"]}));
    let (_, view) = pool.view();
    let old = behaviours::shipped().find("std/pool", Some("10")).unwrap();
    let before = old.next(&view.to_value()).unwrap();
    assert!(before["do"][0]["with"].get("withdraw").is_none());
    let answer = pool.answer();
    let turn = &answer["do"][0]["with"];
    assert_eq!(turn["gives_back_as"], "shop-6");
    assert_eq!(turn["gives_back"], "elsewhere");
    assert_eq!(turn["withdraw"], true);
}
