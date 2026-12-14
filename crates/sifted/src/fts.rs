//! The index that ships: SQLite's FTS5, in the search's own database.
//!
//! What it holds is a table of entries (`entries`), and two indexes of
//! their words kept from it by triggers: one of words (`words`, split as
//! Unicode says, or brought to their stems, each with its first letters
//! kept beside it, [`PREFIXES`]) and one of every run of three
//! letters (`parts`, FTS5's `trigram`), kept only while the setting
//! `analysis` asks for it, and asked only where the words find fewer than
//! are wanted or what is asked is written with no spaces (card 1302). What
//! it knows of its words is read through `fts5vocab` (`vocab`), for a word
//! typed wrong.
//!
//! Each thing asked of it is a function of a connection to a database
//! made with [`SCHEMA`]: the factory runs each on its search database's
//! own thread (`search::fts::Fts`), and [`crate::held::Held`] on a
//! connection of its own. Each that writes is to be one whole, which the
//! one who asks begins around it: the factory a part of the transaction
//! its thread holds open (`journal::whole`), [`crate::held::Held`] a
//! transaction of its own. None begins or ends one here.

use std::collections::{HashMap, HashSet};

use rusqlite::types::Value as Sql;
use rusqlite::{Connection, OptionalExtension, params, params_from_iter};
use serde_json::{Map, Value, json};

use crate::index::{Asking, Entry, Filters, Found, Gone, PARTS, STEMS, Unread, WORDS};
use crate::{Hit, MARK_END, MARK_START};

/// What the setting `index` calls it.
pub const NAME: &str = "fts5";

/// The search's tables, migrated under the name they always had
/// (`search`): the first is what a program from before kept, which the
/// second takes away (a factory from before reads everything into it
/// again as it starts). Steps only grow at the end.
pub const SCHEMA: &[&str] = &[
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
    "
    -- The words index keeps each word's first one, two and three letters
    -- (card 1303), so that a word's beginning, which every keystroke asks,
    -- is read as one word of it rather than by merging every word it
    -- begins. Made again with the words split as Unicode says, and read
    -- again from the entries it is kept from: a factory that splits them
    -- to their stems has them split so again as it starts (`analyse`).
    DROP TABLE vocab;
    DROP TABLE words;
    CREATE VIRTUAL TABLE words USING fts5(
        title, body, content = 'entries', content_rowid = 'rowid',
        tokenize = 'unicode61 remove_diacritics 2', prefix = '1 2 3'
    );
    CREATE VIRTUAL TABLE vocab USING fts5vocab(words, row);
    INSERT INTO words (words, rank) VALUES ('secure-delete', 1);
    INSERT INTO words (words) VALUES ('rebuild');
    DELETE FROM analysis WHERE name IN ('words', 'stems');
    INSERT INTO analysis (name) VALUES ('words');
",
];

/// The beginnings of each word the words index keeps beside it, in
/// letters, as the last step of [`SCHEMA`] made it, and as it is made again
/// where the way of splitting changes. On the measuring set (card 1303) a
/// letter's beginning was ranked in 3 ms rather than 16 and two letters in
/// 2 rather than 7, for a file a fifth larger; `2 3` left a letter at 11 ms,
/// and a fourth letter is not asked slowly without one.
pub const PREFIXES: &str = "1 2 3";

/// How long a passage is, in words, where it is made here.
const PASSAGE: usize = 14;

/// How words are split as each is kept: as Unicode says, and with
/// English stems where asked.
fn splitter(stems: bool) -> &'static str {
    if stems { "porter unicode61 remove_diacritics 2" } else { "unicode61 remove_diacritics 2" }
}

/// A phrase of FTS5's, which says what is in it as words and nothing else.
fn quoted(text: &str) -> String {
    format!("\"{}\"", text.replace('"', "\"\""))
}

