//! A stage given its row as it was looks only for what it missed: which look
//! it owes, what the look says of itself, and what a card's own turn makes of
//! it. Where the row changed, it looks for the changes the version before it
//! did, and for no others.

use super::*;

/// Each stage with a change of its row, by a cell and what it says now.
fn changes() -> Vec<(&'static str, &'static str, Value)> {
    let cells = [
        ("agents", json!(2)),
        ("agents", json!(0)),
        ("rounds", json!(5)),
        ("restarts", json!(9)),
        ("seats", json!(3)),
        ("actions", json!(["Look"])),
        ("next_after", json!("merged")),
        ("paused", json!(true)),
        ("gives", json!("least")),
        ("skip", json!(["bug"])),
        ("only", json!(["bug"])),
    ];
    let of = |name| cells.clone().into_iter().map(move |(cell, says)| (name, cell, says));
    BEFORE.into_iter().flat_map(|(name, ..)| of(name)).collect()
}

/// What the stage at `version` keeps as owed once it took in its row, with `cell` changed, of what it `owed`.
fn owed(name: &'static str, version: Option<&'static str>, cell: &str, says: &Value, owed: Value) -> Value {
    let mut stage = asked(name, "updated", its_own("instance.active"))
        .with(json!({ "row": { cell: says } }))
        .kept(json!({ "row": row(does(name)), "catch_up": owed }));
    stage.version = version;
    let played = stage.played();
    played.iter().find(|(key, _)| key == "row set").unwrap().1["catch_up"].clone()
}

#[test]
fn where_the_row_changed_a_stage_looks_for_the_changes_the_version_before_it_did_and_for_no_others() {
    for (name, cell, says) in changes() {
        let before = BEFORE.iter().find(|(one, ..)| *one == name).unwrap().1;
        let looked = owed(name, Some(before), cell, &says, json!(false));
        assert_eq!(owed(name, None, cell, &says, json!(false)), looked, "{name}: {cell} is {says}");
        // It was given that row with somebody there: elsewhere it looks for what it missed, and no more.
        let missed = if looked == true { json!(true) } else { json!("missed") };
        assert_eq!(owed(name, None, cell, &says, json!("missed")), missed, "{name}: {cell} is {says}");
        // Owed the whole look already, it still is.
        assert_eq!(owed(name, None, cell, &says, json!(true)), true, "{name}: {cell} is {says}");
    }
}

#[test]
fn a_look_for_what_was_missed_says_so_of_each_card_and_one_for_a_changed_row_does_not() {
    for (name, ..) in BEFORE {
        for (owes, takes, says) in
            [(json!("missed"), "taken-missed", json!(true)), (json!(true), "taken", Value::Null)]
        {
            let first = || asked(name, "first", its_own("instance.active"));
            let kept = json!({ "row": row(does(name)), "catch_up": owes });
            assert_eq!(first().kept(kept).decides(), [format!("{takes} set")], "{name}");
            // Asked again, what is kept says that nothing is owed: the step says which look it is.
            let looked = vec![
                ended(takes, "set", json!({})),
                ended("look-waiting", "board.list", json!({ "ids": ["shop-1"] })),
            ];
            let kept = json!({ "row": row(does(name)), "catch_up": false });
            let answer = first().kept(kept).done(looked).answer().1;
            assert_eq!(answer["do"][2]["key"], "look-each", "{name}");
            assert_eq!(answer["do"][2]["with"]["missed"], says, "{name}");
        }
    }
}

/// A card a look only for what was missed says is due, read where it stands.
fn missed(name: &'static str, by: &'static str) -> Asked {
    let mut due = due(name, by);
    due.heard["data"]["missed"] = json!(true);
    due
}

#[test]
fn a_look_for_what_was_missed_begins_nothing_for_a_card_that_does_not_wait_for_a_person() {
    for kept in [
        // Nothing is kept of one whose review was undecided or stopped, or whose merge was stuck.
        json!([]),
        // Sent back as often as is allowed; and left by what its review came to.
        json!([{ "card": "shop-1", "review": "", "person": false, "most": 2 }]),
        json!([{ "card": "shop-1", "review": "" }]),
        // One whose review is under way.
        json!([{ "card": "shop-1", "review": "review-shop-1-3" }]),
        // Another card waits.
        json!([{ "card": "shop-2", "review": "", "person": true, "under": "0/0/0" }]),
    ] {
        let look = missed("std/reviewing", "due").kept(json!({ "reviewing": kept }));
        assert_eq!(look.decides(), ["end on"], "{kept}");
        // Nor where the stage is not for it: it was passed through as it came, and left by its merge.
        let skips = json!({ "row": { "skip": ["bug"] } });
        let look = missed("std/reviewing", "due").with(skips).kept(json!({ "reviewing": kept }));
        assert_eq!(look.decides(), ["end on"], "{kept}");
    }
}

