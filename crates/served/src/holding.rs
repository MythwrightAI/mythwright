//! Which runs kept the words of a comment removed (`removed`), and which
//! of their words: found by SQL on each journal's thread, a piece of its
//! runs at a time, and read in each run's own copies of what it heard.
//!
//! What a removal carries (`topics::comments::Erase`) says which words,
//! and in which fields of each number's copies more of them are; never the
//! events, which housekeeping may have taken. A run is found by the number
//! of what it kept (`"seq":N,`) or by a run found before that said it
//! (`"run":"R"`), and counts only where its copy of that holds the words.
//!
//! A packed run keeps its steps in its project's archive (`runs::archive`)
//! and the numbers they named in `run_named`, with who said each: in each
//! journal it is asked of that, by SQL, after the whole walk of the runs
//! not packed, so that a run packed while the walk was under way is found
//! by the one if not by the other (a run is packed and never unpacked).
//! Its member is read once, off the journal's thread, for the words.

use std::collections::{BTreeMap, BTreeSet};

use journal::{Journal, optional};
use kernel::{Error, Result};
use runs::archive::{Archive, Place, project_of_run, read_member};
use rusqlite::{Connection, params};
use serde_json::{Map, Value, json};
use topics::comments::Erase;

/// How many runs are looked at in one piece of work.
const AT_A_TIME: i64 = 500;

/// Every run, in every journal, that kept something said at one of
/// `seqs`, or something a run in `erase.from` said, holding words `erase`
/// takes away: each with them, and whether it had ended as it was read.
pub(crate) async fn holding(
    journal: &Journal,
    seqs: &BTreeSet<u64>,
    erase: &Erase,
    since: i64,
) -> Result<Vec<Holding>> {
    // A removal from before learns the words, as it did, from what each event says now too.
    let mut now: BTreeMap<u64, Value> = BTreeMap::new();
    if erase.before {
        for journal in journal.every() {
            let asked: Vec<u64> = seqs.iter().copied().filter(|seq| !now.contains_key(seq)).collect();
            let kept = journal.db().call(move |connection| said_now(connection, &asked)).await?;
            now.extend(kept);
        }
    }
    let mut found = Vec::new();
    for journal in journal.every() {
        let archive = Archive::of(&journal);
        let mut after = 0i64;
        loop {
            archive.held_at("holding.piece").await;
            let (seqs, erase, now) = (seqs.clone(), erase.clone(), now.clone());
            let piece =
                journal.db().call(move |connection| piece(connection, (&seqs, &erase, &now), since, after));
            let (rows, last) = piece.await?;
            found.extend(rows.into_iter().map(|(run, words, ended, project)| Holding {
                journal: journal.clone(),
                run,
                words,
                ended,
                project,
            }));
            match last {
                Some(last) => after = last,
                None => break,
            }
        }
        // After the whole walk: a run packed during it is found here.
        let (asked, erase_now) = (seqs.clone(), erase.clone());
        let packed =
            journal.db().call(move |connection| packed(connection, &asked, &erase_now, since)).await?;
        for (run, words, project) in read_packed(&archive, packed, seqs, erase, &now).await? {
            found.push(Holding { journal: journal.clone(), run, words, ended: true, project });
        }
        // And the runs deleted, kept whole in deletions files, by the same rows (`runs_gone`).
        let (asked, erase_now) = (seqs.clone(), erase.clone());
        let gone = journal.db().call(move |connection| gone(connection, &asked, &erase_now, since)).await?;
        for (run, words, project) in read_packed(&archive, gone, seqs, erase, &now).await? {
            found.push(Holding { journal: journal.clone(), run, words, ended: true, project });
        }
    }
    Ok(found)
}

/// A run that kept removed words, as it was found, with the project whose
/// archive lock its clearing holds.
pub(crate) struct Holding {
    pub(crate) journal: Journal,
    pub(crate) run: String,
    pub(crate) words: Vec<String>,
    pub(crate) ended: bool,
    pub(crate) project: String,
}

/// A packed run found by what it named: its id, where its member is, its
/// event without its data, and its project.
type Packed = (String, String, String, String);

