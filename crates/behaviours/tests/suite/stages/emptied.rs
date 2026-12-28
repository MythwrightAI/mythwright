//! A role that empties and fills again before its stage has taken in that
//! it was empty: the stage is told twice that it is active, and both times
//! its row says what the stage kept of it. A card due in between found
//! nobody, and whether anybody looks at it again is what is held here:
//! what each stage decides, and what the runner makes of it (`held`).

use super::*;

mod held;
mod missed;

/// Each stage, the version before it looked again, and what hears that a
/// card is due.
const BEFORE: [(&str, &str, &str); 3] =
    [("std/working", "26", "begun"), ("std/reviewing", "23", "due"), ("std/planning", "9", "begun")];

fn does(name: &str) -> &'static str {
    match name {
        "std/reviewing" => "review",
        "std/planning" => "plan",
        _ => "work",
    }
}

/// A card due in the stage's column, read there.
fn due(name: &'static str, by: &'static str) -> Asked {
    let column = row(does(name))["column"].clone();
    let topic = if name == "std/reviewing" { "review.due" } else { "stage.due" };
    asked(name, by, event(topic, json!({ "card": "shop-1", "stage": column, "project": "shop" })))
        .done(vec![ended("card", "board.get", card(column.as_str().unwrap(), json!({})))])
}

/// The stage told that it is active, its row being what it kept of it.
fn active_as_it_was(name: &'static str) -> Asked {
    asked(name, "updated", its_own("instance.active")).kept(json!({ "row": row(does(name)) }))
}

#[test]
fn a_card_due_with_nobody_there_was_lost_where_the_stage_never_took_in_that_nobody_was() {
    for (name, version, by) in BEFORE {
        let nobody = due(name, by).at(version).with(json!({ "row": { "agents": 0 } }));
        if name == "std/reviewing" {
            // It is marked as waiting for a person, and nothing takes the mark off.
            let mut done = nobody.done.clone();
            done.push(ended("owed", "review.owed", json!({ "came": "person", "said": "Nobody is there." })));
            done.push(ended("left", "keep", json!({})));
            let decided = nobody.done(done).decides();
            assert_eq!(decided, ["card board.get", "owed review.owed", "left keep", "waits emit"]);
        } else {
            assert_eq!(nobody.decides(), ["end on"], "{name}: it keeps nothing of the card");
        }
        // The row said 0 and says 1 again by the time the stage is asked.
        assert_eq!(active_as_it_was(name).at(version).decides(), ["end on"], "{name}: it does not look");
    }
}

/// The stage given its row, with `cells` of it as they are now and `kept`
/// as it kept it: asked before it listens again.
fn given_its_row(name: &'static str, cells: Value, kept: Value) -> Asked {
    asked(name, "on_update", Value::Null).with(json!({ "row": cells })).kept(kept)
}

#[test]
fn a_stage_given_its_row_with_somebody_there_owes_its_column_a_look_though_the_row_is_as_it_was() {
    for (name, version, _) in BEFORE {
        let kept = json!({ "row": row(does(name)) });
        let (decided, answer) = given_its_row(name, json!({}), kept.clone()).answer();
        assert_eq!(decided, ["owes set"], "{name}");
        assert_eq!(answer["do"][0]["with"], json!({ "catch_up": "missed" }));
        let shipped = behaviours::shipped();
        assert!(shipped.find(name, None).unwrap().meta().asked_as_carried);
        assert!(!shipped.find(name, Some(version)).unwrap().meta().asked_as_carried, "{name}: as it did");

        // Told that it is active, it looks, and once: what it owed is taken off before.
        let owes = json!({ "row": row(does(name)), "catch_up": "missed" });
        let first = || asked(name, "first", its_own("instance.active")).kept(owes.clone());
        assert_eq!(first().decides(), ["taken-missed set"], "{name}");
        let looked = vec![
            ended("taken-missed", "set", json!({})),
            ended("look-waiting", "board.list", json!({ "ids": ["shop-1", "shop-2"] })),
        ];
        let answer = first().done(looked).answer().1;
        let topic = if name == "std/reviewing" { "review.due" } else { "stage.due" };
        assert_eq!(answer["do"][2]["with"]["topic"], topic);
        assert_eq!(answer["do"][2]["each"], json!([{ "card": "shop-1" }, { "card": "shop-2" }]));
        for by in ["updated", "first", "staffed"] {
            let again = asked(name, by, its_own("instance.active")).kept(kept.clone());
            if (name, by) != ("std/working", "staffed") {
                assert_eq!(again.decides(), ["end on"], "{name} {by}: it owes no look");
            }
        }
    }
}