/// Whether a word is written in letters that are not set apart by spaces.
pub fn unspaced(text: &str) -> bool {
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

/// How what was ranked is read ([`Unread::from`]): by the passage of the
/// index that matched it (`words`, `parts`), or from what it says, around
/// the words too short for `parts` (`said`) or from its beginning where no
/// word was asked (`latest`).
const SAID: &str = "said";
const LATEST: &str = "latest";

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

/// What matches in one of the two indexes, best first, as row and score: `table` is
/// `words` or `parts`. Nothing of what an entry says is read, and no passage
/// made: those are read of the few kept ([`read`]), where making one for
/// every match before the best were cut was most of what a search took
/// (card 1300).
fn matching(
    connection: &Connection,
    table: &str,
    expression: &str,
    also: &[String],
    asking: &Asking,
    most: usize,
) -> rusqlite::Result<Vec<(i64, f64)>> {
    let mut clauses = vec![format!("{table} MATCH ?")];
    let mut values = vec![Sql::Text(expression.to_string())];
    for short in also {
        clauses.push("(e.title LIKE ? ESCAPE '\\' OR e.body LIKE ? ESCAPE '\\')".into());
        values.extend([Sql::Text(anywhere(short)), Sql::Text(anywhere(short))]);
    }
    filtered(&asking.filters, &mut clauses, &mut values);
    // The entries are joined only where something of them is asked.
    let joined =
        if clauses.len() > 1 { format!("JOIN entries e ON e.rowid = {table}.rowid") } else { String::new() };
    let rank = format!("bm25({table}, {:?}, {:?})", asking.title.max(0.0), asking.body.max(0.0));
    let sql = format!(
        "SELECT {table}.rowid, {rank} FROM {table} {joined} WHERE {} ORDER BY {rank} LIMIT {most}",
        clauses.join(" AND ")
    );
    let mut statement = connection.prepare(&sql)?;
    let rows =
        statement.query_map(params_from_iter(values), |row| Ok((row.get(0)?, -row.get::<_, f64>(1)?)))?;
    rows.collect()
}

/// What `filters` hold with no word asked for (and none of what is left
/// out), the latest first; or what the words too short for `parts` say,
/// written as they are: as rows, each counting one.
fn listing(
    connection: &Connection,
    asking: &Asking,
    says: &[String],
    most: usize,
) -> rusqlite::Result<Vec<(i64, f64)>> {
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
        "SELECT e.rowid FROM entries e WHERE {} ORDER BY e.updated DESC, e.ref LIMIT {most}",
        clauses.join(" AND ")
    );
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params_from_iter(values), |row| Ok((row.get(0)?, 1.0)))?;
    rows.collect()
}

/// Of `rows`, in their order, what ranking and a reader are asked of each:
/// none of what it says.
fn unread(
    connection: &Connection,
    rows: Vec<(i64, f64)>,
    from: &'static str,
) -> rusqlite::Result<Vec<Unread>> {
    let mut statement = connection
        .prepare_cached("SELECT ref, kind, project, title, link, updated FROM entries WHERE rowid = ?1")?;
    let mut all = Vec::with_capacity(rows.len());
    for (rowid, score) in rows {
        let one = statement
            .query_row([rowid], |row| {
                let link: Value = serde_json::from_str(&row.get::<_, String>(4)?).unwrap_or(Value::Null);
                Ok(Found {
                    hit: Hit {
                        reference: row.get(0)?,
                        kind: row.get(1)?,
                        project: row.get(2)?,
                        title: row.get(3)?,
                        snippet: String::new(),
                        place: None,
                        link,
                    },
                    updated: row.get(5)?,
                    text: None,
                    score,
                })
            })
            .optional()?;
        all.extend(one.map(|found| Unread { found, from }));
    }
    Ok(all)
}

/// What answers `asking`, the best first, with no passage or text read.
pub fn rank(connection: &Connection, asking: &Asking) -> rusqlite::Result<Vec<Unread>> {
    let most = asking.offset + asking.limit;
    let mut found: Vec<Unread> = match among_words(asking) {
        Some(expression) => {
            let rows = matching(connection, WORDS, &expression, &[], asking, most)?;
            unread(connection, rows, WORDS)?
        }
        None if asking.has_words() => Vec::new(),
        None => unread(connection, listing(connection, asking, &[], most)?, LATEST)?,
    };
    // Parts of words are a fallback (card 1302): looked in where the words
    // found fewer than are wanted, or where what was typed is written with
    // no spaces, which the words index does not split. Where the words fill
    // what is wanted, a match found only among parts, weighed at half, did
    // not reach the page of any query of the measuring set, and asking for
    // it was most of what a word of three letters or more took.
    let wanted = found.len() < most
        || asking.words.iter().map(|word| &word.text).chain(&asking.phrases).any(|text| unspaced(text));
    let parts = wanted && asking.parts && kept(connection, PARTS)?;
    if parts && let Some((expression, short)) = among_parts(asking) {
        let more = match expression {
            Some(expression) => {
                unread(connection, matching(connection, PARTS, &expression, &short, asking, most)?, PARTS)?
            }
            None => unread(connection, listing(connection, asking, &short, most)?, SAID)?,
        };
        let known: HashSet<String> = found.iter().map(|one| one.found.hit.reference.clone()).collect();
        found.extend(more.into_iter().filter(|one| !known.contains(&one.found.hit.reference)).map(
            |mut one| {
                one.found.score *= asking.parts_weight;
                one
            },
        ));
        found.sort_by(|one, other| other.found.score.total_cmp(&one.found.score));
    }
    Ok(found.into_iter().skip(asking.offset).take(asking.limit).collect())
}

