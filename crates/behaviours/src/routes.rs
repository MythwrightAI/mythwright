//! `std/next-column`: where a card goes once its stage has merged it or
//! landed it, where the stage's row names nothing else (`routes`): to the
//! row's `pass`, the next column.
//!
//! A router is any behaviour asked once for a card that went on, shown
//! the card ([`card_view`]: its labels, the paths it changed, how much,
//! who made it, what the tests after its merge said) and every stage
//! ([`stage_view`]), which ends saying where: `{ "to": "<column>" }`, or
//! `{ "into": "<branch>" }` for the stage that merges onto that branch.
//! What a team routes by is a behaviour of its own, in JavaScript, named
//! in the row's `routes`; this is the one that ships.

use behaviour::{Behaviour, Failed, Meta, View};
use serde_json::{Value, json};

use crate::plan::{end, setting, text_at, view_of};

pub const NAME: &str = "std/next-column";
/// What it is for, in a sentence: shown where blueprints are listed.
pub const DESCRIPTION: &str = "Moves a card to the next column once its stage has merged or landed it.";
pub const VERSION: &str = "1";

pub struct NextColumn {
    meta: Meta,
}

impl Default for NextColumn {
    fn default() -> NextColumn {
        NextColumn { meta: meta() }
    }
}

impl Behaviour for NextColumn {
    fn meta(&self) -> &Meta {
        &self.meta
    }

    fn next(&self, view: &Value) -> Result<Value, Failed> {
        Ok(next(&view_of(view)?))
    }
}

/// What every router takes.
pub fn takes() -> Vec<behaviour::Setting> {
    let text = |name, sentence| setting(name, "text", Some(json!("")), sentence);
    vec![
        setting("project", "text", None, "The project it works in."),
        setting("item", "text", None, "The card."),
        text("here", "The column whose stage merged or landed it."),
        text("pass", "Where its stage's row says it goes on to."),
        setting(
            "card",
            "table",
            Some(json!({})),
            "The card: labels, paths changed, size, who made it, tests.",
        ),
        setting("stages", "list", Some(json!([])), "Every stage: its column, what it merges with and onto."),
    ]
}

fn meta() -> Meta {
    Meta {
        name: NAME.into(),
        version: VERSION.into(),
        description: DESCRIPTION.into(),
        takes: takes(),
        ends: vec!["on".into()],
        ..Meta::default()
    }
}

pub fn next(view: &View) -> Value {
    let pass = view.about.get("pass").cloned().unwrap_or(json!(""));
    end("on", json!({ "to": pass }))
}

/// What a router is shown of a card.
pub(crate) fn card_view(card: &Value, shown: &Value, tests: Option<&Value>) -> Value {
    let changed = text_at(shown, "/changed");
    // `git diff --stat`'s lines: a path, a bar, and what changed in it.
    let paths: Vec<&str> = changed
        .lines()
        .filter_map(|line| line.split_once('|').map(|(path, _)| path.trim()))
        .filter(|path| !path.is_empty())
        .collect();
    let lines: i64 = changed
        .lines()
        .filter_map(|line| line.split_once('|'))
        .filter_map(|(_, bar)| bar.split_whitespace().next()?.parse::<i64>().ok())
        .sum();
    json!({
        "id": card.get("id").cloned().unwrap_or(Value::Null),
        "title": card.get("title").cloned().unwrap_or(json!("")),
        "labels": card.get("labels").cloned().unwrap_or(json!([])),
        "by": card.get("created_by").or_else(|| card.get("by")).cloned().unwrap_or(json!("")),
        "paths": paths,
        "size": lines,
        "tests": tests.map_or(Value::Null, |ran| json!({ "code": ran.get("code"), "printed": crate::merging::printed(ran) })),
    })
}

/// What a router is shown of a stage.
pub(crate) fn stage_view(row: &Value) -> Value {
    let cell = |name: &str| row.get(name).cloned().unwrap_or(json!(""));
    json!({
        "title": cell("title"), "column": cell("column"), "merges": cell("merges"),
        "into": cell("into"), "pass": cell("pass"),
    })
}

/// The column a router's answer names: its `to`, or the column of the
/// stage that merges onto its `into`. Nothing, for the row's own `pass`.
pub(crate) fn answered(said: &Value, rows: &[Value]) -> Option<String> {
    if let Some(to) = said.get("to").and_then(Value::as_str).filter(|to| !to.is_empty()) {
        return Some(to.to_string());
    }
    let into = said.get("into").and_then(Value::as_str).filter(|into| !into.is_empty())?;
    rows.iter().find(|row| row.get("into").and_then(Value::as_str) == Some(into)).map(|row| {
        match row.get("column").and_then(Value::as_str).filter(|column| !column.is_empty()) {
            Some(column) => column.to_string(),
            None => text_at(row, "/title").to_lowercase().split_whitespace().collect::<Vec<_>>().join("-"),
        }
    })
}
