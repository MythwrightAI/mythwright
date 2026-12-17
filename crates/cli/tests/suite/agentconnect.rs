//! An external agent connected (`agent connect`; card 1154, E2 of `docs/design/external-agents.md`), with the real
//! program: what waited printed first, a heading for each place, and then each line as it is told, asked for alone
//! and printed once; across a restart of the daemon what was told meanwhile printed once; a line printed and not read
//! printed again at the next connect; and a person told to follow their own inbox. (`connected.rs` is smart
//! connect's.)

use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::external::{handed, invitation};
use crate::fleets::{event_after, now};
use crate::followed::Following;
use crate::{Rig, run_in, scratch};

/// `walls`, invited into `shop` holding what `invite` says beside it, and joined from a home of its own: that home.
async fn walls(rig: &Rig, label: &str, holds: &[&str]) -> PathBuf {
    let home = scratch(label);
    let invite = [&["agent", "invite", "walls", "--project", "shop"][..], holds].concat();
    let invited = invitation(&rig.run(&invite).await.ok());
    handed(&home, &rig.url, &["agent", "join"], &invited).await.ok();
    home
}

/// Says `words` in `channel` as the owner, and waits for walls's box to be told something.
async fn named(rig: &Rig, channel: &str, words: &[&str]) {
    let before = now(rig);
    rig.run(&[&["post", channel][..], words].concat()).await.ok();
    event_after(rig, before, "inbox.told", |event| event.data["owner"] == "agent:walls").await;
}

/// Gives `card` to walls as the owner, and waits for its box to be told of it.
async fn give(rig: &Rig, card: &str) {
    let before = now(rig);
    rig.run(&["board", "give", card, "walls"]).await.ok();
    event_after(rig, before, "inbox.told", |event| event.data["about"] == card).await;
}

/// Connects walls from `home`, printing as `--json` where `json`.
fn connect(rig: &Rig, home: &Path, json: bool) -> Following {
    let args: &[&str] = if json {
        &["--as", "walls", "agent", "connect", "--json"]
    } else {
        &["--as", "walls", "agent", "connect"]
    };
    Following::start(home, &rig.url, args)
}

