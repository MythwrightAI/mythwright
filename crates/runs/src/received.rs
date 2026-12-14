//! What is kept of what a step was handed once it has ended: what a run's
//! page shows as the step's Received (card 904, V0).
//!
//! While a step is in hand its row keeps the whole of what it was decided
//! as, which is what it is taken up as after a stop. As it ends, its row
//! is written with its key, its action, its `timeout` and `desired` (the
//! state it was meant to reach, card 904's M1), and what it was handed (`with`, and the list it was done for, `each`) cut to so many
//! bytes as the owner says (`journal::letgo::Keeping::received_kept`).
//! Nothing else of the decision is kept: its `env` names secrets, its
//! hooks and rules are the behaviour's, not what the step was handed.
//!
//! The cut is counted over `with` and `each` written out as JSON
//! together. Where they come to more than is kept, the largest of their
//! values goes first (a field of `with`, an element of `each`), each
//! made the text `… cut: <n> bytes`, until what is left fits or nothing
//! more can be cut. `with` stays a mapping and `each` a list, so the row
//! still reads as a decision after a stop (`crate::asked::decided`), and
//! the step is taken up as ended. The text is only for reading: a step
//! that has ended is never begun again from its row.
//!
//! Whoever its run is kept from is handed none of it
//! ([`crate::asked::key_and_action`], in `crate::handed`).
//!
//! But for where it acted ([`ACTED_IN`]): the channel it said something or
//! asked an agent in, the conversation it went on with, and the table and
//! project of the rows it wrote or read, each a short name kept whole
//! however little else is, since who may read its run is judged by them
//! (`crate::handed::places`, card 1076). They are names, never what was
//! said there or written.

use serde_json::{Map, Value, json};

/// What a value that was cut is made: said for whoever reads the step.
pub fn cut_text(bytes: usize) -> String {
    format!("… cut: {bytes} bytes")
}

/// Whether `value` is what a value that was cut is made.
pub fn was_cut(value: &Value) -> bool {
    value.as_str().is_some_and(|text| text.starts_with("… cut: ") && text.ends_with(" bytes"))
}

/// Where a step's row keeps where it acted, once it has ended.
pub const ACTED_IN: &str = "acted_in";

/// What of what a step was handed says where it acted, as [`ACTED_IN`]
/// keeps it.
pub const PLACES: [&str; 4] = ["channel", "thread", "collection", "project"];

/// The longest name of a place kept: any longer is no name of one, and is
/// kept as it is cut with the rest.
const PLACE_MOST: usize = 300;

/// What is kept of `decided` once its step has ended, with what it was
/// handed cut to `most` bytes. With nought, only its key and action, and
/// where it acted.
pub fn kept(decided: &Value, most: usize) -> Value {
    let mut kept = crate::asked::key_and_action(decided);
    let acted: Map<String, Value> = PLACES
        .iter()
        .filter_map(|name| {
            let said = decided.get("with")?.get(*name)?.as_str().filter(|said| !said.is_empty())?;
            (said.len() <= PLACE_MOST).then(|| (name.to_string(), json!(said)))
        })
        .collect();
    if !acted.is_empty() {
        kept[ACTED_IN] = Value::Object(acted);
    }
    if most == 0 {
        return kept;
    }
    // Small, and what a run's page judges the step by: kept whole, beside the budget.
    for small in ["timeout", "desired"] {
        if let Some(value) = decided.get(small).filter(|value| !value.is_null()) {
            kept[small] = value.clone();
        }
    }
    let mut with = decided.get("with").and_then(Value::as_object).cloned().unwrap_or_default();
    let mut each = decided.get("each").and_then(Value::as_array).cloned();
    cut(&mut with, each.as_mut(), most);
    kept["with"] = Value::Object(with);
    if let Some(each) = each {
        kept["each"] = Value::Array(each);
    }
    kept
}

/// Whether `decided`, as a step's row keeps it, says what the step was
/// handed: a step that ended before this was kept keeps its key and
/// action alone, and its Received is said not to be kept.
pub fn says_received(decided: &Value) -> bool {
    decided.get("with").is_some_and(Value::is_object)
}

fn size(value: &Value) -> usize {
    serde_json::to_string(value).map_or(0, |text| text.len())
}

/// Where a value of what was handed is: a field of `with`, or an element
/// of `each`.
enum At {
    With(String),
    Each(usize),
}

fn cut(with: &mut Map<String, Value>, mut each: Option<&mut Vec<Value>>, most: usize) {
    let whole = |with: &Map<String, Value>, each: &Option<&mut Vec<Value>>| {
        size(&json!({ "with": with, "each": each.as_deref() }))
    };
    let mut now = whole(with, &each);
    while now > most {
        let mut largest: Option<(At, usize)> = None;
        for (name, value) in with.iter() {
            let bytes = size(value);
            if !was_cut(value) && largest.as_ref().is_none_or(|(_, most)| bytes > *most) {
                largest = Some((At::With(name.clone()), bytes));
            }
        }
        for (at, value) in each.as_deref().into_iter().flatten().enumerate() {
            let bytes = size(value);
            if !was_cut(value) && largest.as_ref().is_none_or(|(_, most)| bytes > *most) {
                largest = Some((At::Each(at), bytes));
            }
        }
        let Some((at, bytes)) = largest else { return };
        let short = Value::String(cut_text(bytes));
        match at {
            At::With(name) => drop(with.insert(name, short)),
            At::Each(at) => {
                if let Some(each) = each.as_deref_mut() {
                    each[at] = short;
                }
            }
        }
        now = whole(with, &each);
    }
}
