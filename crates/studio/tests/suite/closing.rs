//! Why a card was closed, as plain values (`typed::closing`): what a move and a change of a card come to, held to a
//! table of cases (card 36).

use serde_json::{Map, Value, json};
use typed::closing::{Closing, Held, changed, moved, reason, worded};

fn said(reason: Option<&str>, of: Option<&str>) -> Closing {
    Closing { reason: reason.map(str::to_string), of: of.map(str::to_string) }
}

fn held(reason: Option<&str>, of: Option<&str>) -> Held {
    (reason.map(str::to_string), of.map(str::to_string))
}

#[test]
fn a_move_closes_a_card_as_was_said_and_a_move_out_of_the_last_column_opens_it() {
    // (to, what it held, what the move said) → what it holds, or a refusal that says this.
    let cases: [(&str, Held, Closing, Result<Held, &str>); 9] = [
        ("done", held(None, None), said(None, None), Ok(held(None, None))),
        ("done", held(None, None), said(Some("not planned"), None), Ok(held(Some("not-planned"), None))),
        ("done", held(None, None), said(None, Some("shop-1")), Ok(held(Some("duplicate"), Some("shop-1")))),
        (
            "done",
            held(None, None),
            said(Some("Duplicate"), Some("shop-1")),
            Ok(held(Some("duplicate"), Some("shop-1"))),
        ),
        // Within the last column with nothing said, it keeps what it held.
        ("done", held(Some("not-planned"), None), said(None, None), Ok(held(Some("not-planned"), None))),
        // Opened, it holds nothing.
        ("doing", held(Some("duplicate"), Some("shop-1")), said(None, None), Ok(held(None, None))),
        ("doing", held(None, None), said(Some(""), Some("")), Ok(held(None, None))),
        ("doing", held(None, None), said(Some("completed"), None), Err("the board's last column")),
        ("done", held(None, None), said(Some("wontfix"), None), Err("`wontfix` is none of them")),
    ];
    for (to, was, closing, expected) in cases {
        let got = moved("shop-2", to, "done", was.clone(), &closing);
        match expected {
            Ok(holds) => assert_eq!(got, Ok(holds), "{to} {was:?} {closing:?}"),
            Err(words) => assert!(
                got.as_ref().is_err_and(|why| why.contains(words)),
                "{to} {was:?} {closing:?}: {got:?}"
            ),
        }
    }
}

#[test]
fn a_change_of_a_closed_card_settles_what_it_duplicates_and_an_open_card_is_given_no_reason() {
    let cases: [(&str, Held, Closing, Result<Held, &str>); 7] = [
        // Closed as something else, it lets go of the card it duplicated.
        (
            "done",
            held(Some("duplicate"), Some("shop-1")),
            said(Some("completed"), None),
            Ok(held(Some("completed"), None)),
        ),
        // Naming what it duplicates makes it a duplicate.
        (
            "done",
            held(Some("not-planned"), None),
            said(None, Some("shop-1")),
            Ok(held(Some("duplicate"), Some("shop-1"))),
        ),
        // What it duplicates taken away, it stays a duplicate of nothing named.
        (
            "done",
            held(Some("duplicate"), Some("shop-1")),
            said(None, Some("")),
            Ok(held(Some("duplicate"), None)),
        ),
        (
            "done",
            held(None, None),
            said(Some("completed"), Some("shop-1")),
            Err("only a card closed as a duplicate"),
        ),
        ("done", held(None, None), said(None, Some("shop-2")), Err("cannot be a duplicate of itself")),
        ("doing", held(None, None), said(Some("not-planned"), None), Err("`shop-2` is open")),
        // Taking nothing away of an open card is no change of why it was closed.
        ("doing", held(None, None), said(Some(""), Some("")), Ok(held(None, None))),
    ];
    for (at, was, closing, expected) in cases {
        let got = changed("shop-2", at, "done", was.clone(), &closing);
        match expected {
            Ok(holds) => assert_eq!(got, Ok(holds), "{at} {was:?} {closing:?}"),
            Err(words) => assert!(
                got.as_ref().is_err_and(|why| why.contains(words)),
                "{at} {was:?} {closing:?}: {got:?}"
            ),
        }
    }
}

#[test]
fn why_a_card_was_closed_is_read_from_a_change_and_said_in_words() {
    let mut fields: Map<String, Value> =
        json!({ "closed_as": "Not Planned", "duplicate_of": null, "title": "A cart" })
            .as_object()
            .cloned()
            .unwrap();
    let closing = Closing::taken(&mut fields);
    assert_eq!(closing, said(Some("Not Planned"), Some("")));
    assert_eq!(fields.keys().collect::<Vec<_>>(), ["title"]);
    assert!(!Closing::taken(&mut fields).is_said());
    assert_eq!(reason("not_planned"), Ok("not-planned".to_string()));
    assert_eq!(worded("not-planned", None), "not planned");
    assert_eq!(worded("duplicate", Some("shop-1")), "a duplicate of shop-1");
    assert_eq!(worded("completed", None), "completed");
}
