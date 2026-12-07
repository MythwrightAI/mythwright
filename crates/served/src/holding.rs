//! Which runs kept the words of a comment removed (`removed`), and which
//! of their words: found by SQL on each journal's thread, a piece of its
//! runs at a time, and read in each run's own copies of what it heard.

use std::collections::{BTreeMap, BTreeSet};

use journal::{Journal, optional};
use kernel::Result;
use rusqlite::{Connection, params};
use serde_json::{Value, json};

/// How many runs are looked at in one piece of work.
const AT_A_TIME: i64 = 500;

/// Every run, in every journal, that kept something said at one of
/// `seqs` with words it no longer says: each with them, and whether it
/// had ended as it was read.
pub(crate) async fn holding(journal: &Journal, seqs: &BTreeSet<u64>, since: i64) -> Result<Vec<Holding>> {
    let mut now: BTreeMap<u64, Value> = BTreeMap::new();
    for journal in journal.every() {
        let asked: Vec<u64> = seqs.iter().copied().filter(|seq| !now.contains_key(seq)).collect();
        let kept = journal.db().call(move |connection| said_now(connection, &asked)).await?;
        now.extend(kept);
    }
    let mut found = Vec::new();
    for journal in journal.every() {
        let mut after = 0i64;
        loop {
            let (seqs, now) = (seqs.clone(), now.clone());
            let piece = journal.db().call(move |connection| piece(connection, &seqs, &now, since, after));
            let (rows, last) = piece.await?;
            found.extend(rows.into_iter().map(|(run, words, ended)| Holding {
                journal: journal.clone(),
                run,
                words,
                ended,
            }));
            match last {
                Some(last) => after = last,
                None => break,
            }
        }
    }
    Ok(found)
}

/// A run that kept removed words, as it was found.
pub(crate) struct Holding {
    pub(crate) journal: Journal,
    pub(crate) run: String,
    pub(crate) words: Vec<String>,
    pub(crate) ended: bool,
}

/// What each of `seqs` says now, of those this journal keeps.
fn said_now(connection: &mut Connection, seqs: &[u64]) -> rusqlite::Result<Vec<(u64, Value)>> {
    let mut asked = connection.prepare("SELECT data FROM events WHERE seq = ?1")?;
    let mut found = Vec::new();
    for seq in seqs {
        if let Some(data) = optional(asked.query_row([*seq as i64], |row| row.get::<_, String>(0)))? {
            found.push((*seq, serde_json::from_str(&data).unwrap_or_default()));
        }
    }
    Ok(found)
}

/// The runs of a piece of a journal's runs that kept something said at one
/// of `seqs`, as their event or what a `wait` gave them, with the words it
/// held that it does not hold now (`now`), and whether each had ended; and
/// where the next piece begins: nothing after the last.
type Piece = (Vec<(String, Vec<String>, bool)>, Option<i64>);

fn piece(
    connection: &mut Connection,
    seqs: &BTreeSet<u64>,
    now: &BTreeMap<u64, Value>,
    since: i64,
    after: i64,
) -> rusqlite::Result<Piece> {
    if !connection.table_exists(None, "runs")? {
        return Ok((Vec::new(), None));
    }
    // Written as an event is: its number, and its time after it.
    let named: Vec<String> = seqs.iter().map(|seq| format!("\"seq\":{seq},")).collect();
    let named = json!(named).to_string();
    let last: Option<i64> = connection.query_row(
        "SELECT max(rowid) FROM (SELECT rowid FROM runs WHERE rowid > ?1 ORDER BY rowid LIMIT ?2)",
        [after, AT_A_TIME],
        |row| row.get(0),
    )?;
    let Some(last) = last else { return Ok((Vec::new(), None)) };
    let rows: Vec<(String, String, Option<i64>)> = connection
        .prepare(
            "SELECT id, event, finished FROM runs WHERE rowid > ?1 AND rowid <= ?2 AND (finished IS NULL OR finished >= ?3)
             AND EXISTS (SELECT 1 FROM json_each(?4) seq WHERE instr(runs.event, seq.value) > 0
                 OR EXISTS (SELECT 1 FROM steps WHERE steps.run = runs.id AND instr(steps.output, seq.value) > 0))",
        )?
        .query_map(params![after, last, since, named], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
        .collect::<rusqlite::Result<_>>()?;
    let mut outputs = connection.prepare("SELECT output FROM steps WHERE run = ?1")?;
    let mut found = Vec::new();
    for (id, event, finished) in rows {
        let mut kept: Vec<Value> = vec![serde_json::from_str(&event).unwrap_or_default()];
        for output in outputs.query_map([&id], |row| row.get::<_, String>(0))? {
            kept.push(serde_json::from_str(&output?).unwrap_or_default());
        }
        let mut words: Vec<String> = Vec::new();
        for seq in seqs {
            for copy in kept.iter().filter_map(|kept| copy_of(kept, *seq)) {
                for said in gone_from(copy, now.get(seq)) {
                    if !words.contains(&said) {
                        words.push(said);
                    }
                }
            }
        }
        if !words.is_empty() {
            found.push((id, words, finished.is_some()));
        }
    }
    Ok((found, Some(last)))
}

/// What a run kept of the event said at `seq`, where `value` holds it: its data.
fn copy_of(value: &Value, seq: u64) -> Option<&serde_json::Map<String, Value>> {
    match value {
        Value::Object(map) => {
            let its = map.get("seq").and_then(Value::as_u64) == Some(seq) && map.get("topic").is_some();
            match (its, map.get("data")) {
                (true, Some(Value::Object(data))) => Some(data),
                _ => map.values().find_map(|one| copy_of(one, seq)),
            }
        }
        Value::Array(all) => all.iter().find_map(|one| copy_of(one, seq)),
        _ => None,
    }
}

/// The texts a copy of an event holds that the event, as it is now,
/// says nothing of: what was cleared from it.
fn gone_from(copy: &serde_json::Map<String, Value>, now: Option<&Value>) -> Vec<String> {
    let Some(now) = now else { return Vec::new() };
    let texts = copy.iter().filter_map(|(name, value)| Some((name, value.as_str()?)));
    texts
        .filter(|(name, text)| !text.trim().is_empty() && now.get(name.as_str()) == Some(&json!("")))
        .map(|(_, text)| text.to_string())
        .collect()
}

/// Whether `text` holds any of `words` whole.
pub(crate) fn holds(text: &str, words: &[String]) -> bool {
    words.iter().any(|one| holds_one(text, one))
}

/// Whether `text` holds `words` whole: not as part of a longer word.
fn holds_one(text: &str, words: &str) -> bool {
    let words = words.trim();
    if words.is_empty() {
        return false;
    }
    let bounded = |at: usize| {
        let before = text[..at].chars().next_back();
        let after = text[at + words.len()..].chars().next();
        let (first, last) = (words.chars().next(), words.chars().next_back());
        let joins = |one: Option<char>, other: Option<char>| {
            one.is_some_and(char::is_alphanumeric) && other.is_some_and(char::is_alphanumeric)
        };
        !joins(before, first) && !joins(last, after)
    };
    text.match_indices(words).any(|(at, _)| bounded(at))
}
