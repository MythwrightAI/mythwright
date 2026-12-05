//! The index that ships: SQLite's FTS5, in the search's own database.
//!
//! What it holds is a table of entries (`entries`), and two indexes of
//! their words kept from it by triggers: one of words (`words`, split as
//! Unicode says, or brought to their stems) and one of every run of three
//! letters (`parts`, FTS5's `trigram`), kept only while the setting
//! `analysis` asks for it. What it knows of its words is read through
//! `fts5vocab` (`vocab`), for a word typed wrong.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use journal::Db;
use rusqlite::types::Value as Sql;
use rusqlite::{Connection, params, params_from_iter};
use serde_json::{Map, Value, json};

use crate::index::{Asking, Entry, Filters, Found, Gone, Index, PARTS, STEMS, WORDS};
use crate::{Asked, Hit, MARK_END, MARK_START};

/// What the setting `index` calls it.
pub const NAME: &str = "fts5";

/// The search's tables, migrated under the name they always had: the
/// first is what a program from before kept, which the second takes
/// away (a factory from before reads everything into it again as it
/// starts).
pub(crate) const SCHEMA: &[&str] = &[
    "
    CREATE VIRTUAL TABLE search USING fts5(
        title, body,
        kind UNINDEXED, project UNINDEXED, ref UNINDEXED, link UNINDEXED,
        tokenize = 'unicode61 remove_diacritics 2'
    );

    CREATE TABLE docs (
        ref TEXT PRIMARY KEY,
        stamp TEXT NOT NULL,
        fts INTEGER NOT NULL
    ) WITHOUT ROWID;
",
    "
    DROP TABLE search;
    DROP TABLE docs;

    CREATE TABLE entries (
        rowid INTEGER PRIMARY KEY,
        ref TEXT NOT NULL UNIQUE,
        stamp TEXT NOT NULL,
        kind TEXT NOT NULL,
        project TEXT,
        title TEXT NOT NULL,
        body TEXT NOT NULL,
        link TEXT NOT NULL,
        by TEXT NOT NULL,
        labels TEXT NOT NULL,
        fields TEXT NOT NULL,
        updated INTEGER NOT NULL
    );
    CREATE INDEX entries_by_kind ON entries (kind, updated);

    CREATE TABLE analysis (name TEXT PRIMARY KEY) WITHOUT ROWID;
    INSERT INTO analysis (name) VALUES ('words');

    CREATE VIRTUAL TABLE words USING fts5(
        title, body, content = 'entries', content_rowid = 'rowid',
        tokenize = 'unicode61 remove_diacritics 2'
    );
    CREATE VIRTUAL TABLE parts USING fts5(
        title, body, content = 'entries', content_rowid = 'rowid',
        tokenize = 'trigram remove_diacritics 1'
    );
    CREATE VIRTUAL TABLE vocab USING fts5vocab(words, row);

    CREATE TRIGGER entries_in AFTER INSERT ON entries BEGIN
        INSERT INTO words (rowid, title, body) VALUES (new.rowid, new.title, new.body);
        INSERT INTO parts (rowid, title, body)
            SELECT new.rowid, new.title, new.body WHERE EXISTS (SELECT 1 FROM analysis WHERE name = 'parts');
    END;
    CREATE TRIGGER entries_out AFTER DELETE ON entries BEGIN
        INSERT INTO words (words, rowid, title, body) VALUES ('delete', old.rowid, old.title, old.body);
        INSERT INTO parts (parts, rowid, title, body)
            SELECT 'delete', old.rowid, old.title, old.body WHERE EXISTS (SELECT 1 FROM analysis WHERE name = 'parts');
    END;
",
    "
    -- What is taken out of the index is taken out of it, and not left in
    -- its pages until they are put together: words removed from what they
    -- were said in are in no file.
    INSERT INTO words (words, rank) VALUES ('secure-delete', 1);
    INSERT INTO parts (parts, rank) VALUES ('secure-delete', 1);
",
];

/// Entries written in one transaction: few, so the index's thread is
/// never busy for long and a search never waits behind a big batch.
const BATCH: usize = 25;
/// How long a passage is, in words, where it is made here.
const PASSAGE: usize = 14;

/// How words are split as each is kept: as Unicode says, and with
/// English stems where asked.
fn splitter(stems: bool) -> &'static str {
    if stems { "porter unicode61 remove_diacritics 2" } else { "unicode61 remove_diacritics 2" }
}