/// The passages `table` makes of `rows` for `expression`, by row. The index
/// is asked once, between the first and last of them, and a passage made
/// only of those asked (`+` keeps their list from being asked of FTS5 one
/// row at a time, which for a word's beginning merges all its words again
/// for each).
fn passages(
    connection: &Connection,
    table: &str,
    expression: &str,
    rows: &[i64],
) -> rusqlite::Result<HashMap<i64, String>> {
    let (Some(first), Some(last)) = (rows.iter().min(), rows.iter().max()) else { return Ok(HashMap::new()) };
    let listed = vec!["?"; rows.len()].join(", ");
    let sql = format!(
        "SELECT rowid, snippet({table}, 1, '{MARK_START}', '{MARK_END}', ' … ', {PASSAGE}) FROM {table}
         WHERE {table} MATCH ? AND rowid >= ? AND rowid <= ? AND +rowid IN ({listed})"
    );
    let mut values = vec![Sql::Text(expression.to_string()), Sql::Integer(*first), Sql::Integer(*last)];
    values.extend(rows.iter().map(|row| Sql::Integer(*row)));
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params_from_iter(values), |row| Ok((row.get(0)?, row.get(1)?)))?;
    rows.collect()
}

/// Of `unread`, what [`rank`] gave for `asking`, each with its passage, and
/// of a document and a page of a wiki all it says (to say which heading
/// what matched is under, card 735), in their order. One taken out since is
/// left out; one whose words changed since so that its index no longer
/// matches it has a passage made of what it says.
pub fn read(connection: &Connection, asking: &Asking, unread: Vec<Unread>) -> rusqlite::Result<Vec<Found>> {
    let mut rowid = connection.prepare_cached("SELECT rowid FROM entries WHERE ref = ?1")?;
    let mut rows = Vec::with_capacity(unread.len());
    for one in unread {
        if let Some(at) =
            rowid.query_row([&one.found.hit.reference], |row| row.get::<_, i64>(0)).optional()?
        {
            rows.push((at, one));
        }
    }
    let mut made: HashMap<(&str, i64), String> = HashMap::new();
    let matched =
        [(WORDS, among_words(asking)), (PARTS, among_parts(asking).and_then(|(expression, _)| expression))];
    for (table, expression) in matched {
        let of: Vec<i64> = rows.iter().filter(|(_, one)| one.from == table).map(|(at, _)| *at).collect();
        if let Some(expression) = expression.filter(|_| !of.is_empty()) {
            made.extend(
                passages(connection, table, &expression, &of)?
                    .into_iter()
                    .map(|(at, made)| ((table, at), made)),
            );
        }
    }
    let short = among_parts(asking).map(|(_, short)| short).unwrap_or_default();
    let mut asked: Vec<String> = asking.words.iter().map(|word| word.text.clone()).collect();
    asked.extend(asking.phrases.iter().cloned());
    let mut body = connection.prepare_cached("SELECT body FROM entries WHERE rowid = ?1")?;
    let mut all = Vec::with_capacity(rows.len());
    for (at, Unread { mut found, from }) in rows {
        let passage_made = made.remove(&(from, at));
        let whole = matches!(found.hit.kind.as_str(), "document" | "topic");
        let said: Option<String> = if whole || passage_made.is_none() {
            body.query_row([at], |row| row.get(0)).optional()?
        } else {
            None
        };
        found.hit.snippet = match passage_made {
            Some(made) => made,
            None => {
                let words = match from {
                    SAID => &short[..],
                    LATEST => &[],
                    _ => &asked[..],
                };
                passage(said.as_deref().unwrap_or_default(), words)
            }
        };
        found.text = if whole { said } else { None };
        all.push(found);
    }
    Ok(all)
}

/// What answers `asking`, the best first, each read whole.
pub fn find(connection: &Connection, asking: &Asking) -> rusqlite::Result<Vec<Found>> {
    let ranked = rank(connection, asking)?;
    read(connection, asking, ranked)
}

fn kept(connection: &Connection, analysis: &str) -> rusqlite::Result<bool> {
    connection
        .query_row("SELECT EXISTS (SELECT 1 FROM analysis WHERE name = ?1)", [analysis], |row| row.get(0))
}

fn listed(values: &[String]) -> String {
    json!(values).to_string()
}

