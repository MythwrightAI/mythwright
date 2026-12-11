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
    // Its keys of style under it, each as written, and what is wrong with one.
    let styled = "```section\nid: band\nspacing: space.8\nalign: middle\n# Tuesday\n```\n";
    rig.run(&["page", "make", "Day", "--body", styled]).await.ok();
    let listed = rig.run(&["page", "blocks", "Day", "band"]).await.ok();
    let lines: Vec<&str> = listed.lines().map(str::trim_end).collect();
    assert_eq!(
        lines,
        [
            "1  band         section    Tuesday",
            "       spacing: space.8",
            "       align: middle  (middle is no alignment: say start, centre or end.)",
        ],
        "{listed}"
    );
}

/// Card 1221 (P3): `page web` switches a page's Web page on and off, as its Details and its Design panel do; `show` says
/// it is on, and anything but `on` or `off` is refused with the usage.
#[tokio::test(flavor = "multi_thread")]
async fn a_pages_web_page_switch_is_turned_on_and_off_from_a_terminal() {
    let rig = Rig::signed_in().await;
    rig.run(&["page", "make", "Shop", "--body", "```section\nid: hero\n# Who we are\n```\n"]).await.ok();
    let plain = rig.run(&["page", "show", "Shop"]).await.ok();
    assert!(!plain.contains("web page"), "a page is a plain document until it is switched: {plain}");
    let on = rig.run(&["page", "web", "Shop", "on"]).await.ok();
    assert!(on.starts_with("web page on: drawn as a web page:"), "{on}");
    let shown = rig.run(&["page", "show", "Shop", "--json"]).await.ok();
    let read: serde_json::Value = serde_json::from_str(&shown).unwrap();
    assert_eq!(read["page"]["data"]["page_web"], true, "{shown}");
    assert!(rig.run(&["page", "show", "Shop"]).await.ok().contains("web page: on, drawn as a web page"));
    let off = rig.run(&["page", "web", "Shop", "off"]).await.ok();
    assert!(off.starts_with("web page off: a plain document:"), "{off}");
    assert!(!rig.run(&["page", "show", "Shop"]).await.ok().contains("web page"));
    let wrong = rig.run(&["page", "web", "Shop", "maybe"]).await;
    assert_ne!(wrong.code, 0);
    assert!(wrong.err.contains("web <page> on|off"), "{}", wrong.err);
    let help = rig.run(&["help", "page"]).await.ok();
    assert!(help.contains("page web <page> on | off"), "{help}");
}

/// Card 1221, P7: `page branch` makes a branch of a page (from the page, or from another branch), lists them, and
/// chooses one, the page's history naming it; `page show` says which a page has and whose a branch is.
#[tokio::test(flavor = "multi_thread")]
async fn a_pages_branches_are_made_listed_and_chosen_from_a_terminal() {
    let rig = Rig::signed_in().await;
    rig.run(&["page", "make", "Shop", "--body", "The shop as it is."]).await.ok();
    let none = rig.run(&["page", "branch", "Shop"]).await.ok();
    assert!(none.contains("Shop has no branches"), "{none}");
    let made = rig.run(&["page", "branch", "Shop", "make", "Calm"]).await.ok();
    assert!(made.contains("made the branch Calm of Shop: @-topics-"), "{made}");
    let calm = made.trim().rsplit(' ').next().unwrap().to_string();
    rig.run(&["record", "set", &calm, "body=A calm shop."]).await.ok();
    rig.run(&["page", "branch", "Shop", "make", "Bold", "--from", "Calm"]).await.ok();
    let listed = rig.run(&["page", "branch", "Shop", "list"]).await.ok();
    assert!(listed.contains("branches of Shop (2):"), "{listed}");
    assert!(listed.contains(&format!("{calm}  Calm")) && listed.contains("  Bold"), "{listed}");
    let shown = rig.run(&["page", "show", "Shop"]).await.ok();
    assert!(shown.contains(&format!("branches: Calm ({calm}), Bold (")), "{shown}");
    let shown = rig.run(&["page", "show", &calm]).await.ok();
    assert!(shown.contains("a branch of Shop (@-topics-") && shown.contains("called Calm"), "{shown}");
    let page_list = rig.run(&["page", "list"]).await.ok();
    assert!(!page_list.contains(&calm), "{page_list}");

    let chosen = rig.run(&["page", "branch", "Shop", "choose", "calm", "--trash-others"]).await.ok();
    assert!(chosen.contains("chose Calm: Shop says what it says now"), "{chosen}");
    assert!(chosen.contains("sent to the Trash: Bold"), "{chosen}");
    let shown = rig.run(&["page", "show", "Shop"]).await.ok();
    assert!(shown.contains("A calm shop."), "{shown}");
    let again = rig.run(&["page", "branch", "Shop", "choose", "Calm"]).await.ok();
    assert!(again.contains("Shop says what Calm says already: nothing changed"), "{again}");
    let refused = rig.run(&["page", "branch", "Shop", "make", "calm"]).await;
    assert_ne!(refused.code, 0);
    assert!(refused.err.contains("has a branch called `calm` already"), "{}", refused.err);
}
