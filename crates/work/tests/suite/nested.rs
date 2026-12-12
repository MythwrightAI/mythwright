//! Which kinds of card a board lets be part of which (`work::nested`,
//! card 1032), and what is said where a change would go against it.

use std::collections::BTreeMap;

use work::nested::{Kind, down_refused, either, may, rule_said, up_refused};

/// A board's kinds: `task` may be part of `feature` and `bug`; the
/// others are held to no rule; `chore` names only a kind taken away.
fn kinds() -> BTreeMap<String, Kind> {
    let kind = |title: &str, parents: &[&str]| Kind {
        title: title.into(),
        parents: parents.iter().map(|one| one.to_string()).collect(),
    };
    BTreeMap::from([
        ("feature".to_string(), kind("Feature", &[])),
        ("bug".to_string(), kind("Bug", &[])),
        ("epic".to_string(), kind("Epic", &[])),
        ("task".to_string(), kind("Task", &["feature", " bug ", ""])),
        ("chore".to_string(), kind("Chore", &["gone"])),
    ])
}

#[test]
fn a_kind_that_names_parents_holds_its_cards_to_them_and_one_that_names_none_holds_them_to_nothing() {
    let all = kinds();
    let kinds = |id: &str| all.get(id).cloned();
    // The card's kind, its parent's kind, and whether it may be part of it.
    type Case = (Option<&'static str>, Option<&'static str>, bool);
    let cases: [Case; 9] = [
        (Some("task"), Some("feature"), true),
        (Some("task"), Some("bug"), true),
        (Some("task"), Some("epic"), false),
        (Some("task"), None, false),
        // No rule: a kind that says no parents, or a card of no kind or of a kind no longer there.
        (Some("feature"), Some("epic"), true),
        (None, Some("epic"), true),
        (Some("gone"), Some("epic"), true),
        // A rule that names only kinds taken away is none.
        (Some("chore"), Some("epic"), true),
        (Some("epic"), None, true),
    ];
    for (kind, parent, expected) in cases {
        assert_eq!(may(kind, parent, &kinds), expected, "{kind:?} part of {parent:?}");
    }
}

#[test]
fn a_change_against_the_hierarchy_is_refused_naming_the_rule_and_what_to_do() {
    let all = kinds();
    let kinds = |id: &str| all.get(id).cloned();
    assert_eq!(either(&[]), "");
    assert_eq!(either(&["Feature".into(), "Bug".into(), "Issue".into()]), "Feature, Bug or Issue");
    assert_eq!(
        rule_said(&all["task"], &kinds),
        "a card of type Task may be part of only a card of type Feature or Bug"
    );
    assert_eq!(
        up_refused(("shop-3", Some("task")), ("shop-2", Some("epic")), &kinds).unwrap(),
        "shop-3 cannot be part of shop-2: a card of type Task may be part of only a card of type Feature or Bug \
         (the board's hierarchy of card types), and shop-2 is of type Epic. Make it part of one of those, or \
         change what Task may be part of in the board's settings"
    );
    let untyped = up_refused(("shop-3", Some("task")), ("shop-2", None), &kinds).unwrap();
    assert!(untyped.contains("and shop-2 is of no type."), "{untyped}");
    assert_eq!(up_refused(("shop-3", Some("task")), ("shop-2", Some("feature")), &kinds), None);
    assert_eq!(
        down_refused(("shop-2", Some("epic")), ("shop-3", Some("task")), &kinds).unwrap(),
        "shop-2 cannot be of type Epic while shop-3 is part of it: a card of type Task may be part of only a card \
         of type Feature or Bug (the board's hierarchy of card types). Take shop-3 out of it first, or change what \
         Task may be part of in the board's settings"
    );
    assert_eq!(down_refused(("shop-2", Some("bug")), ("shop-3", Some("task")), &kinds), None);
    assert_eq!(down_refused(("shop-2", Some("epic")), ("shop-3", None), &kinds), None);
}