pub struct Fts {
    db: Db,
}

impl Fts {
    /// The index over the search's own database, its tables made or
    /// brought up to date.
    pub async fn open(db: Db) -> kernel::Result<Arc<dyn Index>> {
        db.migrate("search", SCHEMA).await?;
        Ok(Arc::new(Fts { db }))
    }
}

/// A phrase of FTS5's, which says what is in it as words and nothing else.
fn quoted(text: &str) -> String {
    format!("\"{}\"", text.replace('"', "\"\""))
}

/// Whether a word is written in letters that are not set apart by spaces.
pub(crate) fn unspaced(text: &str) -> bool {
    text.chars().any(|c| {
        matches!(c as u32,
            0x3040..=0x30ff | 0x3400..=0x4dbf | 0x4e00..=0x9fff | 0xac00..=0xd7af | 0xf900..=0xfaff | 0xff66..=0xff9f)
    })
}

/// What `words` is asked to match: every word (the last perhaps a
/// beginning) and phrase, and none of what is left out.
fn among_words(asking: &Asking) -> Option<String> {
    let mut all: Vec<String> = asking
        .words
        .iter()
        .map(|word| if word.prefix { format!("{}*", quoted(&word.text)) } else { quoted(&word.text) })
        .collect();
    all.extend(asking.phrases.iter().map(|phrase| quoted(phrase)));
    if all.is_empty() {
        return None;
    }
    let mut expression = format!("({})", all.join(" "));
    for out in &asking.without {
        expression.push_str(&format!(" NOT {}", quoted(out)));
    }
    Some(expression)
}

/// What `parts` is asked to match, and the words too short for it, which
/// are looked for as they are written where they are written with no
/// spaces (and leave parts of words unasked otherwise).
fn among_parts(asking: &Asking) -> Option<(Option<String>, Vec<String>)> {
    let mut long: Vec<String> = Vec::new();
    let mut short: Vec<String> = Vec::new();
    for text in asking.words.iter().map(|word| &word.text).chain(&asking.phrases) {
        if text.chars().count() >= 3 {
            long.push(quoted(text));
        } else if unspaced(text) {
            short.push(text.clone());
        } else {
            return None;
        }
    }
    if long.is_empty() && short.is_empty() {
        return None;
    }
    let expression = (!long.is_empty()).then(|| {
        let mut expression = format!("({})", long.join(" "));
        for out in asking.without.iter().filter(|out| out.chars().count() >= 3) {
            expression.push_str(&format!(" NOT {}", quoted(out)));
        }
        expression
    });
    Some((expression, short))
}

/// A value for `LIKE` that matches `text` anywhere, as written.
fn anywhere(text: &str) -> String {
    let escaped = text.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_");
    format!("%{escaped}%")
}

