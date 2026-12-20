//! `std/review`, case by case: what it decides for each view.

use behaviour::{Behaviour, Behaviours, Done, DoneStatus, View, read};
use behaviours::review::{self, Review};
use serde_json::{Value, json};

fn about(pool: &str) -> serde_json::Map<String, Value> {
    let about = json!({
        "project": "shop", "item": "shop-1", "stage": "review", "role": "reviewer", "seats": 2,
        "agent": "", "after_restart": "again", "restarts": 3, "picks": "first", "needed": 0,
        "pool": pool, "arranged": "std/review/2/0",
    });
    about.as_object().cloned().unwrap()
}

fn view(heard: Value, done: Vec<Done>) -> View {
    let instance = json!({ "id": "inst-1", "key": "review-shop-1-7", "project": "shop" });
    View {
        about: about(""),
        heard,
        done,
        instance: instance.as_object().cloned().unwrap(),
        ..View::default()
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

fn active() -> Value {
    json!({ "topic": "instance.active", "data": { "outputs": {} } })
}

/// The keys and actions an answer decides, in order; or how it ends.
fn decided(answer: &Value) -> Vec<String> {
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

fn card(status: &str) -> Value {
    json!({ "id": "shop-1", "title": "Add a cart", "body": "A cart, ${not a hole}.", "status": status, "more": {} })
}

fn through_looked(came: &str) -> Vec<Done> {
    vec![
        ended("card", "board.get", card("review")),
        ended("shown", "place.changed", json!({ "dir": "/w/shop-1", "changed": "CHANGES.md | 1 +" })),
        ended("session", "set", json!({ "seated": true })),
        ended("asks", "text.put", json!({ "text": "Asks.\n" })),
        ended("asked", "text.put", json!({ "text": "Look at it.\n" })),
        ended(
            "looked",
            "agent.task",
            json!({ "came": came, "by": "a, b", "words": "a: fine", "approved": 2, "against": 0, "went_on": [] }),
        ),
    ]
}

#[test]
fn a_review_decides_as_the_blueprint_does_step_by_step() {
    let cases: Vec<(&str, View, Vec<&str>)> = vec![
        ("the card is read first", view(Value::Null, vec![]), vec!["card board.get"]),
        (
            "and then that is all of the main run",
            view(Value::Null, vec![ended("card", "board.get", card("review"))]),
            vec!["end on"],
        ),
        (
            "a card that cannot be read fails the run",
            view(Value::Null, vec![failed("card", "board.get", "there is no card `shop-1`")]),
            vec!["card board.get", "failed-for fail"],
        ),
        ("its session begins with the card as it is", view(active(), vec![]), vec!["card board.get"]),
        (
            "a card taken out of its stage meanwhile is not reviewed",
            view(active(), vec![ended("card", "board.get", card("doing"))]),
            vec!["card board.get", "left stop"],
        ),
        (
            "what was changed is shown, whatever that came to",
            view(
                active(),
                vec![ended("card", "board.get", card("review")), failed("shown", "place.changed", "no git")],
            ),
            vec!["card board.get", "shown place.changed", "session set"],
        ),
        (
            "those who look are asked once the words are put",
            view(active(), through_looked("passed")[..5].to_vec()),
            vec![
                "card board.get",
                "shown place.changed",
                "session set",
                "asks text.put",
                "asked text.put",
                "looked agent.task",
            ],
        ),
        (
            "what the looking came to is said",
            view(active(), through_looked("passed")),
            vec![
                "card board.get",
                "shown place.changed",
                "session set",
                "asks text.put",
                "asked text.put",
                "looked agent.task",
                "passed emit",
            ],
        ),
        (
            "and then it ends with that",
            view(
                active(),
                [through_looked("failed"), vec![ended("failed", "emit", json!({ "seq": 9 }))]].concat(),
            ),
            vec!["end failed"],
        ),
        (
            "a looking that came to nothing it says ends the run",
            view(active(), through_looked("left")),
            vec!["end on"],
        ),
        (
            "its card moved away, it ends itself",
            view(
                json!({ "topic": "board.item.moved", "data": { "id": "shop-1", "from": "review" } }),
                vec![],
            ),
            vec!["close stop"],
        ),
        (
            "reviews now arranged another way: not in session, its card is asked for again",
            view(
                json!({ "topic": "review.arranged", "data": { "in_flight": "finish", "arranged": "std/review/3/0" } }),
                vec![],
            ),
            vec!["again emit"],
        ),
        (
            "arranged as it was begun, nothing",
            view(
                json!({ "topic": "review.arranged", "data": { "in_flight": "restart", "arranged": "std/review/2/0" } }),
                vec![],
            ),
            vec!["end on"],
        ),
        (
            "another stage's arrangement, nothing",
            view(
                json!({ "topic": "review.arranged", "data": { "in_flight": "restart", "stage": "check", "arranged": "x" } }),
                vec![],
            ),
            vec!["end on"],
        ),
        (
            "a pool that has it, nothing",
            view(json!({ "topic": "pool.listening", "data": { "held": ["inst-1"], "waiting": [] } }), vec![]),
            vec!["end on"],
        ),
        (
            "a pool that has not got it: its card is asked for again, and it ends",
            view(
                json!({ "topic": "pool.listening", "data": { "held": [], "waiting": [] } }),
                vec![ended("again", "emit", json!({ "seq": 3 }))],
            ),
            vec!["again emit", "close stop"],
        ),
    ];
    let review = Review::default();
    for (case, view, meant) in cases {
        let answer = review::next(&view);
        assert_eq!(decided(&answer), meant, "{case}: {answer}");
        // Every answer is one the runner reads.
        read(review.meta(), &view, &answer).unwrap_or_else(|why| panic!("{case}: {why}"));
    }
}

#[test]
fn reviews_arranged_another_way_leave_one_in_session_to_finish_unless_told_to_begin_again() {
    let mut seated = view(
        json!({ "topic": "review.arranged", "data": { "in_flight": "finish", "arranged": "other" } }),
        vec![],
    );
    seated.kept.insert("seated".into(), json!(true));
    assert_eq!(decided(&review::next(&seated)), ["end on"]);
    seated.heard["data"]["in_flight"] = json!("restart");
    assert_eq!(decided(&review::next(&seated)), ["again emit"]);
}

#[test]
fn what_is_said_and_asked_is_what_the_blueprint_says_and_asks() {
    let looked = review::next(&view(active(), through_looked("passed")[..5].to_vec()));
    let asking = &looked["do"][5]["with"];
    assert_eq!(asking["asking"], "inst-1");
    assert_eq!(asking["thread"], "review:shop-1");
    assert_eq!(asking["cwd"], "/w/shop-1");
    assert_eq!(asking["prompt"], "Look at it.\n");
    assert_eq!(asking["about"], json!({ "card": "shop-1", "title": "Add a cart" }));
    let asks = &looked["do"][3]["with"]["parts"][0]["with"];
    assert_eq!(asks["body"], "A cart, ${not a hole}.", "what a card says is handed on as it says it");
    let said = review::next(&view(active(), through_looked("passed")));
    assert_eq!(
        said["do"][6]["with"],
        json!({
            "topic": "review.passed", "card": "shop-1", "review": "review-shop-1-7", "project": "shop",
            "by": "a, b", "words": "a: fine", "approved": 2, "against": 0, "seats": 2,
        })
    );
}

#[test]
fn where_reviews_take_turns_its_turn_is_asked_for_with_the_cards_priority_before_anybody_looks() {
    let mut first = view(active(), vec![]);
    first.about = about("reviews");
    assert_eq!(decided(&review::next(&first)), ["ranked board.get"]);
    first.done = vec![ended("ranked", "board.get", json!({ "ranked": { "priority": 4 } }))];
    let asked = review::next(&first);
    assert_eq!(decided(&asked), ["ranked board.get", "place wait"]);
    assert_eq!(asked["do"][1]["with"]["say"]["priority"], 4);
    first.done.push(ended("place", "wait", json!({ "event": { "data": { "waited": true } } })));
    assert_eq!(decided(&review::next(&first)), ["ranked board.get", "place wait", "taken emit"]);
}

#[test]
fn it_is_found_among_what_ships_by_its_name_and_version() {
    let shipped = behaviours::shipped();
    let found = shipped.find("std/review", Some("12")).unwrap();
    assert_eq!(found.meta().named(), "std/review@12");
    assert_eq!(found.meta().hears.len(), 6);
}

#[test]
fn a_review_its_stage_started_takes_its_place_only_from_its_own_tree_and_one_applied_on_its_own_as_it_did() {
    let ranked = ended("ranked", "board.get", json!({ "id": "shop-1", "status": "review", "ranked": {} }));
    let mut view = View { about: about("shop/review"), ..view(active(), vec![ranked]) };
    let place = |view: &View| {
        let review = Review::default();
        let answer = review.next(&view.to_value()).unwrap();
        read(review.meta(), view, &answer).unwrap_or_else(|why| panic!("{why}: {answer}"));
        let all = answer["do"].as_array().unwrap();
        all.iter().find(|one| one["key"] == "place").unwrap_or_else(|| panic!("{answer}"))["with"].clone()
    };
    let alone = place(&view);
    assert_eq!(alone["event"], "pool.granted");
    assert_eq!(alone["where"], "event.data.to == instance.id");
    assert_eq!(alone["say"]["pool"], "shop/review");
    assert_eq!(alone.get("scope"), None, "{alone}");
    // Its stage started it: the place is its stage's pool's to give, and nobody else's word is taken (card 1645).
    view.instance.insert("parent".into(), json!("stage-1"));
    let mut under = alone.clone();
    under["scope"] = json!("tree");
    assert_eq!(place(&view), under);
}