/// The packed runs that named one of `seqs`, or something a run in
/// `erase.from` said, and ended since `since`: by `run_named`'s key and its
/// index of who said each, never a member.
fn packed(
    connection: &mut Connection,
    seqs: &BTreeSet<u64>,
    erase: &Erase,
    since: i64,
) -> rusqlite::Result<Vec<Packed>> {
    if !connection.table_exists(None, "run_named")? {
        return Ok(Vec::new());
    }
    let (numbers, from) = (json!(seqs).to_string(), json!(erase.from).to_string());
    connection
        .prepare(&format!(
            "SELECT DISTINCT kept.id, kept.archived, kept.event, {} FROM run_named named JOIN runs kept ON kept.id = named.run
             WHERE (named.seq IN (SELECT value FROM json_each(?1)) OR named.said_by IN (SELECT value FROM json_each(?2)))
               AND kept.archived IS NOT NULL AND kept.finished >= ?3",
            project_of_run()
        ))?
        .query_map(params![numbers, from, since], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)))?
        .collect()
}

/// The runs deleted that named one of `seqs`, or something a run in
/// `erase.from` said, and ended since `since`, each with where its line is
/// in its deletions file and no event, which its line keeps with its row.
fn gone(
    connection: &mut Connection,
    seqs: &BTreeSet<u64>,
    erase: &Erase,
    since: i64,
) -> rusqlite::Result<Vec<Packed>> {
    if !connection.table_exists(None, "runs_gone")? {
        return Ok(Vec::new());
    }
    let (numbers, from) = (json!(seqs).to_string(), json!(erase.from).to_string());
    connection
        .prepare(
            "SELECT DISTINCT gone.run, gone.place, '', gone.project FROM run_named named
             JOIN runs_gone gone ON gone.run = named.run
             WHERE (named.seq IN (SELECT value FROM json_each(?1)) OR named.said_by IN (SELECT value FROM json_each(?2)))
               AND gone.finished >= ?3",
        )?
        .query_map(params![numbers, from, since], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)))?
        .collect()
}

/// The words each packed run holds, of those found: each member read once,
/// off the journal's thread, and only the members of the runs found.
async fn read_packed(
    archive: &Archive,
    found: Vec<Packed>,
    seqs: &BTreeSet<u64>,
    erase: &Erase,
    now: &BTreeMap<u64, Value>,
) -> Result<Vec<(String, Vec<String>, String)>> {
    let mut members: BTreeMap<(String, String), Vec<(String, String)>> = BTreeMap::new();
    for (run, archived, event, project) in found {
        members.entry((project, archived)).or_default().push((run, event));
    }
    let mut holding = Vec::new();
    for ((project, member), runs) in members {
        // A run deleted has no event in a row of its own: its line keeps its row, in its deletions file.
        let deleted = runs.iter().any(|(_, event)| event.is_empty());
        let folder = if deleted { archive.deletions(&project) } else { archive.folder(&project) };
        let (Some(place), Some(folder)) = (Place::read(&member), folder) else { continue };
        let ids: Vec<String> = runs.iter().map(|(run, _)| run.clone()).collect();
        let read = tokio::task::spawn_blocking(move || {
            ids.iter().map(|run| read_member(&folder, &place, run)).collect::<std::io::Result<Vec<_>>>()
        });
        let lines =
            read.await.map_err(|err| Error::internal(format!("reading a packed run crashed: {err}")))?;
        // A member that cannot be read holds nothing that can be cleared now; a reader says so of it.
        let Ok(lines) = lines else { continue };
        for ((run, event), line) in runs.into_iter().zip(lines) {
            let Some(line) = line else { continue };
            let event =
                if event.is_empty() { line["row"]["event"].as_str().unwrap_or_default() } else { &event };
            let mut event: Value = serde_json::from_str(event).unwrap_or_default();
            if let Value::Object(event) = &mut event {
                event.insert("data".into(), line["data"].clone());
            }
            let mut kept = vec![event];
            for step in line["steps"].as_array().into_iter().flatten() {
                kept.push(
                    serde_json::from_str(step["output"].as_str().unwrap_or("null")).unwrap_or_default(),
                );
            }
            let words = held(&kept, seqs, erase, now);
            if !words.is_empty() {
                holding.push((run, words, project.clone()));
            }
        }
    }
    Ok(holding)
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
/// of `seqs` or by a run in `erase.from`, as their event or what a `wait`
/// gave them, holding words to take away, with them, and whether each had
/// ended; and where the next piece begins: nothing after the last.
type Piece = (Vec<(String, Vec<String>, bool, String)>, Option<i64>);

fn piece(
    connection: &mut Connection,
    (seqs, erase, now): (&BTreeSet<u64>, &Erase, &BTreeMap<u64, Value>),
    since: i64,
    after: i64,
) -> rusqlite::Result<Piece> {
    if !connection.table_exists(None, "runs")? {
        return Ok((Vec::new(), None));
    }
    // Written as an event is: its number, and its time after it; and who said it, where a run did.
    let mut named: Vec<String> = seqs.iter().map(|seq| format!("\"seq\":{seq},")).collect();
    named.extend(erase.from.iter().map(|run| format!("\"run\":{}", json!(run))));
    let named = json!(named).to_string();
    let last: Option<i64> = connection.query_row(
        "SELECT max(rowid) FROM (SELECT rowid FROM runs WHERE rowid > ?1 ORDER BY rowid LIMIT ?2)",
        [after, AT_A_TIME],
        |row| row.get(0),
    )?;
    let Some(last) = last else { return Ok((Vec::new(), None)) };
    // Not a packed run, whose event still says its own number: that is found by what it named (`packed`).
    let rows: Vec<(String, String, Option<i64>, String)> = connection
        .prepare(&format!(
            "SELECT id, event, finished, {} FROM runs kept WHERE rowid > ?1 AND rowid <= ?2
             AND (finished IS NULL OR finished >= ?3) AND archived IS NULL
             AND EXISTS (SELECT 1 FROM json_each(?4) seq WHERE instr(kept.event, seq.value) > 0
                 OR EXISTS (SELECT 1 FROM steps WHERE steps.run = kept.id AND instr(steps.output, seq.value) > 0))",
            project_of_run()
        ))?
        .query_map(params![after, last, since, named], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
        })?
        .collect::<rusqlite::Result<_>>()?;
    let mut outputs = connection.prepare("SELECT output FROM steps WHERE run = ?1")?;
    let mut found = Vec::new();
    for (id, event, finished, project) in rows {
        let mut kept: Vec<Value> = vec![serde_json::from_str(&event).unwrap_or_default()];
        for output in outputs.query_map([&id], |row| row.get::<_, String>(0))? {
            kept.push(serde_json::from_str(&output?).unwrap_or_default());
        }
        let words = held(&kept, seqs, erase, now);
        if !words.is_empty() {
            found.push((id, words, finished.is_some(), project));
        }
    }
    Ok((found, Some(last)))
}

