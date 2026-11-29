//! The rows that ship for a table, given to it once (`rows.defaults`).
//!
//! A table a behaviour that ships declares may come with rows of its own
//! that the people who use it are then free to change or take away: a
//! board's kinds of card. Each such row is known by a word of its own (its
//! `by` cell: `shipped: bug`), and what the table has had of them is kept
//! for it, by project and table, in the journal that keeps its records
//! ([`NAMESPACE`], which a copy of the project keeps): which of them it has
//! been shown (`seen`), which it was given (`given`), and which of those
//! it was offered back and turned down (`declined`). So:
//!
//! - a table that has had none of them is given them all, once, the first
//!   time they are asked for: a board made now has its kinds;
//! - a table made by an earlier version, before it had any, is said to
//!   have seen none ([`Records::given_none`]), and is given none;
//! - a row given and then taken away, or called something else, is never
//!   given again: not by declaring the table again, nor by a later
//!   version;
//! - a row a later version ships is never added to a table that was given
//!   rows before it: it is offered ([`Offered::new`]); and so is a row that
//!   was given and is no longer there ([`Offered::back`]). Either is taken
//!   by somebody who may add a row ([`Records::take_defaults`]) or turned
//!   down ([`Records::decline_defaults`]), and is offered no more.
//!
//! What a row is about is the behaviour's that ships it: nothing here
//! knows it, and nothing reads a row's cells but its word and its title.

use behaviour::ActionSpec;
use behaviour::ValueType as T;
use conductor::{ActionError, Registry};
use kernel::text::slug;
use kernel::{Error, Principal, Result};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::Studio;
use crate::actions::{add, project_of, text, through};
use crate::board::Through;
use crate::collections::Record;
use crate::records::Records;

/// What each table has had of the rows that ship for it, by
/// `<project>/<table>`.
pub const NAMESPACE: &str = "rows.defaults";

/// The cell a row that ships is known by where nothing else is said.
pub const BY: &str = "shipped";

/// What a table has had of the rows that ship for it, by their words.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Had {
    /// Every one it has been given or offered.
    #[serde(default)]
    pub seen: Vec<String>,
    /// Those it was given, by whatever gave them.
    #[serde(default)]
    pub given: Vec<String>,
    /// Those it was given and offered back, and that somebody turned down.
    #[serde(default)]
    pub declined: Vec<String>,
}

/// What a table is offered of the rows that ship for it, each as it ships.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Offered {
    /// Rows this version ships that the table was never shown.
    pub new: Vec<Map<String, Value>>,
    /// Rows it was given that are no longer there, nobody having said not
    /// to offer them again.
    pub back: Vec<Map<String, Value>>,
}

/// A row's word, by the cell `by`.
fn word_of(row: &Map<String, Value>, by: &str) -> Option<String> {
    row.get(by).and_then(Value::as_str).map(str::trim).filter(|word| !word.is_empty()).map(str::to_string)
}

/// What a row is called, as a word, to be told from another by.
fn called(row: &Map<String, Value>) -> String {
    slug(&row.get("title").map(kernel::text::display).unwrap_or_default())
}

/// Whether a table's records hold the row that ships as `word`: one says
/// it is that row, or is called what it is called. One given and called
/// something else since is still it.
fn holds(records: &[Record], row: &Map<String, Value>, by: &str) -> bool {
    let word = word_of(row, by);
    records.iter().any(|record| {
        word.is_some() && word_of(&record.data, by) == word
            || (!called(row).is_empty() && called(&record.data) == called(row))
    })
}

fn key(project: &str, table: &str) -> String {
    format!("{project}/{table}")
}

fn put(into: &mut Vec<String>, word: &str) {
    if !into.iter().any(|one| one == word) {
        into.push(word.to_string());
    }
}

