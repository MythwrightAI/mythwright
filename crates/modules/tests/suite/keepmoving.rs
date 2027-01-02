//! `std/keep-moving` over several rounds, each played to its end with what
//! it does answered here: what it keeps from one round to the next of how
//! many it asked in a day, and of what the owner was told once. Its cases
//! say what one round decides.

use behaviour::{Answer, Decision};
use serde_json::{Value, json};

/// One round over `data`, from what is `kept` to what it keeps: what it did, but for reading, keeping and its timer.
/// The step called `fails` fails.
fn round(kept: &mut Value, data: &Value, fails: &str) -> Vec<Decision> {
    let source = include_str!("../../../../behaviours/std/keep-moving.js");
    let watcher = modules::script(source, modules::script::FUEL).unwrap();
    let mut view = json!({ "kept": kept, "done": [] });
    let mut did = Vec::new();
    loop {
        let Answer::Do(steps) = crate::asked(&*watcher, &view) else {
            panic!("a round is saved before it ends")
        };
        let done = view["done"].as_array().unwrap().clone();
        let step = steps.into_iter().find(|step| !done.iter().any(|one| one["key"] == step.key)).unwrap();
        if step.key == "saved" {
            for (name, value) in step.with {
                kept[name] = value;
            }
            // The next round answers no timer here: each is begun by hand.
            return did;
        }
        let output = if step.key == "read" { data.clone() } else { json!({}) };
        let status = if step.key == fails { "failed" } else { "ended" };
        let answered =
            json!({ "key": step.key, "do": step.does, "status": status, "output": output, "why": "refused" });
        view["done"].as_array_mut().unwrap().push(answered);
        if !["read", "timer"].contains(&step.key.as_str()) && step.does != "activity.append" {
            did.push(step);
        }
    }
}

/// Three cards in Doing, each with an agent that owes it since the clock began, on a watcher whose switch is `switch`.
fn data(now: i64, switch: Value) -> Value {
    let names = ["ann", "bob", "cy"];
    let cards: Vec<Value> = names
        .iter()
        .map(|who| {
            json!({ "id": format!("shop-{who}"), "status": "doing", "project": "shop", "agent": format!("agent:{who}"),
                    "moves": 1, "since": 0 })
        })
        .collect();
    let slots: Vec<Value> = names.iter().map(|who| json!({ "name": who, "project": "shop" })).collect();
    json!({
        "now": now, "prompt": "{where}", "owner": "user:a", "owners": {}, "cursor": {}, "events": [],
        "cards": cards, "slots": slots,
        "rules": [switch, { "title": "Doing", "find": "doing", "ask": "assignee", "on": true }],
    })
}

fn asked(did: &[Decision]) -> Vec<&str> {
    did.iter().filter(|one| one.does == "turn.queue").filter_map(|one| one.with["agent"].as_str()).collect()
}

fn told<'a>(did: &'a [Decision], why: &str) -> Vec<&'a str> {
    let of = did.iter().filter(|one| one.does == "inbox.tell" && one.with["why"] == why);
    of.filter_map(|one| one.with["says"].as_str()).collect()
}

const HOUR: i64 = 3_600_000;

#[test]
fn a_limit_for_a_day_holds_over_every_round_of_it_and_is_said_once_and_the_next_day_goes_on() {
    let switch = json!({ "find": "watcher", "on": true, "asks": 2 });
    let mut kept = json!({});
    let first = round(&mut kept, &data(HOUR, switch.clone()), "");
    assert_eq!(asked(&first), ["ann", "bob"]);
    let said = told(&first, "watcher");
    assert!(
        matches!(said.as_slice(), [one] if one.contains("asked 2 times") && one.contains("2 is its limit"))
    );
    // Later that day nobody is asked again, and nothing more is said of it.
    for hour in 2..5 {
        let later = round(&mut kept, &data(hour * HOUR, switch.clone()), "");
        assert!(later.is_empty(), "{later:?}");
    }
    // The day after, what still waits is asked about, those asked once already among it.
    let next = round(&mut kept, &data(25 * HOUR, switch), "");
    assert_eq!(asked(&next), ["ann", "bob"]);
}

