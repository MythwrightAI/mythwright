//! A card's path: where it has been, read from its history, and where it
//! is expected to go from the board's rules and its own settings, each a
//! table of cases reaching every kind of step and every edge.

use std::collections::{BTreeMap, BTreeSet};

use deciding::path::{Ahead, Kind, On, Step, TRIED, Visit, ahead, answered, been, tried};
use deciding::spent::{Does, Said, Turn, rounds};
use serde_json::{Map, Value, json};

fn cells(value: Value) -> Map<String, Value> {
    value.as_object().cloned().unwrap()
}

/// The fleet that ships, with a column between review and done: Ready
/// worked by a worker on to Review, looked over by the reviewers on to
/// Staging, merged, sent back to Doing.
fn board() -> Ahead {
    Ahead {
        bot: "conductor".into(),
        columns: ["backlog", "ready", "doing", "review", "staging", "done"].map(String::from).to_vec(),
        rows: vec![
            (
                "shop-stages-1".into(),
                cells(json!({ "title": "ready", "does": "work", "role": "worker", "pass": "review" })),
            ),
            (
                "shop-stages-2".into(),
                cells(
                    json!({ "title": "review", "role": "reviewer", "pass": "staging", "merge": true, "fail": "doing" }),
                ),
            ),
        ],
        roles: BTreeMap::from([("worker".into(), 1), ("reviewer".into(), 3)]),
        status: "backlog".into(),
        ..Ahead::default()
    }
}

/// The steps as short lines: whom each follows, by what, where to, what
/// kind, and what is said; a step that goes back where it was marked `↺`.
fn lines(steps: &[Step]) -> Vec<String> {
    steps
        .iter()
        .map(|step| {
            let again = if step.again { " ↺" } else { "" };
            format!(
                "{}<-{} {}: {} {} ({}){again}",
                step.id, step.after, step.on, step.column, step.kind, step.says
            )
        })
        .collect()
}

fn step<'a>(steps: &'a [Step], column: &str, kind: Kind) -> &'a Step {
    steps.iter().find(|one| one.column == column && one.kind == kind.word()).unwrap_or_else(|| {
        panic!("no {} step in {column}: {:#?}", kind.word(), lines(steps));
    })
}

#[test]
fn a_card_in_the_first_column_waits_for_a_person_then_goes_the_whole_way_the_rules_say() {
    let steps = ahead(&board());
    assert_eq!(
        lines(&steps),
        [
            "e1<-now next: backlog person (waits for a person to move it on)",
            "e2<-e1 person: ready wait (waits its turn)",
            "e3<-e2 next: doing work (worked by a worker)",
            "e4<-e3 asks: doing asks (asks on the card; in the channel after 1h, naming its lead)",
            "e5<-e3 pass: review review (3 reviewers look it over, 2 to pass)",
            "e6<-e5 fail: doing work (sent back to Doing, worked again) ↺",
            "e7<-e5 pass: staging person (waits for a person to move it on)",
            "e8<-e7 person: done end (finished)",
        ]
    );
    let when: Vec<&str> = steps.iter().map(|one| one.when.as_str()).collect();
    assert_eq!(
        when,
        [
            "",
            "a person moves it to Ready",
            "when a worker is free",
            "while it waits on an answer",
            "once it is worked",
            "on fail · 2 rounds left",
            "on pass · 2 of 3 approve, merged",
            "a person moves it to Done",
        ]
    );
    assert!(steps[0].here && steps.iter().skip(1).all(|one| !one.here), "only the first is where it is");
    let main: Vec<&str> = steps.iter().filter(|one| one.main).map(|one| one.id.as_str()).collect();
    assert_eq!(main, ["e1", "e2", "e3", "e5", "e7", "e8"], "the line it is expected to take");
    assert_eq!(steps[4].rule, "shop-stages-2");
    assert_eq!(steps[4].also, ["seated together", "decided as soon as enough have", "who sits: first"]);
}

