//! What the command line prints of what the daemon answered: plain
//! functions of the answer, a board's Analytics and who opens what. They
//! came out of the command line (`cli`'s `analysed.rs` and `members.rs`)
//! when that crate was at its ceiling.

use serde_json::Value;

use crate::printed::{table, took};

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().unwrap_or_default()
}

fn list(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

/// Who is in what, a line each.
pub fn members(kept: &Value) -> String {
    let mut lines = Vec::new();
    for (workspace, members) in kept["workspaces"].as_object().into_iter().flatten() {
        let all: Vec<String> = members
            .as_object()
            .into_iter()
            .flatten()
            .map(|(member, reach)| format!("{member} ({})", reach.as_str().unwrap_or_default()))
            .collect();
        lines.push(format!(
            "workspace {workspace}: {}",
            if all.is_empty() { "nobody".into() } else { all.join(", ") }
        ));
    }
    for (project, named) in kept["projects"].as_object().into_iter().flatten() {
        let all: Vec<&str> = named.as_array().into_iter().flatten().filter_map(Value::as_str).collect();
        lines.push(format!("project {project}: named {}", all.join(", ")));
    }
    let closed: Vec<&str> =
        kept["closed"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    if !closed.is_empty() {
        lines.push(format!("closed to their workspace: {}", closed.join(", ")));
    }
    lines.join("\n")
}

/// Who looked, and how many views each day.
pub fn views(project: &str, views: &Value) -> String {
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
pub fn counts(counts: &Value) -> String {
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
pub fn times(read: &Value, now: i64) -> String {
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
