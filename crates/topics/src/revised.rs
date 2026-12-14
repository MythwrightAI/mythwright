//! What goes with every change of a topic, in the write that keeps it
//! (`studio::factory::Written`): a revision where what it says changed,
//! what its status came to where that changed, and that its discussion was
//! switched on or off; and that nothing is said on a page as a whole while
//! its discussion is off. Asked inside the
//! write, of the row as it was there and as it is written, whatever door
//! the change came by (the topic's page, a table's row, `record set`, a
//! CSV read in, a behaviour's step, an agent).
//!
//! A save of the topic's page says the sitting it is part of
//! ([`Topics::save`](crate::Topics::save), through [`asking`]): what is saved
//! again in the same sitting, by the same somebody, within
//! `kernel::topics::SITTING_MS` of the last, is kept in the same revision
//! (`kernel::topics::folds`), so that a page saved as it is typed has a
//! revision for each sitting, not for each pause.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{LazyLock, Mutex};

use journal::Writing;
use kernel::Source;
use kernel::topics::{Latest, REVISED};
use kernel::topics::{Line, MODEL, PARENT, Place, Tree};
use rusqlite::params;
use serde_json::{Map, Value, json};
use studio::Collection;
use studio::collections::Record;

/// What the keeper writes beside a topic's row.
pub(crate) struct Revised;

/// The sitting each save of a page in flight said, by its factory and its
/// topic: put here by the keeper while it holds the topic's turn, and found
/// by the write it asked for by what that write says. By the factory
/// ([`journal::Journal::factory`]) as well, since a topic of the same id in
/// another factory of the same program (a test's) may be saved saying the
/// same at the same time, and took this one's sitting.
static ASKED: LazyLock<Mutex<Askings>> = LazyLock::new(Mutex::default);
/// The sittings asked, by the factory and the topic.
type Askings = HashMap<(usize, String), Vec<Asked>>;
static TICKETS: AtomicU64 = AtomicU64::new(1);

struct Asked {
    ticket: u64,
    /// The sitting it is part of; nothing for a branch chosen, which is a revision of its own.
    sitting: Option<String>,
    /// The branch it makes the page's, by its id and name, where it is a choice of one (card 1221, P7).
    chosen: Option<(String, String)>,
    /// What the write says of what a revision keeps: its title, body and summary, as far as it says them.
    says: Map<String, Value>,
}

fn asked() -> std::sync::MutexGuard<'static, Askings> {
    ASKED.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Says that the write of `topic` about to be made, saying `fields`, is part
/// of `sitting`, until what is handed back is let go: asked while the topic's
/// turn is held, so that no other write of it here takes the sitting.
pub(crate) fn asking(
    factory: usize,
    topic: &str,
    sitting: Option<String>,
    fields: &Map<String, Value>,
) -> Asking {
    asked_of(factory, topic, (sitting, None), fields)
}

/// Says that the write of the page `topic` about to be made, saying `fields`, makes the branch `chosen` (its id and
/// name) the page's (card 1221, P7): a revision of its own, which names the branch, until what is handed back is let go.
pub(crate) fn choosing(
    factory: usize,
    topic: &str,
    chosen: (String, String),
    fields: &Map<String, Value>,
) -> Asking {
    asked_of(factory, topic, (None, Some(chosen)), fields)
}

fn asked_of(
    factory: usize,
    topic: &str,
    (sitting, chosen): (Option<String>, Option<(String, String)>),
    fields: &Map<String, Value>,
) -> Asking {
    let ticket = TICKETS.fetch_add(1, Ordering::Relaxed);
    if sitting.is_some() || chosen.is_some() {
        let says = fields
            .iter()
            .filter(|(name, _)| REVISED.contains(&name.as_str()))
            .map(|(name, value)| (name.clone(), value.clone()))
            .collect();
        asked().entry((factory, topic.to_string())).or_default().push(Asked {
            ticket,
            sitting,
            chosen,
            says,
        });
    }
    Asking { topic: (factory, topic.to_string()), ticket }
}

/// A sitting asked for a write, forgotten however the write ends.
pub(crate) struct Asking {
    topic: (usize, String),
    ticket: u64,
}

impl Drop for Asking {
    fn drop(&mut self) {
        let mut all = asked();
        if let Some(some) = all.get_mut(&self.topic) {
            some.retain(|one| one.ticket != self.ticket);
            if some.is_empty() {
                all.remove(&self.topic);
            }
        }
    }
}

