//! A page's branches, as plain values (card 1221, the page builder's P7; spec 1246 q8): a concept of a page kept as
//! a page beside it, not a git branch, so that it keeps writing together, its own history and the Trash as any page
//! does.
//!
//! A branch is a row of the topics' table that says the page it is a concept of ([`OF`]) and its name ([`NAME`],
//! "Calm", "Bold"), each written by the keeper alone. It is made from the page or from another of its branches, a copy
//! of what that says and how it is drawn ([`CARRIED`]). It stands in no tree, on no site's route and in no reader's
//! search ([`apart`]); it is of the page's place, so whoever may read the page may read it. **Choose** makes one
//! branch's text and settings the page's, as one revision of the page that names the branch.

use serde_json::{Map, Value, json};

use super::page;

/// The field of a branch that says the page it is a concept of, by its id.
pub const OF: &str = "branch_of";
/// The field of a branch that says its name.
pub const NAME: &str = "branch";
/// The most characters a branch's name holds.
pub const MOST_NAME: usize = 60;
/// The most branches a page has: enough to try concepts side by side, few enough to choose among.
pub const MOST: usize = 24;

/// What a branch is a copy of, and what choosing it makes the page's: the page's text and how it is drawn (its
/// settings, its cover). Its title, icon, discussion and where it is stay the page's own.
pub const CARRIED: &[&str] = &[
    "body",
    page::TEMPLATE,
    page::WIDTH,
    page::HERO,
    page::BACKGROUNDS,
    page::WEB,
    super::COVER,
    super::COVER_POSITION,
];

/// What [`super::tree::Line::home`] says of a branch: it is left out of the tree as a part's row is.
pub const ASIDE: &str = "branch";

/// The page a row is a branch of, where it is one.
pub fn of(data: &Map<String, Value>) -> Option<&str> {
    data.get(OF).and_then(Value::as_str).filter(|said| !said.is_empty())
}

/// A branch's name, where it is one.
pub fn name_of(data: &Map<String, Value>) -> Option<&str> {
    data.get(NAME).and_then(Value::as_str).filter(|said| !said.is_empty())
}

/// Whether a row of the topics' table is drawn in no tree and listed nowhere a page is: a part's row until its
/// project's tree is drawn (card 905, B3), or a branch.
pub fn apart(data: &Map<String, Value>) -> bool {
    super::home_of(data).is_some() || of(data).is_some()
}

/// What a tree's line says of a row as it is left out (`Line::home`): its part's kind, [`ASIDE`] for a branch, or
/// nothing for a page of the tree.
pub fn line_home(home: Option<String>, branch_of: Option<&str>) -> Option<String> {
    home.or_else(|| branch_of.filter(|said| !said.is_empty()).map(|_| ASIDE.to_string()))
}

/// A branch's name as it is written, or why it cannot be one: words, their spaces folded, at most [`MOST_NAME`]
/// characters.
pub fn named(said: &str) -> Result<String, String> {
    let name = said.split_whitespace().collect::<Vec<_>>().join(" ");
    if name.is_empty() {
        return Err("A branch is called something: name it, as `Calm` or `Bold`.".to_string());
    }
    if name.chars().count() > MOST_NAME {
        return Err(format!("A branch's name is {MOST_NAME} characters at most."));
    }
    Ok(name)
}

/// Whether two names are the same branch's: as titles are told apart, by their words and not their capitals.
pub fn same_name(one: &str, other: &str) -> bool {
    super::title_key(one) == super::title_key(other)
}

/// What a page or branch (`from`) says of [`CARRIED`], each field it says nothing of as nothing: written onto a branch
/// as it is made, or onto the page as the branch is chosen, so that the one is drawn as the other was.
pub fn carried(from: &Map<String, Value>) -> Map<String, Value> {
    CARRIED
        .iter()
        .map(|field| {
            let said = from.get(*field).cloned().unwrap_or(Value::Null);
            // A page's text is words, if none: never nothing, which a revision could not say.
            let said = match (*field, said) {
                ("body", Value::Null) => json!(""),
                (_, said) => said,
            };
            (field.to_string(), said)
        })
        .collect()
}

/// Whether `page` already says what choosing a branch that holds `branch` would write: nothing would change.
pub fn chosen_already(page: &Map<String, Value>, branch: &Map<String, Value>) -> bool {
    let said = |data: &Map<String, Value>, field: &str| match data.get(field) {
        None | Some(Value::Null) => Value::Null,
        Some(Value::String(text)) if text.is_empty() => Value::Null,
        Some(other) => other.clone(),
    };
    CARRIED.iter().all(|field| said(page, field) == said(branch, field))
}

/// A branch as a page's list hands it: its id, name and title.
pub fn listed(id: &str, data: &Map<String, Value>) -> Value {
    json!({
        "id": id,
        "name": name_of(data).unwrap_or_default(),
        "title": data.get("title").and_then(Value::as_str).unwrap_or_default(),
    })
}
