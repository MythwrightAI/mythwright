//! Where what a fleet's worker asks or reports for a person goes: a
//! card's own say over its column's, a field at a time, the defaults, and
//! what is said wrong passed over.

use deciding::asks::{Asks, effective, of, read, says};
use serde_json::{Map, Value, json};

fn map(value: Value) -> Map<String, Value> {
    value.as_object().cloned().unwrap()
}

fn from(column: Value, card: Value) -> Vec<(String, String)> {
    effective(&map(column), &map(card)).into_iter().map(|cell| (cell.value, cell.from.to_string())).collect()
}

fn pairs(said: &[(&str, &str)]) -> Vec<(String, String)> {
    said.iter().map(|(value, from)| (value.to_string(), from.to_string())).collect()
}

#[test]
fn where_nothing_is_said_it_goes_on_the_card_waits_an_hour_then_goes_to_the_channel_naming_the_lead() {
    let asks = of(&Map::new(), &Map::new());
    let usual = Asks { first: "card".into(), wait: Some("1h".into()), then: "channel".into(), lead: true };
    assert_eq!(asks, usual);
    assert_eq!(
        from(json!({}), json!({})),
        pairs(&[("card", "default"), ("1h", "default"), ("channel", "default"), ("on", "default")])
    );
    // An emptied cell says nothing.
    assert_eq!(of(&map(json!({ "asks_first": "", "asks_wait": " " })), &Map::new()), usual);
}

#[test]
fn a_cards_own_say_is_taken_over_its_columns_field_by_field() {
    let column = json!({ "asks_first": "channel", "asks_wait": "2h", "asks_lead": "off" });
    let card = json!({ "asks_first": "card", "asks_then": "nowhere" });
    assert_eq!(
        from(column.clone(), card.clone()),
        pairs(&[("card", "card"), ("2h", "column"), ("nowhere", "card"), ("off", "column")])
    );
    let asks = of(&map(column), &map(card));
    assert_eq!(
        asks,
        Asks { first: "card".into(), wait: Some("2h".into()), then: "nowhere".into(), lead: false }
    );
}

#[test]
fn never_waits_for_good_and_a_flag_is_read_as_on_or_off() {
    let asks = of(&map(json!({ "asks_wait": "never", "asks_lead": false })), &Map::new());
    assert_eq!((asks.wait, asks.lead), (None, false));
    assert!(of(&map(json!({ "asks_lead": true })), &Map::new()).lead);
}

#[test]
fn what_is_none_of_what_a_field_may_be_is_passed_over_for_the_next_down_saying_why() {
    let cells = effective(
        &map(json!({ "asks_wait": "soon", "asks_then": "inbox" })),
        &map(json!({ "asks_first": "wall" })),
    );
    let wrong: Vec<(&str, &str, Option<&str>)> =
        cells.iter().map(|cell| (cell.value.as_str(), cell.from, cell.wrong.as_deref())).collect();
    assert_eq!(
        wrong,
        [
            ("card", "default", Some("`asks_first` is `card` or `channel`; it says `wall`")),
            ("1h", "default", Some("`asks_wait` is a time, as `1h` or `45m`, or `never`; it says `soon`")),
            ("channel", "default", Some("`asks_then` is `channel` or `nowhere`; it says `inbox`")),
            ("on", "default", None),
        ]
    );
    // A card's wrong word falls back to its column's.
    let cells = effective(&map(json!({ "asks_wait": "30m" })), &map(json!({ "asks_wait": "later" })));
    assert_eq!((cells[1].value.as_str(), cells[1].from), ("30m", "column"));
}

#[test]
fn what_applies_is_said_in_one_sentence_with_whose_each_field_is() {
    let cases = [
        (
            json!({}),
            json!({}),
            "what its worker asks or reports for a person is said on the card, and where nobody answers there within 1h where the fleet reports, naming the card's lead",
        ),
        (
            json!({ "asks_wait": "2h" }),
            json!({ "asks_lead": "off" }),
            "what its worker asks or reports for a person is said on the card, and where nobody answers there within 2h (its column's) where the fleet reports, naming nobody (this card's)",
        ),
        (
            json!({ "asks_first": "channel" }),
            json!({}),
            "what its worker asks or reports for a person is said where the fleet reports (its column's), naming the card's lead",
        ),
        (
            json!({}),
            json!({ "asks_wait": "never" }),
            "what its worker asks or reports for a person is said on the card, and waits there for an answer for good (this card's), naming the card's lead",
        ),
        (
            json!({ "asks_then": "nowhere" }),
            json!({}),
            "what its worker asks or reports for a person is said on the card, and goes nowhere more (its column's), naming the card's lead",
        ),
    ];
    for (column, card, said) in cases {
        let cells = effective(&map(column), &map(card));
        assert_eq!(says(&cells), said);
        assert_eq!(read(&cells), read(&cells));
    }
}
