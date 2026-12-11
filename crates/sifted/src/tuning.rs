//! The search's settings: which index it keeps, how what it holds is
//! split, how what it finds is ranked, whether a word typed wrong is
//! tried as one near it, and how far it reads to fill a page for
//! somebody who may read little. Each is a setting with a default and
//! its checks here, none a rule of the program's: a factory says
//! otherwise where it likes (`mw search --set`, `PUT
//! /api/search/settings`), and what it says is kept as one row of the
//! factory's journal (`search`, `settings`) written with `search.tuned`.
//!
//! The defaults were chosen against a small table of cases in the
//! search's suite (`ranked.rs`): what is called by the words before what
//! only says them, what is written to be read (a document, a topic) a
//! little before what was said in passing (a message), the latest of two
//! that say the same before the older, and what is of the project being
//! looked at before what is of another.

use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::{Map, Value, json};

use crate::index::{ANALYSES, PARTS, STEMS, WORDS};

/// The kinds a weight is given to where nobody says, each with its weight.
const KIND_WEIGHTS: &[(&str, f64)] =
    &[("card", 1.1), ("document", 1.2), ("topic", 1.2), ("record", 1.0), ("file", 0.9), ("message", 0.8)];

/// How the search goes.
#[derive(Clone, Debug, PartialEq)]
pub struct Tuning {
    /// Which index is kept, by name: `fts5` unless another is offered and named.
    pub index: String,
    /// How what is kept is split ([`ANALYSES`]): `words` or `stems`, and
    /// `parts` where parts of words are looked in too.
    pub analysis: Vec<String>,
    /// What a word in what something is called counts, against one in what it says.
    pub title: f64,
    pub body: f64,
    /// What something found only among parts of words counts, against one found by its words.
    pub parts: f64,
    /// How much more what changed lately counts: as much more again, at
    /// the most, as this says, halved for every `half_life`.
    pub recent: f64,
    pub half_life: u64,
    /// What each kind counts for; a kind not listed counts for one.
    pub kinds: BTreeMap<String, f64>,
    /// What something of the project being looked at counts for, against another's.
    pub here: f64,
    /// Whether a word that finds nothing is tried as one of the index's near it.
    pub typos: bool,
    /// From how many letters a word may be one edit from what is tried, and two.
    pub one_edit_from: usize,
    pub two_edits_from: usize,
    /// How many of what is found are read at most to fill a page for
    /// somebody who may read only some of it.
    pub most_read: usize,
}

impl Default for Tuning {
    fn default() -> Tuning {
        Tuning {
            index: crate::fts::NAME.to_string(),
            analysis: vec![WORDS.to_string(), PARTS.to_string()],
            title: 6.0,
            body: 1.0,
            parts: 0.5,
            recent: 0.5,
            half_life: 30 * 86_400_000,
            kinds: KIND_WEIGHTS.iter().map(|(kind, weight)| (kind.to_string(), *weight)).collect(),
            here: 1.5,
            typos: true,
            one_edit_from: 4,
            two_edits_from: 8,
            most_read: 1000,
        }
    }
}

/// A setting as it is shown: what it is called, what it is now, what it
/// is where nobody says, and what it is for.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Shown {
    pub name: String,
    /// `word`, `words`, `number`, `whole`, `flag` or `duration`.
    pub kind: &'static str,
    pub value: Value,
    pub default: Value,
    pub sentence: &'static str,
}

/// Every setting there is but a kind's weight (`kind.<kind>`), each with
/// its kind and its sentence.
const SETTINGS: &[(&str, &str, &str)] = &[
    ("index", "word", "Which index is kept: `fts5` (SQLite's), or another offered by name."),
    (
        "analysis",
        "words",
        "How what is kept is split: `words` or `stems` (English words brought to their stems), and `parts` to find parts of words and Chinese, Japanese and Korean.",
    ),
    (
        "weight.title",
        "number",
        "What a word in what something is called counts, against one in what it says.",
    ),
    ("weight.body", "number", "What a word in what something says counts."),
    (
        "weight.parts",
        "number",
        "What something found only among parts of words counts, against what is found by its words.",
    ),
    ("weight.here", "number", "What something of the project being looked at counts, against another's."),
    (
        "recent.weight",
        "number",
        "How much more what changed just now counts: as much again as this, halved for every half-life.",
    ),
    ("recent.half_life", "duration", "How long it takes what changed lately to count half as much more."),
    ("typos", "flag", "Whether a word that finds nothing is tried as one of the index's words near it."),
    (
        "typos.one_edit_from",
        "whole",
        "From how many letters a word may be one letter from what is tried in its place.",
    ),
    (
        "typos.two_edits_from",
        "whole",
        "From how many letters a word may be two letters from what is tried in its place.",
    ),
    (
        "most_read",
        "whole",
        "How many of what is found are read at most to fill a page for somebody who may read only some of it.",
    ),
];

