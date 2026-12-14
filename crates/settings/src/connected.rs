//! A pipeline that fills a table from a file (smart connect,
//! `std/connect`, crate `sources`): kept as a row of `fills` like any, it
//! is where its table came from. Connected once, nothing runs it again,
//! and its one round is the run that connected it; kept in sync, each
//! Sync now is a round of its own (`sync-<row>-<n>`), and so is each round
//! it begins by itself (`std/synced`): on a timer, at a time of day, or as
//! the file changes. Found by the file it names.

use kernel::Result;
use runner::{Engine, ProcessFilter, ProcessInfo};
use serde_json::Value;
use studio::Record;

/// What connects a file, and which of its runs is its round.
pub const CONNECTS: &str = "std/connect";
pub const ROUND: &str = "main";

/// How many values a round left out: what it says it counted, or else
/// those it lists.
pub fn refused(said: &Value) -> usize {
    said.get("refused_count")
        .and_then(Value::as_u64)
        .map(|n| n as usize)
        .unwrap_or_else(|| said.get("refused").and_then(Value::as_array).map_or(0, Vec::len))
}

/// What connected the file `path` of `project`, the latest first.
pub async fn connecting(engine: &Engine, project: &str, path: &str) -> Result<Vec<ProcessInfo>> {
    let filter = ProcessFilter {
        project: Some(project.to_string()),
        behaviour: Some(CONNECTS.into()),
        limit: 200,
        ..Default::default()
    };
    let mut found: Vec<ProcessInfo> = engine
        .processes(filter)
        .await?
        .into_iter()
        .filter(|one| one.params.get("path").and_then(Value::as_str) == Some(path))
        .collect();
    found.sort_by_key(|one| std::cmp::Reverse(one.created));
    Ok(found)
}

/// What connected the file `path` for the pipeline of row `id`, and each
/// round of it since (`sync-<id>-<n>`), the latest first: what connected
/// it is the latest that connected the file, connecting it again being
/// refused while its pipeline is there.
pub async fn rounds_of(engine: &Engine, project: &str, id: &str, path: &str) -> Result<Vec<ProcessInfo>> {
    let all = connecting(engine, project, path).await?;
    let mine = format!("sync-{id}-");
    let first = all.iter().find(|one| one.key.starts_with("connect-")).cloned();
    Ok(all.into_iter().filter(|one| one.key.starts_with(&mine)).chain(first).collect())
}

/// The file a row's contract came from, where it is a file's.
pub fn file_of(row: &Record) -> Option<String> {
    let text = row.data.get(typed::contract::CONTRACT).and_then(Value::as_str).unwrap_or_default();
    let contract = typed::contract::read(text).ok()?;
    (contract.source.kind == "file").then_some(contract.source.path)
}

/// When the next round of the pipeline of row `id` begins by itself, in
/// ms, where its contract says when (`when`) and it is on: its timer's end
/// (`std/later`, begun by its `std/synced`) or the next time of day. None
/// for a file synced as it changes, which nobody can say.
pub async fn next_round(engine: &Engine, project: &str, id: &str, when: &str, on: bool) -> Option<i64> {
    // A retention pipeline's `[retain] when` is `every` or `at`, as a file's may be.
    match typed::when::of_file(when).or_else(|_| typed::when::of_retain(when)).ok()? {
        _ if !on => None,
        typed::when::When::At(at) => behaviour::at::read(&at).ok()?.next_after(engine.journal().now_ms()),
        typed::when::When::Every(ms) => {
            let filter = ProcessFilter {
                project: Some(project.to_string()),
                behaviour: Some("std/later".into()),
                live_only: true,
                limit: 500,
                ..Default::default()
            };
            let timers = engine.processes(filter).await.ok()?;
            let timer =
                timers.iter().find(|one| one.params.get("about").and_then(Value::as_str) == Some(id))?;
            Some(timer.created + ms as i64)
        }
        _ => None,
    }
}