/// The clauses of `filters`, with the values they are bound to.
fn filtered(filters: &Filters, clauses: &mut Vec<String>, values: &mut Vec<Sql>) {
    let listed = |count: usize| vec!["?"; count].join(", ");
    if !filters.kinds.is_empty() {
        clauses.push(format!("e.kind IN ({})", listed(filters.kinds.len())));
        values.extend(filters.kinds.iter().cloned().map(Sql::Text));
    }
    if !filters.projects.is_empty() {
        clauses.push(format!("e.project IN ({})", listed(filters.projects.len())));
        values.extend(filters.projects.iter().cloned().map(Sql::Text));
    }
    if !filters.by.is_empty() {
        clauses.push(format!(
            "EXISTS (SELECT 1 FROM json_each(e.by) WHERE value IN ({}))",
            listed(filters.by.len())
        ));
        values.extend(filters.by.iter().map(|by| Sql::Text(by.to_lowercase())));
    }
    for label in &filters.labels {
        clauses.push("EXISTS (SELECT 1 FROM json_each(e.labels) WHERE value = ?)".into());
        values.push(Sql::Text(label.to_lowercase()));
    }
    if let Some(after) = filters.after {
        clauses.push("e.updated >= ?".into());
        values.push(Sql::Integer(after));
    }
    if let Some(before) = filters.before {
        clauses.push("e.updated < ?".into());
        values.push(Sql::Integer(before));
    }
    for (field, said) in &filters.fields {
        // A field's name is letters, digits, `_` and `-` (as the query
        // reads it), so it is written into the path as it is.
        let name: String = field.chars().filter(|c| c.is_alphanumeric() || matches!(c, '_' | '-')).collect();
        let value =
            "lower(CASE type WHEN 'true' THEN 'true' WHEN 'false' THEN 'false' ELSE CAST(value AS TEXT) END)";
        let said = said.to_lowercase();
        let (test, bound) = match said.strip_suffix('*') {
            Some(begins) => (
                format!("{value} LIKE ? ESCAPE '\\'"),
                format!("{}%", begins.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_")),
            ),
            None => (format!("{value} = ?"), said),
        };
        clauses.push(format!("EXISTS (SELECT 1 FROM json_each(e.fields, '$.\"{name}\"') WHERE {test})"));
        values.push(Sql::Text(bound));
    }
}

/// The columns every finding reads, after the passage and the score: of a document and of a page of a wiki, what it
/// says, to say which heading what matched is under (a page's is read as a document's is, card 735).
const READ: &str = "e.ref, e.kind, e.project, e.title, e.link, e.updated, CASE WHEN e.kind IN ('document', 'topic') THEN e.body END";

fn found_of(row: &rusqlite::Row<'_>, snippet: String, score: f64) -> rusqlite::Result<Found> {
    let link: Value = serde_json::from_str(&row.get::<_, String>(4)?).unwrap_or(Value::Null);
    Ok(Found {
        hit: Hit {
            reference: row.get(0)?,
            kind: row.get(1)?,
            project: row.get(2)?,
            title: row.get(3)?,
            snippet,
            place: None,
            link,
        },
        updated: row.get(5)?,
        text: row.get(6)?,
        score,
    })
}

/// A passage of `text` around the first of `words` it says, each marked.
pub fn passage(text: &str, words: &[String]) -> String {
    let small = text.to_lowercase();
    let at = words.iter().filter_map(|word| small.find(&word.to_lowercase())).min();
    let chars: Vec<char> = text.chars().collect();
    let begins = at.map_or(0, |at| small[..at].chars().count().saturating_sub(PASSAGE * 3));
    let window: String = chars.iter().skip(begins).take(PASSAGE * 8).collect();
    let mut marked = window.clone();
    for word in words.iter().filter(|word| !word.is_empty()) {
        if let Some(at) = marked.to_lowercase().find(&word.to_lowercase())
            && marked.is_char_boundary(at)
            && marked.is_char_boundary(at + word.len())
        {
            marked = format!(
                "{}{MARK_START}{}{MARK_END}{}",
                &marked[..at],
                &marked[at..at + word.len()],
                &marked[at + word.len()..]
            );
        }
    }
    let lead = if begins > 0 { " … " } else { "" };
    format!("{lead}{}", marked.trim())
}

/// What matches in one of the two indexes, best first: `table` is
/// `words` or `parts`.
fn matching(
    connection: &Connection,
    table: &str,
    expression: &str,
    also: &[String],
    asking: &Asking,
    most: usize,
) -> rusqlite::Result<Vec<Found>> {
    let mut clauses = vec![format!("{table} MATCH ?")];
    let mut values = vec![Sql::Text(expression.to_string())];
    for short in also {
        clauses.push("(e.title LIKE ? ESCAPE '\\' OR e.body LIKE ? ESCAPE '\\')".into());
        values.extend([Sql::Text(anywhere(short)), Sql::Text(anywhere(short))]);
    }
    filtered(&asking.filters, &mut clauses, &mut values);
    let rank = format!("bm25({table}, {:?}, {:?})", asking.title.max(0.0), asking.body.max(0.0));
    let sql = format!(
        "SELECT {READ}, snippet({table}, 1, '{MARK_START}', '{MARK_END}', ' … ', {PASSAGE}), {rank}
         FROM {table} JOIN entries e ON e.rowid = {table}.rowid
         WHERE {}
         ORDER BY {rank} LIMIT {most}",
        clauses.join(" AND ")
    );
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params_from_iter(values), |row| {
        let snippet: String = row.get(7)?;
        let rank: f64 = row.get(8)?;
        found_of(row, snippet, -rank)
    })?;
    rows.collect()
}

