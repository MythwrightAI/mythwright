//! One's own inbox from a terminal, with the real program: a person,
//! and an agent the factory does not start asked as with `--as`, each
//! reading what names them, saying it was read and putting it away, and
//! neither reading the other's.

use crate::external::{handed, invitation};
use crate::fleets::{event_after, now};
use crate::{Rig, run_in};

/// The id of the line that says `words`, as a listing printed it.
fn line_of(listed: &str, words: &str) -> String {
    let line = listed.lines().find(|line| line.contains(words));
    line.unwrap_or_else(|| panic!("no line says `{words}`:\n{listed}"))
        .split_whitespace()
        .next()
        .unwrap()
        .to_string()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_person_and_an_agent_from_outside_each_read_their_own_inbox_from_a_terminal() {
    let rig = Rig::signed_in().await;
    let cli = brand::CLI;
    rig.run(&["channel", "create", "general"]).await.ok();
    let empty = rig.run(&["inbox"]).await.ok();
    assert!(empty.starts_with("nothing waits in your inbox"), "{empty}");
    // An agent this factory does not start, joined from this home: it
    // holds what an agent usually does and its own inbox.
    let invited = invitation(&rig.run(&["agent", "invite", "walls", "--template", "helper"]).await.ok());
    handed(&rig.dir, &rig.url, &["agent", "join"], &invited).await.ok();
    let as_walls =
        async |args: &[&str]| run_in(&rig.dir, &rig.url, &[], &[&["--as", "walls"], args].concat()).await;
    assert!(as_walls(&["inbox"]).await.ok().starts_with("nothing waits in your inbox"));

    // Named by a person, the agent is asked nothing and answered by
    // nobody: the message waits in its box, where it reads it as itself.
    let before = now(&rig);
    rig.run(&["post", "general", "@walls", "hang", "the", "gate"]).await.ok();
    event_after(&rig, before, "inbox.told", |event| event.data["owner"] == "agent:walls").await;
    let theirs = as_walls(&["inbox"]).await.ok();
    assert!(theirs.contains("unread  #general  [Ada] @walls hang the gate"), "{theirs}");
    assert!(theirs.ends_with("1 unread\n"), "{theirs}");
    let gate = line_of(&theirs, "hang the gate");
    // And naming somebody back, it is in their inbox: one box, whatever the line is.
    as_walls(&["post", "general", "@ada", "the", "gate", "is", "hung"]).await.ok();
    let mine = rig.run(&["inbox"]).await.ok();
    assert!(mine.contains("unread  #general  [walls] @ada the gate is hung"), "{mine}");
    assert!(mine.ends_with("1 unread\n") && !mine.contains("hang the gate"), "{mine}");
    let hung = line_of(&mine, "the gate is hung");
    assert!(rig.run(&["inbox", "--messages"]).await.ok().contains(&hung));
    assert!(!rig.run(&["inbox", "--notifications"]).await.ok().contains(&hung));
    assert!(rig.run(&["inbox", "show", &hung]).await.ok().contains("the gate is hung"));
    rig.run(&["inbox", "tab", "named", "notifications"]).await.ok();
    assert!(rig.run(&["inbox", "--notifications"]).await.ok().contains(&hung));
    assert!(rig.run(&["inbox", "read", "--all", "--messages"]).await.ok().contains("0 lines read"));
    rig.run(&["inbox", "tab", "named", "messages"]).await.ok();

    // Neither reads the other's: a line that is not one's own is one
    // that is not there, to the factory's owner as to the agent.
    for (asked, line) in [
        (rig.run(&["inbox", "read", &gate]).await, &gate),
        (as_walls(&["inbox", "away", &hung]).await, &hung),
    ] {
        assert!(asked.code != 0, "{}", asked.out);
        assert!(asked.err.contains(&format!("there is no line `{line}` in your inbox")), "{}", asked.err);
    }
    assert!(as_walls(&["inbox"]).await.ok().contains("unread  #general"));

    // Read, then put away: listed no longer, and with everything still.
    assert_eq!(rig.run(&["inbox", "read", &hung]).await.ok().trim(), format!("read {hung}; 0 unread"));
    let read = rig.run(&["inbox"]).await.ok();
    assert!(read.contains(&format!("{hung}  read    #general")) && read.ends_with("0 unread\n"), "{read}");
    // Made to wait unread again, it is counted with the rest; and read once more.
    let again = rig.run(&["inbox", "unread", &hung]).await.ok();
    assert_eq!(again.trim(), format!("{hung} waits unread again; 1 unread"));
    assert!(rig.run(&["inbox"]).await.ok().contains(&format!("{hung}  unread  #general")));
    assert_eq!(rig.run(&["inbox", "read", &hung]).await.ok().trim(), format!("read {hung}; 0 unread"));
    assert_eq!(rig.run(&["inbox", "away", &hung]).await.ok().trim(), format!("put {hung} away; 0 unread"));
    assert!(rig.run(&["inbox"]).await.ok().starts_with("nothing waits in your inbox"));
    let all = rig.run(&["inbox", "--all"]).await.ok();
    assert!(all.contains(&format!("{hung}  away    #general  [walls] @ada the gate is hung")), "{all}");
    // Every line at once, and what the daemon answered as it is.
    assert_eq!(as_walls(&["inbox", "read", "--all"]).await.ok().trim(), "1 line read; 0 unread");
    assert_eq!(as_walls(&["inbox", "read", "--all"]).await.ok().trim(), "0 lines read; 0 unread");
    let whole: serde_json::Value = serde_json::from_str(&as_walls(&["inbox", "--json"]).await.ok()).unwrap();
    assert_eq!(
        (&whole["unread"], &whole["lines"][0]["id"]),
        (&serde_json::json!(0), &serde_json::json!(gate))
    );
    assert_eq!(whole["lines"][0]["said"]["body"], "@walls hang the gate");

    // What is asked wrongly says what to ask; a key that was given no
    // box reads none, its maker's included.
    let which = rig.run(&["inbox", "read"]).await;
    assert!(which.code != 0 && which.err.contains("say which line was read"), "{}", which.err);
    let odd = rig.run(&["inbox", "empty"]).await;
    assert!(odd.code != 0 && odd.err.contains(&format!("`{cli} help inbox`")), "{}", odd.err);
    let key = rig.run(&["key", "ci", "--scope", "channels"]).await.ok();
    let key = key.split_whitespace().find(|word| word.starts_with("key_")).unwrap().to_string();
    let refused = rig.run_with(&[(brand::env_var("TOKEN").as_str(), key)], &["inbox", "--all"]).await;
    assert!(refused.code != 0 && refused.err.contains("needs `inbox:read`"), "{}", refused.err);
    assert!(!refused.err.contains("gate") && refused.out.is_empty(), "{}{}", refused.out, refused.err);

    // And the program says what it is.
    let help = rig.run(&["help", "inbox"]).await.ok();
    assert!(help.starts_with(&format!("{cli} inbox [--all]")), "{help}");
    assert!(help.contains(&format!("`{cli} inbox --as <name>`")), "{help}");
    assert!(
        rig.run(&["help"]).await.ok().contains("inbox [--all] | inbox read <line>|--all | inbox away <line>")
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_cards_a_told_line_lists_are_passed_and_failed_from_a_terminal() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    rig.run(&["apply", "std/board", "--project", "shop", "--param", r#"columns=["ready","staging","done"]"#])
        .await
        .ok();
    rig.run(&["board", "add", "shop", "Fix", "the", "cart", "--status", "staging"]).await.ok();
    let told = rig.dir.join("told.bp");
    std::fs::write(
        &told,
        "blueprint: told\npermissions: [inbox]\nsteps:\n  told:\n    do: inbox.tell\n    with:\n      to: applier\n      \
         says: The preview is ready.\n      why: preview\n      parts: [{ kind: cards, column: staging }]\n",
    )
    .unwrap();
    rig.run(&["apply", told.to_str().unwrap(), "--project", "shop"]).await.ok();
    let line = line_of(&rig.run(&["inbox"]).await.ok(), "The preview is ready.");
    let parts = rig.run(&["inbox", "parts", &line]).await.ok();
    assert!(
        parts.contains("1. the cards of shop that were in staging as it was told; failed go to ready")
            && parts.contains("shop-1  Fix the cart"),
        "{parts}"
    );
    let why = rig.run(&["inbox", "fail", &line, "shop-1"]).await;
    assert!(why.code != 0 && why.err.contains("is failed here only with why"), "{}", why.err);
    let failed = rig.run(&["inbox", "fail", &line, "shop-1", "--reason", "The total is wrong."]).await.ok();
    assert_eq!(failed.trim(), "shop-1 failed: moved to ready");
    let history = rig.run(&["board", "history", "shop-1"]).await.ok();
    assert!(history.contains("sent it back to ready, saying: The total is wrong."), "{history}");
    // Still listed where it is now, and passed or failed there and not from the line.
    let parts = rig.run(&["inbox", "parts", &line]).await.ok();
    assert!(parts.contains("shop-1  Fix the cart  (in ready)"), "{parts}");
    // With what it came to, and how many are left to decide.
    assert!(parts.contains("failed go to ready; none left"), "{parts}");
    assert!(parts.contains(" failed by ") && parts.contains(": The total is wrong."), "{parts}");
    let moved = rig.run(&["inbox", "pass", &line, "shop-1"]).await;
    assert!(moved.code != 0 && moved.err.contains("any more: it is in ready"), "{}", moved.err);
    // Approved on its own where no stage reviews it, it stays and is said to be.
    let approved = rig.run(&["board", "approve", "shop-1"]).await.ok();
    assert_eq!(approved.trim(), "shop-1 is approved, and stays in ready");
    let none = rig.run(&["inbox", "pass", &line, "shop-9"]).await;
    assert!(none.code != 0 && none.err.contains("no part of"), "{}", none.err);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn board_history_keeps_the_approval_before_an_approval_that_moves_the_card() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    rig.run(&["apply", "std/board", "--project", "shop", "--param", r#"columns=["ready","staging","done"]"#])
        .await
        .ok();
    rig.run(&["board", "add", "shop", "Cart", "--status", "staging"]).await.ok();
    rig.run(&["board", "approve", "shop-1"]).await.ok();
    let told = rig.dir.join("preview.bp");
    std::fs::write(&told, "blueprint: preview\npermissions: [inbox]\nsteps:\n  told:\n    do: inbox.tell\n    with:\n      to: applier\n      says: Check the cart.\n      why: preview\n      parts: [{ kind: cards, column: staging, pass_to: done }]\n").unwrap();
    rig.run(&["apply", told.to_str().unwrap(), "--project", "shop"]).await.ok();
    let line = line_of(&rig.run(&["inbox"]).await.ok(), "Check the cart.");
    let before = now(&rig);
    rig.run(&["inbox", "pass", &line, "shop-1"]).await.ok();
    event_after(&rig, before, "collection.history", |event| event.data["topic"] == "board.item.moved").await;
    let history = rig.run(&["board", "history", "shop-1"]).await.ok();
    assert_eq!(history.matches("approved it").count(), 2, "{history}");
    assert!(history.contains("approved it, and it stays in staging"), "{history}");
    assert!(history.contains("approved it, and it went to done"), "{history}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn inbox_changes_says_when_a_followed_table_has_closed() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    let file = rig.dir.join("stock.bp");
    let declare = async |reads: &str| {
        let source = "blueprint: stock
permissions: [projects, records]
steps:
  stock:
    do: collection.ensure
    with:
      name: stock
      fields: { title: { type: text, required: true } }
";
        std::fs::write(&file, format!("{source}{reads}")).unwrap();
        rig.run(&["apply", file.to_str().unwrap(), "--project", "shop"]).await.ok();
    };
    declare("").await;
    let invited = rig.run(&["invite", "nell@example.com"]).await.ok();
    let code = invited.lines().next().unwrap().trim_start_matches("invitation code: ");
    let home = crate::scratch("nell-stock");
    let nell = async |args: &[&str]| run_in(&home, &rig.url, &[], args).await;
    nell(&[
        "register",
        "--email",
        "nell@example.com",
        "--name",
        "Nell",
        "--password",
        "correct horse",
        "--invite",
        code,
    ])
    .await
    .ok();
    nell(&["inbox", "on", "following"]).await.ok();
    nell(&["follow", "table:shop/stock"]).await.ok();
    let before = now(&rig);
    rig.run(&["record", "add", "shop", "stock", "title=Basket"]).await.ok();
    let told = event_after(&rig, before, "inbox.told", |event| event.data["kind"] == "following").await;
    let id = told.data["line"].as_str().unwrap();
    nell(&["inbox", "changes", id]).await.ok();
    let made = nell(&["key", "narrow", "--scope", "inbox:read"]).await.ok();
    let key = made.split_whitespace().find(|word| word.starts_with("key_")).unwrap().to_string();
    let token = brand::env_var("TOKEN");
    let narrow = async || {
        let answer =
            run_in(&home, &rig.url, &[(token.as_str(), key.clone())], &["inbox", "changes", id]).await;
        assert_ne!(answer.code, 0);
        assert!(answer.out.is_empty());
        assert!(answer.err.contains(&format!("there is no line `{id}` in your inbox")), "{}", answer.err);
    };
    narrow().await;
    declare("      reads: private:stock\n").await;
    narrow().await;
    let closed = nell(&["inbox", "changes", id]).await;
    assert_ne!(closed.code, 0, "{}", closed.out);
    assert!(closed.err.contains("What this line is about is no longer open to you."), "{}", closed.err);
    assert!(closed.out.is_empty());
}
