//! What a change of a page's sub-pages leaves for the keeper of their places (card 905, B1), kept in the write that
//! makes the change, whatever door it came by: an entry in the factory's small state (`pages.placing`), by the page
//! whose sub-pages they are, that the keeper (`placing`) takes up after, holding every turn they need.
//!
//! The hook writes no other row: a sub-page's own save writes its whole row back, so a cell set beside it without its
//! turn could be lost. It reads the entry kept and adds to it, so a second change before the keeper runs loses
//! nothing of the first.
//!
//! What the row alone does not say is said to it here by the door, held in memory while the write is in flight, as
//! a save says its sitting (`revised::asking`): that a page was moved among its siblings (its `position`, which the
//! hook is not shown, changed), that a write is the keeper's own, and which blocks a person's editor took out.

use std::collections::{BTreeMap, HashMap};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{LazyLock, Mutex, MutexGuard};

use journal::Writing;
use kernel::topics::{PARENT, PLACING, held};
use rusqlite::params;
use serde_json::{Map, Value, json};
use studio::Collection;
use studio::collections::Record;

/// What is left for the keeper of one page's sub-pages.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Entry {
    /// The pages whose blocks left its body, each with who took it out, where that is known.
    pub left: BTreeMap<String, Option<String>>,
    /// The pages that came under it, or moved among its sub-pages: `made`, `moved`, `back` (from the Trash), or
    /// `all` (every page given a block as B1 came).
    pub arrived: BTreeMap<String, String>,
    /// The pages that went from under it, whose blocks are to be taken out of its body.
    pub gone: Vec<String>,
}

impl Entry {
    pub(crate) fn of(value: Option<Value>) -> Entry {
        let value = value.unwrap_or(Value::Null);
        let map = |key: &str| value.get(key).and_then(Value::as_object).cloned().unwrap_or_default();
        Entry {
            left: map("left").into_iter().map(|(page, by)| (page, by.as_str().map(str::to_string))).collect(),
            arrived: map("arrived")
                .into_iter()
                .filter_map(|(page, how)| how.as_str().map(|how| (page, how.to_string())))
                .collect(),
            gone: value
                .get("gone")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|one| one.as_str().map(str::to_string))
                .collect(),
        }
    }

    pub(crate) fn said(&self) -> Value {
        json!({ "left": self.left, "arrived": self.arrived, "gone": self.gone })
    }
}

static TICKETS: AtomicU64 = AtomicU64::new(1);

/// Something a door says of a write it is about to make, by its factory and the row's id ([`journal::Journal::factory`]),
/// and found by the hook by what the row holds as well. By the factory, because another factory of the same program (a
/// test's) has rows of the same ids holding the same, and a write of one of them took what was said of this one.
struct Said {
    ticket: u64,
    /// The row's `position` (a move), or its body (the keeper's own write).
    holds: Value,
}

/// What is said of writes in flight, by the factory and the row.
type Sayings = LazyLock<Mutex<HashMap<(usize, String), Vec<Said>>>>;
/// Who took a sub-page's block out of a page, by the factory, the page and the sub-page.
type TookOut = HashMap<(usize, String, String), String>;

/// The rows moved among their siblings by a write in flight.
static MOVING: Sayings = LazyLock::new(Mutex::default);
/// The pages the keeper is writing, each with the body it writes.
static PLACING_NOW: Sayings = LazyLock::new(Mutex::default);
/// Which sub-pages' blocks a person's editor took out of a page, by its factory, the page and the sub-page: who.
static TOOK_OUT: LazyLock<Mutex<TookOut>> = LazyLock::new(Mutex::default);

