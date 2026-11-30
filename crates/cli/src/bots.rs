//! `bots`: every bot there is, as the Members page's Bots lists them: the
//! factory's own first, then each bot of a channel you read, with where it
//! is, what it answers to, whether what runs it runs, and its blueprint.

use serde_json::Value;

use crate::client::{Client, table};
use crate::work::{list, show, text};

pub async fn bots(client: &Client) -> Result<(), String> {
    let found = client.get("/api/bots").await?;
    show(client, &found, || said(&found));
    Ok(())
}

/// How a channel is named where it is said: an open one with `#`, a kept one by its title.
fn place(bot: &Value) -> String {
    let called = text(bot, "called");
    let channel = if bot["kept"] == true { called.to_string() } else { format!("#{called}") };
    match bot["project"].as_str() {
        Some(project) => format!("{channel} ({project})"),
        None => channel,
    }
}

/// Whether what runs a bot runs, in words; nothing known where what is applied is not read.
fn runs(bot: &Value) -> String {
    let instance = bot["instance"]["id"].as_str().unwrap_or_default();
    match (bot["running"].as_bool(), bot["member"] == true) {
        (None, _) => String::new(),
        (Some(true), true) => format!("running {instance}"),
        (Some(true), false) => format!("coming in {instance}"),
        (Some(false), _) if instance.is_empty() => "nothing runs it".to_string(),
        (Some(false), _) => format!("{} {instance}", text(bot, "status")),
    }
}

fn said(found: &Value) -> String {
    let speaker = &found["speaker"];
    let within = speaker["channels"].as_u64().unwrap_or(0);
    let mut rows = vec![vec![
        text(speaker, "name").to_string(),
        format!("the factory's bot, in {within} channel{}", if within == 1 { "" } else { "s" }),
        format!("@{}", text(speaker, "name")),
        String::new(),
        "its commands".to_string(),
    ]];
    for bot in list(&found["bots"]) {
        rows.push(vec![
            text(bot, "name").to_string(),
            place(bot),
            text(bot, "answers").to_string(),
            runs(bot),
            bot["blueprint"].as_str().unwrap_or_default().to_string(),
        ]);
    }
    let mut out = table(&rows);
    if list(&found["bots"]).is_empty() {
        out.push_str("\nno other bot is in a channel you read");
    }
    out
}
