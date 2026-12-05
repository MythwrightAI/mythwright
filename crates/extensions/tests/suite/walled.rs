//! What is said of a failed turn whose program ran behind a wall: that the
//! wall may be why, only where what the program said leaves that open.

use extensions::walled::{hint, may_be_the_walls};

#[test]
fn a_wall_may_be_why_a_program_failed_unless_it_said_a_reason_no_wall_is() {
    for (said, may) in [
        ("cannot find my settings", true),
        ("open /home/ada/.cache/thing: permission denied", true),
        ("`agent` ended (exit status: 3) without a result", true),
        ("You have hit your spend limit. It resets at 5pm.", false),
        ("Rate limit reached for requests", false),
        ("You exceeded your current quota, please check your plan and billing details.", false),
        ("Credit balance is too low", false),
        ("Not logged in · Please run /login", false),
        ("Invalid API key · Fix external API key", false),
        ("401 Unauthorized: authentication failed", false),
        ("Please sign in again.", false),
    ] {
        assert_eq!(may_be_the_walls(said), may, "{said}");
    }
}

#[test]
fn the_wall_is_named_beside_a_failure_only_where_it_may_be_why_and_the_program_ended_by_itself() {
    let named = |said: &str, walled: bool, code: Option<i32>| {
        hint(said.to_string(), walled, code).contains("help wall")
    };
    assert!(named("cannot find my settings", true, Some(3)));
    assert!(!named("You have hit your spend limit.", true, Some(1)), "a reason no wall is, said alone");
    assert!(!named("cannot find my settings", false, Some(3)), "no wall");
    assert!(!named("cannot find my settings", true, None), "stopped, not ended by itself");
    assert_eq!(hint("Please sign in again.".into(), true, Some(1)), "Please sign in again.");
}
