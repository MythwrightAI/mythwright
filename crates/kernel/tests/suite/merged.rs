//! Three texts put together a line at a time, as a topic's page saved
//! while it was changed elsewhere puts them (`kernel::merged::merge_both`):
//! the marked kind is the shaped parts' (`shaped`'s suite).

use kernel::merged::{merge, merge_both};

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
