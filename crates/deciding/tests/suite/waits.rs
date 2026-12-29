//! Why a card waits where it is, as its path's field says it: a case for
//! each word, one for each pair that can hold at once, and the sentence of
//! the first step beside each.

use std::collections::{BTreeMap, BTreeSet};

use deciding::path::{Ahead, Halted, Holder, Kind, To, ToPress, Waits, Why, ahead, waiting};
use serde_json::{Map, Value, json};

fn cells(value: Value) -> Map<String, Value> {
    value.as_object().cloned().unwrap()
}

/// A board with a column of each kind, everybody there, and a card in `status`.
fn board(status: &str) -> Ahead {
    let row = |id: &str, said: Value| (id.to_string(), cells(said));
    let mut asked = Ahead {
        columns: ["backlog", "plan", "ready", "doing", "review", "done"].map(String::from).to_vec(),
        rows: vec![
            row("s-plan", json!({ "title": "plan", "does": "plan", "role": "architect", "pass": "ready" })),
            row("s-ready", json!({ "title": "ready", "does": "work", "role": "worker", "pass": "review" })),
            row(
                "s-review",
                json!({ "title": "review", "role": "reviewer", "pass": "done", "fail": "doing" }),
            ),
        ],
        roles: BTreeMap::from([("architect".into(), 1), ("worker".into(), 1), ("reviewer".into(), 2)]),
        status: status.into(),
        ..Ahead::default()
    };
    if status == "doing" {
        asked.taken = "ready".into();
        asked.assignee = "agent:shop-worker-1".into();
    }
    asked
}

fn row<'a>(asked: &'a mut Ahead, id: &str) -> &'a mut Map<String, Value> {
    &mut asked.rows.iter_mut().find(|(row, _)| row == id).unwrap().1
}

fn stop(asked: &mut Ahead) {
    let (by, by_name) = ("user:1".into(), "Ada".into());
    asked.facts.halted = Some(Halted { by, by_name, since: 1_796_000_000_000, until: None });
}

fn ask(asked: &mut Ahead) {
    asked.card.insert("question".into(), json!("Which door?"));
    asked.card.insert("asker".into(), json!("shop-worker-1"));
}

fn give_to_grace(asked: &mut Ahead) {
    asked.assignee = "user:7".into();
    asked.facts.assignee_name = "Grace".into();
}

fn nobody(asked: &mut Ahead, role: &str) {
    asked.roles.insert(role.into(), 0);
}

fn press(asked: &mut Ahead) {
    asked.facts.press = vec![ToPress { action: "signed".into(), title: "Signed".into() }];
}

fn no_places(asked: &mut Ahead) {
    asked.facts.places.paused = "the shop is shut".into();
    asked.facts.places.queued = true;
}

fn full(asked: &mut Ahead) {
    asked.facts.places.limit = 1;
    asked.facts.places.queued = true;
    asked.facts.places.held = vec![Holder { card: "shop-1".into(), agent: "shop-worker-1".into() }];
}

/// One thing that holds a card: what it is called here, which of the
/// board's own cells it is said in (two said in one cell never hold at
/// once), what it does to the board, and the field it comes to.
struct Hold {
    called: &'static str,
    said_in: &'static str,
    done: fn(&mut Ahead),
    field: Value,
}

fn hold(called: &'static str, said_in: &'static str, done: fn(&mut Ahead), field: Value) -> Hold {
    Hold { called, said_in, done, field }
}

fn stopped() -> Hold {
    hold(
        "the project's work is stopped",
        "",
        stop,
        json!({ "for": "stopped", "by": "user:1", "by_name": "Ada", "since": 1_796_000_000_000_i64, "until": null }),
    )
}

fn asks() -> Hold {
    let field = json!({ "for": "person", "to": "answer", "asked_by": "shop-worker-1" });
    hold("a question is open", "", ask, field)
}

fn to_press() -> Hold {
    let each = json!([{ "action": "signed", "title": "Signed" }]);
    hold("something is to be pressed", "", press, json!({ "for": "person", "to": "press", "press": each }))
}

fn withheld() -> Hold {
    hold("no places are given", "", no_places, json!({ "for": "no_places", "why": "the shop is shut" }))
}

fn queued(role: &str) -> Hold {
    let behind = json!([{ "card": "shop-1", "agent": "shop-worker-1" }]);
    hold(
        "every place is taken",
        "",
        full,
        json!({ "for": "turn", "role": role, "limit": 1, "behind": behind }),
    )
}

