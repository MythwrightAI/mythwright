//! Whether a card's being part of another would close a circle
//! (`work::parted`), and what is said of one.

use std::collections::BTreeMap;

use work::parted::{circle, found, refused, within};

/// What each card is part of, as `up` asks it.
fn board(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs.iter().map(|(card, parent)| (card.to_string(), parent.to_string())).collect()
}

fn ids(circle: Option<Vec<String>>) -> Option<String> {
    circle.map(|circle| circle.join(" "))
}

#[test]
fn a_card_part_of_itself_or_of_what_is_part_of_it_closes_a_circle_and_one_under_another_does_not() {
    // What each card is part of, the card made part of, what it is made part of, and the circle that closes.
    type Case = (&'static [(&'static str, &'static str)], &'static str, &'static str, Option<&'static str>);
    let cases: [Case; 7] = [
        (&[], "a", "a", Some("a a")),
        (&[("b", "a")], "a", "b", Some("a b a")),
        (&[("b", "c"), ("c", "a")], "a", "b", Some("a b c a")),
        (&[("b", "c")], "a", "b", None),
        (&[], "a", "", None),
        // One that names a card no longer there is followed no further.
        (&[("b", "gone")], "a", "b", None),
        // A circle made before, not through `a`, is walked once and ends.
        (&[("b", "c"), ("c", "d"), ("d", "c")], "a", "b", None),
    ];
    for (pairs, id, parent, expected) in cases {
        let held = board(pairs);
        let came = ids(circle(id, parent, |at| held.get(at).cloned()));
        assert_eq!(came.as_deref(), expected, "{id} part of {parent} on {pairs:?}");
    }
}

#[test]
fn the_circle_a_card_is_in_now_is_found_and_a_card_beside_one_is_in_none() {
    let held = board(&[("a", "b"), ("b", "c"), ("c", "a"), ("d", "a"), ("e", "e")]);
    let up = |at: &str| held.get(at).cloned();
    assert_eq!(ids(within("a", up)).as_deref(), Some("a b c a"));
    assert_eq!(ids(within("d", up)), None);
    assert_eq!(ids(within("e", up)).as_deref(), Some("e e"));
    assert_eq!(ids(within("f", up)), None);
}

#[test]
fn a_circle_refused_names_every_card_in_it_and_says_what_to_do() {
    let two: Vec<String> = ["shop-1", "shop-2", "shop-1"].map(str::to_string).to_vec();
    assert_eq!(
        refused(&two),
        "shop-1 cannot be part of what is part of it: shop-1 is part of shop-2, which is part of shop-1 (shop-1 → shop-2 → \
         shop-1), and each would be part of the next for ever. Leave one of them out of what it is part of instead"
    );
    let one: Vec<String> = ["shop-1", "shop-1"].map(str::to_string).to_vec();
    assert!(refused(&one).starts_with("shop-1 cannot be part of itself: "), "{}", refused(&one));
    assert!(
        found(&two).starts_with("shop-1 is in a circle of parts: shop-1 → shop-2 → shop-1."),
        "{}",
        found(&two)
    );
}
