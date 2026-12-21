//! A project's parts as pages, as plain values (card 905, B3): which of a
//! project's tables, and which of its other parts, is given a row of the
//! topics table to stand in its tree, by what key, and the one word that
//! row is called by.
//!
//! **No row and no body holds a part's name.** A part's row says only the
//! kind of part it is (`home`), and is called by that kind's word; which
//! part it is, by its key (`table:<name>`), is kept apart from every row
//! (the small state's `pages.parts`), where only the keeper reads it.
//!
//! Which tables get one is what the side panel lists of a project today
//! (`keysOf` and `listedOf` in the client), read among all its project's
//! tables, since whether a table sits beside another depends on the others.
//! The same table of cases is read by the client (`crates/studio/tests/cases/partcases.json`, the classic client's `src/projectparts.ts`).
//! What says a row is a part's (`HOME`), and where which part it is kept (`PARTS`), are the kernel's.

use kernel::topics::home_of;
use serde_json::{Map, Value};

/// The kinds of part a project has whether or not it has a table for them,
/// each given one row: the board is a table, so it is not among them.
pub const FIXED: &[&str] =
    &["design", "environments", "pipelines", "insights", "blueprints", "git", "repo", "root"];

/// The models of a project's settings that are tables: no line of their
/// own under the project (`SETTINGS` in the client's `sits.ts`), board or no
/// board. A project's pipelines that fill a table (`fill`) are its Pipelines
/// part's.
pub const SETTINGS: &[&str] = &["page-visuals", "command-wall", "automation", crate::contract::MODEL];

/// The table a part's row of the kind `board` stands for, by its name.
pub const BOARD: &str = "board";

/// As much of a table as which part it is depends on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Table {
    pub name: String,
    /// Where its records are kept: `local`, `documents` (a library), `mockups`, or another.
    pub store: String,
    /// The model it is of, where it says one.
    pub model: Option<String>,
    /// The table of its project it says it sits beside, where it says one.
    pub beside: Option<String>,
    /// Whether it is kept to some readers (`reads`).
    pub private: bool,
}

/// One part of a project: its kind (`home`) and its key in `pages.parts`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Part {
    pub kind: String,
    pub key: String,
}

/// The table `one` sits beside, of `all`: nothing where it says none, names
/// one that is not there, or where following what each sits beside comes
/// round to a table already passed (as `sitsBeside` in the client).
pub fn sits_beside<'a>(one: &Table, all: &'a [Table]) -> Option<&'a str> {
    let beside = |table: &Table| {
        all.iter()
            .find(|other| Some(other.name.as_str()) == table.beside.as_deref() && other.name != table.name)
    };
    let first = beside(one)?;
    let mut passed = vec![one.name.as_str()];
    let mut at = Some(first);
    while let Some(table) = at {
        if passed.contains(&table.name.as_str()) {
            return None;
        }
        passed.push(&table.name);
        at = beside(table);
    }
    Some(&first.name)
}

/// The part `one` is, read among every table of its project: none for a
/// library, a table that sits beside another, a model's settings table or
/// one kept private.
pub fn part_of(one: &Table, all: &[Table]) -> Option<Part> {
    if one.private || one.store == "documents" {
        return None;
    }
    if one.name == BOARD {
        return Some(Part { kind: "board".into(), key: "board".into() });
    }
    if one.store == "mockups" {
        return Some(Part { kind: "mockups".into(), key: format!("mockups:{}", one.name) });
    }
    if SETTINGS.contains(&one.model.as_deref().unwrap_or_default()) || sits_beside(one, all).is_some() {
        return None;
    }
    Some(Part { kind: "table".into(), key: format!("table:{}", one.name) })
}

/// Every part of a project with these tables: one for each table that is
/// one, and one for each fixed kind, in the order of their keys.
pub fn parts_of(tables: &[Table]) -> Vec<Part> {
    let mut parts: Vec<Part> = tables.iter().filter_map(|one| part_of(one, tables)).collect();
    parts.extend(FIXED.iter().map(|kind| Part { kind: kind.to_string(), key: kind.to_string() }));
    parts.sort();
    parts.dedup();
    parts
}

/// The word a part's row of the kind `kind` is called by, its title: what
/// names no part.
pub fn part_word(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "table" => "Table",
        "mockups" => "Mockups",
        "board" => "Board",
        "design" => "Design",
        "environments" => "Environments",
        "pipelines" => "Pipelines",
        "insights" => "Insights",
        "blueprints" => "Blueprints",
        "git" => "Git",
        "repo" => "Repo",
        "root" => "Home",
        _ => return None,
    })
}

/// Whether a field of a topic holds what it may ([`kernel::topics::fits`]), and a row's `title` is what its part's
/// row may be called: on a row with a `home`, its kind's word alone. Asked of the row as the change leaves it, by
/// every door that writes a record.
pub fn fits(data: &Map<String, Value>, name: &str) -> Result<(), String> {
    kernel::topics::fits(data, name)?;
    if name != "title" {
        return Ok(());
    }
    let Some(kind) = home_of(data) else { return Ok(()) };
    let title = data.get("title").and_then(Value::as_str).unwrap_or_default();
    match part_word(kind) {
        Some(word) if word == title => Ok(()),
        _ => Err("A part's page is called what its part is called: rename the table.".to_string()),
    }
}