fn locked<T>(all: &'static LazyLock<Mutex<T>>) -> MutexGuard<'static, T> {
    all.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Something said of writes in flight, forgotten however they end.
pub(crate) struct Saying {
    of: &'static Sayings,
    rows: Vec<(usize, String)>,
    ticket: u64,
}

impl Drop for Saying {
    fn drop(&mut self) {
        let mut all = locked(self.of);
        for row in &self.rows {
            if let Some(some) = all.get_mut(row) {
                some.retain(|one| one.ticket != self.ticket);
                if some.is_empty() {
                    all.remove(row);
                }
            }
        }
    }
}

fn saying(of: &'static Sayings, factory: usize, rows: Vec<(String, Value)>) -> Saying {
    let ticket = TICKETS.fetch_add(1, Ordering::Relaxed);
    let mut all = locked(of);
    for (row, holds) in &rows {
        all.entry((factory, row.clone())).or_default().push(Said { ticket, holds: holds.clone() });
    }
    Saying { of, rows: rows.into_iter().map(|(row, _)| (factory, row)).collect(), ticket }
}

fn said(of: &'static Sayings, factory: usize, row: &str, holds: &Value) -> bool {
    locked(of).get(&(factory, row.to_string())).is_some_and(|some| some.iter().any(|one| one.holds == *holds))
}

/// Says that the rows about to be written in `factory` are moved among their siblings, each to the position given.
pub(crate) fn moving(factory: usize, rows: Vec<(String, f64)>) -> Saying {
    saying(&MOVING, factory, rows.into_iter().map(|(row, position)| (row, json!(position))).collect())
}

/// Says that the write about to be made of each page is the keeper's own, with the body given.
pub(crate) fn placing(factory: usize, rows: Vec<(String, String)>) -> Saying {
    saying(&PLACING_NOW, factory, rows.into_iter().map(|(row, body)| (row, json!(body))).collect())
}

/// Says that `by` took the blocks of `pages` out of the body of `page` (the editor's `took_out`), until a write of its
/// body finds them gone.
pub(crate) fn took_out(factory: usize, page: &str, pages: &[String], by: &str) {
    let mut all = locked(&TOOK_OUT);
    for one in pages {
        all.insert((factory, page.to_string(), one.clone()), by.to_string());
    }
}

fn taken_out(factory: usize, page: &str, one: &str) -> Option<String> {
    locked(&TOOK_OUT).remove(&(factory, page.to_string(), one.to_string()))
}

fn parent_of(data: Option<&Map<String, Value>>) -> Option<&str> {
    data.and_then(|data| data.get(PARENT)).and_then(Value::as_str).filter(|said| !said.is_empty())
}

fn body_of(data: &Map<String, Value>) -> &str {
    data.get("body").and_then(Value::as_str).unwrap_or_default()
}

/// The sub-pages of `page`, read inside the write: rows under it with no `home` (a part's row is no page's sub-page).
pub(crate) fn sub_pages(
    connection: &rusqlite::Connection,
    collection: &Collection,
    page: &str,
) -> rusqlite::Result<Vec<String>> {
    let mut asked = connection.prepare(
        "SELECT id FROM records WHERE project = ?1 AND collection = ?2 AND json_extract(data, '$.parent') = ?3 \
         AND coalesce(json_extract(data, '$.home'), '') = '' ORDER BY position",
    )?;
    let read = asked.query_map(params![collection.project, collection.name, page], |row| row.get(0))?;
    read.collect()
}

/// Adds to the entry of `page` what `change` says, in the write: kept even where it says nothing more, so that the
/// keeper writes the order of its sub-pages from its body again.
fn add(writing: &mut Writing<'_>, page: &str, change: impl FnOnce(&mut Entry)) -> rusqlite::Result<()> {
    let mut entry = Entry::of(writing.kept(PLACING, page)?);
    change(&mut entry);
    writing.keep(PLACING, page, &entry.said())
}

/// What the write of a page's row leaves for the keeper of places, in the write: a page made, moved or reordered under
/// a page, and a body whose blocks changed. Whether the write is the keeper's own, which keeps nothing, forgets the
/// page's entry, and makes no revision of a change of blocks alone.
pub(crate) fn marked(
    writing: &mut Writing<'_>,
    collection: &Collection,
    before: Option<&Map<String, Value>>,
    record: &Record,
    (by, sitting): (Option<&str>, Option<&str>),
) -> rusqlite::Result<bool> {
    let data = &record.data;
    let factory = writing.factory();
    if said(&PLACING_NOW, factory, &record.id, &json!(body_of(data))) {
        writing.forget(PLACING, &record.id)?;
        return Ok(true);
    }
    let (was, now) = (parent_of(before), parent_of(Some(data)));
    let moved = said(&MOVING, factory, &record.id, &json!(record.position));
    match (before.is_some(), was, now) {
        (false, _, Some(now)) => add(writing, now, |entry| {
            entry.arrived.insert(record.id.clone(), "made".into());
        })?,
        (true, was, now) if was != now || moved => {
            if let Some(now) = now {
                add(writing, now, |entry| {
                    entry.arrived.insert(record.id.clone(), "moved".into());
                    entry.gone.retain(|one| *one != record.id);
                })?;
            }
            if let Some(was) = was.filter(|was| Some(*was) != now) {
                add(writing, was, |entry| {
                    entry.arrived.remove(&record.id);
                    if !entry.gone.contains(&record.id) {
                        entry.gone.push(record.id.clone());
                    }
                })?;
            }
        }
        _ => {}
    }
    let Some(before) = before else { return Ok(false) };
    if body_of(before) == body_of(data) {
        return Ok(false);
    }
    let subs = sub_pages(writing.transaction(), collection, &record.id)?;
    let sub = |page: &str| subs.iter().any(|one| one == page);
    let blocks = |body: &str| held::held(body, &sub).into_iter().map(|one| one.page).collect::<Vec<_>>();
    let (then, after) = (blocks(body_of(before)), blocks(body_of(data)));
    if then == after {
        return Ok(false);
    }
    let left: Vec<(String, Option<String>)> = then
        .iter()
        .filter(|page| !after.contains(page))
        .map(|page| {
            // Who took it out: the editor that said so; else whoever wrote a whole text from a door with no room.
            let who = taken_out(factory, &record.id, page)
                .or_else(|| sitting.is_none().then(|| by.map(str::to_string)).flatten());
            (page.clone(), who)
        })
        .collect();
    add(writing, &record.id, |entry| {
        for (page, who) in left {
            entry.left.insert(page, who);
        }
    })?;
    Ok(false)
}

/// What giving pages back from the Trash leaves for the keeper of places, in the write: the first, under its page
/// again where it is, `back` there.
pub(crate) fn given_back(writing: &mut Writing<'_>, records: &[Record]) -> rusqlite::Result<()> {
    let Some(top) = records.first() else { return Ok(()) };
    match parent_of(Some(&top.data)) {
        Some(parent) => add(writing, parent, |entry| {
            entry.arrived.insert(top.id.clone(), "back".into());
            entry.gone.retain(|one| *one != top.id);
        }),
        None => Ok(()),
    }
}
