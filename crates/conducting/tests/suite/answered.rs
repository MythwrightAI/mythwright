//! What the installed answer says: who looks after what is applied at the
//! top of each place, and what it keeps for the conductors alone.

use conducting::answer::Answer;
use conductor::Supervisors;
use kernel::Principal;

#[test]
fn what_is_applied_at_the_top_is_looked_after_by_its_places_conductor_until_that_one_ends() {
    let answer = Answer::default();
    assert_eq!(answer.of(Some("shop"), "std/board"), None, "nobody, before any conductor is known");
    answer.set(Some("shop"), "in-shop");
    answer.set(None, "in-factory");
    assert_eq!(answer.of(Some("shop"), "std/board").as_deref(), Some("in-shop"));
    assert_eq!(answer.of(None, "std/board").as_deref(), Some("in-factory"));
    assert_eq!(answer.of(Some("yard"), "std/board"), None);
    // A conductor is looked after by whom applies it, never by the answer.
    assert_eq!(answer.of(Some("shop"), "std/conductor"), None);
    // Ended, its place is nobody's until another is known.
    answer.ended("in-shop");
    assert_eq!(answer.of(Some("shop"), "std/board"), None);
    assert_eq!(answer.said(None).as_deref(), Some("in-factory"));
}

#[test]
fn the_key_and_the_blueprint_of_the_conductors_are_refused_anybody_else() {
    let answer = Answer::default();
    let owner = Principal::system();
    let shops = Principal::conductor(Some("shop"));
    let refused = |project, behaviour, key, principal: &Principal, top| {
        answer.refuses(project, behaviour, key, principal, (top, None)).is_some()
    };
    let over = |behaviour, principal: &Principal, there| {
        answer.refuses(Some("shop"), behaviour, "conductor", principal, (true, Some(there))).is_some()
    };
    // As each conductor is applied: at the top, under its key, as its own.
    assert!(!refused(Some("shop"), "std/conductor", "conductor", &shops, true));
    assert!(!refused(None, "std/conductor", "conductor", &Principal::conductor(None), true));
    // Anybody else, under another key, under something, or as another's: refused.
    assert!(refused(Some("shop"), "std/conductor", "conductor", &owner, true));
    assert!(refused(Some("shop"), "std/conductor", "second", &shops, true));
    assert!(refused(Some("shop"), "std/conductor", "conductor", &shops, false));
    assert!(refused(Some("yard"), "std/conductor", "conductor", &shops, true));
    assert!(refused(None, "std/conductor", "conductor", &shops, true));
    // The key is the conductors' at the top, and anybody's below.
    assert!(refused(Some("shop"), "std/board", "conductor", &owner, true));
    assert!(!refused(Some("shop"), "std/board", "conductor", &owner, false));
    assert!(!refused(Some("shop"), "std/board", "board", &owner, true));
    // What holds the key from before goes on, and keeps it from the conductor; nothing takes the conductor's.
    assert!(!over("std/agent", &owner, "std/agent@3"));
    assert!(over("std/conductor@1", &shops, "std/agent@3"));
    assert!(!over("std/conductor@1", &shops, "std/conductor@1"));
    assert!(over("std/agent", &owner, "std/conductor@1"));
}
