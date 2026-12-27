//! Notices from a terminal, with the real program: a card an agent from
//! outside adds to a board of a project one works in is a line of one's
//! inbox, listed and read by `inbox` as any line, once its kind is turned on
//! (`inbox on`; the work's news is off until chosen); which kinds are told
//! is said by `inbox kinds`, and a kind turned off tells nothing until it is
//! on again. There is no `notices` any more (card 1307).

use crate::external::{handed, invitation};
use crate::fleets::{event_after, now};
use crate::{Rig, run_in};

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_card_added_by_an_agent_is_told_in_the_inbox_of_whoever_works_in_its_project_and_a_kind_turned_off_is_not()
 {
    let rig = Rig::signed_in().await;
    let cli = brand::CLI;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    rig.run(&["apply", "std/board", "--project", "shop"]).await.ok();
    // Ada works in it: she is in one of its channels.
    rig.run(&["channel", "create", "shop-talk", "--project", "shop"]).await.ok();
    assert!(rig.run(&["inbox"]).await.ok().starts_with("nothing waits in your inbox"));
    let invited = invitation(&rig.run(&["agent", "invite", "walls", "--template", "helper"]).await.ok());
    handed(&rig.dir, &rig.url, &["agent", "join"], &invited).await.ok();
    let as_walls =
        async |args: &[&str]| run_in(&rig.dir, &rig.url, &[], &[&["--as", "walls"], args].concat()).await;

    // The work's news is told only once chosen (card 760): she turns on cards added and come to Review.
    let kinds = rig.run(&["inbox", "kinds"]).await.ok();
    assert!(
        kinds.contains("card.added  off  A card is added to a board  [from board.item.created]")
            && kinds.contains("factory.upgraded  on   A new version of the program is running")
            // What the factory tells by itself is a kind as the others, with its own switch (card 1692).
            && kinds
                .contains("memory.ended  on   A program was ended for lack of memory  [the factory's own lines]"),
        "{kinds}"
    );
    assert_eq!(rig.run(&["inbox", "on", "card.added"]).await.ok().trim(), "card.added: on for you");
    rig.run(&["inbox", "on", "card.review"]).await.ok();

    let before = now(&rig);
    as_walls(&["board", "add", "shop", "Hang", "the", "gate"]).await.ok();
    event_after(&rig, before, "inbox.told", |event| event.data["kind"] == "notice").await;
    let listed = rig.run(&["inbox"]).await.ok();
    assert!(
        listed.contains("unread  walls added “Hang the gate” to the Shop board  (card:shop-1)"),
        "{listed}"
    );
    assert!(listed.ends_with("1 unread\n"), "{listed}");
    assert_eq!(rig.run(&["inbox", "read", "--all"]).await.ok().trim(), "1 line read; 0 unread");

    let line = listed.split_whitespace().next().unwrap();
    rig.run(&["inbox", "reply", line, "Check", "the", "hinge."]).await.ok();

    // Which kinds are told, and one turned off again: the next card tells nothing, a card moved to Review still does.
    let kinds = rig.run(&["inbox", "kinds"]).await.ok();
    assert!(
        kinds.contains(
            "card.added  on   A card is added to a board  [from board.item.created]  (you chose on)"
        ),
        "{kinds}"
    );
    assert_eq!(rig.run(&["inbox", "off", "card.added"]).await.ok().trim(), "card.added: off for you");
    assert!(
        rig.run(&["inbox", "kinds"]).await.ok().contains(
            "card.added  off  A card is added to a board  [from board.item.created]  (you chose off)"
        )
    );
    as_walls(&["board", "add", "shop", "Oil", "the", "hinge"]).await.ok();
    let before = now(&rig);
    as_walls(&["board", "move", "shop-1", "review"]).await.ok();
    event_after(&rig, before, "inbox.told", |event| event.data["kind"] == "notice").await;
    let listed = rig.run(&["inbox"]).await.ok();
    assert!(
        listed.contains("walls moved “Hang the gate” to Review") && !listed.contains("Oil the hinge"),
        "{listed}"
    );
    let thread = rig.run(&["inbox", "show", line]).await.ok();
    let (first, rest) = thread.split_once("Check the hinge.").unwrap_or_else(|| panic!("{thread}"));
    assert!(
        first.contains("walls added") && rest.contains("walls moved") && first.contains("1 new"),
        "{thread}"
    );
    assert_eq!(
        rig.run(&["inbox", "usual", "card.added"]).await.ok().trim(),
        "card.added: you as it stands without a choice"
    );

    // A kind made from a terminal keeps its words and what it opens, each flag read with its value.
    rig.run(&[
        "inbox",
        "kind",
        "card.left",
        "--topic",
        "board.item.moved",
        "--fits",
        "to=backlog",
        "--whom",
        "members",
        "--says",
        "{who} put {title} back",
        "--opens",
        "card:id",
    ])
    .await
    .ok();
    let kept = rig.run(&["api", "GET", "/api/inbox/kinds"]).await.ok();
    assert!(
        kept.contains("\"says\": \"{who} put {title} back\"")
            && kept.contains("\"opens\": \"card:id\"")
            && kept.contains("\"fits\": \"to=backlog\""),
        "{kept}"
    );

    // Turned off and on again as the help writes it, `--own` after `--on` kept beside it.
    let kind = async |said: &[&str]| -> serde_json::Value {
        let asked = [&["inbox", "kind", "card.left"], said, &["--json"]].concat();
        serde_json::from_str::<serde_json::Value>(&rig.run(&asked).await.ok()).unwrap()["kind"].clone()
    };
    let off = kind(&["--off", "--not-own"]).await;
    assert_eq!((&off["told"], &off["own"]), (&false.into(), &false.into()), "{off}");
    let on = kind(&["--on", "--own"]).await;
    assert_eq!((&on["told"], &on["own"]), (&true.into(), &true.into()), "{on}");
    // And taken away, which leaves none of its name.
    let gone = rig.run(&["inbox", "kind", "card.left", "--remove"]).await.ok();
    assert_eq!(gone.trim(), "took the kind card.left away");
    let kinds = rig.run(&["inbox", "kinds"]).await.ok();
    assert!(!kinds.contains("card.left"), "{kinds}");

    // A kind made of an event nobody describes is refused, with what to do.
    let refused = rig.run(&["inbox", "kind", "nothing.here", "--topic", "nothing.said"]).await;
    assert!(refused.code != 0 && refused.err.contains("no event this factory describes"), "{}", refused.err);
    // `notices` is no command now: the inbox is where notices are.
    let gone = rig.run(&["notices"]).await;
    assert!(gone.code != 0, "{}", gone.out);
    assert!(rig.run(&["help", "inbox"]).await.ok().contains(&format!("{cli} inbox kinds [--project P]")));
}
