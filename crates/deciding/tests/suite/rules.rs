//! A board's rules: whether the bot takes a card from a rule's column,
//! whom it gives a card it takes to, and what each rule is said as, each a
//! table of cases reaching every word it can answer.

use std::collections::{BTreeMap, BTreeSet};

use deciding::rules::{
    BoardRules, CHOSEN_WORDS, CardAt, Choosing, Chosen, Driver, RoleHas, Ruled, TAKES_WORDS, Takes, Taking,
    assigned_words, chosen, gives_to, said, takes,
};
use serde_json::{Value, json};

fn taking(driven: &str, paused: bool, gives: &str, assignee: &str) -> Taking {
    Taking { driven: driven.into(), paused, gives: gives.into(), assignee: assignee.into() }
}

#[test]
fn the_bot_takes_a_card_unless_the_rule_is_paused_moved_by_hand_or_the_card_is_a_persons() {
    let cases: Vec<(&str, Taking, Takes)> = vec![
        ("a row that says nothing: the bot takes it", taking("", false, "", ""), Takes::Take),
        ("said to be the bot's", taking("bot", false, "role", ""), Takes::Take),
        ("one given to an agent already", taking("", false, "", "agent:shop-worker-2"), Takes::Take),
        ("paused", taking("", true, "", ""), Takes::Paused),
        ("paused, whoever drives it", taking("person", true, "", ""), Takes::Paused),
        ("moved on by a person", taking("person", false, "", ""), Takes::ByHand(Driver::Person)),
        (
            "moved on by an agent, named as a record names one",
            taking("agent:shop-lead-1", false, "", ""),
            Takes::ByHand(Driver::Agent("shop-lead-1".into())),
        ),
        (
            "or by its name alone",
            taking("shop-lead-1", false, "", ""),
            Takes::ByHand(Driver::Agent("shop-lead-1".into())),
        ),
        ("given to a person", taking("", false, "", "user:7"), Takes::Held("user:7".into())),
        ("given to nobody where a person says who", taking("", false, "person", ""), Takes::Unpicked),
        ("given to an agent where a person says who", taking("", false, "person", "agent:a"), Takes::Take),
    ];
    let mut reached = BTreeSet::new();
    for (case, asked, expected) in cases {
        let came = takes(&asked).unwrap();
        assert_eq!(came, expected, "{case}");
        reached.insert(came.word());
    }
    assert_eq!(reached, TAKES_WORDS.iter().copied().collect(), "a word no case reaches");
    let refused = takes(&taking("", false, "whoever", "")).unwrap_err();
    assert!(refused.contains("`gives`") && refused.contains("`whoever`"), "{refused}");
}

#[test]
fn why_a_card_is_not_taken_is_said_with_what_lets_it_go() {
    let cases = [
        (Takes::Paused, "the rule for Ready is paused, and no card is taken from here until it is resumed"),
        (
            Takes::ByHand(Driver::Person),
            "the rule for Ready is a person's, and a card is taken from here when somebody moves it on",
        ),
        (
            Takes::ByHand(Driver::Agent("lead".into())),
            "the rule for Ready is lead's, and a card is taken from here when lead moves it on",
        ),
        (Takes::Held("user:7".into()), "it is given to a person, whose it is to move on"),
        (
            Takes::Unpicked,
            "the rule for Ready leaves who works a card to a person, and it is taken once it is given to an agent",
        ),
        (Takes::Take, ""),
    ];
    for (came, why) in cases {
        assert_eq!(came.why("ready"), why);
    }
    assert_eq!(
        assigned_words("shop-worker-1", "ready"),
        "assigned it to shop-worker-1 · by the rule for Ready"
    );
}

fn choosing(gives: &str) -> Choosing {
    Choosing {
        gives: gives.into(),
        gives_to: vec!["ui=shop-worker-2".into(), "kind:bug=role:fixer".into()],
        role: "worker".into(),
        picks: "first".into(),
        ..Choosing::default()
    }
}

fn role(role: &str, picks: &str) -> Chosen {
    Chosen::Role { role: role.into(), picks: picks.into() }
}