/// One card of ann's in Doing on its visit `moves`, last written at `since`, which waits for this.
fn card(now: i64, (since, moves): (i64, u64), waits: Value) -> Value {
    let mut data = data(now, json!({ "find": "watcher", "on": true }));
    data["cards"] = json!([{ "id": "shop-ann", "status": "doing", "project": "shop", "agent": "agent:ann",
        "moves": moves, "since": since, "waits": waits }]);
    data
}

fn does(did: &[Decision]) -> Vec<&str> {
    did.iter()
        .filter(|one| one.with.get("why") != Some(&json!("wake")))
        .map(|one| one.does.as_str())
        .collect()
}

const QUARTER: i64 = HOUR / 4;

#[test]
fn a_card_handed_back_is_left_alone_however_long_and_its_hour_begins_as_somebody_sends_it_on() {
    let mut kept = json!({});
    // Asked once, its agent hands it back for a person.
    assert_eq!(does(&round(&mut kept, &card(HOUR, (0, 1), Value::Null), "")), ["turn.queue"]);
    for at in 5..40 {
        let did = round(&mut kept, &card(at * QUARTER, (HOUR + 1, 1), json!("move")), "");
        assert!(did.is_empty(), "{did:?}");
    }
    // Sent on with nothing written on it, as a stopped project's is: its hour is the round's that found it so.
    for at in 40..44 {
        let did = round(&mut kept, &card(at * QUARTER, (HOUR + 1, 1), Value::Null), "");
        assert!(did.is_empty(), "{at}: {did:?}");
    }
    let did = round(&mut kept, &card(44 * QUARTER, (HOUR + 1, 1), Value::Null), "");
    assert_eq!(does(&did), ["turn.queue"]);
}

#[test]
fn a_card_that_stalls_again_is_put_back_once_and_then_a_person_is_told_until_one_moves_it() {
    let mut kept = json!({});
    let mut stalls = |from: i64, moves: u64, by_hand: bool| {
        let mut did = Vec::new();
        for at in 4..12 {
            let mut data = card((from + at) * QUARTER, (from * QUARTER, moves), Value::Null);
            if by_hand && at == 4 {
                data["events"] = json!([{ "topic": "board.item.moved", "record": "shop-ann", "ts": 1 }]);
            }
            did.extend(does(&round(&mut kept, &data, "")).into_iter().map(str::to_string));
        }
        did
    };
    assert_eq!(stalls(0, 1, false), ["turn.queue", "turn.queue", "board.return"]);
    assert_eq!(stalls(20, 3, false), ["turn.queue", "turn.queue", "inbox.tell"], "a visit of its own");
    assert_eq!(
        stalls(40, 5, true),
        ["turn.queue", "turn.queue", "board.return"],
        "moved by hand, it counts anew"
    );
}

#[test]
fn a_return_that_was_refused_is_none() {
    let mut kept = json!({ "open": { "[\"Doing\",\"shop-ann\",1,\"agent:ann\"]": { "since": 0, "count": 2, "last": 0 } } });
    assert_eq!(does(&round(&mut kept, &card(HOUR, (0, 1), Value::Null), "act-0")), ["board.return"]);
    assert_eq!(kept["returned"], json!({}));
}

#[test]
fn an_ask_that_was_refused_takes_nothing_of_the_days_limit() {
    let switch = json!({ "find": "watcher", "on": true, "asks": 2 });
    let mut kept = json!({});
    assert_eq!(asked(&round(&mut kept, &data(HOUR, switch.clone()), "act-0")), ["ann", "bob"]);
    assert_eq!(kept["spent"]["count"], 1);
    assert_eq!(asked(&round(&mut kept, &data(HOUR + 1, switch), "")), ["ann"]);
}

#[test]
fn what_the_owner_is_told_of_the_rules_is_told_again_until_it_came_to_them_and_then_no_more() {
    let mut told_of = data(HOUR, json!({ "find": "watcher", "on": false }));
    told_of["notices"] = json!([{ "key": "guarded", "once": "watcher guarded 1", "says": "It is off." }]);
    let mut kept = json!({});
    for (fails, says) in [("notice-guarded", 1), ("", 1), ("", 0)] {
        let did = round(&mut kept, &told_of, fails);
        assert_eq!(told(&did, "watcher").len(), says);
        assert!(asked(&did).is_empty());
    }
}
