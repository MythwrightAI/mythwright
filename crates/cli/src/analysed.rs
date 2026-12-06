//! A board's Analytics, as the daemon reads it (`GET
//! /api/board/<project>/activity` and `/api/collections/<project>/board/analytics`):
//! everything that happened to its cards, newest first, who looked at it,
//! and who did what; and with `--times`, how long each of its cards took
//! (`GET /api/board/<project>/times`, `agents::timeline`). Written down
//! here, and worked out not at all. Counted, never scored.

use serde_json::json;

use crate::args::Args;
use crate::client::{Client, encode, now_ms};
use crate::work::{list, show, text};
use manual::read::{counts, times, views};

/// `board activity <project> [--by who] [--kind K] [--since 7d] [--limit N] [--views] [--counts]`.
pub async fn activity(client: &Client, args: &Args) -> Result<(), String> {
    let project = args.need(2, "the project")?;
    let mut asked: Vec<String> = Vec::new();
    for name in ["by", "kind", "since", "limit", "before"] {
        if let Some(value) = args.value(name) {
            asked.push(format!("{name}={}", encode(value)));
        }
    }
    // Every flag is read before anything is sent.
    let (viewed, counted) = (args.has("views"), args.has("counts"));
    if args.has("times") {
        let mut query = Vec::new();
        for name in ["limit", "after"] {
            if let Some(value) = args.value(name) {
                query.push(format!("{name}={}", encode(value)));
            }
        }
        let query = if query.is_empty() { String::new() } else { format!("?{}", query.join("&")) };
        let read = client.get(&format!("/api/board/{}/times{query}", encode(project))).await?;
        show(client, &read, || times(&read, now_ms()));
        return Ok(());
    }
    if viewed || counted {
        let since = args.value("since").map(|since| format!("?since={}", encode(since))).unwrap_or_default();
        let summary =
            client.get(&format!("/api/collections/{}/board/analytics{since}", encode(project))).await?;
        let answer = match (viewed, counted) {
            (true, false) => json!({ "views": summary["views"] }),
            (false, true) => json!({ "counts": summary["counts"], "finished": summary["finished"] }),
            _ => summary.clone(),
        };
        show(client, &answer, || {
            let mut said = Vec::new();
            if viewed {
                said.push(views(project, &summary["views"]));
            }
            if counted {
                said.push(counts(&summary["counts"]));
            }
            said.join("\n\n")
        });
        return Ok(());
    }
    let query = if asked.is_empty() { String::new() } else { format!("?{}", asked.join("&")) };
    let window = client.get(&format!("/api/board/{}/activity{query}", encode(project))).await?;
    show(client, &window, || {
        let lines: Vec<String> = list(&window["lines"])
            .iter()
            .map(|line| {
                let card = match line["title"].as_str() {
                    Some(title) => format!("{} {title}", text(line, "record")),
                    None => text(line, "record").to_string(),
                };
                format!(
                    "{}  {card}: {}",
                    kernel::clock::rfc3339(line["ts"].as_i64().unwrap_or(0)),
                    text(line, "said")
                )
            })
            .collect();
        let mut said = if lines.is_empty() {
            format!("nothing has happened on {project}'s board that fits")
        } else {
            lines.join("\n")
        };
        if let Some(next) = window["next"].as_str() {
            said.push_str(&format!("\n(more: --before {next})"));
        }
        said
    });
    Ok(())
}