/// The sitting the write of `topic` saying `data` was asked to be part of, and the branch it chose, where either was.
fn taken(
    factory: usize,
    topic: &str,
    data: &Map<String, Value>,
) -> (Option<String>, Option<(String, String)>) {
    let all = asked();
    let Some(some) = all.get(&(factory, topic.to_string())) else { return (None, None) };
    some.iter()
        .find(|one| one.says.iter().all(|(name, value)| data.get(name) == Some(value)))
        .map(|one| (one.sitting.clone(), one.chosen.clone()))
        .unwrap_or_default()
}

/// The topic's latest revision, where it has one.
fn latest(writing: &mut Writing<'_>, topic: &str) -> rusqlite::Result<Option<Latest>> {
    journal::optional(writing.transaction().query_row(
        "SELECT nth, by, sitting, at FROM topic_revisions WHERE topic = ?1 ORDER BY nth DESC LIMIT 1",
        [topic],
        |row| Ok(Latest { nth: row.get(0)?, by: row.get(1)?, sitting: row.get(2)?, at: row.get(3)? }),
    ))
}

/// What every event of a topic says of it.
pub(crate) fn about(id: &str, data: &Map<String, Value>) -> Value {
    let mut said =
        json!({ "record": id, "title": data.get("title").and_then(Value::as_str).unwrap_or_default() });
    match Place::of(data) {
        Some(Place::Project(project)) => said["project"] = json!(project),
        Some(Place::Workspace(workspace)) => said["workspace"] = json!(workspace),
        None => {}
    }
    said
}

/// The same of a page's record, which for a library's document says its project and library, its row saying neither.
pub(crate) fn about_of(record: &Record) -> Value {
    let mut said = about(&record.id, &record.data);
    if record.project != kernel::place::FACTORY {
        said["project"] = json!(record.project);
        said["library"] = json!(record.collection);
    }
    said
}

fn text<'a>(data: &'a Map<String, Value>, field: &str) -> &'a str {
    data.get(field).and_then(Value::as_str).unwrap_or_default()
}

impl studio::factory::Written for Revised {
    fn keeps(&self, model: &str) -> bool {
        model == MODEL || model == typed::documents::PAGE.name
    }

