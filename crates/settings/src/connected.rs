//! A pipeline that fills a table from a file, connected once (smart
//! connect, `std/connect`, crate `sources`): kept as a row of `fills` like
//! any, it is where its table came from, and nothing runs it again. Its
//! one round is the run that connected it, found by the file it names.

use conductor::{Engine, InstanceFilter, InstanceInfo};
use kernel::Result;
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
pub async fn connecting(engine: &Engine, project: &str, path: &str) -> Result<Vec<InstanceInfo>> {
    let filter = InstanceFilter {
        project: Some(project.to_string()),
        behaviour: Some(CONNECTS.into()),
        limit: 200,
        ..Default::default()
    };
    let mut found: Vec<InstanceInfo> = engine
        .instances(filter)
        .await?
        .into_iter()
        .filter(|one| one.params.get("path").and_then(Value::as_str) == Some(path))
        .collect();
    found.sort_by_key(|one| std::cmp::Reverse(one.created));
    Ok(found)
}

/// The file a row's contract came from, where it is one connected once.
pub fn file_of(row: &Record) -> Option<String> {
    let text = row.data.get(typed::contract::CONTRACT).and_then(Value::as_str).unwrap_or_default();
    let contract = typed::contract::read(text).ok()?;
    (contract.source.kind == "file").then_some(contract.source.path)
}
