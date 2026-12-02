//! What the defaults rank first, the table of cases they were chosen
//! against, and the settings changing the order.

use search::index::Found;
use search::ranked::{lately, ranked};
use search::{Hit, Tuning};
use serde_json::{Map, json};

const DAY: i64 = 86_400_000;
const NOW: i64 = 20_000 * DAY;

fn found(reference: &str, kind: &str, project: &str, score: f64, age_days: i64) -> Found {
    Found {
        hit: Hit {
            reference: reference.into(),
            kind: kind.into(),
            project: Some(project.into()),
            title: reference.into(),
            snippet: String::new(),
            place: None,
            link: json!({}),
        },
        score,
        updated: NOW - age_days * DAY,
        text: None,
    }
}

fn order(all: Vec<Found>, tuning: &Tuning, here: Option<&str>) -> Vec<String> {
    ranked(all, tuning, here, NOW).into_iter().map(|one| one.hit.reference).collect()
}

fn tuned(said: serde_json::Value) -> Tuning {
    let said: Map<String, serde_json::Value> = said.as_object().unwrap().clone();
    Tuning::read(&said).unwrap()
}

/// What a case says, what was found, the project looked at and the order given.
type Case = (&'static str, Vec<Found>, Option<&'static str>, Vec<&'static str>);

#[test]
fn the_defaults_rank_as_their_cases_say() {
    let usual = Tuning::default();
    // Each case: what was found (the index's own score, its age in days),
    // the project looked at, and the order the defaults give.
    let cases: Vec<Case> = vec![
        (
            "what is called by the words comes before what only says them, however old",
            vec![found("said", "file", "shop", 1.0, 0), found("called", "file", "shop", 6.0, 400)],
            None,
            vec!["called", "said"],
        ),
        (
            "what is written to be read comes before what was said in passing",
            vec![found("message", "message", "shop", 2.0, 3), found("topic", "topic", "shop", 2.0, 3)],
            None,
            vec!["topic", "message"],
        ),
        (
            "a card before a file that says as much",
            vec![found("file", "file", "shop", 2.0, 3), found("card", "card", "shop", 2.0, 3)],
            None,
            vec!["card", "file"],
        ),
        (
            "of two that say the same, the latest first",
            vec![found("old", "message", "shop", 2.0, 365), found("new", "message", "shop", 2.0, 1)],
            None,
            vec!["new", "old"],
        ),
        (
            "of the project looked at before another's",
            vec![found("theirs", "card", "depot", 2.0, 3), found("ours", "card", "shop", 2.0, 3)],
            Some("shop"),
            vec!["ours", "theirs"],
        ),
        (
            "and that counts for less than a far better match",
            vec![found("ours", "card", "shop", 1.0, 3), found("theirs", "card", "depot", 6.0, 3)],
            Some("shop"),
            vec!["theirs", "ours"],
        ),
        (
            "of two the same in every way, the order the index gave",
            vec![found("first", "card", "shop", 2.0, 3), found("second", "card", "shop", 2.0, 3)],
            None,
            vec!["first", "second"],
        ),
    ];
    for (case, all, here, expected) in cases {
        assert_eq!(order(all, &usual, here), expected, "{case}");
    }
}

#[test]
fn each_weight_changes_the_order() {
    let topic_and_message =
        || vec![found("message", "message", "shop", 2.0, 3), found("topic", "topic", "shop", 2.0, 3)];
    assert_eq!(order(topic_and_message(), &tuned(json!({ "kind.message": 2 })), None), ["message", "topic"]);
    let old_and_new = || vec![found("old", "card", "shop", 2.2, 365), found("new", "card", "shop", 2.0, 0)];
    assert_eq!(order(old_and_new(), &Tuning::default(), None), ["new", "old"]);
    assert_eq!(order(old_and_new(), &tuned(json!({ "recent.weight": 0 })), None), ["old", "new"]);
    let here = || vec![found("theirs", "card", "depot", 2.5, 3), found("ours", "card", "shop", 2.0, 3)];
    assert_eq!(order(here(), &Tuning::default(), Some("shop")), ["ours", "theirs"]);
    assert_eq!(order(here(), &tuned(json!({ "weight.here": 1 })), Some("shop")), ["theirs", "ours"]);
}

#[test]
fn what_changed_lately_counts_for_more_halved_for_every_half_life() {
    let usual = Tuning::default();
    assert_eq!(lately(&usual, NOW, NOW), 1.5);
    assert_eq!(lately(&usual, NOW - 30 * DAY, NOW), 1.25);
    assert!((lately(&usual, NOW - 3650 * DAY, NOW) - 1.0).abs() < 1e-9);
    assert_eq!(lately(&usual, 0, NOW), 1.0, "not known when it changed");
}
