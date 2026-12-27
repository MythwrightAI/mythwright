//! An agent asks for a change it may not make with this program's own
//! command while it answers in a channel, a person approves it from a
//! terminal, and the agent is told in the channel it asked from
//! (`docs/approvals.md`).
//!
//! Unix's alone: the agent is a line of a Unix shell that runs the
//! factory's command, as `threads.rs`'s is.
#![cfg(unix)]

use serde_json::Value;

use crate::fleets::event_after;
use crate::threads::rig_running;
use crate::{BINARY, Rig};

/// A table whose `note` takes `shell`, which an agent added by hand does
/// not hold, and whose history keeps its changes.
const SETTINGS: &str = "blueprint: settings
steps:
  table:
    do: collection.ensure
    with:
      project: shop
      name: settings
      fields:
        title: { type: text }
        note: { type: text, takes: shell }
        holds: { type: list, takes: each }
      history:
        record.updated: \"{actor} changed its {changed}\"
";

async fn json(rig: &Rig, args: &[&str]) -> Value {
    serde_json::from_str(&rig.run(&[args, &["--json"]].concat()).await.ok()).unwrap()
}

#[tokio::test]
async fn an_agent_asks_with_the_command_a_person_approves_it_and_the_agent_is_told_where_it_asked() {
    let (rig, id) = waiting("asked").await;

    // Approved, it is made as the agent, and the agent is told in the channel.
    let before = crate::fleets::now(&rig);
    let approved = rig.run(&["approve", &id]).await.ok();
    assert!(
        approved.contains(&format!("{id}  approved")) && approved.contains("\n  approved by Ada"),
        "{approved}"
    );
    assert_eq!(json(&rig, &["record", "show", "shop-settings-1"]).await["data"]["note"], "loud");
    event_after(&rig, before.clone(), "agent.turn.finished", |event| event.data["slot"] == "helper").await;
    let talk = rig.run(&["read", "talk"]).await.ok();
    assert!(talk.contains("@helper Ada approved your change of shop-settings-1, and it is made."), "{talk}");
    // The line is written by what keeps histories, a moment after the change.
    let approved_line =
        |event: &kernel::Event| event.data["said"].as_str().is_some_and(|said| said.contains("approved by"));
    event_after(&rig, before, "collection.history", approved_line).await;
    let history = rig.run(&["board", "history", "shop-settings-1"]).await.ok();
    assert!(history.contains("helper changed its note · approved by Ada"), "{history}");

    // Asked again of what is so already, nothing is asked; and an ask that
    // is decided is so however often it is pressed.
    let again = rig.run(&["approve", &id]).await.ok();
    assert!(again.contains(&format!("{id}  approved")), "{again}");
    let refused = rig.run(&["decline", "ask_nothing", "--why", "no"]).await;
    assert_ne!(refused.code, 0);
    assert!(refused.err.contains("there is no ask `ask_nothing`"), "{}", refused.err);

    // The help says it, under each of its words.
    let help = rig.run(&["help", "approve"]).await.ok();
    assert!(help.contains("`approve` makes the change in the one write"), "{help}");
}

async fn settings(rig: &Rig) {
    rig.run(&["project", "create", "Shop", "--bare"]).await.ok();
    let file = rig.dir.join("settings.bp");
    std::fs::write(&file, SETTINGS).unwrap();
    rig.run(&["apply", file.to_str().unwrap(), "--project", "shop"]).await.ok();
    rig.run(&["record", "add", "shop", "settings", "title=one"]).await.ok();
}

async fn waiting(name: &str) -> (Rig, String) {
    let rig = ask_from_channel(name, "note=loud").await;
    let listed = rig.run(&["asked"]).await.ok();
    assert!(listed.contains("waiting  shop-settings-1 of settings, asked by helper"), "{listed}");
    assert!(listed.contains("  why: it is too quiet"), "{listed}");
    assert!(listed.contains("  note: null -> \"loud\"; takes shell"), "{listed}");
    let found = json(&rig, &["asked"]).await;
    let id = found["asked"][0]["ask"].as_str().unwrap().to_string();

    (rig, id)
}

async fn ask_from_channel(name: &str, fields: &str) -> Rig {
    let asks = format!(
        "cat >/dev/null; \"{BINARY}\" ask shop-settings-1 {fields} --why 'it is too quiet' >/dev/null \
           || echo It could not ask.; \
         echo Asked."
    );
    let rig = rig_running(name, asks).await;
    settings(&rig).await;
    rig.run(&["channel", "create", "talk", "--project", "shop"]).await.ok();
    rig.run(&[
        "agent",
        "add",
        "helper",
        "--adapter",
        "poster",
        "--project",
        "shop",
        "--channel",
        "talk",
        "--template",
        "helper",
        "--yes",
    ])
    .await
    .ok();

    let before = crate::fleets::now(&rig);
    rig.run(&["post", "talk", "@helper", "make", "it", "louder"]).await.ok();
    event_after(&rig, before, "agent.turn.finished", |event| event.data["slot"] == "helper").await;
    let talk = rig.run(&["read", "talk"]).await.ok();
    assert!(talk.contains("[helper] Asked."), "{talk}");

    rig
}