/// What `filters` hold with no word asked for (and none of what is left
/// out), the latest first; or what the words too short for `parts` say,
/// written as they are.
fn listing(
    connection: &Connection,
    asking: &Asking,
    says: &[String],
    most: usize,
) -> rusqlite::Result<Vec<Found>> {
    let mut clauses: Vec<String> = Vec::new();
    let mut values: Vec<Sql> = Vec::new();
    for short in says {
        clauses.push("(e.title LIKE ? ESCAPE '\\' OR e.body LIKE ? ESCAPE '\\')".into());
        values.extend([Sql::Text(anywhere(short)), Sql::Text(anywhere(short))]);
    }
    if !asking.has_words() && !asking.without.is_empty() {
        let out: Vec<String> = asking.without.iter().map(|out| quoted(out)).collect();
        clauses.push("e.rowid NOT IN (SELECT rowid FROM words WHERE words MATCH ?)".into());
        values.push(Sql::Text(out.join(" OR ")));
    }
    filtered(&asking.filters, &mut clauses, &mut values);
    if clauses.is_empty() {
        return Ok(Vec::new());
    }
    let sql = format!(
        "SELECT {READ}, e.body FROM entries e WHERE {} ORDER BY e.updated DESC, e.ref LIMIT {most}",
        clauses.join(" AND ")
    );
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params_from_iter(values), |row| {
        let body: String = row.get(7)?;
        found_of(row, passage(&body, says), 1.0)
    })?;
    rows.collect()
}

fn find(connection: &Connection, asking: &Asking) -> rusqlite::Result<Vec<Found>> {
    let most = asking.offset + asking.limit;
    let mut found: Vec<Found> = match among_words(asking) {
        Some(expression) => matching(connection, "words", &expression, &[], asking, most)?,
        None if asking.has_words() => Vec::new(),
        None => listing(connection, asking, &[], most)?,
    };
    let parts = asking.parts && kept(connection, PARTS)?;
    if parts && let Some((expression, short)) = among_parts(asking) {
        let more = match expression {
            Some(expression) => matching(connection, "parts", &expression, &short, asking, most)?,
            None => listing(connection, asking, &short, most)?,
        };
        let known: HashSet<String> = found.iter().map(|one| one.hit.reference.clone()).collect();
        found.extend(more.into_iter().filter(|one| !known.contains(&one.hit.reference)).map(|mut one| {
            one.score *= asking.parts_weight;
            one
        }));
        found.sort_by(|one, other| other.score.total_cmp(&one.score));
    }
    Ok(found.into_iter().skip(asking.offset).take(asking.limit).collect())
}

fn kept(connection: &Connection, analysis: &str) -> rusqlite::Result<bool> {
    connection
        .query_row("SELECT EXISTS (SELECT 1 FROM analysis WHERE name = ?1)", [analysis], |row| row.get(0))
}

fn listed(values: &[String]) -> String {
    json!(values).to_string()
}

fn put(connection: &mut Connection, entries: &[Entry]) -> rusqlite::Result<()> {
    let transaction = journal::whole(connection)?;
    for entry in entries {
        let (link, by, labels) = (entry.link.to_string(), listed(&entry.by), listed(&entry.labels));
        let fields = Value::Object(entry.fields.clone()).to_string();
        // A card is said to have changed for much that is not in what is
        // found of it (who has it, what it cost): its words are written
        // again only where what it says changed.
        let same: Option<bool> = journal::optional(
            transaction
                .prepare_cached("SELECT title IS ?2 AND body IS ?3 FROM entries WHERE ref = ?1")?
                .query_row(params![entry.reference, entry.title, entry.body], |row| row.get(0)),
        )?;
        if same == Some(true) {
            transaction.execute(
                "UPDATE entries SET stamp = ?2, kind = ?3, project = ?4, link = ?5, by = ?6, labels = ?7,
                        fields = ?8, updated = ?9
                 WHERE ref = ?1",
                params![
                    entry.reference,
                    entry.stamp,
                    entry.kind,
                    entry.project,
                    link,
                    by,
                    labels,
                    fields,
                    entry.updated
                ],
            )?;
            continue;
        }
        transaction.execute("DELETE FROM entries WHERE ref = ?1", [&entry.reference])?;
        transaction.execute(
            "INSERT INTO entries (ref, stamp, kind, project, title, body, link, by, labels, fields, updated)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                entry.reference,
                entry.stamp,
                entry.kind,
                entry.project,
                entry.title,
                entry.body,
                link,
                by,
                labels,
                fields,
                entry.updated
            ],
        )?;
    }
    transaction.commit()
}