#[test]
fn a_card_in_review_is_looked_over_by_its_own_council_and_sent_back_while_it_has_rounds() {
    let in_review = |card: Value, sent: i64, given: i64| {
        let asked = Ahead { status: "review".into(), card: cells(card), sent, given, ..board() };
        ahead(&asked)
    };
    // (case, the card's own policy, sent back, given, what its review says, its fail edge and step)
    let cases = [
        (
            "the column's, every reviewer",
            json!({}),
            0,
            0,
            "3 reviewers look it over, 2 to pass",
            "on fail · 2 rounds left",
        ),
        (
            "its own seats",
            json!({ "seats": 2 }),
            0,
            0,
            "2 reviewers look it over, 2 to pass",
            "on fail · 2 rounds left",
        ),
        (
            "one seat",
            json!({ "seats": 1 }),
            0,
            0,
            "1 reviewer looks it over, 1 to pass",
            "on fail · 2 rounds left",
        ),
        (
            "its own needed",
            json!({ "seats": 3, "needed": 1 }),
            1,
            0,
            "3 reviewers look it over, 1 to pass",
            "on fail · 1 round left",
        ),
        (
            "sent back as often as it may be",
            json!({}),
            2,
            0,
            "3 reviewers look it over, 2 to pass",
            "on fail · no rounds left",
        ),
        ("given one more", json!({}), 2, 1, "3 reviewers look it over, 2 to pass", "on fail · 1 round left"),
    ];
    for (case, card, sent, given, says, fail) in cases {
        let steps = in_review(card, sent, given);
        let council = &steps[0];
        assert!(council.here && council.kind == Kind::Review.word(), "{case}: {:#?}", lines(&steps));
        assert_eq!(council.says, says, "{case}");
        let failed = steps.iter().find(|one| one.on == On::Fail.word()).unwrap();
        assert_eq!(failed.when, fail, "{case}");
        let (kind, again) = if fail.contains("no rounds") { (Kind::Left, false) } else { (Kind::Work, true) };
        assert_eq!(
            (failed.kind, failed.again, failed.column.as_str()),
            (kind.word(), again, "doing"),
            "{case}"
        );
    }
    // Seating and deciding said as the card says them.
    let steps = in_review(json!({ "seating": "each", "picks": "turn" }), 0, 0);
    assert_eq!(
        steps[0].also,
        ["each seat when its agent is ready", "decided once every seat has marked it", "who sits: turn"]
    );
}

#[test]
fn a_review_with_too_few_to_seat_it_waits_for_a_person_who_moves_it_on() {
    let cases = [
        (
            "more seats than the role has",
            json!({ "seats": 4 }),
            3,
            "waits for a person: 4 seats, and the role has 3 reviewers",
        ),
        (
            "more needed than seats",
            json!({ "seats": 2, "needed": 3 }),
            3,
            "waits for a person: 3 to pass, of 2 seats",
        ),
        ("nobody in the role", json!({}), 0, "waits for a person: nobody is in the reviewer role"),
    ];
    for (case, card, reviewers, says) in cases {
        let mut asked = Ahead { status: "review".into(), card: cells(card), ..board() };
        asked.roles.insert("reviewer".into(), reviewers);
        let steps = ahead(&asked);
        assert_eq!(
            lines(&steps),
            [
                format!("e1<-now next: review person ({says})"),
                "e2<-e1 person: staging person (waits for a person to move it on)".to_string(),
                "e3<-e2 person: done end (finished)".to_string(),
            ],
            "{case}"
        );
    }
}