/// The sentence of a kind's weight.
const KIND_SENTENCE: &str =
    "What something of this kind counts for, against what is of another; one where nobody says.";

fn number(name: &str, value: &Value) -> Result<f64, String> {
    match value.as_f64() {
        Some(number) if number.is_finite() && (0.0..=1000.0).contains(&number) => Ok(number),
        _ => Err(format!("`{name}` is a number from 0 to 1000; it was given {value}")),
    }
}

fn whole(name: &str, value: &Value, least: u64) -> Result<usize, String> {
    match value.as_u64() {
        Some(whole) if whole >= least && whole <= 100_000 => Ok(whole as usize),
        _ => Err(format!("`{name}` is a whole number from {least} to 100000; it was given {value}")),
    }
}

/// A value as it was typed (`8`, `true`, `words,parts`), read as the setting it is for takes it.
pub fn typed(name: &str, text: &str) -> Value {
    let text = text.trim();
    if text.is_empty() || text == "default" {
        return Value::Null;
    }
    match kind_of(name) {
        Some("number" | "whole") => text.parse::<f64>().map_or_else(|_| json!(text), |n| json!(n)),
        Some("flag") => match text {
            "true" | "on" | "yes" => json!(true),
            "false" | "off" | "no" => json!(false),
            _ => json!(text),
        },
        Some("words") => json!(text.split([',', ' ']).filter(|one| !one.is_empty()).collect::<Vec<_>>()),
        _ => json!(text),
    }
}

fn kind_of(name: &str) -> Option<&'static str> {
    if name.starts_with("kind.") {
        return Some("number");
    }
    SETTINGS.iter().find(|(one, ..)| *one == name).map(|(_, kind, _)| *kind)
}

impl Tuning {
    /// What `said` says (each setting by its name; one not said is its
    /// default), checked: why not, in a sentence, where it is wrong.
    pub fn read(said: &Map<String, Value>) -> Result<Tuning, String> {
        let mut tuning = Tuning::default();
        for (name, value) in said {
            tuning.set(name, value)?;
        }
        Ok(tuning)
    }

