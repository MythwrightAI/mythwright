//! What the index holds of tables, asked of whoever keeps them ([`Rows`],
//! which the node answers from the studio's tables): every table's
//! rows by what their text fields say, the factory's topics among them
//! with what was said on each, and the documents of every library, which
//! are files of a project's folder and found as documents.
//!
//! Who may read what is found is asked of whoever keeps the tables
//! ([`Rows::may_read`]), a table at a time, as every other way of reading
//! a row asks it.

use std::collections::HashMap;
use std::sync::Arc;

use kernel::{Event, Principal};
use serde_json::{Map, Value, json};

use crate::index::{Entry, Gone};
use crate::sources::{Changes, Pending, Source, by, text};
use crate::{Asked, Hit, Kept};

/// Something said on a topic.
#[derive(Clone, Debug)]
pub struct Reply {
    /// The number it was said at, which its topic's talk is opened at.
    pub seq: u64,
    pub body: String,
    /// How many times it was changed since it was said.
    pub changed: usize,
}

/// A row as the index takes it in.
#[derive(Clone, Debug)]
pub struct Row {
    pub id: String,
    /// Where its table is kept: a project's id, or the factory's own place.
    pub at: String,
    pub table: String,
    /// The project it is of, where it is one's.
    pub project: Option<String>,
    /// Whether it is a topic, a page of a wiki: found as one, and opened as its page.
    pub topic: bool,
    pub title: String,
    /// What its text fields say, one after another.
    pub text: String,
    /// Where it is, in words: the pages above it from its wiki down, or its table.
    pub place: String,
    /// Of a topic, what was said on it, where the whole of it was asked for.
    pub replies: Vec<Reply>,
    /// When it was last changed: what tells the index it is to be read again.
    pub updated: i64,
    /// Its fields that are not words (a choice, a number, a day), by name,
    /// to hold a search to.
    pub fields: Map<String, Value>,
    /// Who made it, as an actor.
    pub created_by: String,
}

/// A library: the folder of a project whose Markdown files are its documents.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Library {
    pub project: String,
    pub name: String,
    /// From the top of the project; empty for the whole of it.
    pub folder: String,
}

impl Library {
    /// Whether a file of its project, by its path from the top, is one of its documents.
    pub fn holds(&self, project: &str, path: &str) -> bool {
        project == self.project
            && pages::document::is_document(path)
            && (self.folder.is_empty()
                || path.strip_prefix(&self.folder).is_some_and(|rest| rest.starts_with('/')))
    }
}

/// What the index reads of tables, asked back of whoever keeps them.
pub trait Rows: Send + Sync {
    /// Every library, optionally limited to one project.
    fn libraries<'a>(&'a self, project: Option<&'a str>) -> Asked<'a, Vec<Library>>;
    /// Every row of every table the index holds (not a board's cards,
    /// which are found as cards, nor a library's documents, which are
    /// found as files are), each topic with what was said on it.
    fn rows(&self) -> Asked<'_, Vec<Row>>;
    /// A row by its id, as it is now, with every page under it where it is
    /// a page of a wiki (what each is under is said of each): without what
    /// was said on any. Nothing where it is not one the index holds.
    fn row<'a>(&'a self, id: &'a str) -> Asked<'a, Vec<Row>>;
    /// What was said on a topic, by its id, as it says it now.
    fn replies<'a>(&'a self, id: &'a str) -> Asked<'a, Vec<Reply>>;
    /// Whether `who` may read the rows of the table `table` kept at `at`.
    fn may_read<'a>(&'a self, at: &'a str, table: &'a str, who: &'a Principal) -> Asked<'a, bool>;
    /// Whether `who` opens where the row `id` is (decision 0012, D5): a page by its place, anything else by its project.
    fn row_opened<'a>(&'a self, id: &'a str, who: &'a Principal) -> Asked<'a, bool>;
}

