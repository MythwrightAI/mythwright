//! The race of a package's behaviours against the texts they stand in for:
//! each case of a package that brings both is played twice, once as
//! written (the behaviours, which the names find) and once with every
//! blueprint it applies named by its text's version, and what the factory
//! said comes out the same both ways.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::Value;

/// The blueprints `case` applies of `package` that it brings both as a
/// behaviour and as a text, each with its text's version.
pub fn texts(package: &Path, case: &Path) -> BTreeMap<String, String> {
    let (packages, _) = agents::extension::load_all(package.parent().unwrap());
    let name = package.file_name().unwrap().to_string_lossy().into_owned();
    let Some(extension) = packages.get(&name) else { return BTreeMap::new() };
    let read: Value = serde_json::from_str(&std::fs::read_to_string(case).unwrap()).unwrap();
    let mut found = BTreeMap::new();
    for step in read["steps"].as_array().into_iter().flatten() {
        let Some(applied) = step["apply"].as_str() else { continue };
        let named = format!("{name}/{applied}");
        let (Some(text), true) =
            (extension.blueprints.get(&named), extension.behaviours.contains_key(&named))
        else {
            continue;
        };
        let version = text.lines().find_map(|line| line.trim().strip_prefix("version: ")).unwrap_or_default();
        found.insert(applied.to_string(), version.trim().to_string());
    }
    found
}

/// What the runner says of itself, which is the way of doing it and not
/// what was done (its runs, steps, instances and behaviours), and what the
/// search index says of how far it has come, which goes by the clock.
const OWN: &[&str] =
    &["run.", "step.", "instance.", "behaviour.", "blueprint.", "handler.", "poll.", "trigger.", "search."];

/// Of what a field may say, what tells one way from the other and nothing
/// else: the runner's own ids and its words for a try, the journal's
/// numbers and what is made of one (a mark), the clock, and where the
/// case's daemon was.
const AS_IT_RAN: &[&str] = &[
    "seq",
    "ts",
    "at",
    "run",
    "instance",
    "took",
    "took_ms",
    "ms",
    "elapsed",
    "duration_ms",
    "parent",
    "address",
    "path",
    "mark",
    "doing",
];

/// An event as it is compared: its topic, and its data with what says how
/// it ran left out and a behaviour's name said without its version, as the
/// text's is. Nothing, for what the runner says of itself.
pub fn said(event: &Value) -> Option<String> {
    let topic = event["topic"].as_str()?;
    if OWN.iter().any(|own| topic.starts_with(own)) {
        return None;
    }
    Some(format!("{topic} {}", plain(&event["data"])))
}

/// A run that ended, as it is compared: which handler it was of and what
/// it was begun for, and then everything it said, in a line.
pub fn run<'a>(run: &Value, said: impl Iterator<Item = &'a Value>) -> String {
    let flow = run["flow"].as_str().unwrap_or_default();
    let event = &run["event"];
    let began = match event.is_null() {
        true => String::new(),
        false => format!("{} {}", event["topic"].as_str().unwrap_or_default(), plain(&event["data"])),
    };
    let mut lines: Vec<String> = said.filter_map(self::said).collect();
    lines.sort();
    format!("{flow} for {began}{SPLIT}{}", lines.join(" | "))
}

/// Between what a run is and what it said, in its line.
const SPLIT: char = '\u{1f}';

fn plain(value: &Value) -> Value {
    match value {
        Value::Object(fields) => Value::Object(
            fields
                .iter()
                .filter(|(key, _)| !AS_IT_RAN.contains(&key.as_str()))
                .map(|(key, value)| (key.clone(), plain(value)))
                .collect(),
        ),
        Value::Array(items) => Value::Array(items.iter().map(plain).collect()),
        Value::String(text) => Value::String(numbered(&made_up(&unversioned(text)))),
        other => other.clone(),
    }
}

/// Every id the factory made up in a text (`ch_1m8fvm3r1pxes8rk`, and in
/// `user:acct_…`), said by its kind alone: each play makes up its own.
fn made_up(text: &str) -> String {
    let mut said = String::new();
    let mut rest = text;
    while let Some(at) = rest.find('_') {
        let kind_from = rest[..at].rfind(|c: char| !c.is_ascii_lowercase()).map_or(0, |at| at + 1);
        let after = &rest[at + 1..];
        let made =
            after.find(|c: char| !(c.is_ascii_lowercase() || c.is_ascii_digit())).unwrap_or(after.len());
        let kind = &rest[kind_from..at];
        if (2..=5).contains(&kind.len()) && made >= 12 {
            said.push_str(&rest[..at]);
            said.push_str("_…");
            rest = &after[made..];
        } else {
            said.push_str(&rest[..=at]);
            rest = after;
        }
    }
    said.push_str(rest);
    said
}

/// The journal's numbers in a text (`once asked 1581`), each said as `#`:
/// the two ways number their events each as they come.
fn numbered(text: &str) -> String {
    let mut said = String::new();
    let mut digits = String::new();
    for c in text.chars().chain(std::iter::once(' ')) {
        if c.is_ascii_digit() {
            digits.push(c);
            continue;
        }
        said.push_str(if digits.len() >= 3 { "#" } else { &digits });
        digits.clear();
        said.push(c);
    }
    said.pop();
    said
}

/// `<package>/<name>@<version>` said as `<package>/<name>`.
fn unversioned(text: &str) -> String {
    match text.rsplit_once('@') {
        Some((name, version)) if name.contains('/') && version.chars().all(|c| c.is_ascii_digit()) => {
            name.into()
        }
        _ => text.into(),
    }
}

/// Holds the two ways to having said the same: each main run, and each
/// run a step of the case waited for, in turn, was of the same handler,
/// begun for the same thing, and said the same things. What nothing in
/// the case waited for goes by the clock (a look heard before or after a
/// ticket it brought was written down says it is due again or does not),
/// and is held only by what the program was asked and what it holds,
/// which each case holds exactly both ways.
pub fn same(case: &Path, written: &[String], texts: &[String]) {
    let shown =
        |all: &[String]| all.iter().map(|line| line.replace(SPLIT, "\n    said: ")).collect::<Vec<_>>();
    assert!(
        written == texts,
        "{}: the behaviours and the texts they stand in for said otherwise.\nas the behaviours:\n  {}\nas the texts:\n  {}",
        case.display(),
        shown(written).join("\n  "),
        shown(texts).join("\n  ")
    );
    assert!(!written.is_empty(), "{}: no run came about both ways to hold to the other", case.display());
}