    fn written(
        &self,
        writing: &mut Writing<'_>,
        collection: &Collection,
        before: Option<&Map<String, Value>>,
        record: &Record,
        source: &Source,
    ) -> rusqlite::Result<()> {
        let data = &record.data;
        let by = source.actor.clone();
        let source = source.clone().taking(collection.reads.as_deref());
        // A library's document (card 735) has its revisions in its file's history: what is said of it here is how it
        // stands, its discussion read as a document's is, off where nothing says it is on.
        if collection.store == studio::Store::Documents {
            let held = |data: &Map<String, Value>| {
                let mut held = data.clone();
                held.insert(kernel::topics::DISCUSSION.into(), json!(typed::documents::discussion_of(data)));
                held
            };
            let before = before.map(held);
            let now = Record { data: held(data), ..record.clone() };
            return self.status(writing, before.as_ref(), &now, &by, source);
        }
        // A part's row (card 905, B3) is the keeper's and says nothing of its own: no revision, nor any line of one.
        if kernel::topics::home_of(data).is_some() {
            return Ok(());
        }
        let (sitting, chosen) = taken(writing.factory(), &record.id, data);
        // What it leaves for the keeper of its sub-pages' places (card 905, B1); the keeper's own write makes no revision.
        let placing =
            crate::placed::marked(writing, collection, before, record, (by.as_deref(), sitting.as_deref()))?;
        // A branch chosen is one revision of its own that names it, whatever of the page's it changed (card 1221, P7).
        if !placing && (chosen.is_some() || kernel::topics::revised(before, data)) {
            let last = latest(writing, &record.id)?;
            if chosen.is_none()
                && kernel::topics::folds(last.as_ref(), sitting.as_deref(), by.as_deref(), record.updated)
            {
                // Saved again in the same sitting: what the revision says is now this, and nothing more is said of it
                // than of the row (`record.updated`), which says it was changed.
                writing.transaction().execute(
                    "UPDATE topic_revisions SET title = ?3, body = ?4, summary = ?5, at = ?6 WHERE topic = ?1 AND nth = ?2",
                    params![
                        record.id,
                        last.as_ref().map(|latest| latest.nth),
                        text(data, "title"),
                        text(data, "body"),
                        text(data, "summary"),
                        record.updated
                    ],
                )?;
                return self.status(writing, before, record, &by, source);
            }
            let nth: i64 = writing.transaction().query_row(
                "SELECT coalesce(max(nth), 0) + 1 FROM topic_revisions WHERE topic = ?1",
                [&record.id],
                |row| row.get(0),
            )?;
            writing.transaction().execute(
                "INSERT INTO topic_revisions (topic, nth, title, body, summary, by, through, at, sitting, branch, branch_name)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                params![
                    record.id,
                    nth,
                    text(data, "title"),
                    text(data, "body"),
                    text(data, "summary"),
                    by,
                    source.instance,
                    record.updated,
                    sitting,
                    chosen.as_ref().map(|(id, _)| id),
                    chosen.as_ref().map(|(_, name)| name)
                ],
            )?;
            let mut said = about(&record.id, data);
            said["nth"] = json!(nth);
            if let Some(by) = &by {
                said["by"] = json!(by);
            }
            if let Some((id, name)) = &chosen {
                said["branch"] = json!({ "id": id, "name": name });
            }
            writing.say_here("topic.revised", source.clone(), said.clone())?;
            if chosen.is_some() {
                writing.say_here("topic.chosen", source.clone(), said)?;
            }
        }
        self.status(writing, before, record, &by, source)
    }

    fn arranging(&self) -> Option<&'static str> {
        Some(crate::tree::ARRANGING)
    }

    /// Every page under it, at any depth, each before the pages under it:
    /// a page deleted takes them into the Trash, and they come back with it.
    fn goes_with(
        &self,
        connection: &rusqlite::Connection,
        collection: &Collection,
        record: &Record,
    ) -> rusqlite::Result<Vec<String>> {
        let lines = lines(connection, collection)?;
        let tree = Tree::read(&lines);
        let under: Vec<String> = tree.subtree(&record.id).into_iter().skip(1).map(str::to_string).collect();
        // The branches of it and of every page under it go with them, and come back with them (card 1221, P7).
        let mut asked = connection.prepare(
            "SELECT id, json_extract(data, '$.branch_of') FROM records WHERE project = ?1 AND collection = ?2 \
             AND coalesce(json_extract(data, '$.branch_of'), '') != '' ORDER BY position",
        )?;
        let branches: Vec<(String, String)> = asked
            .query_map(params![collection.project, collection.name], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?;
        let mut going = under.clone();
        for (branch, of) in branches {
            if of == record.id || under.contains(&of) {
                going.push(branch);
            }
        }
        Ok(going)
    }

    /// The first back under the page it was under, where that is there and
    /// of the same owner; and otherwise a wiki of its own, at the end of the
    /// pages, which is said. Every page given back keeps its owner: being
    /// given back never makes a page another project's (card 905).
    fn given_back(
        &self,
        writing: &mut Writing<'_>,
        collection: &Collection,
        records: &mut [Record],
    ) -> rusqlite::Result<Option<String>> {
        // A branch whose page is not there comes back a page of its own (card 1221, P7).
        for at in 0..records.len() {
            let Some(page) = kernel::topics::branch::of(&records[at].data).map(str::to_string) else {
                continue;
            };
            let there = records.iter().any(|one| one.id == page)
                || journal::optional(writing.transaction().query_row(
                    "SELECT 1 FROM records WHERE id = ?1 AND project = ?2 AND collection = ?3",
                    params![page, collection.project, collection.name],
                    |_| Ok(()),
                ))?
                .is_some();
            crate::branched::orphaned(&mut records[at], there);
        }
        let said = self.back_under(writing.transaction(), collection, records)?;
        // Under its page again, it is left for the keeper of places to give it its block (card 905, B1).
        crate::placed::given_back(writing, records)?;
        Ok(said)
    }

    /// A page whose discussion is off takes nothing said on it as a whole: what is said on its words is its own.
    fn quiet(&self, record: &Record) -> Option<String> {
        (!kernel::topics::discussion_of(&record.data))
            .then(|| kernel::topics::no_discussion(brand::CLI, text(&record.data, "title"), &record.id))
    }

    /// Each page's revisions, and the answers to its questions.
    fn forgotten(&self, writing: &mut Writing<'_>, ids: &[String]) -> rusqlite::Result<()> {
        for id in ids {
            writing.transaction().execute("DELETE FROM topic_revisions WHERE topic = ?1", [id])?;
            writing.transaction().execute("DELETE FROM topic_decided WHERE topic = ?1", [id])?;
        }
        Ok(())
    }
}

