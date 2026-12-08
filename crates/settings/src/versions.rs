//! Which versions a project's file of settings has been at, and what
//! changed at each: kept with the file's last version, so that a file
//! written from an earlier version is told what changed since and by
//! whom, and `settings versions` lists them.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::file::{Rows, said_as};

/// How many versions are kept of each file: the latest, and those before.
pub const KEPT: usize = 50;

/// One version of a file's rows: who wrote it, when, and what changed.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Version {
    pub version: i64,
    /// Who wrote the rows, as an actor; nothing where it is not known.
    #[serde(default)]
    pub by: String,
    pub at: i64,
    /// What changed, a sentence each.
    #[serde(default)]
    pub said: Vec<String>,
}

/// What changed between two sayings of the same file's rows, a sentence
/// each: a row added, a row taken away, a row's cells changed.
pub fn between(before: &Rows, after: &Rows) -> Vec<String> {
    let rows = |said: &Rows| -> BTreeMap<(String, String), serde_json::Map<String, Value>> {
        let mut rows = BTreeMap::new();
        for table in &said.tables {
            let key = table.order.first().cloned().unwrap_or_else(|| "title".into());
            for row in &table.rows {
                let called = row.cells.get(&key).and_then(Value::as_str).unwrap_or_default().to_string();
                rows.insert((said_as(&table.name).to_string(), called), row.cells.clone());
            }
        }
        rows
    };
    let (was, now) = (rows(before), rows(after));
    let mut said = Vec::new();
    if before.columns.is_some() && after.columns.is_some() && before.columns != after.columns {
        said.push(format!(
            "made the board's columns {}",
            after.columns.clone().unwrap_or_default().join(", ")
        ));
    }
    if let (Some(was), Some(now)) = (&before.colours, &after.colours) {
        let drawn: Vec<String> = now
            .iter()
            .filter(|one| !was.contains(one))
            .map(|(column, hue)| format!("`{column}` {hue}"))
            .chain(
                was.iter()
                    .filter(|(column, _)| !now.iter().any(|(said, _)| said == column))
                    .map(|(column, _)| format!("`{column}` as its board declares")),
            )
            .collect();
        if !drawn.is_empty() {
            said.push(format!("drew the board's columns {}", drawn.join(", ")));
        }
    }
    if before.blocked_start != after.blocked_start {
        said.push(format!(
            "made a blocked card's start `{}`",
            after.blocked_start.as_deref().unwrap_or("allow")
        ));
    }
    if before.freed != after.freed {
        said.push(format!(
            "made a card freed `{}`",
            after.freed.as_deref().unwrap_or(typed::depends::Freed::WORDS[0])
        ));
    }
    if before.channel != after.channel {
        said.push(match &after.channel {
            Some(channel) => format!("made the fleet report in #{channel}"),
            None => "made the fleet report in the project's own channel".to_string(),
        });
    }
    for ((table, called), cells) in &now {
        match was.get(&(table.clone(), called.clone())) {
            None => said.push(format!("added `{called}` to `{table}`")),
            Some(before) if before != cells => {
                let mut names: Vec<&str> = cells
                    .iter()
                    .filter(|(name, value)| before.get(*name) != Some(value))
                    .map(|(name, _)| name.as_str())
                    .chain(before.keys().filter(|name| !cells.contains_key(*name)).map(String::as_str))
                    .collect();
                names.sort_unstable();
                names.dedup();
                let names: Vec<String> = names.iter().map(|name| format!("`{name}`")).collect();
                said.push(format!("changed {} of `{called}` in `{table}`", names.join(", ")));
            }
            Some(_) => {}
        }
    }
    for (table, called) in was.keys() {
        if !now.contains_key(&(table.clone(), called.clone())) {
            said.push(format!("took `{called}` out of `{table}`"));
        }
    }
    said
}

/// `versions` with `version` added, the oldest let go past [`KEPT`].
pub fn with(mut versions: Vec<Version>, version: Version) -> Vec<Version> {
    versions.retain(|kept| kept.version < version.version);
    versions.push(version);
    let over = versions.len().saturating_sub(KEPT);
    versions.drain(..over);
    versions
}

/// What changed since `from`, in a sentence: each later version with what
/// it changed and who wrote it.
pub fn since(versions: &[Version], from: i64) -> String {
    let later: Vec<String> = versions
        .iter()
        .filter(|version| version.version > from)
        .map(|version| {
            let what = if version.said.is_empty() {
                "changed the rows".to_string()
            } else {
                version.said.join(", ")
            };
            let by = if version.by.is_empty() { String::new() } else { format!(" ({})", version.by) };
            format!("version {} {what}{by}", version.version)
        })
        .collect();
    later.join("; ")
}