#[test]
fn a_card_goes_to_its_own_agent_else_its_conversations_else_as_the_rule_says() {
    let cases: Vec<(&str, Choosing, Chosen)> = vec![
        ("the usual: the first free of the role", choosing(""), role("worker", "first")),
        (
            "as the row orders them",
            Choosing { picks: "rank".into(), ..choosing("role") },
            role("worker", "rank"),
        ),
        ("the one given least so far", choosing("least"), role("worker", "least")),
        (
            "given to an agent already: that one",
            Choosing { assignee: "agent:shop-worker-3".into(), ..choosing("labels") },
            Chosen::Had("shop-worker-3".into()),
        ),
        (
            "its conversation held with an agent: that one",
            Choosing { holder: "shop-worker-2".into(), ..choosing("") },
            Chosen::Held("shop-worker-2".into()),
        ),
        (
            "by a label a line names an agent for",
            Choosing { labels: vec!["ops".into(), "ui".into()], ..choosing("labels") },
            Chosen::Named("shop-worker-2".into()),
        ),
        (
            "by its kind, a line naming a role",
            Choosing { kinds: vec!["bug".into(), "Bug".into()], ..choosing("labels") },
            role("fixer", "first"),
        ),
        (
            "by its kind as the board calls it, whatever word it ships as",
            Choosing {
                kinds: vec!["task".into(), "Design".into()],
                gives_to: vec!["kind:design=role:architect".into()],
                ..choosing("labels")
            },
            role("architect", "first"),
        ),
        (
            "where it says nothing of how, by its lines all the same",
            Choosing { labels: vec!["ui".into()], ..choosing("") },
            Chosen::Named("shop-worker-2".into()),
        ),
        ("by labels, where no line fits: the usual", choosing("labels"), role("worker", "first")),
        (
            "its members of no other role",
            Choosing {
                members: vec![
                    "agent:helper role=reviewer".into(),
                    "agent:builder".into(),
                    "user:7 notify=all".into(),
                    "agent:second role=worker".into(),
                ],
                ..choosing("members")
            },
            Chosen::Among(vec!["builder".into(), "second".into()]),
        ),
        ("members, where it has none: the usual", choosing("members"), role("worker", "first")),
        (
            "left to a person, and moved by hand with nobody given: the usual",
            choosing("person"),
            role("worker", "first"),
        ),
    ];
    let mut reached = BTreeSet::new();
    for (case, asked, expected) in cases {
        let came = chosen(&asked).unwrap();
        assert_eq!(came, expected, "{case}");
        reached.insert(came.word());
    }
    assert_eq!(reached, CHOSEN_WORDS.iter().copied().collect(), "a word no case reaches");
}

#[test]
fn a_line_of_gives_to_says_what_a_card_fits_and_whom_and_one_that_does_not_is_refused_with_how() {
    assert_eq!(gives_to(&["".into(), " label:docs = agent:writer ".into()]).unwrap().len(), 1);
    for wrong in ["ui", "=writer", "kind:=fixer", "ui=role:"] {
        let refused = gives_to(&[wrong.into()]).unwrap_err();
        assert!(refused.contains("ui=shop-worker-2"), "{wrong}: {refused}");
    }
}

fn row(id: &str, cells: Value) -> Ruled {
    Ruled::of(id, cells.as_object().unwrap())
}

/// The board that ships: a worker's rule for ready and a reviewer's for
/// review, with these cards and two workers, one of them free.
fn shop(work: Value, cards: Vec<CardAt>) -> BoardRules {
    let mut base =
        json!({ "title": "work", "column": "ready", "does": "work", "role": "worker", "pass": "review" });
    base.as_object_mut().unwrap().extend(work.as_object().unwrap().clone());
    BoardRules {
        bot: "conductor".into(),
        columns: ["backlog", "ready", "doing", "review", "done"].map(String::from).to_vec(),
        rules: vec![
            row("shop-stages-1", base),
            row(
                "shop-stages-2",
                json!({ "title": "review", "role": "reviewer", "pass": "done", "fail": "doing", "merge": true }),
            ),
        ],
        roles: BTreeMap::from([
            ("worker".to_string(), RoleHas { count: 2, free: 1 }),
            ("reviewer".to_string(), RoleHas { count: 1, free: 1 }),
        ]),
        cards,
    }
}