/// Asks the connected program to stop, and sees it end well; elsewhere it is ended.
async fn ended(mut following: Following) {
    #[cfg(unix)]
    {
        crate::daemon::signal(following.child.id().unwrap(), "-TERM");
        let ended = crate::soon("the agent connected to end", following.child.wait()).await.unwrap();
        assert_eq!(ended.code(), Some(0));
    }
    #[cfg(not(unix))]
    following.child.kill().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_agent_connecting_is_printed_what_waited_by_place_and_then_each_line_as_it_is_told() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "shop"]).await.ok();
    rig.run(&["channel", "create", "general"]).await.ok();
    let home = walls(&rig, "walls-connect", &["--template", "helper"]).await;
    named(&rig, "general", &["@walls", "hang", "the", "gate"]).await;
    rig.run(&["board", "add", "shop", "Oil", "the", "latch"]).await.ok();
    give(&rig, "shop-1").await;
    named(&rig, "general", &["@walls", "and", "paint", "it"]).await;

    // What waited, by place, the places and their lines oldest first: the channel, then the card, where it is.
    let mut walls = connect(&rig, &home, false);
    assert_eq!(walls.next().await, "#general");
    let gate = walls.next().await;
    assert!(
        gate.starts_with("  inb_") && gate.ends_with("unread  #general  [Ada] @walls hang the gate"),
        "{gate}"
    );
    let paint = walls.next().await;
    assert!(paint.starts_with("  inb_") && paint.ends_with("[Ada] @walls and paint it"), "{paint}");
    assert_eq!(walls.next().await, "shop-1 · Oil the latch");
    let card = walls.next().await;
    assert!(
        card.starts_with("  inb_") && card.ends_with("unread  Ada gave you shop-1  (in backlog)"),
        "{card}"
    );

    // Then each line as it is told, a line each, and nothing printed before again.
    rig.run(&["post", "general", "@walls", "the", "gate", "swings"]).await.ok();
    let told = walls.next().await;
    assert!(
        told.starts_with("inb_") && told.ends_with("unread  #general  [Ada] @walls the gate swings"),
        "{told}"
    );
    rig.run(&["board", "add", "shop", "Hang", "the", "door"]).await.ok();
    rig.run(&["board", "give", "shop-2", "walls"]).await.ok();
    let given = walls.next().await;
    assert!(given.ends_with("unread  Ada gave you shop-2  (in backlog)"), "{given}");
    ended(walls).await;
    let _ = std::fs::remove_dir_all(&home);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_person_asking_to_connect_is_told_to_follow_their_inbox() {
    let rig = Rig::signed_in().await;
    let refused = rig.run(&["agent", "connect"]).await;
    assert!(refused.code != 0, "{}", refused.out);
    assert!(refused.err.contains("only an external agent is answered what waits for it"), "{}", refused.err);
    assert!(refused.err.contains("inbox --follow"), "{}", refused.err);
    assert!(refused.out.is_empty(), "{}", refused.out);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn asked_with_waiting_an_agent_is_printed_what_waited_and_it_ends_never_connected() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "shop"]).await.ok();
    rig.run(&["channel", "create", "general"]).await.ok();
    let home = walls(&rig, "walls-waiting", &["--template", "helper"]).await;
    let waiting = |json: bool| {
        let (home, url) = (home.clone(), rig.url.clone());
        async move {
            let args: &[&str] = match json {
                true => &["--as", "walls", "agent", "connect", "--waiting", "--json"],
                false => &["--as", "walls", "agent", "connect", "--waiting"],
            };
            let ran = run_in(&home, &url, &[], args).await;
            assert_eq!(ran.code, 0, "{}{}", ran.out, ran.err);
            ran
        }
    };

    // Nothing waits: said, and nothing printed where the lines go.
    let nothing = waiting(false).await;
    assert!(nothing.out.is_empty(), "{}", nothing.out);
    assert!(nothing.err.contains("nothing waits for you"), "{}", nothing.err);

    // What waited, by place as connecting prints it, and then it ends.
    named(&rig, "general", &["@walls", "hang", "the", "gate"]).await;
    let waited = waiting(false).await;
    let lines: Vec<&str> = waited.out.lines().collect();
    assert_eq!(lines.len(), 2, "{}", waited.out);
    assert_eq!(lines[0], "#general");
    assert!(
        lines[1].starts_with("  inb_") && lines[1].ends_with("[Ada] @walls hang the gate"),
        "{}",
        waited.out
    );
    assert!(waited.err.contains("1 line waits for you"), "{}", waited.err);

    // As objects, a line each; nothing was marked read, so it is printed again.
    let json = waiting(true).await;
    let printed: Vec<Value> = json.out.lines().map(|line| serde_json::from_str(line).unwrap()).collect();
    assert_eq!(printed.len(), 1, "{}", json.out);
    assert_eq!(
        (&printed[0]["words"], &printed[0]["called"]),
        (&"@walls hang the gate".into(), &"#general".into())
    );

    // It opened no stream: the agent was never connected by it, and having asked, it is working (card 1490).
    let listed = rig.run(&["agent", "list"]).await.ok();
    let line = listed.lines().find(|line| line.starts_with("walls")).unwrap_or_default();
    assert!(line.contains("joined, working"), "{listed}");

    // A person asking is told to read their own inbox, as connecting is.
    let refused = rig.run(&["agent", "connect", "--waiting"]).await;
    assert!(refused.code != 0 && refused.err.contains("inbox --follow"), "{}", refused.err);
    let _ = std::fs::remove_dir_all(&home);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_line_printed_and_not_read_is_printed_again_at_the_next_connect() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "shop"]).await.ok();
    rig.run(&["channel", "create", "general"]).await.ok();
    let home = walls(&rig, "walls-again", &["--template", "helper"]).await;
    named(&rig, "general", &["@walls", "hang", "the", "gate"]).await;

    let mut first = connect(&rig, &home, true);
    let printed = first.next_json().await;
    assert_eq!((&printed["words"], &printed["called"]), (&"@walls hang the gate".into(), &"#general".into()));
    first.child.kill().await.unwrap();

    // Connected again, it is printed again: nothing was marked read.
    let mut again = connect(&rig, &home, true);
    let reprinted = again.next_json().await;
    assert_eq!(reprinted["id"], printed["id"], "{reprinted}");
    again.child.kill().await.unwrap();

    // Read, it is not: what is printed first at the next connect is the next line told.
    let id = printed["id"].as_str().unwrap();
    run_in(&home, &rig.url, &[], &["--as", "walls", "inbox", "read", id]).await.ok();
    named(&rig, "general", &["@walls", "oil", "the", "latch"]).await;
    let mut third = connect(&rig, &home, true);
    let next = third.next_json().await;
    assert_eq!(next["words"], "@walls oil the latch", "{next}");
    ended(third).await;
    let _ = std::fs::remove_dir_all(&home);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn each_line_told_while_connected_is_asked_for_alone_and_printed_once() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "shop"]).await.ok();
    rig.run(&["channel", "create", "general"]).await.ok();
    rig.run(&["board", "add", "shop", "Hang", "the", "gate"]).await.ok();
    // It reads the channels and not the board: a card given to it is told, and passed over.
    let home = walls(&rig, "walls-alone", &["--scope", "inbox", "--scope", "channels"]).await;
    let mut walls = connect(&rig, &home, true);
    rig.run(&["post", "general", "@walls", "first"]).await.ok();
    assert_eq!(walls.next_json().await["words"], "@walls first");
    give(&rig, "shop-1").await;
    rig.run(&["post", "general", "@walls", "second"]).await.ok();
    assert_eq!(walls.next_json().await["words"], "@walls second", "the card it may not read is not printed");

    // Given the board, the card's line is listed from then; but it says nothing of being told, so what is printed
    // next is the next line told, asked for alone, and not the box read whole again.
    rig.run(&["agent", "add", "walls", "--scope", "inbox", "--scope", "channels", "--scope", "board"])
        .await
        .ok();
    rig.run(&["post", "general", "@walls", "third"]).await.ok();
    assert_eq!(walls.next_json().await["words"], "@walls third");
    // A conversation is one line, printed again each time it is told, and once each time.
    rig.run(&["to", "walls", "--subject", "plans", "the", "fence", "next"]).await.ok();
    let written = walls.next_json().await;
    assert_eq!((&written["kind"], &written["count"]), (&"message".into(), &1.into()), "{written}");
    let conversation = written["place"].as_str().unwrap().to_string();
    rig.run(&["post", &conversation, "and", "the", "post"]).await.ok();
    let again = walls.next_json().await;
    assert_eq!(
        (&again["id"], &again["count"], &again["words"]),
        (&written["id"], &2.into(), &"and the post".into())
    );
    rig.run(&["post", "general", "@walls", "fourth"]).await.ok();
    assert_eq!(walls.next_json().await["words"], "@walls fourth");
    walls.child.kill().await.unwrap();

    // At the next connect the card is among what waited, with the rest: the channel's lines, then the card's, then
    // the conversation's, each place where its oldest line is.
    let mut next = connect(&rig, &home, true);
    let mut waited: Vec<Value> = Vec::new();
    for _ in 0..6 {
        waited.push(next.next_json().await);
    }
    let said: Vec<&str> = waited.iter().map(|line| line["words"].as_str().unwrap_or_default()).collect();
    assert_eq!(
        said,
        [
            "@walls first",
            "@walls second",
            "@walls third",
            "@walls fourth",
            "Ada gave you shop-1",
            "and the post"
        ],
        "{waited:?}"
    );
    assert_eq!(
        (&waited[4]["kind"], &waited[4]["settled"]),
        (&"given".into(), &false.into()),
        "{}",
        waited[4]
    );
    ended(next).await;
    let _ = std::fs::remove_dir_all(&home);
}

