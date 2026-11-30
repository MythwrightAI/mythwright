//! A project's fleet made to report in a channel there is, shared with
//! another's, from the terminal (`project create --channel`), and moved
//! between channels (`fleet channel`).

use crate::Rig;

#[tokio::test]
async fn a_project_made_with_a_channel_reports_there_and_a_fleet_is_moved_and_back_from_the_terminal() {
    let rig = Rig::signed_in().await;
    rig.run(&["channel", "create", "self-education"]).await.ok();
    let made = rig.run(&["project", "create", "statistics", "--channel", "self-education"]).await.ok();
    assert!(
        made.contains(
            "Its fleet reports in #self-education, which it shares, and it has no channel of its own"
        ),
        "{made}"
    );
    let listed = rig.run(&["channel", "list"]).await.ok();
    assert!(listed.contains("#self-education") && !listed.contains("#statistics"), "{listed}");
    let said = rig.run(&["fleet", "channel", "statistics"]).await.ok();
    assert_eq!(said.trim_end(), "`statistics`'s fleet reports in #self-education");
    let read = rig.run(&["read", "self-education"]).await.ok();
    assert!(read.contains(" · statistics] The fleet for statistics is up."), "{read}");

    // Another, of its own channel, moved there and back.
    rig.run(&["project", "create", "physics"]).await.ok();
    let own = rig.run(&["fleet", "channel", "physics"]).await.ok();
    assert!(own.starts_with("`physics`'s fleet reports in its own channel"), "{own}");
    let moved = rig.run(&["fleet", "channel", "physics", "#self-education"]).await.ok();
    assert_eq!(
        moved.trim_end(),
        "`physics`'s fleet reports in #self-education now, and its agents are there"
    );
    let again = rig.run(&["fleet", "channel", "physics", "self-education"]).await.ok();
    assert_eq!(again.trim_end(), "`physics`'s fleet reports in #self-education already");
    let back = rig.run(&["fleet", "channel", "physics", "--own"]).await.ok();
    assert_eq!(back.trim_end(), "`physics`'s fleet reports in its own channel now, and its agents are there");

    // What cannot be is said, and nothing is made.
    let refused = rig.run(&["project", "create", "depot", "--channel", "nonesuch"]).await;
    assert!(refused.code != 0 && refused.err.contains("there is no channel #nonesuch"), "{}", refused.err);
    let refused = rig.run(&["project", "create", "depot", "--bare", "--channel", "self-education"]).await;
    assert!(refused.code != 0 && refused.err.contains("`--bare` gives it none"), "{}", refused.err);
    assert!(!rig.run(&["project", "list"]).await.ok().contains("depot"));
    let told = rig.run(&["help", "project"]).await.ok();
    assert!(told.contains("[--channel C]"), "{told}");
}
