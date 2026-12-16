//! The first things to look at when something is wrong: what a service printed (`GET /api/services/{name}/log`), as
//! the client's Services page shows it, and how far the search index is, or it read again from the start (`GET
//! /api/search/status`, `POST /api/search/reindex`), as System's Search part does. Each is a door to its route.

use serde_json::json;

use crate::args::Args;
use crate::client::{Client, encode};
use crate::shown::{list, show, text};

/// `services log <name> [--tail N] [--after LINE]`: its last lines, or those after one already read.
pub async fn log(client: &Client, args: &Args) -> Result<(), String> {
    let name = args.need(2, "the service, by its name as `services` lists it")?;
    let mut asked = Vec::new();
    for flag in ["tail", "after"] {
        if let Some(value) = args.value(flag) {
            value.parse::<u64>().map_err(|_| format!("`--{flag}` is a number of a line, not `{value}`"))?;
            asked.push(format!("{flag}={value}"));
        }
    }
    let query = if asked.is_empty() { String::new() } else { format!("?{}", asked.join("&")) };
    let read = client.get(&format!("/api/services/{}/log{query}", encode(name))).await?;
    show(client, &read, || {
        let lines = list(&read["lines"]);
        let Some(last) = lines.last() else {
            return format!("{name} has printed nothing here (`{} services` lists what runs)", brand::CLI);
        };
        let mut said: Vec<String> = lines
            .iter()
            .map(|line| {
                let when = kernel::clock::rfc3339(line["ts"].as_i64().unwrap_or(0));
                let from = match text(line, "stream") {
                    "e" => "  error",
                    "s" => "  system",
                    _ => "",
                };
                format!("{when}{from}  {}", text(line, "text"))
            })
            .collect();
        said.push(format!("(read on: --after {})", last["line"]));
        said.join("\n")
    });
    Ok(())
}

/// `search --index`: how far the index is. Its counts are said only to whoever manages the factory.
pub async fn index(client: &Client) -> Result<(), String> {
    let status = client.get("/api/search/status").await?;
    show(client, &status, || {
        let phase = text(&status, "phase");
        let docs = status["docs"].as_u64();
        match (phase, docs) {
            ("idle", Some(docs)) => format!("the search index is up to date: {docs} things in it"),
            ("idle", None) => "the search index is up to date".to_string(),
            (phase, Some(_)) => format!(
                "the search index is {phase}: {} of {} read",
                status["done"].as_u64().unwrap_or(0),
                status["total"].as_u64().unwrap_or(0)
            ),
            (phase, None) => format!("the search index is {phase}"),
        }
    });
    Ok(())
}

/// `search --reindex`: everything read for search again, begun and not waited for.
pub async fn reindex(client: &Client) -> Result<(), String> {
    let begun = client.post("/api/search/reindex", json!({})).await?;
    show(client, &begun, || {
        format!(
            "everything is being read for search again; `{} search --index` says how far it has got",
            brand::CLI
        )
    });
    Ok(())
}
