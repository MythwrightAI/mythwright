//! How a project runs its work, as plain values: the one row of its table
//! `run-mode` ([`TABLE`]), one of four modes (card 1426, spec
//! @-topics-1377). The record of what happens is on in every mode; only who
//! decides the next step changes.
//!
//! - `guided`: a blueprint (`std/guided`) works each step, checked, and a
//!   person approves each gate.
//! - `autopilot`, the default: the same, but a gate passes as its checks
//!   pass; a person is asked only when a step's rounds run out, or where it
//!   spends, publishes or deletes.
//! - `agent`: the agent decides, by its own judgment, with the factory's
//!   commands as its tools; no guided process is started.
//! - `direct`: the person directs it, step by step in the channel; no guided
//!   process is started.
//!
//! A project that never said is under the default, with no table. The
//! conductor keeps nothing of it: whatever begins a guided process reads it,
//! and a guided process reads it again at each gate.

use serde_json::{Map, Value, json};

/// The table a project's mode is the one row of.
pub const TABLE: &str = "run-mode";

/// The model its rows are, by which a value of one is checked ([`fits`]) wherever it is written.
pub const MODEL: &str = "run-mode";

/// What the setting is called, its table and its one row.
pub const ROW: &str = "How its work is run";

/// The modes, the default among them.
pub const MODES: &[&str] = &["guided", "autopilot", "agent", "direct"];

/// The mode that has a person asked at every gate.
pub const ASKS: &str = "guided";

/// A project's mode where it says none.
pub const DEFAULT: &str = "autopilot";

/// What each mode is called where a person reads it, by the word it is written with.
pub const SAID: &[(&str, &str)] =
    &[("guided", "Guided"), ("autopilot", "Autopilot"), ("agent", "Agent decides"), ("direct", "You direct")];

/// Whether a guided process works the steps under `mode`: under `guided` and `autopilot`, and not where the agent
/// decides or the person directs.
pub fn guided(mode: &str) -> bool {
    matches!(mode, "guided" | "autopilot")
}

/// Which way a project's mode goes that has fewer people asked, and what going it takes (decision 0047): from Guided to
/// any other, and from any to the agent deciding.
pub(crate) fn eases() -> crate::eased::Eases {
    let said = json!({ "from": [ASKS], "to": ["agent"], "takes": kernel::principal::GATES_WRITE });
    serde_json::from_value(said).expect("a mode's guard is written here")
}

/// The mode the rows of the table say: its row's, or the default where none says one. A table somebody gave a second
/// row is under Guided where either says it, so that a row added never has fewer people asked.
pub fn of_rows(rows: &[&Map<String, Value>]) -> &'static str {
    let says = |row: &&Map<String, Value>| row.get("mode").and_then(Value::as_str) == Some(ASKS);
    let named = |row: &&Map<String, Value>| row.get("title").and_then(Value::as_str) == Some(ROW);
    let row = rows.iter().copied().find(says).or(rows.iter().copied().find(named)).or(rows.first().copied());
    let said = row.and_then(|row| row.get("mode")).and_then(Value::as_str).unwrap_or_default();
    MODES.iter().find(|mode| **mode == said).copied().unwrap_or(DEFAULT)
}

/// The row a project is first given: the default.
pub fn first_row() -> Map<String, Value> {
    let mut row = Map::new();
    row.insert("title".into(), Value::from(ROW));
    row.insert("mode".into(), Value::from(DEFAULT));
    row
}

/// The table as a project is given it ([`TABLE`]).
pub fn table() -> Value {
    json!({
        "name": TABLE,
        "title": ROW,
        "description": "How the project's work is run: `guided`, `autopilot` (the default), `agent` or `direct`. The record is kept in every mode.",
        "model": MODEL,
        "takes": "projects:write",
        "fields": {
            "title": { "type": "text", "required": true },
            "mode": { "type": "choice", "of": MODES },
        },
        "views": { TABLE: { "kind": "table" } },
        // Who changed how the project's work is run, and when.
        "history": {
            "record.created": "{actor} added it",
            "record.updated": "{actor} changed its {changed}",
            "record.removed": "{actor} took it away",
        },
    })
}

/// Whether a cell of its row (`name`) is what the setting allows: a sentence of what it may be where it is not.
/// Asked at every door that writes a row (`crate::models::RUN_MODE`).
pub fn fits(row: &Map<String, Value>, name: &str) -> Result<(), String> {
    match (name, row.get(name)) {
        (_, None | Some(Value::Null)) => Ok(()),
        ("mode", Some(Value::String(mode))) if MODES.contains(&mode.as_str()) => Ok(()),
        ("mode", Some(other)) => Err(format!(
            "`mode` of {ROW:?} is one of {}, and not {other}",
            MODES.iter().map(|mode| format!("`{mode}`")).collect::<Vec<_>>().join(", ")
        )),
        _ => Ok(()),
    }
}