#[test]
fn a_card_waiting_where_cards_are_worked_says_what_lets_it_be_taken() {
    let ready = |row: Value, assignee: &str, workers: i64| {
        let mut asked = board();
        asked.status = "ready".into();
        asked.assignee = assignee.into();
        asked.roles.insert("worker".into(), workers);
        let mut cells = asked.rows[0].1.clone();
        cells.extend(row.as_object().cloned().unwrap());
        asked.rows[0].1 = cells;
        let steps = ahead(&asked);
        (steps[0].says.clone(), steps[1].when.clone(), steps[1].says.clone())
    };
    let cases = [
        ("the bot's", json!({}), "", 1, ("waits its turn", "when a worker is free", "worked by a worker")),
        (
            "paused",
            json!({ "paused": true }),
            "",
            1,
            ("waits: its rule is paused", "once the rule is resumed", "worked by a worker"),
        ),
        (
            "moved on by a person",
            json!({ "driven": "person" }),
            "",
            1,
            ("waits for a person to move it on", "a person moves it to Doing", "worked by a worker"),
        ),
        (
            "moved on by an agent",
            json!({ "driven": "agent:shop-lead-1" }),
            "",
            1,
            ("waits for shop-lead-1 to move it on", "shop-lead-1 moves it to Doing", "worked by a worker"),
        ),
        (
            "given to nobody where a person says who",
            json!({ "gives": "person" }),
            "",
            1,
            ("waits to be given to an agent", "once a person gives it to an agent", "worked by a worker"),
        ),
        (
            "given to a person",
            json!({}),
            "user:7",
            1,
            ("waits: it is given to a person", "once they move it on", "worked by a worker"),
        ),
        (
            "given to an agent",
            json!({}),
            "agent:shop-worker-2",
            1,
            ("waits its turn", "when a worker is free", "worked by shop-worker-2"),
        ),
        (
            "nobody in the role",
            json!({}),
            "",
            0,
            (
                "waits: nobody is in the worker role",
                "once somebody is in the worker role",
                "worked by a worker",
            ),
        ),
    ];
    for (case, row, assignee, workers, expected) in cases {
        let (says, when, worked) = ready(row, assignee, workers);
        assert_eq!((says.as_str(), when.as_str(), worked.as_str()), expected, "{case}");
    }
}

#[test]
fn what_its_worker_asks_goes_where_the_card_and_its_column_say() {
    let asks = |card: Value| {
        let asked = Ahead { status: "doing".into(), taken: "ready".into(), card: cells(card), ..board() };
        let steps = ahead(&asked);
        assert_eq!(steps[0].kind, Kind::Work.word(), "in hand, it is being worked: {:#?}", lines(&steps));
        steps.iter().find(|one| one.kind == Kind::Asks.word()).unwrap().says.clone()
    };
    let cases = [
        ("as the default", json!({}), "asks on the card; in the channel after 1h, naming its lead"),
        (
            "in the channel at once",
            json!({ "asks_first": "channel" }),
            "asks in the channel at once, naming its lead",
        ),
        (
            "waiting for good",
            json!({ "asks_wait": "never" }),
            "asks on the card, and waits there for an answer, naming its lead",
        ),
        (
            "nowhere after",
            json!({ "asks_then": "nowhere", "asks_lead": "off" }),
            "asks on the card, and nowhere else",
        ),
        (
            "waiting longer",
            json!({ "asks_wait": "4h" }),
            "asks on the card; in the channel after 4h, naming its lead",
        ),
    ];
    for (case, card, says) in cases {
        assert_eq!(asks(card), says, "{case}");
    }
}

#[test]
fn a_column_no_rule_moves_cards_out_of_waits_for_a_person_and_the_last_ends_it() {
    // A card a person put straight into hand is no rule's.
    let asked = Ahead { status: "doing".into(), ..board() };
    let steps = ahead(&asked);
    assert_eq!(steps[0].says, "in hand, worked by whoever has it");
    assert_eq!((steps[1].on, steps[1].column.as_str()), (On::Person.word(), "review"));
    // Staging has no rule, and the last column is the end.
    let steps = ahead(&Ahead { status: "staging".into(), ..board() });
    assert_eq!(
        lines(&steps),
        [
            "e1<-now next: staging person (waits for a person to move it on)",
            "e2<-e1 person: done end (finished)"
        ]
    );
    assert!(
        ahead(&Ahead { status: "done".into(), ..board() }).is_empty(),
        "nothing is ahead of a finished card"
    );
}

