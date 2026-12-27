//! The names a view may say where a page or a command sends it: one it
//! does not have is refused in a sentence, and never dropped, since a
//! filter written `filters` would otherwise be answered as saved while the
//! view shows every row.
//!
//! What is sent is looked at here before it is read (`View::sent`), and
//! nothing else is: a view that is kept, and a draft of one, are read with
//! whatever is in them, since one with a name from before would be lost
//! otherwise, and a view a behaviour declares is read as it always was.
//!
//! What a view says is said once, in `kernel::inside::VIEWS`; here is what
//! only a view that is sent says beside it, and what each thing inside it
//! says. Whoever sends a view back as it was handed out is never refused:
//! what it is handed out with and nobody may say (`back`) is taken, and
//! counts for nothing. A chart and the colour rules refuse a name they do
//! not have as they are read (`charted`, `coloured`), and the keys of
//! `widths`, `figures`, `only` and `lanes` are columns, not names.

use kernel::{Error, Result};
use serde_json::{Map, Value};

/// What a view says only where it is sent: what it is called, what a board's columns show, the order its records are
/// shown in, what it asks as a form, and the name it had until now.
pub const VIEW: &[&str] = &["name", "lanes", "sort", "form", "was"];
/// What a view is handed out with that is the daemon's to say.
pub const VIEW_BACK: &[&str] = &["saved", "visibility", "owner"];

/// A thing inside a view: what it is called, the names it says, and those it is handed out with that count for
/// nothing where they are sent back.
pub struct Part {
    is: &'static str,
    pub says: &'static [&'static str],
    pub back: &'static [&'static str],
    /// What the sentence ends with, beside the names.
    ends: &'static str,
}

pub const SORT: Part = Part { is: "a sort", says: &["field", "down"], back: &[], ends: "" };
pub const CONDITION: Part = Part {
    is: "a condition",
    says: &["field", "is", "value"],
    back: &[],
    ends: ", and conditions are joined in a group as `{ any: [...] }` or `{ all: [...] }`",
};
pub const GROUP: Part = Part {
    is: "a group of conditions",
    says: &["any", "all"],
    back: &[],
    ends: ": one of the two, with its conditions in a list",
};
pub const LANE: Part =
    Part { is: "a column of `lanes`", says: &["only", "text", "sort"], back: &[], ends: "" };
pub const FORM: Part = Part {
    is: "a form",
    says: &["title", "lead", "questions", "thanks", "limit"],
    back: &["id", "senders", "granted_by"],
    ends: "",
};
pub const QUESTION: Part =
    Part { is: "a question", says: &["field", "ask", "help", "required"], back: &[], ends: "" };
pub const LIMIT: Part = Part { is: "a limit", says: &["count", "per", "each"], back: &[], ends: "" };

/// Every name a view says where it is sent, in the order a refusal lists them; none of those it is only handed out
/// with.
pub fn names() -> Vec<&'static str> {
    let declared = kernel::inside::VIEWS
        .iter()
        .filter(|(_, kind, _)| !["each", "word"].contains(kind))
        .filter_map(|(path, ..)| path.strip_prefix("*."))
        .filter(|name| !name.contains('.'));
    let mut names: Vec<&str> = VIEW.iter().copied().filter(|name| *name == "name").collect();
    names.extend(declared);
    names.extend(VIEW.iter().copied().filter(|name| *name != "name"));
    names
}

/// Says which name of the view `name`, as it is sent (`body`), is none a view has, wherever in it that is; nothing
/// where each is known. What each name holds is for its reading to say.
pub fn known(name: &str, body: &Value) -> Result<()> {
    let Some(body) = body.as_object() else { return Ok(()) };
    let view = match name.trim() {
        "" => "the view".to_string(),
        name => format!("the view `{name}`"),
    };
    let names = names();
    if let Some(unknown) = body.keys().find(|key| !among(key, &names, VIEW_BACK)) {
        return Err(Error::invalid(format!(
            "{view} says `{unknown}`, which is no part of a view; a view says {}",
            listed(&names)
        )));
    }
    for (at, sort) in each(body.get("sorts")) {
        part(&view, &format!("sort {at} of its `sorts`"), &SORT, sort)?;
    }
    clauses(&view, "its `filter`", body.get("filter"))?;
    for (column, lane) in body.get("lanes").and_then(Value::as_object).into_iter().flatten() {
        if let Some(lane) = lane.as_object() {
            part(&view, &format!("its column `{column}`"), &LANE, lane)?;
        }
    }
    if let Some(form) = body.get("form").and_then(Value::as_object) {
        part(&view, "its `form`", &FORM, form)?;
        for (at, question) in each(form.get("questions")) {
            part(&view, &format!("question {at} of its `form`"), &QUESTION, question)?;
        }
        if let Some(limit) = form.get("limit").and_then(Value::as_object) {
            part(&view, "the `limit` of its `form`", &LIMIT, limit)?;
        }
    }
    Ok(())
}

/// The conditions in `said`, those in groups too, however deep: one that says `any` or `all` and no `field` is a group.
fn clauses(view: &str, within: &str, said: Option<&Value>) -> Result<()> {
    for (at, clause) in each(said) {
        let place = format!("part {at} of {within}");
        let grouped = !clause.contains_key("field") && GROUP.says.iter().any(|key| clause.contains_key(*key));
        if !grouped {
            part(view, &place, &CONDITION, clause)?;
            continue;
        }
        part(view, &place, &GROUP, clause)?;
        for key in GROUP.says {
            clauses(view, &format!("`{key}` in {place}"), clause.get(*key))?;
        }
    }
    Ok(())
}

/// Says which name of one thing inside a view it does not have, and where that is.
fn part(view: &str, place: &str, of: &Part, said: &Map<String, Value>) -> Result<()> {
    match said.keys().find(|key| !among(key, of.says, of.back)) {
        None => Ok(()),
        Some(unknown) => Err(Error::invalid(format!(
            "{view} says `{unknown}` in {place}, which is no part of {}; {} says {}{}",
            of.is,
            of.is,
            listed(of.says),
            of.ends
        ))),
    }
}

/// Each thing of a list that is a map, with its place from one; none where it is no list, which its reading refuses.
fn each(said: Option<&Value>) -> impl Iterator<Item = (usize, &Map<String, Value>)> {
    let all = said.and_then(Value::as_array).into_iter().flatten().enumerate();
    all.filter_map(|(at, one)| one.as_object().map(|one| (at + 1, one)))
}

fn among(key: &str, says: &[&str], back: &[&str]) -> bool {
    says.contains(&key) || back.contains(&key)
}

/// Names as a sentence lists them: `a`, `b` and `c`.
fn listed(names: &[&str]) -> String {
    let quoted: Vec<String> = names.iter().map(|name| format!("`{name}`")).collect();
    match quoted.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        _ => quoted.concat(),
    }
}
