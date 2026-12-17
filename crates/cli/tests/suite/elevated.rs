//! Elevated access from the terminal (`people::elevated`, `cli::elevated`):
//! a command refused for want of it asked again, elevated for that request
//! alone by proving this machine's data folder, and saying so; `elevate`
//! elevating the terminal's session for the factory's minutes, `whoami`
//! saying how long is left and `elevate --end` ending it; and `elevations`
//! the record.

use crate::Rig;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_command_that_needs_elevated_access_is_asked_again_elevated_for_itself_and_says_so() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    let trusted = rig.run(&["project", "trust", "shop"]).await;
    assert_eq!(trusted.code, 0, "{}\n{}", trusted.out, trusted.err);
    assert!(trusted.out.contains("`shop` is trusted"), "{}", trusted.out);
    assert!(
        trusted.err.contains("elevated for this command, proved by this machine's data folder"),
        "{}",
        trusted.err
    );
    // Nothing is left elevated by it.
    let who = rig.run(&["whoami"]).await.ok();
    assert!(who.contains("once elevated: elevated"), "{who}");
    assert!(!who.contains("elevated for"), "{who}");
    // What needs nothing of it says nothing of it.
    let listed = rig.run(&["project", "list"]).await;
    assert_eq!((listed.code, listed.err.as_str()), (0, ""), "{}", listed.err);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn elevate_elevates_the_terminal_for_the_factorys_minutes_and_end_ends_it() {
    let rig = Rig::signed_in().await;
    let made = rig.run(&["elevate"]).await.ok();
    assert!(made.contains("elevated for 10m, proved by this machine's data folder"), "{made}");
    let who = rig.run(&["whoami"]).await.ok();
    assert!(who.contains("elevated for 10m more"), "{who}");
    // While it lasts nothing is asked again.
    let trusted = rig.run(&["group", "make", "deploys"]).await;
    assert_eq!(trusted.code, 0, "{}\n{}", trusted.out, trusted.err);
    assert!(!trusted.err.contains("elevated for this command"), "{}", trusted.err);
    assert!(rig.run(&["elevate", "--end"]).await.ok().contains("elevated access ended"));
    assert!(rig.run(&["elevate", "--end"]).await.ok().contains("nothing was elevated"));

    let record = rig.run(&["elevations"]).await.ok();
    assert!(record.contains("data folder") && record.contains("ended"), "{record}");
    assert!(record.contains("POST /api/groups"), "{record}");
}