#[tokio::test]
async fn an_agent_that_may_not_write_in_channels_asks_with_the_command_in_its_turn_and_is_told_there() {
    // What the command prints is what the agent answers.
    let asks = format!("cat >/dev/null; \"{BINARY}\" ask shop-settings-1 note=loud --why 'too quiet' 2>&1");
    let rig = rig_running("asked-in-turn", asks).await;
    settings(&rig).await;
    rig.run(&["channel", "create", "talk", "--project", "shop"]).await.ok();
    let helper = ["agent", "add", "helper", "--adapter", "poster", "--project", "shop", "--channel", "talk"];
    let holds = ["--scope", "projects:read", "--scope", "records", "--yes"];
    rig.run(&[&helper[..], &holds[..]].concat()).await.ok();

    let before = crate::fleets::now(&rig);
    rig.run(&["post", "talk", "@helper", "make", "it", "louder"]).await.ok();
    event_after(&rig, before, "agent.turn.finished", |event| event.data["slot"] == "helper").await;
    let talk = rig.run(&["read", "talk"]).await.ok();
    let printed = format!("asked: 1 told; `{} asked` says how it stands", brand::CLI);
    assert!(talk.contains(&printed), "{talk}");
    assert!(!talk.contains("channels:write"), "{talk}");

    let found = json(&rig, &["asked"]).await;
    let id = found["asked"][0]["ask"].as_str().unwrap();
    let before = crate::fleets::now(&rig);
    rig.run(&["approve", id]).await.ok();
    event_after(&rig, before, "agent.turn.finished", |event| event.data["slot"] == "helper").await;
    let talk = rig.run(&["read", "talk"]).await.ok();
    assert!(talk.contains("@helper Ada approved your change of shop-settings-1, and it is made."), "{talk}");
}

#[tokio::test]
async fn an_agent_can_ask_for_holds_as_a_json_list() {
    let rig = ask_from_channel("holds", r#"note=loud 'holds=["board:read","projects:read"]'"#).await;
    let found = json(&rig, &["asked"]).await;
    let ask = &found["asked"][0];
    assert_eq!(ask["status"], "waiting", "{found}");
    let holds = ask["cells"].as_array().unwrap().iter().find(|cell| cell["name"] == "holds").unwrap();
    assert_eq!(holds["after"], serde_json::json!(["board:read", "projects:read"]));
}

#[tokio::test]
async fn asked_shows_the_system_decision_after_an_edit() {
    let (rig, id) = waiting("stale").await;
    let before = crate::fleets::now(&rig);
    rig.run(&["record", "set", "shop-settings-1", "title=edited"]).await.ok();
    event_after(&rig, before, "record.ask.decided", |event| event.data["ask"] == id).await;
    let found = json(&rig, &["asked", &id]).await;
    assert_eq!(found["status"], "stale", "{found}");
    assert_eq!(found["decided"]["by"], "system", "{found}");
}

#[tokio::test]
async fn asking_again_from_the_terminal_after_an_edit_only_allows_the_fresh_ask() {
    let rig = Rig::signed_in().await;
    settings(&rig).await;
    rig.run(&[
        "agent",
        "add",
        "helper",
        "--adapter",
        "builtin",
        "--project",
        "shop",
        "--template",
        "helper",
        "--yes",
    ])
    .await
    .ok();
    let helper = std::fs::read_to_string(rig.dir.join("data/slots/helper/token")).unwrap();
    let ask = ["--token", helper.trim(), "ask", "shop-settings-1", "note=loud"];
    let show = ["record", "show", "shop-settings-1"];
    let first = json(&rig, &ask).await;
    let old = first["ask"]["ask"].as_str().unwrap();
    rig.run(&["record", "set", "shop-settings-1", "title=edited"]).await.ok();
    let second = json(&rig, &ask).await;
    let fresh = second["ask"]["ask"].as_str().unwrap();
    assert_ne!(fresh, old);
    assert_eq!(second["ask"]["status"], "waiting");

    let edited = json(&rig, &show).await;
    assert_eq!(json(&rig, &["asked", old]).await["status"], "stale");
    assert_eq!(json(&rig, &["approve", old]).await["status"], "stale");
    assert_eq!(json(&rig, &show).await, edited);
    assert_eq!(json(&rig, &["approve", fresh]).await["status"], "approved");
    let made = json(&rig, &show).await;
    assert_eq!(made["data"]["title"], "edited");
    assert_eq!(made["data"]["note"], "loud");
    assert_eq!(json(&rig, &["approve", fresh]).await["status"], "approved");
    assert_eq!(json(&rig, &show).await, made);
    assert_eq!(json(&rig, &["asked", old]).await["status"], "stale");
}