/// Unix's: the daemon is a process of its own here, stopped by a signal and started again where it was
/// (`daemon.rs`).
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_agent_connected_across_a_restart_is_printed_what_was_told_meanwhile_once() {
    use crate::daemon::Daemon;

    let mut daemon = Daemon::start("serve").await;
    daemon
        .run(&["register", "--email", "ada@example.com", "--name", "Ada", "--password", "correct horse"])
        .await
        .ok();
    daemon.run(&["channel", "create", "general"]).await.ok();
    let home = scratch("walls-restart");
    let invited = invitation(&daemon.run(&["agent", "invite", "walls", "--template", "helper"]).await.ok());
    handed(&home, &daemon.url, &["agent", "join"], &invited).await.ok();
    daemon.run(&["post", "general", "@walls", "before", "it", "connected"]).await.ok();
    let mut walls = Following::start(&home, &daemon.url, &["--as", "walls", "agent", "connect", "--json"]);
    assert_eq!(walls.next_json().await["words"], "@walls before it connected");
    walls.says("1 line waited").await;
    daemon.run(&["post", "general", "@walls", "before", "it", "stopped"]).await.ok();
    assert_eq!(walls.next_json().await["words"], "@walls before it stopped");

    // Lost, it says so, and is connected again once the daemon is back.
    daemon.stop().await;
    walls.says("lost the daemon").await;
    daemon.begin("serve");
    daemon.until("is running at").await;
    daemon.run(&["post", "general", "@walls", "while", "it", "was", "away"]).await.ok();
    let meanwhile = walls.next_json().await;
    assert_eq!(
        (&meanwhile["words"], &meanwhile["called"]),
        (&"@walls while it was away".into(), &"#general".into())
    );
    walls.says("connected again").await;
    // Nothing printed before is printed again, though none of it was read: the next line is the next told.
    daemon.run(&["post", "general", "@walls", "after", "it", "was", "back"]).await.ok();
    assert_eq!(walls.next_json().await["words"], "@walls after it was back");
    crate::daemon::signal(walls.child.id().unwrap(), "-TERM");
    let ended = crate::soon("the agent connected to end", walls.child.wait()).await.unwrap();
    assert_eq!(ended.code(), Some(0));
    let _ = std::fs::remove_dir_all(&home);
}

