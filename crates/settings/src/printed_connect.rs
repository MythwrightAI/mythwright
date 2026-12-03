//! A file being connected, or a round of one kept in sync, as the command
//! line prints it (`mw connect list|show`): where it stands, what it read,
//! what was proposed and what it changed, and what a round waits to write.
//! Plain functions of what the daemon answers (`/api/connect`).

use serde_json::{Value, json};

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().unwrap_or_default()
}

fn list(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

/// A stage in words.
fn stage(one: &Value) -> String {
    match text(one, "stage") {
        "reading" => "reading the file".into(),
        "proposing" => "asking an agent for a contract".into(),
        "waiting" => "waits for whoever asked to approve it".into(),
        "making" => "making the table".into(),
        "loading" => "loading its rows".into(),
        "syncing" => "syncing the table's rows".into(),
        "synced" | "same" => format!(
            "synced {}: +{} ~{} -{}",
            text(one, "table"),
            one["came"]["added"],
            one["came"]["changed"],
            one["came"]["removed"]
        ),
        "loaded" => format!("made {}: {} rows", text(one, "table"), one["came"]["added"]),
        "failed" => format!("failed: {}", text(one, "error")),
        other => other.to_string(),
    }
}

pub fn line(one: &Value) -> String {
    format!("{}  {}  {}", text(one, "instance"), text(one, "path"), stage(one))
}

/// One, as `show` prints it: where it stands, who proposed what, what it
/// changed of the guess, and the contract to approve.
pub fn shown(one: &Value) -> String {
    let mut out = vec![line(one)];
    // A round waiting for its changes, or for rows to go past its guard: what it is to write.
    let plan = &one["plan"];
    if one["asks"] != json!("contract") && !plan.is_null() {
        let removing: Vec<String> =
            list(&plan["removing"]).iter().map(|row| format!("{} {}", text(row, "id"), row["key"])).collect();
        out.push(format!(
            "+{} ~{} -{} of {} rows: {}",
            plan["adds"],
            plan["changes"],
            plan["removes"],
            plan["total"],
            removing.join(", ")
        ));
        return out.join("\n");
    }
    for changed in list(&one["reshaped"]) {
        out.push(format!("  {}", changed.as_str().unwrap_or_default()));
    }
    let read = &one["read"];
    if !read.is_null() {
        out.push(format!(
            "{} rows, {} columns ({}, {})",
            read["rows"],
            list(&read["columns"]).len(),
            text(read, "format"),
            text(read, "encoding")
        ));
    }
    let by = match one["agent"].as_str() {
        Some(agent) if one["floor"] == json!(false) => format!("Proposed by {agent}."),
        _ => "No agent proposed a contract: this is the factory's own guess.".into(),
    };
    out.push(by);
    for changed in list(&one["changed"]) {
        out.push(format!("  {}", changed.as_str().unwrap_or_default()));
    }
    let wrong = list(&one["wrong"]);
    if !wrong.is_empty() {
        out.push("The agent's answer was not used:".into());
        out.extend(wrong.iter().map(|one| format!("  {}", one.as_str().unwrap_or_default())));
    }
    out.push(String::new());
    out.push(text(one, "text").to_string());
    out.join("\n")
}
