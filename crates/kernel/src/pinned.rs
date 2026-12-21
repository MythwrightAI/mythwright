//! What a tab pinned to a channel's Tools panel shows: a page of the
//! factory (Activity, Measurements, the API), or a thing of a project or
//! of the forum (a board, a table or one of its views, a document, a
//! wiki's page), named as the client names a tab of its own; or a message
//! said in the channel, which the channel pins as it pins a tab.
//!
//! A pin is somebody's (kept with their account, `people::arranged`) or
//! the channel's (`talk::pins`, for everybody in it). Both say what they
//! show the same way: a mapping of its `kind` and the few words that name
//! one of that kind, checked here ([`checked`], case for case with the
//! client's table, `crates/kernel/tests/cases/pinnedcases.json`), and known by one line of
//! text ([`Pinned::key`]), which is what the client knows the same tab by
//! (`tabKey` in the classic client's `src/tab.ts`, with a view after a `#`) and what the
//! command line says it as ([`Pinned::from_key`]).
//!
//! Nothing here says who may read what a tab shows: that is asked where
//! a channel's pins are listed, of each one, as whoever looks may read it.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Each kind of page a tab may show: the words that name one, in the
/// order its key says them, and those it may say beside them.
pub const KINDS: &[(&str, &[&str], &[&str])] = &[
    ("activity", &[], &[]),
    ("metrics", &[], &[]),
    ("api", &[], &[]),
    ("project", &["id"], &[]),
    ("board", &["project"], &["view"]),
    ("table", &["project", "name"], &["view"]),
    ("library", &["project", "name"], &["view"]),
    ("mockups", &["project", "name"], &["view"]),
    ("analytics", &["project", "name"], &[]),
    ("file", &["project", "path"], &[]),
    ("livepage", &["project", "path"], &[]),
    ("repo", &["project"], &[]),
    ("git", &["project"], &[]),
    ("environments", &["project"], &[]),
    ("insights", &["project"], &[]),
    ("pipelines", &["project"], &[]),
    ("design", &["project"], &[]),
    ("blueprints", &["project"], &[]),
    ("run", &["id"], &[]),
    ("topic", &["id"], &["title", "wiki"]),
    // A message said in the channel, pinned there for everybody in it (card 707): never a tab of one's own.
    ("message", &["id"], &[]),
];

/// The most letters any word of a tab has.
pub const LONGEST: usize = 512;

/// What a pinned tab shows.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pinned {
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// Of a board or a table: the view it shows, by its name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub view: Option<String>,
    /// Of a wiki's page: what it and its wiki were called when it was pinned, which its address says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wiki: Option<String>,
}

fn kind_of(kind: &str) -> Option<&'static (&'static str, &'static [&'static str], &'static [&'static str])> {
    KINDS.iter().find(|(one, ..)| *one == kind)
}

impl Pinned {
    /// One of the words that name it, by what it is called.
    pub fn field(&self, field: &str) -> Option<&str> {
        match field {
            "id" => self.id.as_deref(),
            "project" => self.project.as_deref(),
            "name" => self.name.as_deref(),
            "path" => self.path.as_deref(),
            "view" => self.view.as_deref(),
            "title" => self.title.as_deref(),
            "wiki" => self.wiki.as_deref(),
            _ => None,
        }
    }

    fn set(&mut self, field: &str, to: String) {
        let at = match field {
            "id" => &mut self.id,
            "project" => &mut self.project,
            "name" => &mut self.name,
            "path" => &mut self.path,
            "view" => &mut self.view,
            "title" => &mut self.title,
            _ => &mut self.wiki,
        };
        *at = Some(to);
    }

    /// The project whose it is, where it is of one: a project's own page is its own.
    pub fn project_of(&self) -> Option<&str> {
        if self.kind == "project" { self.id.as_deref() } else { self.project.as_deref() }
    }