#[test]
fn a_plan_a_blueprint_of_its_own_and_a_review_that_passes_nowhere_go_as_their_rows_say() {
    let mut asked = board();
    asked.rows.push(("shop-stages-3".into(), cells(json!({ "title": "plan", "column": "backlog", "does": "plan", "role": "architect", "pass": "ready" }))));
    asked.rows.push((
        "shop-stages-4".into(),
        cells(json!({ "title": "staging", "does": "std/deploy", "pass": "done" })),
    ));
    asked.roles.insert("architect".into(), 1);
    let steps = ahead(&asked);
    assert_eq!(
        lines(&steps)[..3],
        [
            "e1<-now next: backlog plan (planned by an architect)",
            "e2<-e1 asks: backlog asks (asks on the card; in the channel after 1h, naming its lead)",
            "e3<-e1 pass: ready wait (waits its turn)",
        ]
    );
    assert_eq!(steps[0].also, ["8 more times it may be sent back to be planned"]);
    let deploy = step(&steps, "staging", Kind::Stage);
    assert_eq!(deploy.says, "std/deploy is started for it");
    let done = steps.iter().find(|one| one.after == deploy.id).unwrap();
    assert_eq!((done.when.as_str(), done.kind), ("once std/deploy is done with it", Kind::End.word()));
    // A review that says no `pass` leaves a card that passed for a person.
    let mut asked = Ahead { status: "review".into(), ..board() };
    asked.rows[1].1.remove("pass");
    let steps = ahead(&asked);
    let left = steps.iter().find(|one| one.on == On::Pass.word()).unwrap();
    assert_eq!((left.kind, left.says.as_str()), (Kind::Person.word(), "left here for a person to move on"));
    assert_eq!(steps.iter().find(|one| one.after == left.id).unwrap().column, "staging");
}

#[test]
fn a_column_whose_stage_is_not_for_the_card_is_passed_through_on_to_where_the_stage_hands_it() {
    // Review skips bugs: a bug goes from Doing's work straight on to Staging, nobody looking.
    let mut asked = Ahead { status: "ready".into(), kinds: vec!["bug".into(), "Bug".into()], ..board() };
    asked.rows[1].1.insert("skip".into(), json!(["kind:bug"]));
    let steps = ahead(&asked);
    let through = step(&steps, "review", Kind::Through);
    assert_eq!(through.says, "passes through: the stage skips cards of kind bug");
    assert!(through.main && through.rule == "shop-stages-2");
    let next = steps.iter().find(|one| one.after == through.id).unwrap();
    assert_eq!((next.column.as_str(), next.on, next.kind), ("staging", On::Pass.word(), Kind::Person.word()));
    assert!(!steps.iter().any(|one| one.kind == Kind::Review.word()), "nobody looks: {:#?}", lines(&steps));
    // A card that says it goes through review, whatever its row says, is looked over there.
    let card = cells(json!({ "through": ["review"] }));
    let steps = ahead(&Ahead { card, ..asked });
    assert!(steps.iter().any(|one| one.kind == Kind::Review.word()), "{:#?}", lines(&steps));
    // What a card says it skips may be tried over it, as words between commas.
    let tried = tried(&cells(json!({})), &cells(json!({ "skips": "review, staging" }))).unwrap();
    assert_eq!(tried["skips"], json!(["review", "staging"]));
}

#[test]
fn every_kind_of_step_and_every_edge_is_reached() {
    let mut kinds = BTreeSet::new();
    let mut edges = BTreeSet::new();
    let mut walked = |asked: Ahead| {
        for one in ahead(&asked) {
            kinds.insert(one.kind);
            edges.insert(one.on);
        }
    };
    walked(board());
    walked(Ahead { status: "review".into(), sent: 2, ..board() });
    let mut planned = board();
    planned.rows.push((
        "p".into(),
        cells(json!({ "title": "backlog", "does": "plan", "role": "architect", "pass": "ready" })),
    ));
    planned
        .rows
        .push(("s".into(), cells(json!({ "title": "staging", "does": "std/deploy", "pass": "done" }))));
    walked(planned);
    walked(Ahead { card: cells(json!({ "skips": ["review"] })), ..board() });
    assert_eq!(kinds, Kind::ALL.iter().map(|one| one.word()).collect(), "a kind no case reaches");
    assert_eq!(edges, On::ALL.iter().map(|one| one.word()).collect(), "an edge no case reaches");
}

#[test]
fn what_is_tried_over_a_card_is_its_own_policy_and_where_it_asks_and_nothing_else() {
    let card = cells(json!({ "title": "Add a cart", "seats": 2 }));
    let over = cells(json!({ "seats": "3", "needed": "", "asks_first": "channel" }));
    let fields = tried(&card, &over).unwrap();
    assert_eq!(fields["seats"], 3);
    assert_eq!(fields["needed"], Value::Null, "an empty count is the column's");
    assert_eq!(fields["asks_first"], "channel");
    assert_eq!(fields["title"], "Add a cart");
    let refused = tried(&card, &cells(json!({ "title": "x" }))).unwrap_err();
    assert!(refused.contains("`title`") && TRIED.iter().all(|one| refused.contains(one)), "{refused}");
    let refused = tried(&card, &cells(json!({ "seats": "three" }))).unwrap_err();
    assert!(refused.contains("a count"), "{refused}");
    // Tried, the expected council changes and nothing else does.
    let as_tried = Ahead { status: "review".into(), card: fields, ..board() };
    assert_eq!(
        ahead(&as_tried)[0].says,
        "3 reviewers look it over, 2 to pass",
        "needed taken away is more than half"
    );
}

