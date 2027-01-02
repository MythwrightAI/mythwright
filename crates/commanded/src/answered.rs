//! `decide`: a question asked in a channel's message answered where it is said (card 1372). With the message alone it
//! lists the message's questions, each with its choices, its answer and what was said under it; with a question's
//! block and a choice (several split by `|` where it takes many), or `--comment` words of one's own, it answers it. A
//! page's are answered by `page decide`, the same way. A choice is named by its words, its group's and its words
//! (`Colour/Red`) or its number. `--settings` says the factory's settings of every question, and `--set most=150`
//! changes one (card 1479).

use serde_json::json;

use crate::args::Args;
use crate::client::{Client, encode};
use crate::shown::{list, show};
use crate::topics::decided_line;

fn usage() -> String {
    format!(
        "usage: {cli} decide <message> [<block> [<choice>...] [--comment TEXT]]\n       {cli} decide --settings | --set NAME=VALUE...",
        cli = brand::CLI
    )
}

/// The factory's settings of its questions, a line each.
fn settings_said(read: &serde_json::Value) -> String {
    list(&read["settings"])
        .iter()
        .map(|one| {
            let name = one["name"].as_str().unwrap_or_default();
            format!(
                "{name} = {}  (default {}, {} to {}): {}",
                one["value"],
                one["default"],
                one["least"],
                one["most"],
                one["sentence"].as_str().unwrap_or_default()
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub async fn decide(client: &Client, args: &Args) -> Result<(), String> {
    if args.has("settings") {
        let read = client.get("/api/decide/settings").await?;
        show(client, &read, || settings_said(&read));
        return Ok(());
    }
    let set = args.values("set");
    if !set.is_empty() {
        let mut changes = serde_json::Map::new();
        for one in set {
            let Some((name, value)) = one.split_once('=') else {
                return Err(format!("`--set {one}` says a setting and its value: `--set most=150`"));
            };
            let value = value.trim();
            let value = if value.is_empty() { serde_json::Value::Null } else { json!(value) };
            changes.insert(name.trim().to_string(), value);
        }
        let changed = client
            .call(reqwest::Method::PUT, "/api/decide/settings", Some(serde_json::Value::Object(changes)))
            .await?;
        show(client, &changed, || settings_said(&changed));
        return Ok(());
    }
    let message = args.word(1).ok_or_else(usage)?;
    answer(client, args, message, 2, false, usage).await
}

pub async fn board_decide(client: &Client, args: &Args) -> Result<(), String> {
    let usage =
        || format!("usage: {} board decide <card> [<block> [<choice>...] [--comment TEXT]]", brand::CLI);
    let card = args.word(2).ok_or_else(usage)?;
    answer(client, args, card, 3, true, usage).await
}

async fn answer(
    client: &Client,
    args: &Args,
    id: &str,
    at: usize,
    card: bool,
    usage: fn() -> String,
) -> Result<(), String> {
    let Some(block) = args.word(at) else {
        let read = if card {
            client.get(&format!("/api/board/items/{}/decided", encode(id))).await?
        } else {
            client.get(&format!("/api/messages/{}/decided", encode(id))).await?
        };
        show(client, &read, || {
            let blocks = list(&read["blocks"]);
            match blocks.is_empty() {
                true => format!("{id} asks nothing: its words hold no `decide` block"),
                false => blocks.iter().map(decided_line).collect::<Vec<_>>().join("\n"),
            }
        });
        return Ok(());
    };
    let (choice, comment) = (args.rest(at + 1), args.value("comment"));
    if choice.is_empty() && comment.is_none() {
        return Err(usage());
    }
    let asked =
        json!({ "block": block, "choice": (!choice.is_empty()).then_some(choice), "comment": comment });
    let done = if card {
        client.post(&format!("/api/board/items/{}/decide", encode(id)), asked).await?
    } else {
        client.post(&format!("/api/messages/{}/decide", encode(id)), asked).await?
    };
    show(client, &done, || decided_line(&done["block"]));
    Ok(())
}
