//! Everything's history in one place, as the daemon reads it (`GET
//! /api/history`, `analytics::history`): every line of every record's
//! history whoever asks may read, newest first, a line each. Written down
//! here, and worked out not at all.

use crate::args::Args;
use crate::client::{Client, encode};
use crate::work::{list, show, text};

/// `history [--project P] [--workspace W] [--by WHO] [--kind K] [--words W] [--since 7d] [--limit N] [--before AT]`.
pub async fn history(client: &Client, args: &Args) -> Result<(), String> {
    let mut asked: Vec<String> = Vec::new();
    for (flag, name) in [
        ("project", "project"),
        ("workspace", "workspace"),
        ("by", "by"),
        ("kind", "kind"),
        ("words", "q"),
        ("since", "since"),
        ("limit", "limit"),
        ("before", "before"),
    ] {
        if let Some(value) = args.value(flag) {
            asked.push(format!("{name}={}", encode(value)));
        }
    }
    let query = if asked.is_empty() { String::new() } else { format!("?{}", asked.join("&")) };
    let window = client.get(&format!("/api/history{query}")).await?;
    show(client, &window, || {
        let lines: Vec<String> = list(&window["lines"])
            .iter()
            .map(|line| {
                let record = match line["title"].as_str() {
                    Some(title) => format!("{} {title}", text(line, "record")),
                    None => text(line, "record").to_string(),
                };
                let table = line["table_title"].as_str().unwrap_or_else(|| text(line, "table"));
                let project = match text(line, "project") {
                    "@" => "pages".to_string(),
                    project => format!("{project} {table}"),
                };
                format!(
                    "{}  {}  {project}  {record}: {}",
                    kernel::clock::rfc3339(line["ts"].as_i64().unwrap_or(0)),
                    text(line, "who"),
                    text(line, "said")
                )
            })
            .collect();
        let mut said = match lines.is_empty() {
            true => "nothing you may read has a history that fits".to_string(),
            false => lines.join("\n"),
        };
        if let Some(next) = window["next"].as_str() {
            said.push_str(&format!("\n(more: --before {next})"));
        }
        said
    });
    Ok(())
}