fn line(seq: u64, topic: &str, who: &str, data: Value) -> Said {
    Said { seq, topic: topic.into(), ts: seq as i64 * 1000, who: who.into(), said: String::new(), data }
}

fn columns() -> Vec<String> {
    ["backlog", "ready", "doing", "review", "staging", "done"].map(String::from).to_vec()
}

/// A card added, made ready, worked, sent back, worked again, and in
/// review again, asked something on its way.
fn history() -> Vec<Said> {
    let moved = |from: &str, to: &str, note: &str| json!({ "from": from, "to": to, "note": note });
    vec![
        line(1, "board.item.created", "Ada", json!({ "status": "backlog" })),
        line(2, "board.item.moved", "Ada", moved("backlog", "ready", "")),
        line(3, "board.item.moved", "conductor", moved("ready", "doing", "")),
        line(
            4,
            "card.asked",
            "shop-worker-1",
            json!({ "asker": "shop-worker-1", "question": "Which cart?" }),
        ),
        line(5, "card.answered", "Ada", json!({ "asker": "shop-worker-1" })),
        line(6, "card.worked", "shop-worker-1", json!({ "agent": "shop-worker-1" })),
        line(7, "board.item.moved", "conductor", moved("doing", "review", "")),
        line(8, "card.marked", "shop-reviewer-1", json!({ "by": "shop-reviewer-1", "mark": "send_back" })),
        line(9, "board.item.moved", "conductor", moved("review", "doing", "The total is wrong.")),
        line(10, "card.worked", "shop-worker-1", json!({ "agent": "shop-worker-1" })),
        line(11, "board.item.moved", "conductor", moved("doing", "review", "")),
    ]
}

fn shape(stays: &[Visit]) -> Vec<(String, &'static str, &'static str, Vec<String>, usize)> {
    stays.iter().map(|one| (one.column.clone(), one.came, one.went, one.who.clone(), one.round)).collect()
}

#[test]
fn where_a_card_has_been_is_each_stay_how_it_came_and_went_who_held_it_and_its_round() {
    let stays = been(&columns(), &history(), "review", "", &[]);
    let who = |names: &[&str]| names.iter().map(|one| one.to_string()).collect::<Vec<_>>();
    assert_eq!(
        shape(&stays),
        [
            ("backlog".to_string(), "added", "moved", who(&[]), 0),
            ("ready".to_string(), "on", "moved", who(&[]), 0),
            ("doing".to_string(), "on", "asked", who(&["shop-worker-1"]), 1),
            ("review".to_string(), "on", "back", who(&["shop-reviewer-1"]), 1),
            ("doing".to_string(), "back", "moved", who(&["shop-worker-1"]), 2),
            ("review".to_string(), "on", "", who(&[]), 0),
        ]
    );
    let sent = &stays[3];
    assert_eq!(
        (sent.words.as_str(), sent.decided, sent.since, sent.until),
        ("The total is wrong.", 9, 7000, Some(9000))
    );
    assert_eq!((stays[2].asked.as_slice(), stays[2].words.as_str()), (&[4][..], "Which cart?"));
    let now = stays.last().unwrap();
    assert!(now.now && now.until.is_none() && stays.iter().filter(|one| one.now).count() == 1);
    assert_eq!((now.by.as_str(), now.seq), ("conductor", 11));
    // Whom it is given to has it where it is in hand and nobody did anything there yet; anywhere else it does not.
    assert!(been(&columns(), &history(), "review", "agent:shop-worker-1", &[]).pop().unwrap().who.is_empty());
    let mut again = history();
    again.push(line(
        12,
        "board.item.moved",
        "conductor",
        json!({ "from": "review", "to": "doing", "note": "Again." }),
    ));
    assert_eq!(
        been(&columns(), &again, "doing", "agent:shop-worker-1", &[]).pop().unwrap().who,
        ["shop-worker-1"]
    );
}

