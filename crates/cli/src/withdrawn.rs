//! What withdrawing a key came to, as a terminal is told it, and the agents
//! that open more than whoever made them (card 1517): what was let in with
//! a key or by somebody, and what becomes of it.

use serde_json::Value;

use crate::client::Client;
use crate::work::{list, show, text};

/// The key withdrawn and what went with it: the keys made with it, the agents let in with it, and what it applied.
pub fn said(gone: &Value) -> String {
    let named = |all: &Value| -> Vec<String> {
        list(all)
            .iter()
            .map(|one| {
                let project =
                    one["project"].as_str().map_or(String::new(), |project| format!(" in {project}"));
                let why = one["why"].as_str().map_or(String::new(), |why| format!(": {why}"));
                format!("  {}  {}{project}{why}", text(one, "id"), text(one, "blueprint"))
            })
            .collect()
    };
    let mut lines =
        vec![format!("`{}` is withdrawn: it is nobody's credential any more", text(gone, "name"))];
    let with: Vec<String> = list(&gone["keys"])
        .iter()
        .map(|one| format!("  {}  {}", text(one, "id"), text(one, "name")))
        .collect();
    if !with.is_empty() {
        lines.push("So are the keys made with it:".into());
        lines.extend(with);
    }
    let agents = |key: &str| -> Vec<&str> { list(&gone[key]).iter().filter_map(Value::as_str).collect() };
    let (let_in, invited) = (agents("agents"), agents("invited"));
    if !let_in.is_empty() {
        lines.push(format!(
            "So is the credential of each agent let in with it, which `{} agent invite <name>` lets in again: {}",
            brand::CLI,
            let_in.join(", ")
        ));
    }
    if !invited.is_empty() {
        lines.push(format!("Its invitations that waited let nobody in now: {}", invited.join(", ")));
    }
    let (running, stopped) = (named(&gone["running"]), named(&gone["stopped"]));
    if !stopped.is_empty() {
        lines.push("What it applied was stopped:".into());
        lines.extend(stopped);
    }
    if !running.is_empty() {
        lines.push(format!(
            "What it applied is still running, with what the key held. Stop one with `{} stop <id>`:",
            brand::CLI
        ));
        lines.extend(running);
    }
    lines.join("\n")
}

/// The agents that open more than whoever made them does now, for whoever manages the factory.
pub async fn wider(client: &Client) -> Result<(), String> {
    let found = client.get("/api/members/wider").await?;
    show(client, &found, || {
        let lines: Vec<String> = list(&found["agents"])
            .iter()
            .map(|one| {
                let beyond: Vec<&str> = list(&one["beyond"]).iter().filter_map(Value::as_str).collect();
                let what =
                    if beyond.is_empty() { "a workspace's own channels".into() } else { beyond.join(", ") };
                format!(
                    "{}  made by {}, who does not open {what}",
                    text(one, "agent"),
                    text(one, "made_by_name")
                )
            })
            .collect();
        match lines.is_empty() {
            true => "no agent opens more than whoever made it".to_string(),
            false => format!(
                "{}\nEach is left as it is. `{} agent narrow <name>` keeps one to its own project.",
                lines.join("\n"),
                brand::CLI
            ),
        }
    });
    Ok(())
}