fn card(status: &str, taken: &str, assignee: &str) -> CardAt {
    CardAt { status: status.into(), taken: taken.into(), assignee: assignee.into() }
}

fn of<'a>(columns: &'a [deciding::rules::ColumnSaid], column: &str) -> &'a deciding::rules::ColumnSaid {
    columns.iter().find(|one| one.column == column).unwrap()
}

#[test]
fn each_rule_is_said_in_a_sentence_with_the_bots_name_and_the_column_it_brings_cards_to_says_so() {
    let cards = vec![
        card("doing", "ready", "agent:shop-worker-1"),
        card("ready", "", "user:7"),
        card("ready", "", ""),
    ];
    let columns = said(&shop(json!({}), cards));
    assert_eq!(columns.len(), 5, "every column, with a rule or not");
    let ready = of(&columns, "ready");
    assert_eq!(
        ready.rules[0].says,
        "When a worker is free, conductor moves the next card to Doing and gives it to a worker; on pass, to Review."
    );
    assert_eq!(ready.rules[0].waits, vec!["1 held for people"]);
    assert_eq!(ready.head.as_deref(), Some("1 held for people"));
    let doing = of(&columns, "doing");
    assert!(doing.rules.is_empty());
    assert_eq!(
        doing.brings,
        vec![
            "conductor brings cards here from Ready (1 at work, 1 worker free)",
            "conductor sends cards back here from Review when they fail",
        ]
    );
    assert_eq!(doing.head.as_deref(), Some("1 worker free"));
    let review = of(&columns, "review");
    assert_eq!(
        review.rules[0].says,
        "When a card comes to Review, conductor asks the reviewer to look it over; on pass, it merges it and moves it to Done; on fail, back to Doing."
    );
    assert_eq!(review.brings, vec!["conductor brings cards here from Doing once they are worked"]);
    assert_eq!(of(&columns, "done").brings, vec!["conductor brings cards here from Review once they pass"]);
    assert!(of(&columns, "backlog").rules.is_empty() && of(&columns, "backlog").brings.is_empty());
}

#[test]
fn a_rule_says_who_moves_its_cards_whom_it_gives_them_to_and_that_it_is_paused() {
    let says = |work: Value| said(&shop(work, vec![card("ready", "", "")]))[1].rules[0].clone();
    let cases: Vec<(Value, &str)> = vec![
        (
            json!({ "driven": "person" }),
            "A person moves cards from Ready to Doing; conductor then gives each to a worker; on pass, to Review.",
        ),
        (
            json!({ "driven": "agent:shop-lead-1", "gives": "least" }),
            "shop-lead-1 moves cards from Ready to Doing; conductor then gives each to the worker given least so far; on pass, to Review.",
        ),
        (
            json!({ "gives": "labels", "gives_to": ["ui=shop-worker-2", "kind:bug=role:fixer"] }),
            "When a worker is free, conductor moves the next card to Doing and gives it to whom its labels and kind say (ui to shop-worker-2, a bug to a fixer), else to a worker; on pass, to Review.",
        ),
        (
            json!({ "gives": "members" }),
            "When a worker is free, conductor moves the next card to Doing and gives it to one of its members, else to a worker; on pass, to Review.",
        ),
        (
            json!({ "gives": "person" }),
            "When a worker is free, conductor moves the next card a person has given to an agent to Doing; on pass, to Review.",
        ),
        (
            json!({ "next_after": "merged" }),
            "When the last card worked from here is merged and a worker is free, conductor moves the next card to Doing and gives it to a worker; on pass, to Review.",
        ),
        (
            json!({ "at_once": 1 }),
            "When a worker is free and no card is at work, conductor moves the next card to Doing and gives it to a worker; on pass, to Review.",
        ),
    ];
    for (work, sentence) in cases {
        assert_eq!(says(work.clone()).says, sentence, "{work}");
    }
    let paused = says(json!({ "paused": true }));
    assert_eq!(
        paused.state.as_deref(),
        Some("Paused: conductor takes no card from Ready until the rule is resumed.")
    );
    assert_eq!((paused.paused, paused.waits.clone()), (true, vec!["1 wait while it is paused".to_string()]));
    assert_eq!(says(json!({ "driven": "person" })).waits, vec!["1 waits to be moved by hand"]);
    assert_eq!(says(json!({ "gives": "person" })).waits, vec!["1 to be given to an agent"]);
    assert!(says(json!({ "gives": "whoever" })).wrong.unwrap().contains("`whoever`"));
    let mut review_paused = shop(json!({}), vec![]);
    review_paused.rules[1].paused = true;
    let review = &said(&review_paused)[3];
    assert!(
        !review.marked && review.rules[0].state.is_none() && !review.rules[0].takes,
        "a rule that takes no card from its column is not paused: {review:?}"
    );
    let board = shop(json!({ "paused": true }), vec![]);
    assert!(said(&board)[1].marked, "a column with a paused rule is marked");
    assert!(said(&board)[2].brings[0].contains("is paused"));
}