pub(crate) fn row_ref(id: &str) -> String {
    format!("row:{id}")
}

fn link(row: &Row) -> Value {
    json!({ "id": row.id, "at": row.at, "table": row.table, "where": row.place })
}

fn kind(row: &Row) -> &'static str {
    if row.topic { "topic" } else { "record" }
}

fn fields(row: &Row) -> Map<String, Value> {
    let mut fields = row.fields.clone();
    fields.insert("table".into(), json!(row.table));
    fields
}

pub(crate) fn row_entry(row: &Row) -> Entry {
    Entry {
        reference: row_ref(&row.id),
        // Where it is goes with when it changed: a page whose wiki was
        // called something else is written again.
        stamp: format!("{}:{}", row.updated, row.place),
        kind: kind(row).into(),
        project: row.project.clone(),
        title: row.title.clone(),
        // Its words as they read: a colour it is written in is no word of it.
        body: kernel::inked::unmarked(&row.text).into_owned(),
        link: link(row),
        by: by(&row.created_by, ""),
        fields: fields(row),
        updated: row.updated,
        ..Entry::default()
    }
}

pub(crate) fn reply_entry(row: &Row, reply: &Reply) -> Entry {
    let mut link = link(row);
    link["reply"] = json!(reply.seq);
    Entry {
        reference: format!("{}/r{}", row_ref(&row.id), reply.seq),
        stamp: match reply.changed {
            0 => reply.seq.to_string(),
            times => format!("{}:{times}", reply.seq),
        },
        kind: kind(row).into(),
        project: row.project.clone(),
        title: row.title.clone(),
        body: reply.body.clone(),
        link,
        fields: fields(row),
        updated: row.updated,
        ..Entry::default()
    }
}

/// A document of a library: called by the heading it begins with, or by
/// its file's name where it begins with none.
pub(crate) fn document_entry(library: &Library, path: &str, stamp: String, text: String) -> Entry {
    let parts = pages::document::parts(&text);
    let name = pages::document::stem(path);
    let within = path.strip_prefix(&library.folder).unwrap_or(path).trim_start_matches('/');
    let folders = within.rsplit_once('/').map(|(folders, _)| folders.replace('/', " › "));
    let place = match folders {
        Some(folders) => format!("{} › {folders}", library.name),
        None => library.name.clone(),
    };
    Entry {
        reference: crate::files::file_ref(&library.project, path),
        stamp,
        kind: "document".into(),
        project: Some(library.project.clone()),
        title: parts
            .heading
            .map_or_else(|| name.to_string(), |heading| kernel::inked::unmarked(&heading).into_owned()),
        body: kernel::inked::unmarked(&text).into_owned(),
        link: json!({ "path": path, "library": library.name, "where": place }),
        fields: crate::fts::fields([("path".into(), json!(path)), ("library".into(), json!(library.name))]),
        ..Entry::default()
    }
}

/// Every table's rows as a source, the topics among them with what was
/// said on each.
pub(crate) struct Tables {
    pub(crate) kept: Arc<Kept>,
}

const HEARS: &[&str] = &[
    "record.created",
    "record.updated",
    "record.removed",
    "record.commented",
    "comment.edited",
    "comment.redacted",
    "comment.deleted",
    "topic.moved",
    "topic.placed",
];

impl Tables {
    /// A row as it is now, with the pages under it: nothing where there is
    /// nobody to read it or it is none the index holds.
    async fn read(&self, id: &str) -> Vec<Row> {
        let Some(rows) = self.kept.rows() else { return Vec::new() };
        rows.row(id).await.unwrap_or_default()
    }
}

