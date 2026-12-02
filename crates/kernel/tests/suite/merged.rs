//! Three texts put together a line at a time, as a topic's page saved
//! while it was changed elsewhere puts them (`kernel::merged::merge_both`):
//! the marked kind is the shaped parts' (`shaped`'s suite).

use kernel::merged::{Place, merge, merge_both, places};

#[test]
fn changes_that_do_not_meet_are_both_kept_and_where_they_meet_both_are_kept_unmarked_the_writers_first() {
    let base = "One.\n\nTwo.\n\nThree.\n";
    let clean = merge_both(base, "One.\n\nTwo.\n\nThree.\n\nFour.\n", "Zero.\n\nOne.\n\nTwo.\n\nThree.\n");
    assert_eq!((clean.text.as_str(), clean.conflicts), ("Zero.\n\nOne.\n\nTwo.\n\nThree.\n\nFour.\n", 0));
    let both = merge_both(base, "One.\n\nTwo, mine.\n\nThree.\n", "One.\n\nTwo, theirs.\n\nThree.\n");
    assert_eq!(both.conflicts, 1);
    assert_eq!(both.text, "One.\n\nTwo, mine.\n\nTwo, theirs.\n\nThree.\n");
    assert!(!both.text.contains("<<<<<<<"), "no mark of a file's merge in words");
    // The same texts merged as a part's are marked, as they were.
    assert!(
        merge(base, "One.\n\nTwo, mine.\n\nThree.\n", "One.\n\nTwo, theirs.\n\nThree.\n")
            .text
            .contains("<<<<<<<")
    );
}

#[test]
fn a_last_line_with_no_end_is_ended_before_the_other_sides() {
    let both = merge_both("a", "mine", "theirs");
    assert_eq!((both.text.as_str(), both.conflicts), ("mine\n\ntheirs\n", 1));
}

#[test]
fn where_both_changed_a_place_differently_it_is_a_place_of_its_own_with_each_side_for_whoever_chooses() {
    let base = "One.\n\nTwo.\n\nThree.\n";
    let agreed = |text: &str| Place::Agreed { agreed: text.to_string() };
    assert_eq!(
        places(base, "One.\n\nTwo, mine.\n\nThree.\n", "One.\n\nTwo, theirs.\n\nThree.\n"),
        [
            agreed("One.\n\n"),
            Place::Both {
                mine: "Two, mine.\n".into(),
                was: "Two.\n".into(),
                theirs: "Two, theirs.\n".into()
            },
            agreed("\nThree.\n"),
        ]
    );
    // Where they do not meet, one place, which is the text put together.
    assert_eq!(
        places(base, "One.\n\nTwo.\n\nThree.\n\nFour.\n", "Zero.\n\nOne.\n\nTwo.\n\nThree.\n"),
        [agreed("Zero.\n\nOne.\n\nTwo.\n\nThree.\n\nFour.\n")]
    );
    // Each place's agreed words, or a side chosen, put together again are a text.
    let chosen: String =
        places(base, "One, mine.\n\nTwo.\n\nThree.\n", "One, theirs.\n\nTwo.\n\nThree, theirs.\n")
            .into_iter()
            .map(|place| match place {
                Place::Agreed { agreed } => agreed,
                Place::Both { theirs, .. } => theirs,
            })
            .collect();
    assert_eq!(chosen, "One, theirs.\n\nTwo.\n\nThree, theirs.\n");
}
