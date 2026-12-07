//! How long a project keeps its runs whole, and when it packs them, as
//! plain values: the one row of its table `runs-kept` ([`TABLE`]).
//!
//! A run that ended is whole in its project's journal for so many days
//! after the day it ended, and is then packed into the project's archive
//! (`runs::archive`) by the project's conductor's nightly process
//! (`std/runs-kept`): at the time of day the row says, in its zone, whose
//! days are the days counted and the days a part is named by. A cell that
//! says nothing is the factory's: its owner's span (`mw logs
//! --runs-whole`), three in the morning in the owner's zone, and an hour
//! at most a night.

use serde_json::{Map, Value, json};

/// The table a project's setting is the one row of.
pub const TABLE: &str = "runs-kept";

/// The model its rows are, by which a value of one is checked ([`fits`]) wherever it is written.
pub const MODEL: &str = "runs-kept";

/// What the setting is called, its table and its one row.
pub const ROW: &str = "How long its runs are kept";

/// The most days a run is kept whole: a hundred years, as logs are.
pub const MOST_DAYS: u64 = 36_500;

/// The most minutes a night's packing is given.
pub const MOST_MINUTES: u64 = 1_440;

/// For how long a project keeps its runs whole.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Whole {
    /// As the factory's owner says.
    #[default]
    Factory,
    /// So many days after the day a run ended.
    Days(u32),
    /// Every run whole, never packed.
    Always,
}

/// The setting as its row says it.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Said {
    pub whole: Whole,
    /// The time of day its runs are packed, with its zone; none for the factory's.
    pub at: Option<String>,
    /// For how many minutes a night at most; none for an hour.
    pub within: Option<u32>,
}

fn number(value: Option<&Value>) -> Option<u64> {
    let value = value?;
    value
        .as_u64()
        .or_else(|| value.as_f64().filter(|one| one.fract() == 0.0 && *one >= 0.0).map(|one| one as u64))
}

/// The setting its row says: a cell that says nothing is as it is unsaid.
pub fn of_row(row: &Map<String, Value>) -> Said {
    let days =
        number(row.get("whole_days")).and_then(|days| u32::try_from(days).ok()).filter(|days| *days > 0);
    let whole = match (row.get("always").and_then(Value::as_bool), days) {
        (Some(true), _) => Whole::Always,
        (_, Some(days)) => Whole::Days(days),
        _ => Whole::Factory,
    };
    let at = row.get("at").and_then(Value::as_str).map(str::trim).filter(|at| !at.is_empty());
    let within =
        number(row.get("within")).and_then(|minutes| u32::try_from(minutes).ok()).filter(|one| *one > 0);
    Said { whole, at: at.map(str::to_string), within }
}

/// The row a project is first given: everything as the factory says.
pub fn first_row() -> Map<String, Value> {
    let mut row = Map::new();
    row.insert("title".into(), Value::from(ROW));
    row
}

/// The cells that say `whole`, as a row is written with them.
pub fn cells_of(whole: Whole) -> Map<String, Value> {
    let mut cells = Map::new();
    let (days, always) = match whole {
        Whole::Factory => (Value::Null, Value::Null),
        Whole::Days(days) => (json!(days), Value::Null),
        Whole::Always => (Value::Null, json!(true)),
    };
    cells.insert("whole_days".into(), days);
    cells.insert("always".into(), always);
    cells
}

/// The table as a project is given it ([`TABLE`]): as it first says how
/// long its runs are kept.
pub fn table() -> Value {
    json!({
        "name": TABLE,
        "title": ROW,
        "description": "How long a run that ended stays whole before it is packed into the project's archive, and \
                        when each night. A cell that says nothing is the factory's.",
        "model": MODEL,
        "takes": "projects:write",
        "fields": {
            "title": { "type": "text", "required": true },
            "whole_days": { "type": "number" },
            "always": { "type": "flag" },
            "at": { "type": "text" },
            "within": { "type": "number" },
        },
        "views": { TABLE: { "kind": "table" } },
        // Who changed how long the project's runs are kept, and when.
        "history": {
            "record.created": "{actor} added it",
            "record.updated": "{actor} changed its {changed}",
            "record.removed": "{actor} took it away",
        },
    })
}

/// Whether a cell of its row (`name`), as the row holds it once changed, is
/// what the setting allows: a sentence of what it may be where it is not.
/// Asked at every door that writes a row (`crate::models::RUNS_KEPT`).
pub fn fits(row: &Map<String, Value>, name: &str) -> Result<(), String> {
    let said = row.get(name);
    match (name, said) {
        (_, None | Some(Value::Null)) => Ok(()),
        ("whole_days", Some(days))
            if number(Some(days)).is_some_and(|days| (1..=MOST_DAYS).contains(&days)) =>
        {
            Ok(())
        }
        ("whole_days", Some(days)) => Err(format!(
            "`whole_days` of {ROW:?} is for how many days a run stays whole after the day it ended, from 1 to \
             {MOST_DAYS}; not {days}. Say `always = true` to keep every run whole, or nothing for the factory's"
        )),
        ("always", Some(Value::Bool(_))) => Ok(()),
        ("always", Some(other)) => {
            Err(format!("`always` of {ROW:?} is true or false, whether every run is kept whole; not {other}"))
        }
        ("at", Some(Value::String(at))) if at.trim().is_empty() => Ok(()),
        ("at", Some(Value::String(at))) => {
            behaviour::at::read(at).map(|_| ()).map_err(|why| format!("`at` of {ROW:?}: {why}"))
        }
        ("at", Some(other)) => Err(format!(
            "`at` of {ROW:?} is the time of day its runs are packed, with its zone, as `03:00 Europe/Zagreb`; not \
             {other}"
        )),
        ("within", Some(minutes))
            if number(Some(minutes)).is_some_and(|minutes| (1..=MOST_MINUTES).contains(&minutes)) =>
        {
            Ok(())
        }
        ("within", Some(minutes)) => Err(format!(
            "`within` of {ROW:?} is for how many minutes at most a night's packing goes on, from 1 to \
             {MOST_MINUTES}; not {minutes}"
        )),
        _ => Ok(()),
    }
}
