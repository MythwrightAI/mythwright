//! A behaviour's steps laid out (`Meta::steps`, card 904): what a
//! process's page draws before it has run, a flow at a time, and lights
//! as each run goes. Said by the behaviour, beside its cases, and held to
//! them as it is loaded ([`check`], from `Meta::check_cases`): each step it
//! lays out is one some case of that flow decides, so a list cannot name
//! a step the behaviour never decides without its loading saying so.
//!
//! It shows only that each step laid out is decided somewhere. A key a
//! run decides that nothing lays out is still drawn, where it began, by
//! whoever draws a run: nothing a run did is hidden by a list.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::Meta;

/// One step laid out: its key, and a few words of what it does.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LaidOut {
    pub key: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub says: String,
}

/// The flow of a behaviour's own steps, run as its process is applied.
pub const MAIN: &str = "main";

/// Whether the step laid out as `laid` stands for `key`: the same key,
/// or, where `laid` ends in `-`, any key that begins with it.
pub fn stands_for(laid: &str, key: &str) -> bool {
    match laid.strip_suffix('-') {
        Some(_) => key.starts_with(laid),
        None => laid == key,
    }
}

/// What a behaviour hears, by the name a run begun for it is called by:
/// its own, or by its place (`heard-1`, …).
fn heard_names(meta: &Meta) -> Vec<String> {
    let named = |(at, one): (usize, &crate::Hears)| {
        one.name.clone().filter(|name| !name.is_empty()).unwrap_or_else(|| format!("heard-{}", at + 1))
    };
    meta.hears.iter().enumerate().map(named).collect()
}

/// Which flow a case is of: what its view says it was begun by (`by`);
/// else, where it was given something heard and the behaviour hears one
/// thing, that thing; else its own steps.
fn flow_of(case: &crate::Case, heard: &[String]) -> Result<String, String> {
    let view = &case.view;
    if let Some(by) = view.get("by").and_then(Value::as_str).filter(|by| !by.is_empty()) {
        return Ok(by.to_string());
    }
    let given = view.get("heard").is_some_and(|heard| !heard.is_null());
    match (given, heard) {
        (false, _) => Ok(MAIN.to_string()),
        (true, [one]) => Ok(one.clone()),
        (true, _) => Err(format!(
            "its case `{}` is given something heard and says not which of what it hears (`by` of its view): one \
             that lays out its steps says it in each such case",
            case.name
        )),
    }
}

/// The keys a case decides, in its answer or as done in its view.
fn decided(case: &crate::Case) -> Vec<String> {
    let keys = |list: Option<&Value>| -> Vec<String> {
        let each = list.and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
        each.iter().filter_map(|one| one.get("key").and_then(Value::as_str).map(str::to_string)).collect()
    };
    let mut all = keys(case.answer.get("do"));
    all.extend(keys(case.view.get("done")));
    all
}

/// Holds a behaviour's steps laid out to its cases: each flow is its own
/// or one of what it hears, and each step laid out is decided by some
/// case of that flow. A sentence that names what is wrong where one is.
pub fn check(meta: &Meta) -> Result<(), String> {
    if meta.steps.is_empty() {
        return Ok(());
    }
    let heard = heard_names(meta);
    let mut by_flow: std::collections::BTreeMap<String, Vec<String>> = Default::default();
    for case in &meta.cases {
        by_flow.entry(flow_of(case, &heard)?).or_default().extend(decided(case));
    }
    for (flow, laid) in &meta.steps {
        if flow != MAIN && !heard.contains(flow) {
            return Err(format!(
                "`{}` lays out steps of `{flow}`, which is neither its own steps (`main`) nor anything it hears \
                 ({})",
                meta.name,
                heard.join(", ")
            ));
        }
        let keys = by_flow.get(flow).map(Vec::as_slice).unwrap_or_default();
        for one in laid {
            if one.key.is_empty() {
                return Err(format!("`{}` lays out a step of `{flow}` with no key", meta.name));
            }
            if !keys.iter().any(|key| stands_for(&one.key, key)) {
                return Err(format!(
                    "`{}` lays out the step `{}` of `{flow}`, which no case of `{flow}` decides: a case that \
                     decides it says that it does, or the step is not laid out",
                    meta.name, one.key
                ));
            }
        }
    }
    Ok(())
}