impl Records {
    /// What `project`'s `table` has had of the rows that ship for it;
    /// nothing where it has never had any said of it.
    pub async fn defaults_had(&self, project: &str, table: &str) -> Result<Option<Had>> {
        let kept = self.collections.journal_of(project).kv_get(NAMESPACE, &key(project, table)).await?;
        Ok(kept.and_then(|kept| serde_json::from_value(kept).ok()))
    }

    async fn keep_had(&self, project: &str, table: &str, had: &Had) -> Result<()> {
        let value = serde_json::to_value(had).unwrap_or(Value::Null);
        self.collections.journal_of(project).kv_set(NAMESPACE, &key(project, table), &value).await
    }

    /// Gives `project`'s `table` the rows that ship for it (`rows`, each
    /// known by its cell `by`), where it has had none said of it before:
    /// each it does not hold already, and all of them are then what it
    /// was shown and given. Where it has, nothing: what it was given, and
    /// what became of that, are its people's. The ids of the rows added.
    pub async fn give_defaults(
        &self,
        (project, table): (&str, &str),
        rows: &[Map<String, Value>],
        by_cell: &str,
        by: &Principal,
        through: Option<&Through>,
    ) -> Result<Vec<String>> {
        if self.defaults_had(project, table).await?.is_some() {
            return Ok(Vec::new());
        }
        let records = self.list(project, table, by).await?;
        let mut added = Vec::new();
        for row in rows.iter().filter(|row| !holds(&records, row, by_cell)) {
            added.push(self.add(project, table, row.clone(), by, through).await?.id);
        }
        let words: Vec<String> = rows.iter().filter_map(|row| word_of(row, by_cell)).collect();
        self.keep_had(project, table, &Had { seen: words.clone(), given: words, declined: Vec::new() })
            .await?;
        Ok(added)
    }

    /// Says of `project`'s `table`, made by an earlier version before any
    /// rows shipped for it, that it has had none: so it is given none, and
    /// is offered each. Nothing where something is said of it already.
    pub async fn given_none(&self, project: &str, table: &str) -> Result<()> {
        match self.defaults_had(project, table).await? {
            Some(_) => Ok(()),
            None => self.keep_had(project, table, &Had::default()).await,
        }
    }

    /// What `project`'s `table` is offered of `rows`, those that ship for
    /// it now: those it was never shown, and those it was given and holds
    /// no more, unless that was turned down. Nothing of a table that has
    /// had nothing said of it, whose rows are given it when it is first
    /// declared.
    pub async fn defaults_offered(
        &self,
        (project, table): (&str, &str),
        rows: &[Map<String, Value>],
        by_cell: &str,
        by: &Principal,
    ) -> Result<Offered> {
        let Some(had) = self.defaults_had(project, table).await? else { return Ok(Offered::default()) };
        let records = self.list(project, table, by).await?;
        let mut offered = Offered::default();
        for row in rows {
            let Some(word) = word_of(row, by_cell) else { continue };
            let has = |list: &[String]| list.contains(&word);
            if holds(&records, row, by_cell) {
                continue;
            }
            if !has(&had.seen) {
                offered.new.push(row.clone());
            } else if has(&had.given) && !has(&had.declined) {
                offered.back.push(row.clone());
            }
        }
        Ok(offered)
    }

    /// Gives `project`'s `table` the rows of `rows` whose words are
    /// `words`, as they ship, where it does not hold them: each then
    /// seen and given, and no longer turned down. A word no row ships
    /// under is refused, before anything is added. The rows added.
    pub async fn take_defaults(
        &self,
        (project, table): (&str, &str),
        rows: &[Map<String, Value>],
        words: &[String],
        by_cell: &str,
        by: &Principal,
    ) -> Result<Vec<Record>> {
        let taken = shipped_as(rows, words, by_cell)?;
        let records = self.list(project, table, by).await?;
        let mut had = self.defaults_had(project, table).await?.unwrap_or_default();
        let mut added = Vec::new();
        for row in taken {
            if !holds(&records, row, by_cell) {
                added.push(self.add(project, table, row.clone(), by, None).await?);
            }
            let word = word_of(row, by_cell).unwrap_or_default();
            put(&mut had.seen, &word);
            put(&mut had.given, &word);
            had.declined.retain(|one| *one != word);
        }
        self.keep_had(project, table, &had).await?;
        Ok(added)
    }