/// Puts entries in, each in place of what had its reference: one whole.
pub fn put(transaction: &Connection, entries: &[Entry]) -> rusqlite::Result<()> {
    for entry in entries {
        let (link, by, labels) = (entry.link.to_string(), listed(&entry.by), listed(&entry.labels));
        let fields = Value::Object(entry.fields.clone()).to_string();
        // A card is said to have changed for much that is not in what is
        // found of it (who has it, what it cost): its words are written
        // again only where what it says changed.
        let same: Option<bool> = transaction
            .prepare_cached("SELECT title IS ?2 AND body IS ?3 FROM entries WHERE ref = ?1")?
            .query_row(params![entry.reference, entry.title, entry.body], |row| row.get(0))
            .optional()?;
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
    Ok(())
}

/// Splits what is held in these ways from now on, reading it all again
/// where that changes: one whole.
pub fn analyse(transaction: &Connection, analysis: &[String]) -> rusqlite::Result<()> {
    let wants = |one: &str| analysis.iter().any(|said| said == one);
    let stems = kept(transaction, STEMS)?;
    if stems != wants(STEMS) {
        let splits = splitter(wants(STEMS));
        transaction.execute_batch(&format!(
            "DROP TABLE vocab;
             DROP TABLE words;
             CREATE VIRTUAL TABLE words USING fts5(
                 title, body, content = 'entries', content_rowid = 'rowid', tokenize = '{splits}',
                 prefix = '{PREFIXES}'
             );
             CREATE VIRTUAL TABLE vocab USING fts5vocab(words, row);
             INSERT INTO words (words, rank) VALUES ('secure-delete', 1);
             INSERT INTO words (words) VALUES ('rebuild');
             DELETE FROM analysis WHERE name IN ('{WORDS}', '{STEMS}');"
        ))?;
        let splitting = if wants(STEMS) { STEMS } else { WORDS };
        transaction.execute("INSERT INTO analysis (name) VALUES (?1)", [splitting])?;
    }
    match (kept(transaction, PARTS)?, wants(PARTS)) {
        (false, true) => transaction.execute_batch(&format!(
            "INSERT INTO analysis (name) VALUES ('{PARTS}'); INSERT INTO parts (parts) VALUES ('rebuild');"
        ))?,
        (true, false) => transaction.execute_batch(&format!(
            "DELETE FROM analysis WHERE name = '{PARTS}'; INSERT INTO parts (parts) VALUES ('delete-all');"
        ))?,
        _ => {}
    }
    Ok(())
}

/// Takes entries out: one whole.
pub fn take_out(transaction: &Connection, gone: Vec<Gone>) -> rusqlite::Result<()> {
    for one in gone {
        match one {
            Gone::One(reference) => transaction.execute("DELETE FROM entries WHERE ref = ?1", [reference])?,
            Gone::Under(prefix) => transaction
                .execute("DELETE FROM entries WHERE ref >= ?1 AND ref < ?1 || char(1114111)", [prefix])?,
        };
    }
    Ok(())
}

/// Every reference held, with its stamp.
pub fn stamps(connection: &Connection) -> rusqlite::Result<HashMap<String, String>> {
    let mut statement = connection.prepare("SELECT ref, stamp FROM entries")?;
    let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
    rows.collect()
}

/// How many entries are held.
pub fn count(connection: &Connection) -> rusqlite::Result<usize> {
    connection.query_row("SELECT count(*) FROM entries", [], |row| row.get::<_, i64>(0)).map(|n| n as usize)
}

/// The words held that begin with `first`, each with how many entries say it; at most `most`.
pub fn words_from(connection: &Connection, first: char, most: usize) -> rusqlite::Result<Vec<(String, u64)>> {
    let from: String = first.to_lowercase().collect();
    let to = from.chars().next().and_then(|c| char::from_u32(c as u32 + 1)).unwrap_or(char::MAX).to_string();
    let mut statement =
        connection.prepare("SELECT term, doc FROM vocab WHERE term >= ?1 AND term < ?2 LIMIT ?3")?;
    let rows = statement.query_map(params![from, to, most as i64], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)? as u64))
    })?;
    rows.collect()
}

/// Forgets everything held.
pub fn clear(connection: &Connection) -> rusqlite::Result<()> {
    connection.execute("DELETE FROM entries", []).map(|_| ())
}

/// An entry's fields as the index keeps them: values, and lists of them.
pub fn fields(pairs: impl IntoIterator<Item = (String, Value)>) -> Map<String, Value> {
    pairs.into_iter().filter(|(_, value)| !value.is_null()).collect()
}
