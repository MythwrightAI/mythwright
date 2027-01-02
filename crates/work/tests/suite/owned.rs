//! A place held by a name is whoever asked for it (card 1645, decision
//! 0052): what a pool takes of a word of such a place, by who said it and
//! who asked for it, and what it keeps of who asked (`work::pool`).

use serde_json::json;
use work::pool::{Came, Owners, heeded, kept_owners, nobodys, whose};

fn owners(all: &[(&str, &str)]) -> Owners {
    all.iter().map(|(name, by)| (name.to_string(), by.to_string())).collect()
}

#[test]
fn a_name_is_asked_for_again_or_given_back_only_by_whoever_asked_for_it_or_what_it_started() {
    for came in [Came::Asked("key:shop-1"), Came::GaveBack("key:shop-1")] {
        // The stage that asked, or the work it started (`under`).
        assert_eq!(heeded(came, Some("stage"), Some("stage"), true), came);
        assert_eq!(heeded(came, Some("work"), Some("stage"), true), came);
        // Something applied apart that may say the topic.
        assert_eq!(heeded(came, Some("apart"), Some("stage"), false), Came::Nothing);
        // Nobody: said from outside.
        assert_eq!(heeded(came, None, Some("stage"), false), Came::Nothing);
    }
}

#[test]
fn an_instance_speaks_for_its_own_place_and_nothing_else_comes_of_who_asked() {
    for came in [Came::Asked("round"), Came::GaveBack("round"), Came::Ended("stage"), Came::Nothing] {
        assert_eq!(heeded(came, Some("round"), None, false), came);
    }
}

#[test]
fn an_old_name_is_bound_to_the_stage_that_asks_again() {
    // The owner check alone cannot decide this. The block checks the tree too.
    for came in [Came::Asked("key:shop-1"), Came::GaveBack("key:shop-1")] {
        assert_eq!(heeded(came, Some("stage"), None, false), came);
        assert_eq!(heeded(came, None, None, false), came);
    }
    let held = vec!["key:shop-1".to_string()];
    let kept = kept_owners(Owners::new(), Came::Asked("key:shop-1"), Some("stage"), &held, &[]);
    assert_eq!(kept, owners(&[("key:shop-1", "stage")]));
}

#[test]
fn who_asked_for_a_name_is_kept_while_it_holds_or_waits_and_is_not_changed_by_an_ask_from_under_it() {
    let (held, waiting) = (vec!["key:shop-1".to_string()], vec!["key:shop-2".to_string()]);
    let before = owners(&[("key:shop-1", "stage"), ("key:shop-9", "stage")]);
    // The work under the stage asks again for the card's place: it is still the stage's. What holds and waits
    // for nothing is not kept.
    let kept = kept_owners(before.clone(), Came::Asked("key:shop-1"), Some("work"), &held, &waiting);
    assert_eq!(kept, owners(&[("key:shop-1", "stage")]));
    let kept = kept_owners(before, Came::Asked("key:shop-2"), Some("other"), &held, &waiting);
    assert_eq!(kept, owners(&[("key:shop-1", "stage"), ("key:shop-2", "other")]));
    // An instance asking for its own place is no name, and kept as nobody's.
    let kept = kept_owners(Owners::new(), Came::Asked("round"), Some("round"), &["round".to_string()], &[]);
    assert!(kept.is_empty());
}

#[test]
fn a_place_given_by_a_name_says_whose_it_is_and_one_given_to_an_instance_or_nobodys_name_says_nothing_more() {
    let granted = vec![
        json!({ "to": "key:shop-1", "as": "shop-1", "waited": true }),
        json!({ "to": "round", "as": "", "waited": false }),
        json!({ "to": "key:shop-2", "as": "shop-2", "waited": true }),
    ];
    let said = whose(granted, &owners(&[("key:shop-1", "stage")]));
    assert_eq!(said[0], json!({ "to": "key:shop-1", "as": "shop-1", "waited": true, "for": "stage" }));
    assert_eq!(said[1], json!({ "to": "round", "as": "", "waited": false }));
    assert_eq!(said[2], json!({ "to": "key:shop-2", "as": "shop-2", "waited": true }));
}

