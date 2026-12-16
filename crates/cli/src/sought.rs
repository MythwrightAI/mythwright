//! `search`: what the factory's index finds for some words, held to the
//! filters they say (and a kind and a project where asked), and the
//! search's settings, read and changed; and how far its index is, or it read
//! again (`--index`, `--reindex`).

use reqwest::Method;
use serde_json::{Map, Value};

use crate::args::Args;
use crate::client::{Client, encode};
use crate::work::{show, text};

fn list(value: &serde_json::Value) -> &[serde_json::Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

pub async fn search(client: &Client, args: &Args) -> Result<(), String> {
    // How far the index is, or it read again (`commanded::watched`).
    let (index, reindex) = (args.has("index"), args.has("reindex"));
    if reindex {
        return commanded::watched::reindex(client).await;
    }
    if index {
        return commanded::watched::index(client).await;
    }
    if args.has("settings") {
        return settings(client, &client.get("/api/search/settings").await?);
    }
    let set = args.values("set");
    if !set.is_empty() {
        let mut changes = Map::new();
        for one in set {
            let Some((name, value)) = one.split_once('=') else {
                return Err(format!("`--set {one}` says a setting and its value: `--set weight.title=8`"));
            };
            let name = name.trim();
            changes.insert(name.to_string(), search::tuning::typed(name, value));
        }
        let changed = client.call(Method::PUT, "/api/search/settings", Some(Value::Object(changes))).await?;
        return settings(client, &changed);
    }
    let words = args.rest(1);
    if words.is_empty() {
        return Err("missing what to search for".into());
    }
    let mut path = format!("/api/search?q={}", encode(&words));
    for filter in ["kind", "project", "limit"] {
        if let Some(value) = args.value(filter) {
            path.push_str(&format!("&{filter}={}", encode(value)));
        }
    }
    // The project being looked at, whose things count for more.
    if let Some(project) = args.value("in") {
        path.push_str(&format!("&here={}", encode(project)));
    }
    let found = client.get(&path).await?;
    show(client, &found, || {
        let mut lines: Vec<String> = Vec::new();
        if let Some(instead) = found["instead"].as_str() {
            lines.push(format!("Showing results for {instead}"));
        }
        for unread in list(&found["unread"]) {
            lines.push(format!("(passed over: {})", unread.as_str().unwrap_or_default()));
        }
        for hit in list(&found["hits"]) {
            // The marks around matched words are for the client; drop them here.
            let snippet: String =
                text(hit, "snippet").chars().filter(|c| !('\u{e000}'..='\u{e001}').contains(c)).collect();
            // Where it is, where that says more than what it is called: its table, its wiki, its library.
            let place = Some(text(hit, "place")).filter(|place| !place.is_empty());
            let place = place.map(|place| format!("  ({place})")).unwrap_or_default();
            lines.push(format!("{}  {}{place}", text(hit, "kind"), text(hit, "title")));
            lines.push(format!("    {}", snippet.replace('\n', " ")));
        }
        let index = &found["index"];
        // How far it has come is counted only to whoever manages the factory: to anybody else, that it is still going.
        match (&index["done"], &index["total"]) {
            _ if index["phase"] == "idle" => {}
            (Value::Number(done), Value::Number(total)) => {
                lines.push(format!("(still indexing: {done} of {total})"))
            }
            _ => lines.push("(still indexing)".to_string()),
        }
        if list(&found["hits"]).is_empty() {
            lines.push("nothing found".to_string());
        }
        lines.join("\n")
    });
    Ok(())
}

/// The settings, a line each: its name, what it is now, and its default where that differs.
fn settings(client: &Client, said: &Value) -> Result<(), String> {
    show(client, said, || {
        let mut lines = vec![format!("index kept: {}", said["index"].as_str().unwrap_or_default())];
        for one in list(&said["settings"]) {
            let (value, default) = (&one["value"], &one["default"]);
            let shown = |value: &Value| match value {
                Value::String(text) => text.clone(),
                Value::Array(all) => all.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(","),
                // A whole number as one: `6`, not `6.0`.
                Value::Number(number) => match number.as_f64() {
                    Some(whole) if whole.fract() == 0.0 && whole.abs() < 1e15 => format!("{}", whole as i64),
                    _ => number.to_string(),
                },
                other => other.to_string(),
            };
            let usual =
                if value == default { String::new() } else { format!("  (default {})", shown(default)) };
            lines.push(format!("{} = {}{usual}", text(one, "name"), shown(value)));
            lines.push(format!("    {}", text(one, "sentence")));
        }
        lines.join("\n")
    });
    Ok(())
}