    /// The line it is known by: its kind, the words that name it after a
    /// `:` each, and a view after a `#` (`table:shop:tickets#newest`).
    pub fn key(&self) -> String {
        let named = kind_of(&self.kind).map_or(&[][..], |(_, named, _)| *named);
        let mut key = self.kind.clone();
        for field in named {
            key.push(':');
            key.push_str(self.field(field).unwrap_or_default());
        }
        if let Some(view) = &self.view {
            key.push('#');
            key.push_str(view);
        }
        key
    }

    /// What the line `key` says ([`Pinned::key`]), checked as any tab is;
    /// or why it says none.
    pub fn from_key(key: &str) -> Result<Pinned, String> {
        let (kind, rest) = key.split_once(':').unwrap_or((key, ""));
        let Some((_, named, may)) = kind_of(kind) else {
            return Err(unknown(kind));
        };
        let (rest, view) = match may.contains(&"view") {
            true => rest.rsplit_once('#').map_or((rest, None), |(rest, view)| (rest, Some(view))),
            false => (rest, None),
        };
        let mut said = serde_json::Map::new();
        said.insert("kind".into(), Value::from(kind));
        if !named.is_empty() {
            let words: Vec<&str> = rest.splitn(named.len(), ':').collect();
            for (field, word) in named.iter().zip(words) {
                said.insert((*field).into(), Value::from(word));
            }
        } else if !rest.is_empty() {
            return Err(format!("`{key}` names nothing more than `{kind}`: it is said as `{kind}` alone."));
        }
        if let Some(view) = view {
            said.insert("view".into(), Value::from(view));
        }
        checked(&Value::Object(said))
    }
}

fn unknown(kind: &str) -> String {
    let all: Vec<&str> = KINDS.iter().map(|(kind, ..)| *kind).collect();
    format!("`{kind}` is no page a pinned tab shows: it is one of {}.", all.join(", "))
}

/// What `said` shows, as it is kept, or why it is no tab.
pub fn checked(said: &Value) -> Result<Pinned, String> {
    let Some(said) = said.as_object() else {
        return Err("A tab is said as a mapping of its `kind` and the words that name it.".to_string());
    };
    let Some(kind) = said.get("kind").and_then(Value::as_str) else {
        return Err("A tab says its `kind`: the page it shows, as `activity` or `board`.".to_string());
    };
    let Some((kind, named, may)) = kind_of(kind) else {
        return Err(unknown(kind));
    };
    let mut kept = Pinned { kind: kind.to_string(), ..Pinned::default() };
    for (field, value) in said {
        if field == "kind" || (value.is_null() && may.contains(&field.as_str())) {
            continue;
        }
        if !named.contains(&field.as_str()) && !may.contains(&field.as_str()) {
            let says: Vec<String> = named.iter().chain(may.iter()).map(|one| format!("`{one}`")).collect();
            return Err(match says.is_empty() {
                true => format!("`{field}` is nothing a tab of `{kind}` says: it says its kind alone."),
                false => format!("`{field}` is nothing a tab of `{kind}` says: it says {}.", says.join(", ")),
            });
        }
        let text = value.as_str().unwrap_or_default();
        let letters = text.chars().count();
        if !value.is_string()
            || text.trim().is_empty()
            || letters > LONGEST
            || text.chars().any(char::is_control)
        {
            return Err(format!("`{field}` of a tab is words on one line, {LONGEST} letters at most."));
        }
        // What names it is said in its key between `:`s: no word but the last has one.
        if named.iter().position(|one| one == field).is_some_and(|at| at + 1 < named.len())
            && text.contains(':')
        {
            return Err(format!("`{field}` of a tab has no `:` in it."));
        }
        kept.set(field, text.to_string());
    }
    if let Some(missing) = named.iter().find(|field| kept.field(field).is_none()) {
        return Err(format!("A tab of `{kind}` says its `{missing}`."));
    }
    Ok(kept)
}