#[test]
fn a_stay_ends_passed_left_or_waiting_on_an_answer_as_its_history_says() {
    let mut passed = history();
    passed.push(line(
        12,
        "card.approved",
        "conductor",
        json!({ "by": "shop-reviewer-1", "words": "It does." }),
    ));
    passed.push(line(13, "board.item.moved", "conductor", json!({ "from": "review", "to": "staging" })));
    let stays = been(&columns(), &passed, "staging", "", &[]);
    let review = &stays[5];
    assert_eq!(
        (review.went, review.words.as_str(), review.decided, review.round),
        ("passed", "It does.", 12, 2)
    );
    assert_eq!((stays[6].column.as_str(), stays[6].round), ("staging", 0));

    let mut left = history();
    left.push(line(12, "card.left", "conductor", json!({ "why": "sent back twice", "rounds": 2 })));
    assert_eq!(been(&columns(), &left, "review", "", &[]).last().unwrap().went, "left");

    let mut asks = history();
    asks.push(line(
        12,
        "card.asked",
        "shop-reviewer-1",
        json!({ "asker": "shop-reviewer-1", "question": "Tests?" }),
    ));
    let now = been(&columns(), &asks, "review", "", &[]).pop().unwrap();
    assert_eq!((now.went, now.words.as_str(), now.decided), ("asks", "Tests?", 12));
    asks.push(line(13, "card.answered", "Ada", json!({})));
    assert_eq!(been(&columns(), &asks, "review", "", &[]).pop().unwrap().went, "");

    let mut given = history();
    given.push(line(12, "board.item.moved", "Ada", json!({ "from": "review", "to": "doing", "given": 1 })));
    assert_eq!(been(&columns(), &given, "doing", "", &[]).pop().unwrap().came, "given");
}

#[test]
fn a_history_that_says_little_still_says_where_the_card_is() {
    let stays = been(&columns(), &[], "ready", "", &[]);
    assert_eq!(
        (stays.len(), stays[0].column.as_str(), stays[0].came, stays[0].now),
        (1, "ready", "unread", true)
    );
    let moved = [line(4, "board.item.moved", "Ada", json!({ "from": "ready", "to": "doing" }))];
    let stays = been(&columns(), &moved, "doing", "", &[]);
    assert_eq!(shape(&stays)[0], ("ready".to_string(), "unread", "moved", vec![], 0));
    assert_eq!(stays[1].column, "doing");
}

fn turn(nth: i64, agent: &str, does: Does, begun: u64) -> Turn {
    Turn {
        id: format!("turn-{nth}"),
        agent: agent.into(),
        does,
        status: "done".into(),
        chose: None,
        sent: 0,
        wrote: 0,
        cost_usd: 0.0,
        model: Some("quill".into()),
        cost_said: false,
        asked: 0,
        nth,
        begun: Some(begun),
        took_ms: None,
        kept_from: false,
        way: None,
        helpers: 0,
        helper_tokens: 0,
    }
}

#[test]
fn the_agents_that_took_a_rounds_turns_held_the_card_where_its_history_does_not_name_them() {
    let turns = vec![
        turn(1, "shop-worker-1", Does::Works, 3),
        turn(2, "shop-reviewer-1", Does::Looks, 7),
        turn(3, "shop-reviewer-2", Does::Looks, 7),
        turn(4, "shop-worker-1", Does::Works, 9),
        turn(5, "shop-reviewer-1", Does::Looks, 11),
    ];
    let rounds = rounds(&columns(), &history(), turns);
    let stays = been(&columns(), &history(), "review", "", &rounds);
    let who: Vec<Vec<String>> = stays.iter().map(|one| one.who.clone()).collect();
    let names = |names: &[&str]| names.iter().map(|one| one.to_string()).collect::<Vec<_>>();
    assert_eq!(
        who,
        [
            names(&[]),
            names(&[]),
            names(&["shop-worker-1"]),
            names(&["shop-reviewer-1", "shop-reviewer-2"]),
            names(&["shop-worker-1"]),
            names(&["shop-reviewer-1"]),
        ],
        "{stays:#?}"
    );
    assert_eq!(stays[5].round, 2, "a round under way is the stay's where somebody is at it");
    // A finished card is nobody's, whoever it is still given to.
    let mut done = history();
    done.push(line(12, "board.item.moved", "conductor", json!({ "from": "review", "to": "done" })));
    assert!(been(&columns(), &done, "done", "agent:shop-worker-1", &[]).pop().unwrap().who.is_empty());
}