impl Source for Tables {
    fn name(&self) -> &'static str {
        "rows"
    }

    fn holds(&self, kind: &str) -> bool {
        matches!(kind, "record" | "topic")
    }

    fn prefix(&self) -> &'static str {
        "row:"
    }

    fn hears(&self) -> &'static [&'static str] {
        HEARS
    }

    fn everything(&self) -> Asked<'_, Vec<Pending>> {
        Box::pin(async move {
            let Some(rows) = self.kept.rows() else { return Ok(Vec::new()) };
            let mut all = Vec::new();
            for row in rows.rows().await? {
                all.extend(row.replies.iter().map(|reply| Pending::ready(reply_entry(&row, reply))));
                all.push(Pending::ready(row_entry(&row)));
            }
            Ok(all)
        })
    }

    fn heard<'a>(&'a self, event: &'a Event) -> Asked<'a, Changes> {
        Box::pin(async move {
            let rows = |read: Vec<Row>| {
                Changes::put(read.iter().map(|row| Pending::ready(row_entry(row))).collect())
            };
            Ok(match event.topic.as_str() {
                "record.removed" => {
                    let row = row_ref(&text(event, "id"));
                    Changes::gone(vec![Gone::Under(format!("{row}/")), Gone::One(row)])
                }
                "record.created" | "record.updated" => rows(self.read(&text(event, "id")).await),
                "topic.moved" | "topic.placed" => rows(self.read(&text(event, "record")).await),
                "record.commented" => {
                    // Said on a topic: found as what was said there, from what
                    // the event says, as the topic's history may not have it yet.
                    let read = self.read(&text(event, "id")).await;
                    let Some(row) = read.first().filter(|row| row.topic) else { return Ok(rows(read)) };
                    let reply = Reply { seq: event.seq, body: text(event, "body"), changed: 0 };
                    let mut changes = rows(read.clone());
                    changes.put.push(Pending::ready(reply_entry(row, &reply)));
                    changes
                }
                // Changed after it was said: as its line says it now, or gone with its words.
                topic if topic.starts_with("comment.") => {
                    let read = self.read(&text(event, "record")).await;
                    let Some(row) = read.first().filter(|row| row.topic) else {
                        return Ok(Changes::default());
                    };
                    let seq = event.data.get("comment").and_then(Value::as_u64).unwrap_or_default();
                    let replies = match self.kept.rows() {
                        Some(rows) => rows.replies(&row.id).await?,
                        None => Vec::new(),
                    };
                    match replies.iter().find(|reply| reply.seq == seq) {
                        Some(reply) => Changes::put(vec![Pending::ready(reply_entry(row, reply))]),
                        None => Changes::gone(vec![Gone::One(format!("{}/r{seq}", row_ref(&row.id)))]),
                    }
                }
                _ => Changes::default(),
            })
        })
    }

    fn readable<'a>(&'a self, who: &'a Principal, hits: &'a [Hit]) -> Asked<'a, Vec<bool>> {
        Box::pin(async move {
            let Some(rows) = self.kept.rows().filter(|_| who.can("records:read")) else {
                return Ok(vec![false; hits.len()]);
            };
            let mut tables: HashMap<(String, String), bool> = HashMap::new();
            let mut may = Vec::with_capacity(hits.len());
            for hit in hits {
                let said =
                    |key: &str| hit.link.get(key).and_then(Value::as_str).unwrap_or_default().to_string();
                let table = (said("at"), said("table"));
                let reads = match tables.get(&table) {
                    Some(reads) => *reads,
                    None => {
                        let reads = rows.may_read(&table.0, &table.1, who).await.unwrap_or(false);
                        tables.insert(table, reads);
                        reads
                    }
                };
                // A row at the factory's own place that says no project (a workspace's own page) is held to its place,
                // read again; one that says its project is held to it with every hit (`Finding::readable`).
                let placed = reads
                    && !who.opens.every()
                    && hit.project.is_none()
                    && said("at") == kernel::place::FACTORY;
                let reads = match placed {
                    true => rows.row_opened(&said("id"), who).await.unwrap_or(false),
                    false => reads,
                };
                may.push(reads);
            }
            Ok(may)
        })
    }
}