fn analyse(connection: &mut Connection, analysis: &[String]) -> rusqlite::Result<()> {
    let wants = |one: &str| analysis.iter().any(|said| said == one);
    let transaction = journal::whole(connection)?;
    let stems = kept(&transaction, STEMS)?;
    if stems != wants(STEMS) {
        let splits = splitter(wants(STEMS));
        transaction.execute_batch(&format!(
            "DROP TABLE vocab;
             DROP TABLE words;
             CREATE VIRTUAL TABLE words USING fts5(
                 title, body, content = 'entries', content_rowid = 'rowid', tokenize = '{splits}'
             );
             CREATE VIRTUAL TABLE vocab USING fts5vocab(words, row);
             INSERT INTO words (words, rank) VALUES ('secure-delete', 1);
             INSERT INTO words (words) VALUES ('rebuild');
             DELETE FROM analysis WHERE name IN ('{WORDS}', '{STEMS}');"
        ))?;
        let splitting = if wants(STEMS) { STEMS } else { WORDS };
        transaction.execute("INSERT INTO analysis (name) VALUES (?1)", [splitting])?;
    }
    match (kept(&transaction, PARTS)?, wants(PARTS)) {
        (false, true) => transaction.execute_batch(&format!(
            "INSERT INTO analysis (name) VALUES ('{PARTS}'); INSERT INTO parts (parts) VALUES ('rebuild');"
        ))?,
        (true, false) => transaction.execute_batch(&format!(
            "DELETE FROM analysis WHERE name = '{PARTS}'; INSERT INTO parts (parts) VALUES ('delete-all');"
        ))?,
        _ => {}
    }
    transaction.commit()
}

impl Index for Fts {
    fn name(&self) -> &'static str {
        NAME
    }

    fn put(&self, entries: Vec<Entry>) -> Asked<'_, ()> {
        Box::pin(async move {
            for batch in entries.chunks(BATCH) {
                let batch = batch.to_vec();
                self.db.call(move |connection| put(connection, &batch)).await?;
                tokio::task::yield_now().await;
            }
            Ok(())
        })
    }

    fn take_out(&self, gone: Vec<Gone>) -> Asked<'_, ()> {
        Box::pin(async move {
            if gone.is_empty() {
                return Ok(());
            }
            self.db
                .call(move |connection| {
                    let transaction = journal::whole(connection)?;
                    for one in gone {
                        match one {
                            Gone::One(reference) => {
                                transaction.execute("DELETE FROM entries WHERE ref = ?1", [reference])?
                            }
                            Gone::Under(prefix) => transaction.execute(
                                "DELETE FROM entries WHERE ref >= ?1 AND ref < ?1 || char(1114111)",
                                [prefix],
                            )?,
                        };
                    }
                    transaction.commit()
                })
                .await
        })
    }

    fn find(&self, asking: Asking) -> Asked<'_, Vec<Found>> {
        Box::pin(self.db.call(move |connection| find(connection, &asking)))
    }

    fn stamps(&self) -> Asked<'_, HashMap<String, String>> {
        Box::pin(self.db.call(|connection| {
            let mut statement = connection.prepare("SELECT ref, stamp FROM entries")?;
            let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
            rows.collect()
        }))
    }

    fn count(&self) -> Asked<'_, usize> {
        Box::pin(self.db.call(|connection| {
            connection
                .query_row("SELECT count(*) FROM entries", [], |row| row.get::<_, i64>(0))
                .map(|n| n as usize)
        }))
    }

    fn words_from(&self, first: char, most: usize) -> Asked<'_, Vec<(String, u64)>> {
        let from: String = first.to_lowercase().collect();
        let to =
            from.chars().next().and_then(|c| char::from_u32(c as u32 + 1)).unwrap_or(char::MAX).to_string();
        Box::pin(self.db.call(move |connection| {
            let mut statement =
                connection.prepare("SELECT term, doc FROM vocab WHERE term >= ?1 AND term < ?2 LIMIT ?3")?;
            let rows = statement.query_map(params![from, to, most as i64], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)? as u64))
            })?;
            rows.collect()
        }))
    }

    fn analyse(&self, analysis: Vec<String>) -> Asked<'_, ()> {
        Box::pin(self.db.call(move |connection| analyse(connection, &analysis)))
    }

    fn clear(&self) -> Asked<'_, ()> {
        Box::pin(self.db.call(|connection| connection.execute("DELETE FROM entries", []).map(|_| ())))
    }
}

/// An entry's fields as the index keeps them: values, and lists of them.
pub fn fields(pairs: impl IntoIterator<Item = (String, Value)>) -> Map<String, Value> {
    pairs.into_iter().filter(|(_, value)| !value.is_null()).collect()
}
