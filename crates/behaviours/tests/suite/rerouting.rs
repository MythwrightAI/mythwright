//! `std/reroute`, case by case: which cards a stage routed are asked its
//! rule again, and what each comes to as its row's `reroute` says; and a
//! card riding a train when the rule changed, asked again once it lands.

use behaviour::{Behaviour, Done, DoneStatus, View, read};
use behaviours::merge_train::MergeTrain;
use behaviours::reroute::{Reroute, marked, note};
use serde_json::{Map, Value, json};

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

fn asked(behaviour: &dyn Behaviour, view: &View) -> Value {
    let answer = behaviour.next(&view.to_value()).unwrap();
    read(behaviour.meta(), view, &answer).unwrap_or_else(|why| panic!("{why}: {answer}"));
    answer
}

/// The chain's rows: `c` routes by `hotfix-first` and reroutes as `mode`
/// says; `b` gathers trains.
fn rows(mode: &str) -> Value {
    json!({ "items": [
        { "data": { "title": "c", "column": "c", "pass": "b", "fail": "draft", "routes": "hotfix-first", "reroute": mode } },
        { "data": { "title": "b", "column": "b", "pass": "a", "merges": "std/merge-train" } },
        { "data": { "title": "a", "column": "a", "pass": "done" } },
    ] })
}

/// A card in `status` that came there as `moved` says.
fn card(id: &str, status: &str, moved: [&str; 4]) -> Value {
    json!({ "id": id, "status": status, "moved": moved, "labels": [] })
}

/// Plays one run of `std/reroute` to its end against what each card is:
/// each decision answered as `world` says, asked again after every one.
fn play(
    mode: &str,
    cards: &[Value],
    world: impl Fn(&str, &Map<String, Value>) -> Value,
) -> (Value, Vec<String>) {
    let reroute = Reroute::default();
    let about: Map<String, Value> = json!({ "project": "shop", "here": "c" }).as_object().cloned().unwrap();
    let mut done: Vec<Done> = Vec::new();
    let mut did = Vec::new();
    for _ in 0..200 {
        let view = View { about: about.clone(), done: done.clone(), ..View::default() };
        let answer = asked(&reroute, &view);
        assert_eq!(answer, asked(&reroute, &view), "the same view gives the same answer");
        if let Some(said) = answer.get("said").filter(|_| answer.get("end").is_some()) {
            return (said.clone(), did);
        }
        let fresh = answer["do"]
            .as_array()
            .unwrap()
            .iter()
            .find(|one| view.done(one["key"].as_str().unwrap()).is_none())
            .cloned();
        let fresh = fresh.unwrap_or_else(|| panic!("nothing new: {answer}"));
        let (key, does) = (fresh["key"].as_str().unwrap(), fresh["do"].as_str().unwrap());
        let with = fresh["with"].as_object().cloned().unwrap_or_default();
        let output = match does {
            "record.list" => rows(mode),
            "board.list" => json!({ "items": cards }),
            "board.get" => cards.iter().find(|one| one["id"] == with["id"]).cloned().unwrap(),
            "place.changed" => json!({ "changed": "" }),
            _ => world(does, &with),
        };
        did.push(format!("{key} {does}"));
        done.push(ended(key, does, output));
    }
    panic!("never ends");
}

/// The router says `done` of every card; what is live is as `live` says:
/// each key's instances, by what they run and keep.
fn world(live: Value) -> impl Fn(&str, &Map<String, Value>) -> Value {
    move |does, with| match does {
        "call" => json!({ "to": "done" }),
        "blueprint.live" => live[with["key"].as_str().unwrap()].clone(),
        _ => json!({}),
    }
}

fn none() -> Value {
    json!({ "instances": [], "count": 0 })
}

#[test]
fn a_move_said_by_a_rerouting_is_known_again_as_that_stages_and_no_other_stages() {
    let said = note("done", "c");
    assert_eq!(said, "routed to done: the rule of c changed");
    assert!(marked(&said, "c"));
    assert!(!marked(&said, "b"));
    assert!(!marked("passed and merged", "c"));
}

#[test]
fn with_new_nothing_is_read_of_the_board_and_nothing_is_asked() {
    let cards = [card("shop-1", "b", ["c", "behaviour", "", "4"])];
    let (said, did) = play("new", &cards, world(json!({})));
    assert_eq!(said, json!({ "cards": [] }));
    assert_eq!(did, ["row record.list"]);
}