#[test]
fn a_card_that_waited_for_a_person_as_the_look_reached_it_is_asked_about_and_reviewed_once() {
    // The word that it waits may have been kept after the column was read, by the run before this in the card's turn:
    // it is weighed here, and not as the look picked its cards.
    let marked = json!([{ "card": "shop-1", "review": "", "person": true, "under": "0/0/0" }]);
    let look = || missed("std/reviewing", "due").kept(json!({ "reviewing": marked }));
    let (decided, answer) = look().answer();
    assert_eq!(decided, ["card board.get", "owed review.owed"]);
    assert_eq!(answer["do"][1]["with"]["kept"], json!([]));
    // Its review is kept in the place of that word: the run asked again after it goes on as it began.
    let mut done = look().done;
    done.push(ended("owed", "review.owed", json!({ "came": "review", "with": {}, "row": "", "order": 10 })));
    assert_eq!(look().done(done.clone()).decides().last().unwrap(), "begun keep");
    done.push(ended("begun", "keep", json!({})));
    let under_way = json!([{ "card": "shop-1", "review": "review-shop-1-41" }]);
    let again = missed("std/reviewing", "due").kept(json!({ "reviewing": under_way })).done(done);
    assert_eq!(again.decides().last().unwrap(), "review start");
    // And the next look finds its review.
    let next = missed("std/reviewing", "due").kept(json!({ "reviewing": under_way }));
    assert_eq!(next.decides(), ["end on"]);
}

#[test]
fn a_card_that_waited_for_a_person_and_passes_through_waits_no_more_whatever_its_merge_comes_to() {
    let marked = json!([{ "card": "shop-1", "review": "", "person": true, "under": "0/0/0" }]);
    let look = |kept: &Value| {
        let look = missed("std/reviewing", "due").with(json!({ "row": { "skip": ["bug"] } }));
        look.kept(json!({ "reviewing": kept }))
    };
    let mut done = look(&marked).done;
    done.push(ended("passes", "item.passes", json!({ "passes": true, "to": "done", "why": "it is a bug" })));
    assert_eq!(look(&marked).done(done.clone()).decides().last().unwrap(), "unmarked drop");
    // Asked again once the word is gone, it goes on to the merge.
    done.push(ended("unmarked", "drop", json!({})));
    let nothing = json!([]);
    assert_eq!(look(&nothing).done(done).decides().last().unwrap(), "passed-merge call");
    assert_eq!(look(&nothing).decides(), ["end on"], "and the next look leaves it");
}

#[test]
fn a_card_that_could_not_be_passed_through_is_tried_again_by_a_look_and_not_said_again_to_be_refused() {
    for name in ["std/working", "std/planning"] {
        let skips = json!({ "row": { "skip": ["bug"] } });
        let passes = json!({ "passes": true, "to": "review", "why": "it is a bug" });
        let on = |mut asked: Asked, moved: Option<Done>| {
            asked = asked.with(skips.clone());
            asked.done.push(ended("passes", "item.passes", passes.clone()));
            asked.done.extend(moved);
            asked.decides()
        };
        let read = ["card board.get", "passes item.passes"];
        // As it comes it is said to pass, and moved on.
        assert_eq!(on(due(name, "begun"), None), [&read[..], &["passed emit"]].concat(), "{name}");
        // Found by a look for what was missed it is moved on first, and said to pass once it was.
        assert_eq!(
            on(missed(name, "begun"), None),
            [&read[..], &["passed-on board.move"]].concat(),
            "{name}"
        );
        let refused = failed("passed-on", "board.move", "it waits on shop-9");
        assert_eq!(on(missed(name, "begun"), Some(refused)), ["end on"], "{name}");
        let moved = ended("passed-on", "board.move", json!({}));
        let decided = on(missed(name, "begun"), Some(moved));
        assert_eq!(decided.last().unwrap(), "passed emit", "{name}");
    }
}