#[test]
fn a_rule_that_plans_or_begins_a_blueprint_is_said_so_and_a_role_with_nobody_says_cards_wait() {
    let mut board = shop(json!({}), vec![]);
    board.rules.push(row(
        "shop-stages-3",
        json!({ "title": "plan", "column": "backlog", "does": "plan", "role": "architect" }),
    ));
    board.rules.push(row(
        "shop-stages-4",
        json!({ "title": "test", "does": "std/check", "role": "tester", "pass": "done" }),
    ));
    board.roles.insert("worker".into(), RoleHas { count: 0, free: 0 });
    let columns = said(&board);
    assert_eq!(
        of(&columns, "backlog").rules[0].says,
        "When a card comes to Backlog, conductor gives it to an architect to plan; a person moves it on once it is planned."
    );
    assert_eq!(
        of(&columns, "test").rules[0].says,
        "When a card comes to Test, conductor starts std/check for it; on pass, to Done.",
        "a column the board has not got is said after its own"
    );
    assert_eq!(
        of(&columns, "ready").rules[0].state.as_deref(),
        Some("Nobody is in the worker role, so cards wait here for a person.")
    );
}

#[test]
fn the_head_of_the_column_cards_are_worked_in_says_plainly_how_it_stands_or_nothing() {
    let at_work = || card("doing", "ready", "agent:shop-worker-1");
    let waiting = || card("ready", "", "");
    let held = || card("ready", "", "user:7");
    let cases: Vec<(Value, RoleHas, Vec<CardAt>, Option<&str>)> = vec![
        (json!({}), RoleHas { count: 2, free: 2 }, vec![], None),
        (json!({}), RoleHas { count: 2, free: 2 }, vec![held()], None),
        (json!({}), RoleHas { count: 2, free: 1 }, vec![at_work()], Some("1 worker free")),
        (json!({}), RoleHas { count: 3, free: 2 }, vec![waiting()], Some("2 workers free")),
        (
            json!({}),
            RoleHas { count: 2, free: 0 },
            vec![at_work(), at_work(), waiting(), waiting(), waiting(), held()],
            Some("All 2 workers busy"),
        ),
        (json!({}), RoleHas { count: 1, free: 0 }, vec![at_work()], Some("The worker is busy")),
        (json!({}), RoleHas { count: 0, free: 0 }, vec![waiting()], Some("No worker")),
        (json!({ "paused": true }), RoleHas { count: 1, free: 1 }, vec![], None),
        (
            json!({ "paused": true }),
            RoleHas { count: 1, free: 1 },
            vec![waiting(), waiting()],
            Some("Paused"),
        ),
        (json!({ "paused": true }), RoleHas { count: 1, free: 0 }, vec![at_work()], Some("Paused")),
    ];
    for (work, has, cards, head) in cases {
        let mut board = shop(work.clone(), cards.clone());
        board.roles.insert("worker".into(), has);
        assert_eq!(of(&said(&board), "doing").head.as_deref(), head, "{work} with {has:?} and {cards:?}");
    }
}
