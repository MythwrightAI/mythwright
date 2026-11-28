//! The three stages (`std/working`, `std/reviewing`, `std/planning`),
//! case by case: what each decides for what it heard and what was done so
//! far, and that every answer is one the runner can read.

use behaviour::{Behaviour, Behaviours, Done, DoneStatus, View, read};
use serde_json::{Map, Value, json};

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
    Done { key: key.into(), does: does.into(), status: DoneStatus::Ended, output, why: None }
}

fn failed(key: &str, does: &str, why: &str) -> Done {
    Done {
        key: key.into(),
        does: does.into(),
        status: DoneStatus::Failed,
        output: Value::Null,
        why: Some(why.into()),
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
        ])
    };
    let (decided, answer) = go().answer();
    assert_eq!(decided, ["card board.get", "mine board.update", "round call"]);
    let round = &answer["do"][2]["with"];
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
fn the_look_at_a_column_says_each_card_due_one_after_another() {
    let first =
        || asked("std/working", "first", its_own("instance.active")).kept(json!({ "catch_up": true }));
    assert_eq!(first().decides(), ["taken set"]);
    let looked = vec![
        ended("taken", "set", json!({})),
        ended("look-waiting", "board.list", json!({ "ids": ["shop-1", "shop-2"] })),
    ];
    assert_eq!(
        first().done(looked.clone()).decides(),
        ["taken set", "look-waiting board.list", "look-0 emit"]
    );
    let mut all = looked;
    all.push(ended("look-0", "emit", json!({})));
    let (decided, answer) = first().done(all).answer();
    assert_eq!(decided.last().unwrap(), "look-1 emit");
    assert_eq!(answer["do"][3]["with"]["card"], "shop-2");
    // Asked again once the set is done, with nothing more to catch up on,
    // it goes on with what it began.
    let taken = vec![ended("taken", "set", json!({}))];
    let again = asked("std/working", "first", its_own("instance.active")).done(taken);
    assert_eq!(again.decides(), ["taken set", "look-waiting board.list"]);
}
