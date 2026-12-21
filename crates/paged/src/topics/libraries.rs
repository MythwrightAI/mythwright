//! A project's library among the pages (card 1474), as plain values: a link a page writes to one, and where one
//! placed among the pages stands.
//!
//! **A link to a library** names its project by its id, which stays as the project is renamed or its folder moved:
//!
//! ```text
//! [Knowledge library](library:systems-design)        the project's library
//! [Its guides](library:shop/guides)                  one of several, by its name
//! ```
//!
//! `library:<project>` is the project's one library; of a project with several it is the one called `docs`, and
//! where none is, the first by name ([`chosen`]). `library:<project>/<name>` is the resource's address of the same
//! library (`resources::Address::Library`). The client reads a link so too (the classic client's `src/pagelinks.ts`), case for case
//! with the table both read (`crates/kernel/tests/cases/librarylinkcases.json`).
//!
//! **A library placed among the pages** is an entry of the tree that stands for the library: no copy of it, and no
//! row of its own. The page it is under keeps it, in a list of its row the keeper of topics alone writes
//! ([`LIBRARIES`]), each item the library's page (`shop-docs`) and where it stands among the pages beside it, as JSON.
//! A library is under one page at most; where two say they hold it (one given back from the Trash after it was
//! placed elsewhere), the first of them in the order the pages stand holds it.

use serde_json::{Map, Value, json};

/// The field of a page that keeps the libraries placed under it.
pub const LIBRARIES: &str = "libraries";

/// How the address of a link to a library begins.
pub const LINK: &str = "library:";

/// What a library is called where nothing but its project is said and the project has several.
pub const USUAL: &str = "docs";

/// A library a page holds: the library's page, by its id (`shop-docs`), and where it stands among the pages beside it.
#[derive(Clone, Debug, PartialEq)]
pub struct Held {
    pub library: String,
    pub position: f64,
}

/// The libraries a page's row says it holds, in the order it keeps them: an item that does not read is passed over.
pub fn held_of(said: Option<&Value>) -> Vec<Held> {
    let Some(Value::Array(all)) = said else { return Vec::new() };
    all.iter()
        .filter_map(|one| match one {
            Value::String(text) => serde_json::from_str::<Value>(text).ok(),
            other => Some(other.clone()),
        })
        .filter_map(|one| {
            let library = one.get("library")?.as_str().filter(|id| !id.is_empty())?.to_string();
            let position = one.get("position")?.as_f64().filter(|at| at.is_finite())?;
            Some(Held { library, position })
        })
        .collect()
}

/// The libraries a page holds as its row keeps them: each as JSON, in order.
pub fn kept(held: &[Held]) -> Value {
    Value::Array(
        held.iter()
            .map(|one| Value::String(json!({ "library": one.library, "position": one.position }).to_string()))
            .collect(),
    )
}

/// The libraries `data`, a page's row, holds.
pub fn held_in(data: &Map<String, Value>) -> Vec<Held> {
    held_of(data.get(LIBRARIES))
}

/// Where a link to a library leads: its project, and the library's name where it says one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibraryLink {
    pub project: String,
    pub name: Option<String>,
}

/// Whether `part` is a slug, as a project's id and a table's name are: letters, digits and `-`, and something.
fn slug(part: &str) -> bool {
    !part.is_empty() && part.chars().all(|one| one.is_ascii_alphanumeric() || one == '-')
}

/// Where an address leads, where it is a link to a library: `library:`, a project's id, and `/` and a library's name
/// where it says one. Nothing where it is not one.
pub fn library_link(said: &str) -> Option<LibraryLink> {
    let rest = said.strip_prefix(LINK)?;
    let (project, name) = match rest.split_once('/') {
        Some((project, name)) => (project, Some(name)),
        None => (rest, None),
    };
    if !slug(project) || name.is_some_and(|name| !slug(name)) {
        return None;
    }
    Some(LibraryLink { project: project.to_string(), name: name.map(str::to_string) })
}

/// Which of a project's libraries (by name) a link that says nothing but the project leads to: its one library, the
/// one called [`USUAL`] of several, or the first by name. Nothing where it has none.
pub fn chosen<'a>(names: &[&'a str]) -> Option<&'a str> {
    match names {
        [] => None,
        [one] => Some(one),
        several => several.iter().find(|one| **one == USUAL).or_else(|| several.iter().min()).copied(),
    }
}

/// The address a link to `name` of `project` is written with, where `names` are its project's libraries: the project
/// alone where that leads to it, and the project and its name otherwise.
pub fn address(project: &str, name: &str, names: &[&str]) -> String {
    match chosen(names) {
        Some(one) if one == name => format!("{LINK}{project}"),
        _ => format!("{LINK}{project}/{name}"),
    }
}
