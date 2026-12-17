//! What `project stop`, `project start` and `project show` say of a project
//! whose work is stopped (`help stopwork`).

use serde_json::Value;

use crate::client::{now_ms, took};
use crate::shown::{list, text};

/// What came of a press of `stop`, or of `start`.
pub fn said(project: &str, stop: bool, now: &Value) -> String {
    let mut lines = match (stop, now["started"].as_bool()) {
        (true, _) => {
            vec![standing(project, now).unwrap_or_else(|| format!("The work of `{project}` goes on."))]
        }
        (false, Some(true)) => vec![format!("The work of `{project}` goes on from where it was stopped.")],
        (false, _) => vec![format!("The work of `{project}` was not stopped.")],
    };
    if let Some(more) = now["said"].as_str() {
        lines.push(format!("{more}."));
    }
    lines.join("\n")
}

/// How the work of `project` stands where it is stopped; nothing where it is not.
pub fn standing(project: &str, now: &Value) -> Option<String> {
    let hold = now.get("stopped").filter(|hold| !hold.is_null())?;
    let through = match hold["through"].as_str() {
        Some(key) => format!(" through the key `{key}`"),
        None => String::new(),
    };
    let until = match hold["until"].as_i64() {
        Some(until) => {
            format!(" for another {}", took(((until - now_ms()).max(0) + 59_999) / 60_000 * 60_000))
        }
        None => String::new(),
    };
    let by = text(hold, "by_name");
    let waits: Vec<&str> = list(&now["waits_for"]).iter().filter_map(Value::as_str).collect();
    Some(match hold["stands"] == "holding" {
        true if !waits.is_empty() => format!(
            "The work of `{project}` is being stopped ({by}{through}): it waits for {}, which is not cut half way.",
            waits.join(", ")
        ),
        true => format!("The work of `{project}` is being stopped ({by}{through})."),
        false => format!(
            "The work of `{project}` is stopped{until} ({by} stopped it{through}). `{} project start {project}` has it \
             go on.",
            brand::CLI
        ),
    })
}