#[test]
fn a_look_is_owed_with_nobody_there_only_for_which_cards_the_stage_is_for_and_stays_owed_until_it_is_made() {
    for (name, ..) in BEFORE {
        let nobody = json!({ "agents": 0 });
        let kept = json!({ "row": row(does(name)) });
        assert_eq!(given_its_row(name, nobody.clone(), kept.clone()).decides(), ["end on"], "{name}");
        // Cards here it is no longer for pass through, whoever is there.
        let skips = json!({ "agents": 0, "skip": ["bug"] });
        assert_eq!(given_its_row(name, skips, kept).decides(), ["owes set"], "{name}");
        // Owed already, it is left owed as it is, whoever is there by now.
        for owed in [json!(true), json!("missed")] {
            let owes = json!({ "row": row(does(name)), "catch_up": owed });
            assert_eq!(given_its_row(name, nobody.clone(), owes.clone()).decides(), ["end on"], "{name}");
            assert_eq!(given_its_row(name, json!({}), owes).decides(), ["end on"], "{name}");
        }
    }
}

#[test]
fn a_look_owed_waits_for_the_row_to_be_taken_in_and_is_made_with_it() {
    // What is taken in with the row lets a card that was left be owed a review again: looked at before that, it
    // would be passed by, and nothing would look again.
    for (name, ..) in BEFORE {
        let mut before = row(does(name));
        before["rounds"] = json!(1);
        let kept = json!({ "row": before, "catch_up": true });
        for by in ["first", "staffed"] {
            let decided = asked(name, by, its_own("instance.active")).kept(kept.clone()).decides();
            assert!(!decided.iter().any(|one| one.starts_with("look-")), "{name} {by}: {decided:?}");
            assert!(!decided.contains(&"taken set".to_string()), "{name} {by}: {decided:?}");
        }
        let played = asked(name, "updated", its_own("instance.active")).kept(kept).played();
        let at = |key: &str| played.iter().position(|(one, _)| one == key).unwrap();
        assert!(at("row set") < at("taken set") && at("taken set") < at("look-waiting board.list"), "{name}");
    }
}

#[test]
fn a_stage_that_works_cards_looks_at_those_in_hand_too_where_it_owes_a_look() {
    // A card in hand whose worker went as the role emptied is taken up again only by this look.
    let owes = json!({ "row": row("work"), "catch_up": true });
    let first = || asked("std/working", "first", its_own("instance.active")).kept(owes.clone());
    let looked =
        vec![ended("taken", "set", json!({})), ended("look-waiting", "board.list", json!({ "ids": [] }))];
    let decided = first().done(looked.clone()).decides();
    assert_eq!(decided, ["taken set", "look-waiting board.list", "doing board.list"]);
    // As a stage begins, what one before it left in hand is `took`'s to find.
    let begins = json!({ "row": row("work"), "catch_up": true, "anew": true });
    assert_eq!(first().kept(begins).done(looked).decides(), ["end on"]);
}

#[test]
fn a_card_something_was_begun_for_is_not_begun_again_by_another_look() {
    use deciding::reviews::{Owed, OwedCame};
    use deciding::work::{Coming, ComingCame};

    // To be planned: that it was begun for, and at which coming, is kept (`had`), and is what is asked of it.
    let had = json!([{ "card": "shop-1", "at": "0" }]);
    let answer = due("std/planning", "begun").kept(json!({ "had": had })).answer().1;
    let handed = &answer["do"][1]["with"];
    assert_eq!((&answer["do"][1]["do"], &handed["kept"]), (&json!("work.owed"), &had));
    let coming = Coming {
        item: "shop-1".into(),
        found: true,
        status: "ready".into(),
        here: "ready".into(),
        kept: had.as_array().unwrap().clone(),
        ..Coming::default()
    };
    assert_eq!(deciding::work::coming(&coming).unwrap(), ComingCame::Had);

    // To be reviewed: the review under way is kept (`reviewing`), whoever is in the role by now.
    let reviewing = json!([{ "card": "shop-1", "review": "review-shop-1-3" }]);
    let answer = due("std/reviewing", "due").kept(json!({ "reviewing": reviewing })).answer().1;
    let handed = &answer["do"][1]["with"];
    assert_eq!((&answer["do"][1]["do"], &handed["kept"]), (&json!("review.owed"), &reviewing));
    let owed = Owed {
        item: "shop-1".into(),
        found: true,
        status: "review".into(),
        here: "review".into(),
        agents: 1,
        most: 2,
        kept: reviewing.as_array().unwrap().clone(),
        ..Owed::default()
    };
    assert_eq!(deciding::reviews::owed(&owed).unwrap(), OwedCame::Nothing);
}