    /// Says that `project`'s `table` is not to be offered the rows of
    /// `rows` whose words are `words`: a new one is seen, one given is
    /// turned down. Asks what adding a row to it asks.
    pub async fn decline_defaults(
        &self,
        (project, table): (&str, &str),
        rows: &[Map<String, Value>],
        words: &[String],
        by_cell: &str,
        by: &Principal,
    ) -> Result<()> {
        by.require("records:write")?;
        self.collections.get(project, table).await?.may_change(by)?;
        let declined = shipped_as(rows, words, by_cell)?;
        let mut had = self.defaults_had(project, table).await?.unwrap_or_default();
        for row in declined {
            let word = word_of(row, by_cell).unwrap_or_default();
            match had.given.contains(&word) {
                true => put(&mut had.declined, &word),
                false => put(&mut had.seen, &word),
            }
        }
        self.keep_had(project, table, &had).await
    }
}

/// The rows of `rows` whose words are `words`, matched as words, in the
/// order asked; or why one is none of them.
fn shipped_as<'a>(
    rows: &'a [Map<String, Value>],
    words: &[String],
    by: &str,
) -> Result<Vec<&'a Map<String, Value>>> {
    let mut found = Vec::new();
    for asked in words {
        let asked = slug(asked);
        let row = rows.iter().find(|row| {
            word_of(row, by).map(|word| slug(&word)) == Some(asked.clone()) || called(row) == asked
        });
        match row {
            Some(row) => found.push(row),
            None => {
                let there: Vec<String> = rows.iter().filter_map(|row| word_of(row, by)).collect();
                return Err(Error::invalid(format!(
                    "`{asked}` is none of what ships for this table; what does is: {}",
                    if there.is_empty() { "nothing".to_string() } else { there.join(", ") }
                )));
            }
        }
    }
    Ok(found)
}

pub(crate) fn register(registry: &mut Registry, studio: &Studio) {
    add(
        registry,
        studio,
        ActionSpec::new(
            "rows.defaults",
            "Give a table the rows that ship for it, once: where nothing is kept of what it has had of them, each \
             it does not hold is added and all of them are kept as given; where something is, nothing is added, \
             so a row taken away or called something else is never given again, and one a later version ships is \
             offered to whoever uses the table rather than added.",
        )
        .making("the rows that ship for the table", "collection")
        .required("collection", T::String, "the table's name")
        .required("rows", T::List, "the rows that ship, in order: each what a row holds, by cell, with its word in `by`")
        .arg("project", T::String, "which project (default: this instance's)")
        .arg("by", T::String, "the cell each row is known by, which a person does not change (default `shipped`)")
        .capability("records:write")
        .output("added", "the rows added just now, by id, in the order they were added")
        .output("count", "how many those are")
        .idempotent(),
        |studio, cx, args| async move {
            let project = project_of(&cx, &args)?;
            let name = slug(&text(&args, "collection").unwrap_or_default());
            let by = text(&args, "by").unwrap_or_else(|| BY.to_string());
            let rows: Vec<Map<String, Value>> = args
                .get("rows")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .map(|row| row.as_object().cloned())
                .collect::<Option<_>>()
                .ok_or_else(|| ActionError::new("each of `rows` is what a row holds, by cell: a mapping"))?;
            let through = through(&cx);
            let added =
                studio.records.give_defaults((&project, &name), &rows, &by, cx.principal(), Some(&through)).await?;
            Ok(json!({ "added": added, "count": added.len() }))
        },
    );
}