#[test]
fn only_the_stages_own_cards_are_asked_again_and_each_is_sent_where_the_rule_now_says() {
    let cards = [
        // Routed by the stage, and in no train: asked, and moved.
        card("shop-1", "b", ["c", "behaviour", "merged", "4"]),
        // Moved there by somebody, sent back, still here, or nowhere a stage is: none of the stage's.
        card("shop-2", "b", ["c", "user", "", "4"]),
        card("shop-3", "draft", ["c", "behaviour", "", "4"]),
        card("shop-4", "c", ["doing", "behaviour", "", "3"]),
        card("shop-5", "done", ["c", "behaviour", "", "4"]),
        // Sent on by an earlier change of this rule: still the stage's.
        card("shop-6", "a", ["b", "behaviour", "routed to a: the rule of c changed", "5"]),
    ];
    let live = json!({ "merge-shop-1-": none(), "merge-shop-6-": none() });
    let (said, did) = play("waiting", &cards, world(live));
    let moved: Vec<&str> =
        said["cards"].as_array().unwrap().iter().map(|one| one["card"].as_str().unwrap()).collect();
    assert_eq!(moved, ["shop-1", "shop-6"], "{said}");
    for card in ["shop-1", "shop-6"] {
        assert!(did.contains(&format!("routed-{card} emit")), "{did:?}");
        assert!(did.contains(&format!("moved-{card} board.move")), "{did:?}");
    }
    assert!(!did.iter().any(|one| one.contains("shop-2") && one.contains("route-")), "{did:?}");
}

#[test]
fn a_card_in_a_train_is_left_with_waiting_taken_out_with_unlanded_and_one_whose_gates_run_only_told() {
    let train = |list: &str| {
        json!({ "merge-shop-1-": { "instances": [{ "key": "merge-shop-1-9", "behaviour": "std/merge-train@1", "kept": {} }] },
        "train-b": { "instances": [{ "key": "train-b", "behaviour": "std/merge-train-keeper@1", "kept": { list: [{ "card": "shop-1" }] } }] } })
    };
    let cards = [card("shop-1", "b", ["c", "behaviour", "", "4"])];
    let cases = [
        ("waiting", "waiting", "in a train", false, false),
        ("unlanded", "waiting", "moved", true, true),
        ("waiting", "riding", "in a train", false, false),
        ("unlanded", "riding", "held", true, false),
    ];
    for (mode, list, came, says, moves) in cases {
        let (said, did) = play(mode, &cards, world(train(list)));
        assert_eq!(said["cards"][0]["came"], came, "{mode}, {list}: {said}");
        assert_eq!(did.contains(&"routed-shop-1 emit".to_string()), says, "{mode}, {list}: {did:?}");
        assert_eq!(did.contains(&"moved-shop-1 board.move".to_string()), moves, "{mode}, {list}: {did:?}");
    }
    // Being merged by itself there, it is not moved under its merge.
    let merging = json!({ "merge-shop-1-": { "instances": [{ "key": "merge-shop-1-9", "behaviour": "std/merge-each@1", "kept": {} }] } });
    let (said, _) = play("unlanded", &cards, world(merging));
    assert_eq!(said["cards"][0]["came"], "merging", "{said}");
}

#[test]
fn a_card_told_the_rule_changed_while_it_rides_asks_that_rule_once_its_train_lands_and_goes_where_it_says() {
    let train = MergeTrain::default();
    let about: Map<String, Value> = json!({
        "project": "shop", "item": "shop-1", "title": "Add a cart", "here": "b", "pass": "a", "fail": "draft",
        "by": "a", "words": "fine", "person": false, "within": 14, "approved": 1, "against": 0, "looked": 1,
        "from": "", "to": "", "channel": "", "actor": "",
    })
    .as_object()
    .cloned()
    .unwrap();
    let routed = json!({ "event": { "topic": "card.routed", "data": { "card": "shop-1", "to": "done", "why": "rule changed", "rule": "c" } } });
    let landed =
        json!({ "event": { "topic": "train.landed", "data": { "card": "shop-1", "train": "train-b" } } });
    let mut done = vec![
        ended("row", "record.list", rows("unlanded")),
        ended("train", "blueprint.apply", json!({})),
        ended("joined", "wait", routed),
        ended("heard-2", "wait", landed),
        ended("then", "review.verdict", json!({ "word": "on", "says": "merged", "behind": false })),
        ended("follows", "place.follows", json!({ "reverts": [], "again": [] })),
    ];
    let view = |done: &Vec<Done>| View { about: about.clone(), done: done.clone(), ..View::default() };
    let answer = asked(&train, &view(&done));
    let last = answer["do"].as_array().unwrap().last().unwrap().clone();
    assert_eq!(
        (last["key"].clone(), last["do"].clone()),
        (json!("rows-landed"), json!("record.list")),
        "{answer}"
    );
    done.push(ended("rows-landed", "record.list", rows("unlanded")));
    done.push(ended("card-landed", "board.get", card("shop-1", "b", ["c", "behaviour", "", "4"])));
    done.push(ended("shown-landed", "place.changed", json!({ "changed": "" })));
    let answer = asked(&train, &view(&done));
    let last = answer["do"].as_array().unwrap().last().unwrap().clone();
    assert_eq!(last["with"]["behaviour"], "hotfix-first", "the rule of c, asked again: {answer}");
    assert_eq!(last["with"]["with"]["here"], "c", "{answer}");
    done.push(ended("route-landed", "call", json!({ "to": "done" })));
    let answer = asked(&train, &view(&done));
    assert_eq!(
        (answer["end"].clone(), answer["said"]["to"].clone()),
        (json!("on"), json!("done")),
        "{answer}"
    );
}