#[test]
fn a_card_whose_turn_was_asked_for_twice_waits_once_and_is_worked_once() {
    use kernel::pool::{Came, Order, turn};

    // Its pool keeps one asking by a card's name, however often its stage looks.
    let mut waiting = Vec::new();
    for _ in 0..2 {
        let asked = due("std/working", "begun").with(json!({ "pool": "shop/ready" })).answer().1;
        assert_eq!(asked["do"][1]["with"]["topic"], "pool.asked");
        let who = kernel::pool::who(None, asked["do"][1]["with"]["as"].as_str()).unwrap();
        waiting = turn(vec![], waiting, Came::Asked(&who), 1, false, Order::First).1;
    }
    assert_eq!(waiting, ["key:shop-1"]);
    // Asked for again while a round has the card, its turn comes when that round is over: and the place is given
    // back, the card being in hand and owed none, or no longer the stage's.
    for (status, more) in
        [("doing", json!({ "taken": "ready", "again": ["heard", "0"] })), ("review", json!({}))]
    {
        let grant = event("pool.granted", json!({ "as": "shop-1", "pool": "shop/ready", "for": "stage-1" }));
        let played: Vec<(String, Value)> = asked("std/working", "go", grant)
            .with(json!({ "pool": "shop/ready" }))
            .done(vec![ended("card", "board.get", card(status, more))])
            .played();
        assert!(played.iter().all(|(key, _)| !key.ends_with(" call")), "{status}: {played:?}");
        assert_eq!(played[0].1["topic"], "pool.released", "{status}: {played:?}");
    }
}

/// What is asked of a card due a review, of those kept, with `cells` of the row as they are now.
fn asked_of(version: &'static str, kept: Value, cells: Value) -> Value {
    let due = due("std/reviewing", "due").at(version).with(json!({ "row": cells }));
    let (decided, answer) = due.kept(json!({ "reviewing": kept })).answer();
    assert_eq!(decided, ["card board.get", "owed review.owed"]);
    answer["do"][1]["with"]["kept"].clone()
}

#[test]
fn a_card_that_waits_for_a_person_is_asked_about_again_once_a_reviewer_is_there() {
    let marked = |under: Value| json!([{ "card": "shop-1", "review": "", "person": true, "under": under }]);
    // Nobody was there. The word may have been kept after the row was taken in: it is weighed in the card's turn.
    assert_eq!(asked_of("24", marked(json!("0/0/0")), json!({ "agents": 1 })), json!([]));
    // One an earlier version kept says nothing of what it was judged under.
    assert_eq!(asked_of("24", marked(Value::Null), json!({ "agents": 1 })), json!([]));
    // With nobody there yet it stands, and is not said again.
    assert_eq!(asked_of("24", marked(json!("0/0/0")), json!({ "agents": 0 })), marked(json!("0/0/0")));
    // Where too few are there it stands under the very same row, and is asked about again under another.
    let few = json!({ "agents": 1, "seats": 3 });
    assert_eq!(asked_of("24", marked(json!("1/3/0")), few.clone()), marked(json!("1/3/0")));
    assert_eq!(asked_of("24", marked(json!("0/3/0")), few), json!([]));
    // Before, it stood whoever had come.
    assert_eq!(asked_of("23", marked(Value::Null), json!({ "agents": 1 })), marked(Value::Null));
}

#[test]
fn a_card_a_person_was_given_for_another_reason_stays_theirs_however_often_the_stage_looks() {
    for kept in [
        // Sent back as often as is allowed; and left by what its review came to.
        json!([{ "card": "shop-1", "review": "", "person": false, "most": 2 }]),
        json!([{ "card": "shop-1", "review": "" }]),
        // Another card's word is not this one's to weigh.
        json!([{ "card": "shop-2", "review": "", "person": true, "under": "0/0/0" }]),
    ] {
        assert_eq!(asked_of("24", kept.clone(), json!({ "agents": 1 })), kept);
    }
}

#[test]
fn what_a_card_was_judged_under_is_kept_as_it_was_judged_though_the_row_has_changed_since() {
    let person = json!({ "came": "person", "said": "Nobody is there.", "under": "0/0/0" });
    let judged = |version| {
        let due = due("std/reviewing", "due").at(version);
        let mut done = due.done.clone();
        done.push(ended("owed", "review.owed", person.clone()));
        // The row says 1 by now.
        due.done(done).answer().1["do"][2]["with"]["what"].clone()
    };
    assert_eq!(judged("24")["under"], "0/0/0");
    assert!(judged("23").get("under").is_none());
}
