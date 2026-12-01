//! A board's Analytics, as the daemon reads it (`GET
//! /api/board/<project>/activity` and `/api/collections/<project>/board/analytics`):
//! everything that happened to its cards, newest first, who looked at it,
//! and who did what; and with `--times`, how long each of its cards took
//! (`GET /api/board/<project>/times`, `agents::timeline`). Written down
//! here, and worked out not at all. Counted, never scored.

use serde_json::{Value, json};

use crate::args::Args;
use crate::client::{Client, encode, now_ms, table, took};
use crate::work::{list, show, text};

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

/// Who looked, and how many views each day.
fn views(project: &str, views: &Value) -> String {
    let mut said = Vec::new();
    if views["kept"] == false {
        said.push("Views are not kept in this factory just now.".to_string());
    }
    let viewers = list(&views["viewers"]);
    if viewers.is_empty() {
        said.push(format!("Nobody looked at {project}'s board or its cards in this span."));
    } else {
        let mut rows = vec![vec!["who".to_string(), "views".to_string(), "last".to_string()]];
        rows.extend(viewers.iter().map(|one| {
            vec![
                text(one, "who").to_string(),
                one["views"].to_string(),
                kernel::clock::rfc3339(one["last"].as_i64().unwrap_or(0)),
            ]
        }));
        said.push(table(&rows));
        let mut days = vec![vec!["day".to_string(), "views".to_string(), "viewers".to_string()]];
        days.extend(list(&views["days"]).iter().map(|day| {
            vec![text(day, "day").to_string(), day["views"].to_string(), day["viewers"].to_string()]
        }));
        said.push(table(&days));
    }
    said.join("\n\n")
}

/// Who did what, a row each, in the order of who did anything last.
fn counts(counts: &Value) -> String {
    let all = list(counts);
    if all.is_empty() {
        return "Nobody did anything to its cards in this span.".to_string();
    }
    let heads = ["who", "made", "moved", "finished", "changed", "commented", "lines"];
    let mut rows = vec![heads.iter().map(|head| head.to_string()).collect::<Vec<_>>()];
    rows.extend(all.iter().map(|one| {
        heads
            .iter()
            .map(|head| if *head == "who" { text(one, "who").to_string() } else { one[*head].to_string() })
            .collect()
    }));
    table(&rows)
}

/// How long each card of a window took, a line each: its card, where it
/// is, how long in all (or so far), each column it was in, how often it
/// was sent back, its rounds and who worked it.
fn times(read: &Value, now: i64) -> String {
    let mut rows = vec![
        ["card", "where", "in all", "in each column", "back", "rounds", "worked by"]
            .map(String::from)
            .to_vec(),
    ];
    for card in list(&read["cards"]) {
        let added = card["added"].as_i64();
        let all = match (added, card["done"].as_i64()) {
            (Some(added), Some(done)) => took(done - added),
            (Some(added), None) => format!("{} so far", took(now - added)),
            _ => "-".into(),
        };
        let each: Vec<String> = list(&card["spent"])
            .iter()
            .filter(|one| one["ms"].as_i64().unwrap_or(0) > 0)
            .map(|one| format!("{} {}", text(one, "column"), took(one["ms"].as_i64().unwrap_or(0))))
            .collect();
        let worked: Vec<&str> = list(&card["worked"]).iter().filter_map(Value::as_str).collect();
        let number = |key: &str| card[key].as_i64().unwrap_or(0).to_string();
        rows.push(vec![
            format!("{} {}", text(card, "card"), text(card, "title")),
            text(card, "status").to_string(),
            all,
            each.join(", "),
            number("back"),
            number("rounds"),
            worked.join(", "),
        ]);
    }
    let mut said = table(&rows);
    if let Some(after) = read["after"].as_str() {
        said.push_str(&format!("\nmore: --after {after}"));
    }
    said
}