#[test]
fn a_card_whose_train_was_cancelled_waits_as_long_again_before_it_asks_for_the_train_to_go() {
    let train = MergeTrain::default();
    let about: Map<String, Value> = json!({
        "project": "shop", "item": "shop-1", "title": "Add a cart", "here": "b", "pass": "a", "fail": "draft",
        "by": "a", "words": "fine", "person": false, "within": 14, "approved": 1, "against": 0, "looked": 1,
        "from": "", "to": "", "channel": "", "actor": "",
    })
    .as_object()
    .cloned()
    .unwrap();
    let mut row = rows("new");
    row["items"][1]["data"]["wait"] = json!("5m");
    let back = json!({ "event": { "topic": "train.back", "data": { "card": "shop-1", "train": "train-b", "why": "cancelled" } } });
    let done = vec![
        ended("row", "record.list", row),
        ended("train", "blueprint.apply", json!({})),
        ended("joined", "wait", json!({ "timed_out": true })),
        ended("heard-2", "wait", back),
    ];
    let view = View { about, done, ..View::default() };
    let answer = asked(&train, &view);
    let last = answer["do"].as_array().unwrap().last().unwrap().clone();
    assert_eq!((last["key"].clone(), last["do"].clone()), (json!("heard-3"), json!("wait")), "{answer}");
    assert_eq!(last["with"]["timeout"], "5m", "{answer}");
    assert!(last["with"].get("say").is_none(), "{answer}");
}

#[test]
fn a_train_asked_again_while_its_taking_of_the_cards_is_in_hand_decides_nothing_more_until_it_has_ended() {
    use behaviours::merge_train::Keeper;
    let keeper = Keeper::default();
    let about: Map<String, Value> =
        json!({ "project": "shop", "here": "b", "train": "train-b" }).as_object().cloned().unwrap();
    let mut row = rows("new");
    row["items"][1]["data"]["size"] = json!(1);
    let riding = json!([{ "card": "shop-1", "title": "Add a cart" }]);
    let mut done = vec![
        ended("there", "board.get", json!({ "id": "shop-1", "status": "b" })),
        ended("waits", "keep", json!({})),
        ended("row", "record.list", row),
    ];
    // Taken up after a stop, what it set is in what it keeps, and the step
    // that set it is in hand again.
    let in_hand = Done {
        key: "riding".into(),
        does: "set".into(),
        status: DoneStatus::InHand,
        output: Value::Null,
        why: None,
        attempts: 0,
        duration_ms: None,
    };
    let heard = json!({ "topic": "train.joined", "data": { "train": "train-b", "card": "shop-1", "title": "Add a cart" } });
    let kept: Map<String, Value> = json!({ "riding": riding, "waiting": [] }).as_object().cloned().unwrap();
    let view = |done: Vec<Done>| View {
        about: about.clone(),
        heard: heard.clone(),
        kept: kept.clone(),
        done,
        ..View::default()
    };
    let answer = asked(&keeper, &view([done.clone(), vec![in_hand]].concat()));
    assert!(answer.get("end").is_none(), "it does not end with its cards taken and not gathered: {answer}");
    let keys: Vec<&str> =
        answer["do"].as_array().unwrap().iter().map(|one| one["key"].as_str().unwrap()).collect();
    assert!(keys.iter().all(|key| ["there", "waits", "row", "riding"].contains(key)), "{answer}");
    // Ended, the train is gathered.
    done.push(ended("riding", "set", json!({ "riding": riding, "waiting": [] })));
    let answer = asked(&keeper, &view(done));
    assert_eq!(answer["do"].as_array().unwrap().last().unwrap()["key"], "gather-1", "{answer}");
}