/// What can hold a card in each column, in the order it is given.
fn order() -> Vec<(&'static str, Vec<Hold>)> {
    let own = json!({ "for": "person", "to": "own", "who": "user:7", "who_name": "Grace" });
    let moves = json!({ "for": "person", "to": "move", "left": false });
    let left = json!({ "for": "person", "to": "move", "left": true });
    let role = |role: &str, person: bool| json!({ "for": "role", "role": role, "person": person });
    let after = |asked: &mut Ahead| asked.facts.after = vec!["shop-2".into(), "till-3".into()];
    let after_said = json!([{ "card": "shop-2", "until": "done" }, { "card": "till-3", "until": "done" }]);
    vec![
        ("backlog", vec![stopped(), asks(), hold("no rule moves it on", "", |_| {}, moves.clone())]),
        (
            "plan",
            vec![
                stopped(),
                asks(),
                hold("its round left it", "", |asked| asked.left = true, left.clone()),
                hold("nobody plans", "", |asked| nobody(asked, "architect"), role("architect", false)),
                withheld(),
                to_press(),
                queued("architect"),
            ],
        ),
        (
            "ready",
            vec![
                stopped(),
                asks(),
                hold(
                    "its rule is wrong",
                    "gives",
                    |asked| drop(row(asked, "s-ready").insert("gives".into(), json!("luck"))),
                    json!({
                        "for": "rule", "rule": "s-ready",
                        "why": deciding::rules::gives_word("luck").unwrap_err(),
                    }),
                ),
                hold(
                    "its rule is paused",
                    "",
                    |asked| drop(row(asked, "s-ready").insert("paused".into(), json!(true))),
                    json!({ "for": "paused", "rule": "s-ready" }),
                ),
                hold(
                    "a person moves its cards",
                    "driven",
                    |asked| drop(row(asked, "s-ready").insert("driven".into(), json!("person"))),
                    moves,
                ),
                hold(
                    "an agent moves its cards",
                    "driven",
                    |asked| drop(row(asked, "s-ready").insert("driven".into(), json!("agent:shop-lead-1"))),
                    json!({ "for": "agent", "agent": "shop-lead-1" }),
                ),
                hold("it is given to a person", "", give_to_grace, own.clone()),
                hold(
                    "a person says who works it",
                    "gives",
                    |asked| drop(row(asked, "s-ready").insert("gives".into(), json!("person"))),
                    json!({ "for": "to_be_given" }),
                ),
                hold("nobody works", "", |asked| nobody(asked, "worker"), role("worker", false)),
                withheld(),
                to_press(),
                hold(
                    "it waits on others",
                    "cards",
                    after,
                    json!({ "for": "cards", "cards": after_said, "unread": 0 }),
                ),
                hold(
                    "the last is not merged",
                    "cards",
                    |asked| asked.facts.unmerged = vec!["shop-1".into()],
                    json!({ "for": "cards", "cards": [{ "card": "shop-1", "until": "merged" }], "unread": 0 }),
                ),
                queued("worker"),
            ],
        ),
        (
            "doing",
            vec![
                stopped(),
                hold(
                    "its agent is stopped",
                    "assignee",
                    |asked| asked.stopped = true,
                    json!({ "for": "agent_stopped", "agent": "shop-worker-1" }),
                ),
                asks(),
                hold("it is given to a person", "assignee", give_to_grace, own),
                hold(
                    "nobody has it, and nobody works",
                    "assignee",
                    |asked| {
                        asked.assignee.clear();
                        asked.roles.insert("worker".into(), 0);
                    },
                    role("worker", false),
                ),
                hold(
                    "nobody has it",
                    "assignee",
                    |asked| asked.assignee.clear(),
                    json!({ "for": "worker", "role": "worker" }),
                ),
                hold(
                    "its round left it",
                    "",
                    |asked| drop(asked.card.insert("again".into(), json!(["left", "No verdict."]))),
                    left.clone(),
                ),
                withheld(),
                hold(
                    "it was sent back behind others",
                    "",
                    |asked| {
                        let said = kernel::cards::waiting_for(&["shop-2".into()]);
                        asked.card.insert("waiting".into(), json!(said));
                        asked.facts.after = vec!["shop-2".into()];
                    },
                    json!({ "for": "cards", "cards": [{ "card": "shop-2", "until": "done" }], "unread": 0 }),
                ),
                queued("worker"),
            ],
        ),
        (
            "review",
            vec![
                stopped(),
                asks(),
                hold("its round left it", "", |asked| asked.left = true, left),
                hold("nobody reviews", "role", |asked| nobody(asked, "reviewer"), role("reviewer", true)),
                hold(
                    "too few to seat it",
                    "role",
                    |asked| drop(asked.card.insert("seats".into(), json!(3))),
                    json!({ "for": "seats", "role": "reviewer", "seats": 3, "needed": 2, "has": 2 }),
                ),
                withheld(),
                to_press(),
                queued("reviewer"),
            ],
        ),
    ]
}