impl Revised {
    /// Where the first given back stands: under its page, or a wiki of its own, said.
    fn back_under(
        &self,
        connection: &rusqlite::Connection,
        collection: &Collection,
        records: &mut [Record],
    ) -> rusqlite::Result<Option<String>> {
        let Some(top) = records.first() else { return Ok(None) };
        let Some(parent) = top.data.get(PARENT).and_then(Value::as_str).filter(|said| !said.is_empty())
        else {
            return Ok(None);
        };
        let title = text(&top.data, "title").to_string();
        let held: Option<String> = journal::optional(connection.query_row(
            "SELECT data FROM records WHERE id = ?1 AND project = ?2 AND collection = ?3",
            params![parent, collection.project, collection.name],
            |row| row.get(0),
        ))?;
        let above = held.and_then(|held| serde_json::from_str::<Map<String, Value>>(&held).ok());
        let said = match above {
            None => format!("The page `{title}` was under is gone, so `{title}` is a wiki of its own now."),
            Some(above) => {
                let (was, now) = (Place::of(&top.data), Place::of(&above));
                if was.is_some() && was == now {
                    return Ok(None);
                }
                format!(
                    "The page `{title}` was under, `{}`, is {} now, so `{title}` is a wiki of its own.",
                    text(&above, "title"),
                    whose_now(was.as_ref(), now.as_ref())
                )
            }
        };
        // At the end of every page, as one made is (`make_in`), so that it stands apart from every wiki there is.
        let last = lines(connection, collection)?.iter().map(|line| line.position).fold(0.0_f64, f64::max);
        records[0].data.insert(PARENT.into(), Value::Null);
        records[0].position = last + 1.0;
        Ok(Some(said))
    }
}

/// Every topic of the table as the tree is read from, inside a piece of
/// work on the database that keeps it.
fn lines(connection: &rusqlite::Connection, collection: &Collection) -> rusqlite::Result<Vec<Line>> {
    let mut asked = connection.prepare(
        "SELECT id, json_extract(data, '$.parent'), position, json_extract(data, '$.home'), \
         json_extract(data, '$.branch_of') FROM records WHERE project = ?1 AND collection = ?2",
    )?;
    let read = asked.query_map(params![collection.project, collection.name], |row| {
        let branch_of: Option<String> = row.get(4)?;
        Ok(Line {
            id: row.get(0)?,
            parent: row.get(1)?,
            position: row.get(2)?,
            owner: None,
            home: kernel::topics::branch::line_home(row.get(3)?, branch_of.as_deref()),
        })
    })?;
    read.collect()
}

/// Whose the page above is now, said against whose the page given back is.
fn whose_now(was: Option<&Place>, now: Option<&Place>) -> &'static str {
    match (was, now) {
        (_, Some(Place::Project(_))) => "another project's",
        (Some(Place::Workspace(_)), Some(Place::Workspace(_))) => "another workspace's",
        (_, Some(Place::Workspace(_))) => "the workspace's",
        (_, None) => "of no project or workspace",
    }
}

impl Revised {
    /// What its status came to, where that changed.
    fn status(
        &self,
        writing: &mut Writing<'_>,
        before: Option<&Map<String, Value>>,
        record: &Record,
        by: &Option<String>,
        source: Source,
    ) -> rusqlite::Result<()> {
        let data = &record.data;
        if let Some(topic) = kernel::topics::status_said(before, data) {
            let mut said = about_of(record);
            if let Some(by) = &by {
                said["by"] = json!(by);
            }
            if topic == "topic.answered" && !text(data, "answer").is_empty() {
                said["answer"] = json!(text(data, "answer"));
            }
            say(writing, record, topic, source.clone(), said)?;
        }
        if let Some(topic) = kernel::topics::discussion_said(before, data) {
            let mut said = about_of(record);
            if let Some(by) = &by {
                said["by"] = json!(by);
            }
            say(writing, record, topic, source, said)?;
        }
        Ok(())
    }
}

/// Says `topic` of a page in the write that keeps it: a page of a wiki's in the factory's journal for good, a library's
/// document's (card 735) in its project's, as everything else of it is.
fn say(
    writing: &mut Writing<'_>,
    record: &Record,
    topic: &str,
    source: Source,
    said: Value,
) -> rusqlite::Result<u64> {
    match record.project == kernel::place::FACTORY {
        true => writing.say_here(topic, source, said),
        false => writing.say(topic, source, said),
    }
}
