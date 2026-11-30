use shaped::merged::{diff, has_conflicts, merge};

const BASE: &str = "one\ntwo\nthree\nfour\nfive\n";

#[test]
fn a_change_on_one_side_alone_is_taken_whichever_side_made_it() {
    let theirs = "one\nTWO\nthree\nfour\nfive\n";
    let new = "one\ntwo\nthree\nfour\nFIVE\n";
    let merged = merge(BASE, theirs, new);
    assert_eq!(merged.text, "one\nTWO\nthree\nfour\nFIVE\n");
    assert_eq!(merged.conflicts, 0);
    assert!(!has_conflicts(&merged.text));
}

#[test]
fn the_same_change_on_both_sides_is_taken_once() {
    let both = "one\ntwo\n3\nfour\nfive\n";
    let merged = merge(BASE, both, both);
    assert_eq!(merged.text, both);
    assert_eq!(merged.conflicts, 0);
}

#[test]
fn changes_that_meet_are_both_kept_and_marked_with_what_they_began_from() {
    let theirs = "one\ntwo\nmine\nfour\nfive\n";
    let new = "one\ntwo\nshipped\nfour\nfive\n";
    let merged = merge(BASE, theirs, new);
    assert_eq!(merged.conflicts, 1);
    assert_eq!(
        merged.text,
        "one\ntwo\n<<<<<<< yours\nmine\n||||||| as it shipped before\nthree\n=======\nshipped\n>>>>>>> as it ships now\nfour\nfive\n"
    );
    assert!(has_conflicts(&merged.text));
}

#[test]
fn lines_added_at_the_same_place_differently_meet() {
    let merged = merge("a\nb\n", "a\nmine\nb\n", "a\nnew\nb\n");
    assert_eq!(merged.conflicts, 1);
    assert!(merged.text.starts_with("a\n<<<<<<< yours\nmine\n"), "{}", merged.text);
}

#[test]
fn lines_added_and_taken_away_apart_from_each_other_both_come_through() {
    let theirs = "zero\none\ntwo\nthree\nfour\nfive\n";
    let new = "one\ntwo\nthree\nfive\nsix\n";
    let merged = merge(BASE, theirs, new);
    assert_eq!(merged.text, "zero\none\ntwo\nthree\nfive\nsix\n");
    assert_eq!(merged.conflicts, 0);
}

#[test]
fn a_last_line_without_its_end_is_put_together_as_it_is() {
    let merged = merge("a\nb", "a\nb", "a\nc");
    assert_eq!(merged.text, "a\nc");
    let merged = merge("a\nb", "a\nmine", "a\nc");
    assert_eq!(merged.conflicts, 1);
    assert!(
        merged.text.contains("mine\n||||||| as it shipped before\nb\n=======\nc\n>>>>>>>"),
        "{}",
        merged.text
    );
}

#[test]
fn a_diff_says_each_change_with_three_lines_about_it() {
    let new = "one\ntwo\nthree\nFOUR\nfive\n";
    assert_eq!(
        diff(BASE, new, "before", "after"),
        "--- before\n+++ after\n@@ -1,5 +1,5 @@\n one\n two\n three\n-four\n+FOUR\n five\n"
    );
    assert_eq!(diff(BASE, BASE, "before", "after"), "");
}

#[test]
fn changes_far_apart_are_pieces_of_their_own() {
    let base: String = (1..=20).map(|n| format!("{n}\n")).collect();
    let new: String = (1..=20)
        .map(|n| match n {
            2 => "two\n".to_string(),
            19 => "nineteen\n".to_string(),
            n => format!("{n}\n"),
        })
        .collect();
    let said = diff(&base, &new, "a", "b");
    assert_eq!(said.matches("@@ ").count(), 2, "{said}");
    assert!(said.contains("@@ -1,5 +1,5 @@\n 1\n-2\n+two\n"), "{said}");
    assert!(said.contains("@@ -16,5 +16,5 @@\n 16\n 17\n 18\n-19\n+nineteen\n 20\n"), "{said}");
}

#[test]
fn a_diff_of_lines_only_added_says_where_they_go() {
    assert_eq!(diff("", "a\n", "x", "y"), "--- x\n+++ y\n@@ -0,0 +1,1 @@\n+a\n");
    assert_eq!(diff("a\n", "", "x", "y"), "--- x\n+++ y\n@@ -1,1 +0,0 @@\n-a\n");
}