/// The field, once what the first step says is held to it.
fn field(asked: &Ahead, case: &str) -> Value {
    let waits = waiting(asked);
    let first = ahead(asked).into_iter().next().expect("a step where the card is");
    if let Some(waits) = &waits {
        assert_eq!(first.says, waits.says(), "{case}: the sentence is the field's");
    }
    waits.map_or(Value::Null, |waits| waits.value())
}

#[test]
fn each_reason_is_told_by_its_word_with_who_and_which() {
    let mut words = BTreeSet::new();
    let mut to = BTreeSet::new();
    for (column, holds) in order() {
        for one in holds {
            let mut asked = board(column);
            (one.done)(&mut asked);
            let said = field(&asked, one.called);
            assert_eq!(said, one.field, "{column}: {}", one.called);
            words.insert(said["for"].as_str().unwrap().to_string());
            to.extend(said["to"].as_str().map(str::to_string));
        }
    }
    let every: BTreeSet<String> = Why::ALL.iter().map(|why| why.word().to_string()).collect();
    assert_eq!(words, every, "each word is reached");
    let every: BTreeSet<String> = To::ALL.iter().map(|to| to.word().to_string()).collect();
    assert_eq!(to, every, "and each thing a person is to do");
}

#[test]
fn where_two_hold_at_once_the_earlier_in_the_order_is_given() {
    let mut pairs = 0;
    for (column, holds) in order() {
        for (nth, first) in holds.iter().enumerate() {
            for second in &holds[nth + 1..] {
                if !first.said_in.is_empty() && first.said_in == second.said_in {
                    continue;
                }
                let case = format!("{column}: {}, and {}", first.called, second.called);
                // Whichever came about first: the order is the reasons', not that of what happened.
                for done in [[first.done, second.done], [second.done, first.done]] {
                    let mut asked = board(column);
                    done.iter().for_each(|done| done(&mut asked));
                    let said = field(&asked, &case);
                    assert_eq!(said["for"], first.field["for"], "{case}");
                    assert_eq!(said["to"], first.field["to"], "{case}");
                }
                pairs += 1;
            }
        }
    }
    assert!(pairs > 100, "every pair is asked: {pairs}");
}

#[test]
fn both_kinds_of_cards_it_is_behind_are_named_once_and_those_that_may_not_be_read_are_counted() {
    let mut asked = board("ready");
    asked.facts.after = vec!["shop-2".into()];
    asked.facts.unmerged = vec!["shop-1".into(), "shop-2".into()];
    asked.facts.unread = 2;
    assert_eq!(
        field(&asked, "both"),
        json!({
            "for": "cards", "unread": 2,
            "cards": [{ "card": "shop-2", "until": "done" }, { "card": "shop-1", "until": "merged" }],
        })
    );
    asked = board("ready");
    asked.facts.unread = 1;
    assert_eq!(field(&asked, "one unread"), json!({ "for": "cards", "cards": [], "unread": 1 }));
}

#[test]
fn a_turn_with_no_limit_known_says_none() {
    let said = field(&board("ready"), "nothing known of its places");
    assert_eq!(said, json!({ "for": "turn", "role": "worker", "limit": null, "behind": [] }));
}

#[test]
fn a_card_that_is_worked_looked_over_passed_through_or_finished_waits_for_nothing() {
    let none = |asked: &Ahead, case: &str| assert_eq!(waiting(asked), None, "{case}");
    none(&board("doing"), "worked");
    none(&board("review"), "looked over");
    none(&board("plan"), "planned");

    let mut done = board("done");
    stop(&mut done);
    ask(&mut done);
    none(&done, "finished, whatever else holds");

    let mut through = board("review");
    through.card.insert("skips".into(), json!(["review"]));
    none(&through, "passed through");
    stop(&mut through);
    let steps = ahead(&through);
    assert_eq!(waiting(&through).unwrap().why(), Why::Stopped, "stopped, nothing passes it through");
    assert_eq!(steps[0].kind, Kind::Through.word());
    assert!(steps[0].also[0].starts_with("passes through"), "{:?}", steps[0].also);

    // A stop that lets what is at work finish: the turn goes on, and what it asked before is being answered.
    let mut finishing = board("doing");
    stop(&mut finishing);
    ask(&mut finishing);
    finishing.facts.at_work = true;
    none(&finishing, "its turn is under way");
    finishing.facts.at_work = false;
    assert_eq!(waiting(&finishing).unwrap().why(), Why::Stopped);

    let mut unruled = board("doing");
    unruled.rows.clear();
    none(&unruled, "in hand where no rule works cards");
}

