//! How far words are from one another, how far one typed wrong may be
//! from what is tried in its place, and which of the index's words is.

use search::near::{distance, edits, nearest};

#[test]
fn how_many_edits_make_one_word_another() {
    for (one, other, most, away) in [
        ("checkout", "checkout", 2, 0),
        ("chekout", "checkout", 2, 1),
        ("chcekout", "checkout", 2, 1),
        ("checkuot", "checkout", 2, 1),
        ("checkot", "checkout", 2, 1),
        ("cheqout", "checkout", 2, 2),
        ("refunds", "checkout", 2, 3),
        ("a", "abcdef", 2, 3),
        ("", "ab", 2, 2),
        ("東京", "東都", 1, 1),
    ] {
        assert_eq!(distance(one, other, most), away, "{one} {other}");
    }
}

#[test]
fn a_longer_word_may_be_further_from_what_is_tried_in_its_place() {
    for (letters, may) in [(1, 0), (3, 0), (4, 1), (7, 1), (8, 2), (20, 2)] {
        assert_eq!(edits(letters, 4, 8), may, "{letters}");
    }
}

#[test]
fn the_nearest_word_is_the_fewest_edits_away_and_then_the_most_said() {
    let held: Vec<(String, u64)> = [("checkout", 3), ("checked", 9), ("chickens", 1), ("cheapest", 2)]
        .iter()
        .map(|(w, n)| (w.to_string(), *n))
        .collect();
    assert_eq!(nearest("chekout", false, &held, 1).as_deref(), Some("checkout"));
    assert_eq!(nearest("Chekout", false, &held, 1).as_deref(), Some("checkout"), "whatever the case");
    assert_eq!(nearest("chicken", false, &held, 1).as_deref(), Some("chickens"));
    assert_eq!(nearest("checkd", false, &held, 1).as_deref(), Some("checked"));
    assert_eq!(nearest("zzz", false, &held, 2), None);
    assert_eq!(nearest("chekout", false, &held, 0), None, "no edit allowed");
    // A beginning is held against as much of each as it has letters.
    assert_eq!(nearest("chekou", true, &held, 1).as_deref(), Some("checkout"));
    // The same distance: the one more entries say.
    let even: Vec<(String, u64)> =
        [("cart", 2), ("card", 7)].iter().map(|(w, n)| (w.to_string(), *n)).collect();
    assert_eq!(nearest("carx", false, &even, 1).as_deref(), Some("card"));
}
