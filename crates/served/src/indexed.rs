//! What the search index reads of tables (`search::Rows`), answered from
//! the studio's tables, the factory's topics among them: the index stands
//! below both, so it asks for them back, as it asks the studio for files
//! and cards. Installed by `api` as the studio is opened; what a search
//! finds by what it is called is [`crate::named`].

use std::collections::HashMap;
use std::sync::Arc;

use kernel::topics::{PARENT, Place, TOPICS};
use kernel::{Principal, Result};
use serde_json::{Map, Value};
use studio::board::BOARD;
use studio::search::{Asked, Library, Reply, Row};
use studio::{Collection, Collections, Record, Store, Studio};

const FACTORY: &str = kernel::place::FACTORY;

/// Says what reads the tables for the index of `studio`.
pub fn install(studio: &Studio) {
    // The tables alone, and not the studio: the index is the studio's, and
    // what it holds must not hold the studio in turn.
    studio.search.rows_with(Arc::new(Tables { collections: studio.collections.clone() }));
}

struct Tables {
    collections: Collections,
}

/// Whether a table's rows are found as rows: a board's are found as cards,
/// a library's as the documents they are, and mockups are pages.
/// The factory's Agent requests are found where each was asked, and not again as a row of what the factory keeps of
/// them (card 1245).
fn held(table: &Collection) -> bool {
    let asks = table.project == FACTORY && table.name == kernel::place::AGENT_REQUESTS;
    table.name != BOARD && !asks && !matches!(table.store, Store::Documents | Store::Mockups)
}

fn is_topics(table: &Collection) -> bool {
    table.project == FACTORY && table.name == TOPICS
}

fn said<'a>(data: &'a Map<String, Value>, field: &str) -> &'a str {
    data.get(field).and_then(Value::as_str).unwrap_or_default()
}

/// What a row is called: its `title`, or its first field of text, as the
/// client calls it; its id where that says nothing.
fn title_of(table: &Collection, record: &Record) -> String {
    let field = table
        .fields
        .iter()
        .find(|field| field.name == "title")
        .or_else(|| table.fields.iter().find(|field| field.kind == "text"));
    let title = field.map(|field| said(&record.data, &field.name)).unwrap_or_default();
    if title.trim().is_empty() { record.id.clone() } else { title.to_string() }
}

/// What a row's fields of words say, but what it is called.
fn text_of(table: &Collection, record: &Record, title: &str) -> String {
    // A row's page among them (card 1114): it is found by what its page says.
    let fields = table.fields_and_page();
    let words = fields.iter().filter(|field| matches!(field.kind.as_str(), "text" | "document"));
    words
        .map(|field| said(&record.data, &field.name))
        .filter(|text| !text.is_empty() && *text != title)
        .collect::<Vec<_>>()
        .join("\n")
}

/// What a row's fields that are not words say (a choice, a number, a day,
/// a flag), by name: what a search may be held to.
fn fields_of(table: &Collection, record: &Record) -> Map<String, Value> {
    let short = |value: &Value| match value {
        Value::String(text) => text.chars().count() <= 200,
        Value::Array(all) => all.iter().all(|one| !one.is_object() && !one.is_array()),
        Value::Object(_) | Value::Null => false,
        _ => true,
    };
    let fields = table.fields.iter().filter(|field| !matches!(field.kind.as_str(), "text" | "document"));
    fields
        .filter_map(|field| {
            record
                .data
                .get(&field.name)
                .filter(|value| short(value))
                .map(|value| (field.name.clone(), value.clone()))
        })
        .collect()
}

/// The titles of the pages above each page, from its wiki down.
struct Wiki {
    pages: HashMap<String, (String, Option<String>)>,
}

impl Wiki {
    fn read(records: &[Record]) -> Wiki {
        let pages = records
            .iter()
            .map(|record| {
                let parent = Some(said(&record.data, PARENT).to_string()).filter(|parent| !parent.is_empty());
                (record.id.clone(), (said(&record.data, "title").to_string(), parent))
            })
            .collect();
        Wiki { pages }
    }

    /// The pages above `id`, nearest last, no deeper than a wiki goes.
    fn above(&self, id: &str) -> Vec<&str> {
        let mut above = Vec::new();
        let mut at = self.pages.get(id).and_then(|(_, parent)| parent.as_deref());
        while let Some(page) = at.filter(|page| above.len() <= kernel::topics::DEPTH && !above.contains(page))
        {
            above.push(page);
            at = self.pages.get(page).and_then(|(_, parent)| parent.as_deref());
        }
        above.reverse();
        above
    }

    fn place(&self, id: &str) -> String {
        let titles: Vec<&str> = self
            .above(id)
            .iter()
            .filter_map(|page| self.pages.get(*page))
            .map(|(title, _)| title.as_str())
            .collect();
        if titles.is_empty() { "Pages".to_string() } else { titles.join(" › ") }
    }
}

