//! A page's questions from a terminal (card 1237): `page show` prints each `decide` block with what was chosen, by
//! whom and what was commented, and `page decide` answers one, by its choice's words or its number.

use crate::external::{handed, invitation};
use crate::{Rig, run_in, scratch};

#[tokio::test(flavor = "multi_thread")]
async fn a_pages_question_is_answered_and_shown_with_its_answer_from_a_terminal() {
    let rig = Rig::signed_in().await;
    let body = "Ship it on Friday?\n\n```decide\nYes | No\n```\n\nRestart?\n\n```decide\nname: restart\nMake the change \
                | Restarting is fine\n```\n";
    rig.run(&["page", "make", "Plans", "--body", body]).await.ok();
    let shown = rig.run(&["page", "show", "Plans"]).await.ok();
    assert!(
        shown.contains("decide ship-it-on-friday: Ship it on Friday?  Yes | No  not answered yet"),
        "{shown}"
    );
    let answered =
        rig.run(&["page", "decide", "Plans", "restart", "2", "--comment", "After the freeze."]).await.ok();
    assert!(
        answered.contains("decide restart: Restart?  Make the change | [Restarting is fine]  chosen by"),
        "{answered}"
    );
    assert!(answered.contains(": After the freeze."), "{answered}");
    rig.run(&["page", "decide", "Plans", "ship-it-on-friday", "no"]).await.ok();
    let shown = rig.run(&["page", "show", "Plans"]).await.ok();
    assert!(shown.contains("Yes | [No]") && shown.contains("[Restarting is fine]"), "{shown}");
    let refused = rig.run(&["page", "decide", "Plans", "restart", "Maybe"]).await;
    assert_ne!(refused.code, 0);
    assert!(refused.err.contains("`Maybe` is no choice of `restart`"), "{}", refused.err);
}

/// Card 1290: an agent the question asks replies under it from its terminal with `--comment` and no choice, shown as
/// a comment of its own and no answer; a choice of its own on a block for people is refused in the same sentence.
#[tokio::test(flavor = "multi_thread")]
async fn an_asked_agent_replies_under_a_question_from_a_terminal_and_never_chooses_for_a_person() {
    let rig = Rig::signed_in().await;
    let body =
        "Restart?\n\n```decide\nname: restart\nMake the change | Restarting is fine\nasks: @walls\n```\n";
    rig.run(&["page", "make", "Plans", "--body", body]).await.ok();
    let home = scratch("walls-decide");
    let invited = invitation(&rig.run(&["agent", "invite", "walls", "--template", "helper"]).await.ok());
    handed(&home, &rig.url, &["agent", "join"], &invited).await.ok();
    let walls = |args: &'static [&'static str]| run_in(&home, &rig.url, &[], args);
    let refused = walls(&["--as", "walls", "page", "decide", "Plans", "restart", "1"]).await;
    assert_ne!(refused.code, 0, "{}", refused.out);
    assert!(refused.err.contains("an agent never answers for a person"), "{}", refused.err);
    let replied =
        walls(&["--as", "walls", "page", "decide", "Plans", "restart", "--comment", "Restart: it is safer."])
            .await
            .ok();
    assert!(replied.contains("Make the change | Restarting is fine  not answered yet"), "{replied}");
    assert!(replied.contains("\n    walls (agent): Restart: it is safer."), "{replied}");
    let shown = rig.run(&["page", "show", "Plans"]).await.ok();
    assert!(shown.contains("walls (agent): Restart: it is safer."), "{shown}");
}

/// Card 1221: `page blocks` lists a page's layout blocks with their ids, kinds and first words, one inside another
/// under it, and shows one by its id.
#[tokio::test(flavor = "multi_thread")]
async fn a_pages_layout_blocks_are_listed_by_their_ids_from_a_terminal() {
    let rig = Rig::signed_in().await;
    let body = "```section\nid: hero\n# Who we are\n```\n\n````columns\n## Fast\n---\n## Cheap\n```button\nid: start\n\
                text: Start\nto: /pricing\n```\n````\n";
    rig.run(&["page", "make", "Shop", "--body", body]).await.ok();
    let listed = rig.run(&["page", "blocks", "Shop"]).await.ok();
    let lines: Vec<&str> = listed.lines().map(str::trim_end).collect();
    assert_eq!(
        lines,
        [
            "  1  hero         section    Who we are",
            "  2  -            columns    Fast",
            "  3    start        button     Start",
        ],
        "{listed}"
    );
    let one = rig.run(&["page", "blocks", "Shop", "start"]).await.ok();
    assert_eq!(one.trim(), "3    start        button     Start");
    let refused = rig.run(&["page", "blocks", "Shop", "nothing"]).await;
    assert_ne!(refused.code, 0);
    assert!(refused.err.contains("has no block `nothing`"), "{}", refused.err);
}