#[test]
fn whoever_is_refused_a_name_is_told_once_when_it_is_free_and_not_while_it_is_held() {
    use work::pool::{Refused, refusals};
    let held = vec!["key:shop-1".to_string()];
    // Refused, twice by the same stage: kept once, and nobody told while the name is held.
    let (kept, freed) = refusals(Refused::new(), Some(("key:shop-1", "stage")), &held, &[]);
    let (kept, freed_again) = refusals(kept, Some(("key:shop-1", "stage")), &held, &[]);
    assert!(freed.is_empty() && freed_again.is_empty());
    assert_eq!(kept.get("key:shop-1"), Some(&vec!["stage".to_string()]));
    // The name is free: the stage is told, once, and nothing is kept of it.
    let (kept, freed) = refusals(kept, None, &[], &[]);
    assert_eq!(freed, vec![json!({ "to": "stage", "as": "shop-1" })]);
    assert!(kept.is_empty());
    let (_, freed) = refusals(kept, None, &[], &[]);
    assert!(freed.is_empty());
}

#[test]
fn a_name_a_pool_keeps_with_nobody_known_to_have_asked_for_it_is_nobodys_until_it_is_given_back() {
    let (held, waiting) = (vec!["key:shop-1".to_string()], vec!["key:shop-2".to_string()]);
    for name in ["key:shop-1", "key:shop-2"] {
        assert!(nobodys(Came::Asked(name), None, &held, &waiting));
        // Asked for by something of another tree, it is bound to nobody: what asked first is heard still.
        assert!(kept_owners(Owners::new(), Came::Asked(name), None, &held, &waiting).is_empty());
        assert!(nobodys(Came::GaveBack(name), None, &held, &waiting));
        for came in [Came::Asked(name), Came::GaveBack(name)] {
            assert!(!nobodys(came, Some("stage"), &held, &waiting));
        }
    }
    // A name the pool keeps nothing of is whoever's asks for it.
    assert!(!nobodys(Came::Asked("key:shop-3"), None, &held, &waiting));
    // Nor is an instance's own place, which is its own.
    assert!(!nobodys(Came::Asked("round"), None, &["round".to_string()], &[]));
}

#[test]
fn no_empty_refusal_list_is_kept_for_a_name_still_held_or_waiting() {
    use work::pool::{Refused, refusals};
    let before = Refused::from([("key:x".into(), vec![]), ("key:y".into(), vec![])]);
    let (kept, freed) = refusals(before, None, &["key:x".into()], &["key:y".into()]);
    assert!(kept.is_empty() && freed.is_empty());
}

#[test]
fn a_withdrawal_only_removes_the_owners_request_and_rejoining_goes_to_the_tail() {
    use work::pool::{Order, turn};
    let held = vec!["key:a".to_owned()];
    let waiting = vec!["key:a".to_owned(), "key:b".to_owned()];
    let cancel = Came::Withdrew("key:a");
    assert_eq!(heeded(cancel, Some("other"), Some("owner"), false), Came::Nothing);
    assert!(nobodys(cancel, None, &held, &waiting));
    let (held, waiting, given) = turn(held, waiting, cancel, 1, true, Order::First);
    assert_eq!(held, ["key:a"]);
    assert_eq!(waiting, ["key:b"]);
    assert!(given.is_empty());
    let (held, waiting, _) = turn(held, waiting, Came::Asked("key:a"), 1, true, Order::First);
    let (_, waiting, given) = turn(held, waiting, Came::GaveBack("key:a"), 1, true, Order::First);
    assert_eq!(given, ["key:b"]);
    assert_eq!(waiting, ["key:a"]);
}