impl Tables {
    fn row(&self, table: &Collection, record: &Record, wiki: Option<&Wiki>) -> Row {
        let title = title_of(table, record);
        let (project, place) = match wiki {
            Some(wiki) => {
                let project = Place::of(&record.data).and_then(|place| place.project().map(str::to_string));
                (project, wiki.place(&record.id))
            }
            None => {
                let called = table.shown.title_chosen.clone().or_else(|| table.shown.title.clone());
                let project = Some(table.project.clone()).filter(|project| project != FACTORY);
                (project, called.unwrap_or_else(|| table.name.clone()))
            }
        };
        Row {
            id: record.id.clone(),
            at: table.project.clone(),
            table: table.name.clone(),
            project,
            topic: wiki.is_some(),
            text: text_of(table, record, &title),
            title,
            place,
            replies: Vec::new(),
            updated: record.updated,
            fields: fields_of(table, record),
            created_by: record.created_by.clone(),
        }
    }

    async fn replies(&self, id: &str) -> Result<Vec<Reply>> {
        let lines = self.collections.history(id).await?;
        let said = lines.into_iter().filter(|line| line.topic == studio::records::COMMENTED);
        Ok(said
            .map(|line| Reply {
                seq: line.seq,
                body: said_of(&line.data, "body"),
                changed: line.data[topics::comments::CHANGES].as_array().map_or(0, Vec::len),
            })
            .filter(|reply| !reply.body.is_empty())
            .collect())
    }
}

fn said_of(data: &Value, field: &str) -> String {
    data.get(field).and_then(Value::as_str).unwrap_or_default().to_string()
}

impl studio::search::Rows for Tables {
    fn may_read<'a>(&'a self, at: &'a str, table: &'a str, who: &'a Principal) -> Asked<'a, bool> {
        Box::pin(async move {
            Ok(match self.collections.get(at, table).await {
                Ok(collection) => collection.may_read(who).is_ok(),
                Err(_) => false,
            })
        })
    }

    fn row_opened<'a>(&'a self, id: &'a str, who: &'a Principal) -> Asked<'a, bool> {
        Box::pin(async move {
            Ok(match self.collections.record(id).await {
                Ok((table, record)) => who.opens.row_opened(&table.project, &table.name, &record.data),
                Err(_) => false,
            })
        })
    }

    fn libraries<'a>(&'a self, project: Option<&'a str>) -> Asked<'a, Vec<Library>> {
        Box::pin(async move {
            let tables = self.collections.list(project).await?;
            Ok(tables
                .iter()
                .filter(|table| table.store == Store::Documents)
                .map(|table| Library {
                    project: table.project.clone(),
                    name: table.name.clone(),
                    folder: studio::documents::folder(table).to_string(),
                })
                .collect())
        })
    }

    fn rows(&self) -> Asked<'_, Vec<Row>> {
        Box::pin(async move {
            let mut rows = Vec::new();
            for table in self.collections.list(None).await?.iter().filter(|table| held(table)) {
                let records = self.collections.records(table).await?;
                let wiki = is_topics(table).then(|| Wiki::read(&records));
                // A part's row is indexed nothing of: it holds no words, and is drawn nowhere (card 905, B3).
                // Nor of a branch of a page, which no reader finds (card 1221, P7).
                for record in records.iter().filter(|record| !kernel::topics::branch::apart(&record.data)) {
                    let mut row = self.row(table, record, wiki.as_ref());
                    if row.topic {
                        row.replies = self.replies(&record.id).await?;
                    }
                    rows.push(row);
                }
            }
            Ok(rows)
        })
    }

    fn replies<'a>(&'a self, id: &'a str) -> Asked<'a, Vec<Reply>> {
        Box::pin(Tables::replies(self, id))
    }

    fn row<'a>(&'a self, id: &'a str) -> Asked<'a, Vec<Row>> {
        Box::pin(async move {
            let (table, record) = self.collections.record(id).await?;
            if !held(&table) || kernel::topics::branch::apart(&record.data) {
                return Ok(Vec::new());
            }
            if !is_topics(&table) {
                return Ok(vec![self.row(&table, &record, None)]);
            }
            // A page, and every page under it: what each is under is said of each.
            let records = self.collections.records(&table).await?;
            let wiki = Wiki::read(&records);
            let under = records.iter().filter(|other| other.id != id && wiki.above(&other.id).contains(&id));
            let mut rows = vec![self.row(&table, &record, Some(&wiki))];
            rows.extend(under.map(|page| self.row(&table, page, Some(&wiki))));
            Ok(rows)
        })
    }
}