/// Unix's, as the restart above. Seen live (card bigleagues-41): a mention in a card's comment put a line in an
/// external agent's box, and a watcher started around a restart printed nothing of it. Each watcher prints it as it
/// is told, across a restart of the daemon in between; and connected again it is in what waited, once.
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_mention_on_a_card_is_printed_once_to_a_connected_agent_and_across_a_restart_once_in_what_waited() {
    use crate::daemon::Daemon;

    let mut daemon = Daemon::start("serve").await;
    daemon
        .run(&["register", "--email", "ada@example.com", "--name", "Ada", "--password", "correct horse"])
        .await
        .ok();
    daemon.run(&["project", "create", "shop"]).await.ok();
    daemon.run(&["board", "add", "shop", "Hang", "the", "gate"]).await.ok();
    let home = scratch("walls-card");
    let invite = ["agent", "invite", "walls", "--project", "shop", "--template", "helper"];
    let invited = invitation(&daemon.run(&invite).await.ok());
    handed(&home, &daemon.url, &["agent", "join"], &invited).await.ok();
    let mut walls = Following::start(&home, &daemon.url, &["--as", "walls", "agent", "connect", "--json"]);
    let mut inbox = Following::start(&home, &daemon.url, &["--as", "walls", "inbox", "--follow", "--json"]);
    walls.says("nothing waited").await;

    // Live: one line to each, with the card, who said it and the words.
    daemon.run(&["record", "comment", "shop-1", "@walls", "agreed,", "do", "it"]).await.ok();
    for following in [&mut walls, &mut inbox] {
        let said = following.next_json().await;
        assert_eq!(
            (&said["kind"], &said["where"], &said["who"], &said["words"]),
            (&"commented".into(), &"shop-1".into(), &"Ada".into(), &"@walls agreed, do it".into()),
            "{said}"
        );
    }

    // Across a restart in between, each is back and prints the next said on the card, once.
    daemon.stop().await;
    walls.says("lost the daemon").await;
    inbox.says("lost the daemon").await;
    daemon.begin("serve");
    daemon.until("is running at").await;
    walls.says("connected again").await;
    inbox.says("following your inbox again").await;
    daemon.run(&["record", "comment", "shop-1", "@walls", "and", "the", "latch"]).await.ok();
    for following in [&mut walls, &mut inbox] {
        let said = following.next_json().await;
        assert_eq!(
            (&said["kind"], &said["words"]),
            (&"commented".into(), &"@walls and the latch".into()),
            "{said}"
        );
    }
    walls.child.kill().await.unwrap();

    // Connected again, both wait, each once, under the card.
    let mut again = Following::start(&home, &daemon.url, &["--as", "walls", "agent", "connect"]);
    assert_eq!(again.next().await, "shop-1 · Hang the gate");
    let first = again.next().await;
    assert!(first.contains("unread  on shop-1  [Ada] @walls agreed, do it"), "{first}");
    let second = again.next().await;
    assert!(second.contains("unread  on shop-1  [Ada] @walls and the latch"), "{second}");
    again.says("2 lines waited").await;
    for following in [again, inbox] {
        crate::daemon::signal(following.child.id().unwrap(), "-TERM");
    }
    let _ = std::fs::remove_dir_all(&home);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_waited_and_each_line_told_while_connected_are_only_the_kinds_its_slot_hears() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "shop"]).await.ok();
    rig.run(&["channel", "create", "general"]).await.ok();
    rig.run(&["board", "add", "shop", "Hang", "the", "gate"]).await.ok();
    rig.run(&["board", "add", "shop", "Oil", "the", "latch"]).await.ok();
    let home = walls(&rig, "walls-hears-connect", &["--template", "helper"]).await;
    named(&rig, "general", &["@walls", "before", "it", "connected"]).await;
    give(&rig, "shop-1").await;
    rig.run(&["agent", "hears", "walls", "given"]).await.ok();

    // What waited is the card alone: what named it is in its box, and not delivered.
    let mut walls = connect(&rig, &home, true);
    let first = walls.next_json().await;
    assert_eq!((&first["kind"], &first["about"]), (&"given".into(), &"shop-1".into()), "{first}");
    walls.says("1 line waited").await;
    // Live the same: what names it is not printed, and the next card given is.
    named(&rig, "general", &["@walls", "while", "connected"]).await;
    give(&rig, "shop-2").await;
    let next = walls.next_json().await;
    assert_eq!((&next["kind"], &next["about"]), (&"given".into(), &"shop-2".into()), "{next}");

    // Hearing every kind again holds from the next line told, which is printed alone; what waited unread of the
    // kinds it now hears is printed at the next connect, the oldest first.
    rig.run(&["agent", "hears", "walls", "every"]).await.ok();
    rig.run(&["post", "general", "@walls", "after", "it", "heard", "again"]).await.ok();
    assert_eq!(walls.next_json().await["words"], "@walls after it heard again");
    walls.child.kill().await.unwrap();
    let mut again = connect(&rig, &home, true);
    let mut said = Vec::new();
    for _ in 0..5 {
        said.push(again.next_json().await["words"].as_str().unwrap_or_default().to_string());
    }
    assert_eq!(
        said,
        [
            "@walls before it connected",
            "@walls while connected",
            "@walls after it heard again",
            "Ada gave you shop-1",
            "Ada gave you shop-2"
        ],
        "{said:?}"
    );
    ended(again).await;
    let _ = std::fs::remove_dir_all(&home);
}