    fn set(&mut self, name: &str, value: &Value) -> Result<(), String> {
        if value.is_null() {
            return Ok(());
        }
        if let Some(kind) = name.strip_prefix("kind.") {
            if kind.is_empty() || !kind.chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | '/')) {
                return Err(format!(
                    "`{name}` names no kind: `kind.` is followed by a kind, such as `kind.card`"
                ));
            }
            self.kinds.insert(kind.to_string(), number(name, value)?);
            return Ok(());
        }
        match name {
            "index" => {
                let Some(index) = value.as_str().map(str::trim).filter(|one| !one.is_empty()) else {
                    return Err(format!(
                        "`index` is the name of an index, such as `fts5`; it was given {value}"
                    ));
                };
                self.index = index.to_string();
            }
            "analysis" => {
                let listed: Vec<String> = match value {
                    Value::Array(listed) => {
                        listed.iter().filter_map(Value::as_str).map(str::to_string).collect()
                    }
                    Value::String(said) => {
                        said.split([',', ' ']).filter(|one| !one.is_empty()).map(str::to_string).collect()
                    }
                    other => {
                        return Err(format!(
                            "`analysis` is a list of ways of splitting; it was given {other}"
                        ));
                    }
                };
                if let Some(wrong) = listed.iter().find(|one| !ANALYSES.contains(&one.as_str())) {
                    return Err(format!(
                        "`{wrong}` is no way of splitting: `analysis` takes `words` or `stems`, and `parts`"
                    ));
                }
                let splits = listed.iter().filter(|one| *one == WORDS || *one == STEMS).count();
                if splits != 1 {
                    return Err("`analysis` says how words are split once: `words` or `stems`, beside `parts` where it is wanted".to_string());
                }
                let mut listed = listed;
                listed.dedup();
                self.analysis = listed;
            }
            "weight.title" => self.title = number(name, value)?,
            "weight.body" => self.body = number(name, value)?,
            "weight.parts" => self.parts = number(name, value)?,
            "weight.here" => self.here = number(name, value)?,
            "recent.weight" => self.recent = number(name, value)?,
            "recent.half_life" => {
                let said = value.as_str().ok_or_else(|| {
                    format!("`{name}` is a length of time, such as `30d`; it was given {value}")
                })?;
                let ms = kernel::duration::parse(said).map_err(|why| format!("`{name}`: {why}"))?;
                if ms == 0 {
                    return Err(format!("`{name}` is longer than nothing"));
                }
                self.half_life = ms;
            }
            "typos" => {
                self.typos = value
                    .as_bool()
                    .ok_or_else(|| format!("`typos` is `true` or `false`; it was given {value}"))?
            }
            "typos.one_edit_from" => self.one_edit_from = whole(name, value, 1)?,
            "typos.two_edits_from" => self.two_edits_from = whole(name, value, 1)?,
            "most_read" => self.most_read = whole(name, value, 1)?,
            other => {
                let names: Vec<String> = SETTINGS.iter().map(|(name, ..)| format!("`{name}`")).collect();
                return Err(format!(
                    "`{other}` is no setting of the search's: there are {} and `kind.<kind>`",
                    names.join(", ")
                ));
            }
        }
        Ok(())
    }

    /// What it says of the setting `name`.
    fn value(&self, name: &str) -> Value {
        match name {
            "index" => json!(self.index),
            "analysis" => json!(self.analysis),
            "weight.title" => json!(self.title),
            "weight.body" => json!(self.body),
            "weight.parts" => json!(self.parts),
            "weight.here" => json!(self.here),
            "recent.weight" => json!(self.recent),
            "recent.half_life" => json!(kernel::duration::format(self.half_life)),
            "typos" => json!(self.typos),
            "typos.one_edit_from" => json!(self.one_edit_from),
            "typos.two_edits_from" => json!(self.two_edits_from),
            "most_read" => json!(self.most_read),
            kind => json!(
                kind.strip_prefix("kind.").and_then(|kind| self.kinds.get(kind)).copied().unwrap_or(1.0)
            ),
        }
    }

    /// Every setting, as it is now and where nobody says.
    pub fn shown(&self) -> Vec<Shown> {
        let usual = Tuning::default();
        let mut shown: Vec<Shown> = SETTINGS
            .iter()
            .map(|(name, kind, sentence)| Shown {
                name: name.to_string(),
                kind,
                value: self.value(name),
                default: usual.value(name),
                sentence,
            })
            .collect();
        let kinds: std::collections::BTreeSet<&String> =
            usual.kinds.keys().chain(self.kinds.keys()).collect();
        shown.extend(kinds.into_iter().map(|kind| {
            let name = format!("kind.{kind}");
            Shown {
                kind: "number",
                value: self.value(&name),
                default: usual.value(&name),
                name,
                sentence: KIND_SENTENCE,
            }
        }));
        shown
    }

    /// What a kind counts for.
    pub fn kind(&self, kind: &str) -> f64 {
        self.kinds.get(kind).copied().unwrap_or(1.0)
    }

    /// Whether parts of words are kept and looked in.
    pub fn parts(&self) -> bool {
        self.analysis.iter().any(|one| one == PARTS)
    }
}

/// `kept` with `changes` over it, a setting given nothing going back to
/// its default: what is kept of the settings once they are changed so.
pub fn changed(
    kept: &Map<String, Value>,
    changes: &Map<String, Value>,
) -> Result<Map<String, Value>, String> {
    let mut now = kept.clone();
    for (name, value) in changes {
        if value.is_null() {
            now.remove(name);
        } else {
            now.insert(name.clone(), value.clone());
        }
    }
    Tuning::read(&now)?;
    Ok(now)
}