/// The words a run is to be cleared of, of what it `kept`: those `erase`
/// carries, with what its own copies hold in the fields `erase` names for
/// each number; none where no copy of something said at one of `seqs`, or
/// by a run in `erase.from`, holds any of them.
fn held(kept: &[Value], seqs: &BTreeSet<u64>, erase: &Erase, now: &BTreeMap<u64, Value>) -> Vec<String> {
    let mut words = erase.words.clone();
    let mut add = |text: &str| {
        if !text.trim().is_empty() && !words.iter().any(|one| one == text) {
            words.push(text.to_string());
        }
    };
    let mut copies: Vec<&Map<String, Value>> = Vec::new();
    for seq in seqs {
        for copy in kept.iter().filter_map(|kept| copy_of(kept, *seq)) {
            copies.push(copy);
            for name in erase.fields.get(seq).into_iter().flatten() {
                add(copy.get(name).and_then(Value::as_str).unwrap_or_default());
            }
            if erase.before {
                gone_from(copy, now.get(seq)).iter().for_each(|said| add(said));
            }
        }
    }
    for one in kept {
        said_by(one, &erase.from, &mut copies);
    }
    let holding = copies
        .iter()
        .any(|copy| copy.values().any(|value| value.as_str().is_some_and(|text| holds(text, &words))));
    match holding {
        true => words,
        false => Vec::new(),
    }
}

/// Every copy `value` holds of something a run in `from` said: its data.
fn said_by<'a>(value: &'a Value, from: &[String], copies: &mut Vec<&'a Map<String, Value>>) {
    match value {
        Value::Object(map) => {
            let run = map.get("source").and_then(|source| source.get("run")).and_then(Value::as_str);
            match (map.get("topic"), run, map.get("data")) {
                (Some(_), Some(run), Some(Value::Object(data))) if from.iter().any(|one| one == run) => {
                    copies.push(data)
                }
                _ => map.values().for_each(|one| said_by(one, from, copies)),
            }
        }
        Value::Array(all) => all.iter().for_each(|one| said_by(one, from, copies)),
        _ => {}
    }
}

/// What a run kept of the event said at `seq`, where `value` holds it: its data.
fn copy_of(value: &Value, seq: u64) -> Option<&Map<String, Value>> {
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
fn gone_from(copy: &Map<String, Value>, now: Option<&Value>) -> Vec<String> {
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
