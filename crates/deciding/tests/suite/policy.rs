//! A card's review policy over its column's, a field at a time: what is
//! taken from where, what the marks of a council taken each come to, and
//! what changes for one whose policy changed between marks.

use deciding::policy::{Mark, Retaken, effective, layered, retaken, same, says, weigh, word};
use deciding::tally::Vote;
use serde_json::{Map, Value, json};

/// A case of weighing: what it is, the marks, seats, needed, how it is
/// decided, what it comes to and how many are counted.
type Weighing = (&'static str, Vec<Mark>, i64, i64, &'static str, &'static str, i64);

/// A case of seats changed: what it is, the seats live, those marked, the
/// seats there are to be, and what changes.
type Seating = (&'static str, Vec<i64>, Vec<i64>, i64, Retaken);

fn map(value: Value) -> Map<String, Value> {
    value.as_object().cloned().unwrap()
}

fn mark(seat: i64, decision: &str) -> Mark {
    Mark {
        seat,
        vote: Vote { by: format!("shop-reviewer-{seat}"), decision: decision.into(), words: "Seen.".into() },
    }
}

#[test]
fn a_cards_own_policy_is_taken_over_its_columns_field_by_field_and_the_rest_comes_from_the_column_or_the_default()
 {
    let column = map(json!({ "title": "review", "seats": 1, "seating": "each", "picks": "" }));
    let card = map(json!({ "seats": 3, "needed": 2, "picks": null, "decides": "" }));
    let cells = effective(&column, &card, 4);
    let seen: Vec<(&str, Value, &str)> =
        cells.iter().map(|cell| (cell.name, cell.value.clone(), cell.from)).collect();
    assert_eq!(
        seen,
        [
            ("seats", json!(3), "card"),
            ("needed", json!(2), "card"),
            ("picks", json!("first"), "default"),
            ("seating", json!("each"), "column"),
            // Unsaid, where seats are taken each it waits for them all.
            ("decides", json!("all"), "default"),
        ]
    );
    assert_eq!(
        says(&cells),
        "it is reviewed by 3 seats (this card's), 2 of them to approve (this card's), each taken when its agent is \
         ready (its column's); decided once every seat has marked it; who sits: first"
    );

    // Nothing said anywhere: every agent of the role, more than half,
    // together, and as soon as enough have, as reviews always were.
    let plain = effective(&Map::new(), &Map::new(), 3);
    let values: Vec<Value> = plain.iter().map(|cell| cell.value.clone()).collect();
    assert_eq!(values, [json!(3), json!(2), json!("first"), json!("together"), json!("enough")]);
    assert!(plain.iter().all(|cell| cell.from == "default"));

    // The row a stage is handed, with the card's said over it and nothing
    // the card leaves unsaid.
    // The reviewers a card names sit first, there being as many seats at least.
    let named =
        map(json!({ "members": ["agent:helper role=reviewer", "agent:scout role=reviewer", "user:7"] }));
    let cells = effective(&column, &named, 4);
    let seats = cells.iter().find(|cell| cell.name == "seats").unwrap();
    assert_eq!((seats.value.clone(), seats.from), (json!(2), "card"));
    let sitting = cells.iter().find(|cell| cell.name == "reviewers").unwrap();
    assert_eq!(sitting.value, json!(["helper", "scout"]));
    assert!(
        says(&cells).ends_with("who sits: helper and scout (this card's), then first"),
        "{}",
        says(&cells)
    );
    assert_eq!(deciding::policy::own(&named)["reviewers"], json!(["helper", "scout"]));

    let row = map(json!({ "seats": 1, "needed": 0, "role": "reviewer" }));
    let over = layered(&row, &map(json!({ "seats": 3, "needed": 0, "seating": " " })));
    assert_eq!(Value::Object(over), json!({ "seats": 3, "needed": 0, "role": "reviewer" }));
}

#[test]
fn a_review_is_told_of_a_change_only_where_what_it_reviews_under_is_another_now() {
    let row = map(json!({ "seats": 1 }));
    // A card that says nothing, of a row that says nothing of how seats
    // are taken: the word it always was.
    assert_eq!(word("std/review/1/0", &row, &Map::new()), "std/review/1/0");
    let own = word("std/review/1/0", &row, &map(json!({ "seats": 3, "needed": 2 })));
    assert_eq!(own, r#"std/review/1/0|{"needed":2,"seats":3}"#);

    let cases: Vec<(&str, &str, &str, bool)> = vec![
        ("the same row, nothing of the card's", "std/review/1/0", "std/review/1/0", true),
        ("the row's seats changed", "std/review/1/0", "std/review/2/0", false),
        ("a card's own council, the row's seats changed under it", &own, "std/review/2/0", true),
        ("a card's own council, the row's review changed under it", &own, "my/review/1/0", false),
        ("a card's own seats changed", &own, r#"std/review/1/0|{"needed":2,"seats":2}"#, false),
        ("a card's own the same, said again", &own, r#"std/review/1/0|{"seats":3,"needed":2}"#, true),
        ("seated each from now", "std/review/1/0", r#"std/review/1/0|{"seating":"each"}"#, false),
        (
            "together said where nothing was",
            "std/review/1/0",
            r#"std/review/1/0|{"seating":"together"}"#,
            true,
        ),
        ("decided by all from now", "std/review/1/0", r#"std/review/1/0|{"decides":"all"}"#, false),
        ("reviewers of its own named", "std/review/1/0", r#"std/review/1/0|{"reviewers":["helper"]}"#, false),
        (
            "other reviewers of its own named",
            r#"std/review/1/0|{"reviewers":["helper"]}"#,
            r#"std/review/1/0|{"reviewers":["scout"]}"#,
            false,
        ),
    ];
    for (case, mine, now, alike) in cases {
        assert_eq!(same(mine, now), alike, "{case}");
    }
}

#[test]
fn the_marks_of_a_council_taken_each_are_weighed_under_its_policy_as_it_is_now() {
    let two_approve = [mark(1, "approve"), mark(2, "approve")];
    let cases: Vec<Weighing> = vec![
        ("all: two of three marked, nothing yet", two_approve.to_vec(), 3, 2, "all", "", 2),
        ("enough: two of three approve, passed", two_approve.to_vec(), 3, 2, "enough", "passed", 2),
        (
            "all: the third marks, and it is passed on the three",
            vec![mark(1, "approve"), mark(2, "send_back"), mark(3, "approve")],
            3,
            2,
            "all",
            "passed",
            3,
        ),
        (
            "all: two sent back of three",
            vec![mark(1, "send_back"), mark(2, "send_back"), mark(3, "approve")],
            3,
            2,
            "all",
            "failed",
            3,
        ),
        (
            "a seat taken away keeps its mark, which is not counted",
            vec![mark(1, "approve"), mark(3, "send_back")],
            2,
            2,
            "all",
            "",
            1,
        ),
        ("one seat less, and the two left have marked", two_approve.to_vec(), 2, 2, "all", "passed", 2),
        ("neither chosen by all: undecided", vec![mark(1, ""), mark(2, "")], 2, 1, "all", "undecided", 2),
    ];
    for (case, marks, seats, needed, decides, came, counted) in cases {
        let weighed = weigh(&marks, seats, needed, decides).unwrap();
        assert_eq!((weighed.came, weighed.counted), (came, counted), "{case}");
    }
    let refused = weigh(&[], 3, 2, "most").unwrap_err();
    assert_eq!(refused, "`decides` is `enough` or `all`; it is `most`");
}

#[test]
fn a_council_whose_seats_change_between_marks_asks_a_seat_added_and_calls_off_one_taken_away_that_has_not_marked()
 {
    let of = |ask: &[i64], off: &[i64], uncounted: &[i64]| Retaken {
        ask: ask.to_vec(),
        off: off.to_vec(),
        uncounted: uncounted.to_vec(),
    };
    let cases: Vec<Seating> = vec![
        ("as it was", vec![1, 2, 3], vec![1], 3, of(&[], &[], &[])),
        ("a seat added", vec![1, 2], vec![1], 3, of(&[3], &[], &[])),
        ("a seat taken away that has not marked", vec![1, 2, 3], vec![1], 2, of(&[], &[3], &[])),
        ("a seat taken away that has marked", vec![1, 2, 3], vec![1, 3], 2, of(&[], &[], &[3])),
        ("given back, a seat that was called off is asked again", vec![1, 2], vec![1], 3, of(&[3], &[], &[])),
        (
            "given back, a seat that had marked is counted again",
            vec![1, 2, 3],
            vec![1, 3],
            3,
            of(&[], &[], &[]),
        ),
        ("from one to three", vec![1], vec![], 3, of(&[2, 3], &[], &[])),
    ];
    for (case, live, marked, seats, wanted) in cases {
        assert_eq!(retaken(&live, &marked, seats), wanted, "{case}");
    }
}