#[test]
fn what_a_worker_said_of_its_work_after_the_card_was_handed_on_is_of_the_stay_where_it_was_worked() {
    let mut said = history();
    // As a round says it: the card moved on to review, then that it was worked.
    let worked = said.remove(9);
    said.insert(10, Said { seq: 12, ..worked });
    let stays = been(&columns(), &said, "review", "", &[]);
    assert_eq!(stays[4].who, ["shop-worker-1"]);
    assert!(stays[5].who.is_empty(), "{:?}", stays[5]);
}

#[test]
fn each_turn_is_said_on_the_stay_it_was_taken_in_and_an_answer_on_the_stay_it_was_asked_in() {
    let turns = vec![
        turn(1, "shop-worker-1", Does::Works, 3),
        turn(2, "shop-reviewer-1", Does::Looks, 7),
        turn(3, "shop-worker-1", Does::Works, 9),
    ];
    let rounds = rounds(&columns(), &history(), turns);
    let mut stays = been(&columns(), &history(), "review", "", &rounds);
    let ids = |stays: &[Visit]| -> Vec<Vec<String>> {
        stays
            .iter()
            .map(|stay| stay.turns.iter().map(|one| one["id"].as_str().unwrap().to_string()).collect())
            .collect()
    };
    let named = |lists: &[&[&str]]| -> Vec<Vec<String>> {
        lists.iter().map(|list| list.iter().map(|one| one.to_string()).collect()).collect()
    };
    assert_eq!(ids(&stays), named(&[&[], &[], &["turn-1"], &["turn-2"], &["turn-3"], &[]]), "{stays:#?}");
    assert_eq!(
        (&stays[2].turns[0]["agent"], &stays[2].turns[0]["does"]),
        (&json!("shop-worker-1"), &json!("works"))
    );
    // Answering what was said on it: of the stay it was asked in, one asked as it moved of where it came, one asked
    // before anything its history says of the first.
    let asking = |nth: i64, at: i64| Turn { asked: at, ..turn(nth, "ada-helper", Does::Answers, 0) };
    answered(&mut stays, &[asking(7, 500), asking(8, 7000), asking(9, 8500), asking(10, 20_000)]);
    assert_eq!(
        ids(&stays),
        named(&[&["turn-7"], &[], &["turn-1"], &["turn-2", "turn-8", "turn-9"], &["turn-3"], &["turn-10"]])
    );
    assert_eq!(stays[5].turns[0]["does"], "answers");
}

#[test]
fn a_review_left_for_a_person_does_not_start_another_review() {
    let cases = [json!({"why": "No verdict."}), json!({"rounds": 2, "words": "Sent back twice."})];
    let paths = cases.map(|data| {
        let mut asked =
            Ahead { status: "review".into(), sent: data["rounds"].as_i64().unwrap_or(0), ..board() };
        let mut said = history();
        said.push(line(12, "card.left", "conductor", data));
        let past = been(&asked.columns, &said, &asked.status, "", &[]);
        asked.left = past.last().unwrap().went == "left";
        ahead(&asked)
    });
    assert_eq!(paths.each_ref().map(|steps| steps[0].kind), [Kind::Person.word(); 2]);
    for steps in paths {
        assert!(steps[0].main && steps[0].here && steps[0].who.is_empty());
        assert_eq!(steps[0].rule, "shop-stages-2");
        assert_eq!((steps[1].on, steps[1].column.as_str()), (On::Person.word(), "staging"));
        assert!(steps.iter().all(|step| step.on != On::Fail.word()));
    }
}

#[test]
fn doing_without_a_worker_waits_for_the_role() {
    let mut asked = board();
    asked.status = "doing".into();
    asked.taken = "ready".into();
    asked.roles.insert("worker".into(), 0);
    let next = &ahead(&asked)[0];
    assert_eq!(next.who, "");
    assert_eq!(next.says, "waits: nobody is in the worker role");
}
