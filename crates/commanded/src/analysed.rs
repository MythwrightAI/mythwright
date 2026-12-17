//! A table's Analytics, as the daemon reads it (`GET /api/collections/<project>/<table>/activity` and
//! `…/analytics`, a board's also `GET /api/board/<project>/activity`): everything that happened to its rows,
//! newest first, who looked at it, and who did what; and of a board with `--times`, how long each of its cards
//! took (`GET /api/board/<project>/times`, `agents::timeline`). `board activity` reads a board's, `table
//! activity` any table's. Written down here, and worked out not at all. Counted, never scored.
//!
//! It came out of `cli` (its `analysed.rs`) when that crate neared its ceiling and every table was given it.

use serde_json::json;

use crate::args::Args;
use crate::client::{Client, encode, now_ms};
use crate::shown::{list, show, text};
use manual::read::{counts, times, views};

/// Whose Analytics: a project's board, or one of its tables.
enum Of<'a> {
    Board(&'a str),
    Table(&'a str, &'a str),
}

impl Of<'_> {
    fn project(&self) -> &str {
        match self {
            Of::Board(project) | Of::Table(project, _) => project,
        }
    }

    fn table(&self) -> &str {
        match self {
            Of::Board(_) => "board",
            Of::Table(_, table) => table,
        }
    }

    /// What it is called in a sentence, and what its rows are.
    fn called(&self) -> (String, &'static str) {
        match self {
            Of::Board(project) => (format!("{project}'s board"), "cards"),
            Of::Table(project, table) => (format!("{table} of {project}"), "rows"),
        }
    }
}

/// `board activity <project> [--by who] [--kind K] [--since 7d] [--limit N] [--views] [--counts] [--times]`.
pub async fn board(client: &Client, args: &Args) -> Result<(), String> {
    let project = args.need(2, "the project")?;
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
    activity(client, args, Of::Board(project)).await
}

/// `table activity <project> <table> [--by who] [--kind K] [--since 7d] [--until T] [--record R] [--limit N]
/// [--views] [--counts]`.
pub async fn table(client: &Client, args: &Args) -> Result<(), String> {
    let (project, table) = (args.need(2, "the project")?, args.need(3, "the table")?);
    activity(client, args, Of::Table(project, table)).await
}

async fn activity(client: &Client, args: &Args, of: Of<'_>) -> Result<(), String> {
    let mut asked: Vec<String> = Vec::new();
    let held = match of {
        Of::Board(_) => &["by", "kind", "since", "limit", "before"][..],
        Of::Table(..) => &["by", "kind", "since", "until", "record", "limit", "before"][..],
    };
    for name in held {
        if let Some(value) = args.value(name) {
            asked.push(format!("{name}={}", encode(value)));
        }
    }
    // Every flag is read before anything is sent.
    let (viewed, counted) = (args.has("views"), args.has("counts"));
    let (called, rows) = of.called();
    if viewed || counted {
        let since = args.value("since").map(|since| format!("?since={}", encode(since))).unwrap_or_default();
        let at = format!("/api/collections/{}/{}/analytics{since}", encode(of.project()), encode(of.table()));
        let summary = client.get(&at).await?;
        let answer = match (viewed, counted) {
            (true, false) => json!({ "views": summary["views"] }),
            (false, true) => json!({ "counts": summary["counts"], "finished": summary["finished"] }),
            _ => summary.clone(),
        };
        show(client, &answer, || {
            let mut said = Vec::new();
            if viewed {
                said.push(views(&format!("{called} or its {rows}"), &summary["views"]));
            }
            if counted {
                said.push(counts(&summary["counts"], rows));
            }
            said.join("\n\n")
        });
        return Ok(());
    }
    let query = if asked.is_empty() { String::new() } else { format!("?{}", asked.join("&")) };
    // Each path written where it is sent, which the `headless` gate reads.
    let window = match of {
        Of::Board(project) => client.get(&format!("/api/board/{}/activity{query}", encode(project))).await?,
        Of::Table(project, table) => {
            client
                .get(&format!("/api/collections/{}/{}/activity{query}", encode(project), encode(table)))
                .await?
        }
    };
    show(client, &window, || {
        let lines: Vec<String> = list(&window["lines"])
            .iter()
            .map(|line| {
                let row = match line["title"].as_str() {
                    Some(title) => format!("{} {title}", text(line, "record")),
                    None => text(line, "record").to_string(),
                };
                format!(
                    "{}  {row}: {}",
                    kernel::clock::rfc3339(line["ts"].as_i64().unwrap_or(0)),
                    text(line, "said")
                )
            })
            .collect();
        let mut said = if lines.is_empty() {
            format!("nothing has happened on {called} that fits")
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