#[test]
fn a_card_on_its_way_to_a_column_says_there_only_what_the_rule_says() {
    let mut asked = board("backlog");
    full(&mut asked);
    press(&mut asked);
    asked.facts.after = vec!["shop-2".into()];
    let steps = ahead(&asked);
    let ready = steps.iter().find(|step| step.column == "ready").unwrap();
    assert_eq!((ready.says.as_str(), ready.here), ("waits its turn", false));
}

#[test]
fn a_stopped_project_is_never_said_to_lack_a_worker() {
    for column in ["ready", "doing"] {
        let mut asked = board(column);
        asked.assignee.clear();
        asked.roles.insert("worker".into(), 0);
        stop(&mut asked);
        let steps = ahead(&asked);
        assert_eq!(field(&asked, column)["for"], "stopped");
        assert!(!steps[0].says.contains("role"), "{}", steps[0].says);
        assert_eq!(steps[0].who, "", "{column}: nobody has it");
        if column == "ready" {
            assert_eq!(steps[1].when, "once the project's work is started again");
        }
    }
}

#[test]
fn what_holds_a_review_is_said_first_and_who_would_look_it_over_under_it() {
    let mut asked = board("review");
    stop(&mut asked);
    let first = &ahead(&asked)[0];
    assert_eq!(first.kind, Kind::Review.word());
    assert_eq!(first.also[0], "2 reviewers look it over, 2 to pass");
    assert_eq!(first.also.len(), 4, "{:?}", first.also);
}

#[test]
fn each_reason_has_its_sentence() {
    let halted = |until| {
        let (by, by_name) = ("user:1".into(), "Ada".into());
        Waits::Stopped(Halted { by, by_name, since: 1_796_000_000_000, until })
    };
    let turn = |limit, cards: &[&str]| Waits::Turn {
        role: "worker".into(),
        limit,
        behind: cards.iter().map(|card| Holder { card: card.to_string(), agent: String::new() }).collect(),
    };
    let cards = |done: &[&str], merged: &[&str], unread| Waits::Cards {
        done: done.iter().map(|id| id.to_string()).collect(),
        merged: merged.iter().map(|id| id.to_string()).collect(),
        unread,
    };
    let to_press = |titles: &[&str]| Waits::Press {
        press: titles
            .iter()
            .map(|one| ToPress { action: one.to_lowercase(), title: one.to_string() })
            .collect(),
    };
    let cases = [
        (halted(None), "waits: the project's work is stopped, by Ada since 2026-11-30 00:53 UTC"),
        (
            halted(Some(1_796_003_600_000)),
            "waits: the project's work is stopped, by Ada since 2026-11-30 00:53 UTC, until 2026-11-30 01:53 UTC",
        ),
        (
            Waits::Answer { asked_by: "shop-worker-1".into() },
            "waits for an answer to what shop-worker-1 asked",
        ),
        (Waits::Answer { asked_by: String::new() }, "waits for an answer to what was asked on it"),
        (to_press(&["Signed"]), "waits for Signed to be pressed"),
        (to_press(&["Signed", "Cleared", "Paid"]), "waits for Signed, Cleared and Paid to be pressed"),
        (Waits::NoPlaces { why: "lunch".into() }, "waits: no work is being started here for now: lunch"),
        (cards(&["a-1"], &[], 0), "waits for a-1 to be done"),
        (cards(&["a-1", "b-2"], &[], 1), "waits for a-1, b-2 and a card you may not read to be done"),
        (cards(&[], &[], 3), "waits for 3 cards you may not read to be done"),
        (
            cards(&["a-1"], &["a-3"], 0),
            "waits for a-1 to be done, and for a-3, worked from here before it, to be merged",
        ),
        (turn(0, &[]), "waits its turn"),
        (turn(1, &["a-1"]), "waits its turn: one card is worked at a time here, now a-1"),
        (turn(2, &["a-1", "a-2"]), "waits its turn: 2 cards are worked at a time here, now a-1 and a-2"),
    ];
    for (waits, says) in cases {
        assert_eq!(waits.says(), says);
    }
}
