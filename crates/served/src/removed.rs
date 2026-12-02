//! What is owed of a comment changed (`topics::comments`), done wherever
//! its words are besides its line: whom an edit newly named is told, and
//! the words of one redacted or deleted are cleared from everything the
//! factory holds and can change.
//!
//! Several files cannot be one write, so each removal is owed from the
//! write that takes the words from their line until it is done, and what
//! is here is done again from its beginning by a daemon that finds it
//! owed: every part of it done twice is done once. What each clears:
//!
//! - the two events that carried the words, where the journal that keeps
//!   them is not the one that keeps the line;
//! - the inbox lines of a comment that is deleted;
//! - what a run the comment set off, or one that waited for it, kept of
//!   it, with what that run said and whatever that set off. A run under
//!   way is asked again by what it keeps, so it is left until it has
//!   ended, and a run is cleared after everything it led to: it is what
//!   the rest is found by;
//! - the prompts and logs of the later turns of its conversation, each
//!   whole, and what the turn that said it answered. One not over is left
//!   until it is.
//!
//! A run may still be begun by the comment while the daemon that heard it
//! is up (a handler that is behind holds what it heard), so what is owed
//! is settled by the next start's look, which finds nothing left, and
//! looked at again as each run and turn it waits for ends.
//!
//! The index of search is put right by the change being heard
//! (`search::rows`), and holds its own stamp of it for a start.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::sync::{Arc, Mutex};

use agents::Agents;
use journal::logs::RUNS;
use journal::{Journal, optional};
use kernel::Result;
use rusqlite::{Connection, params};
use serde_json::{Value, json};
use studio::Studio;
use studio::records::COMMENTED;
use topics::comments::{OWED, clear_events};

/// What a prompt, or an answer, that held removed words says instead.
pub const BLANK: &str = "(removed with a comment)";

/// How long after a removal a turn may still be queued with the words as
/// they were: what it is asked with was read a moment before.
const A_MOMENT_MS: i64 = 60_000;
/// How long after an agent's program answered what it answered is said.
const ANSWERED_MS: i64 = 10 * 60_000;
/// How many runs are looked at in one piece of work.
const AT_A_TIME: i64 = 500;

/// A removal, as it is owed.
#[derive(Clone)]
struct Removal {
    journal: Journal,
    key: String,
    record: String,
    project: String,
    collection: String,
    seq: u64,
    author: String,
    said_at: i64,
    at: i64,
    deleted: bool,
    /// The runs found to have been handed the words.
    led: Vec<String>,
    /// As it is kept.
    owed: Value,
}

/// What a look found.
#[derive(Clone, Debug, Default)]
pub struct Look {
    /// What is still owed, by its record and number.
    pub owed: Vec<(String, u64)>,
    /// Whether any of it waits for a run or a turn to end.
    pub waiting: bool,
    /// Whether it was stopped where a test had it stop.
    pub stopped: bool,
}

impl Look {
    /// One that could not be made: something may be owed, and the next run
    /// or turn that ends has it looked for again.
    fn again() -> Look {
        Look { owed: vec![(String::new(), 0)], waiting: true, stopped: false }
    }
}

/// Does what is owed of comments changed.
#[derive(Clone)]
pub struct Removed {
    journal: Journal,
    studio: Studio,
    agents: Agents,
    logs: journal::Logs,
    /// What this daemon found done, and need not look at again.
    settled: Arc<Mutex<HashSet<String>>>,
}

/// Where a test has it stop, as a daemon that went there would: before its
/// so many-th part.
#[derive(Default)]
pub struct Stop(Option<usize>);

impl Stop {
    pub fn before(part: usize) -> Stop {
        Stop(Some(part))
    }

    fn here(&mut self) -> bool {
        match &mut self.0 {
            Some(0) => true,
            Some(left) => {
                *left -= 1;
                false
            }
            None => false,
        }
    }
}

impl Removed {
    pub fn of(journal: &Journal, studio: &Studio, agents: &Agents, logs: &journal::Logs) -> Removed {
        Removed {
            journal: journal.clone(),
            studio: studio.clone(),
            agents: agents.clone(),
            logs: logs.clone(),
            settled: Arc::default(),
        }
    }

    /// Does what is owed, as the daemon starts and from then on as
    /// comments are changed and what was waited for ends.
    pub async fn keep(self) {
        let topics = "comment.*,run.finished,agent.turn.finished";
        let mut follow = self.journal.follow_every(self.journal.now(), topics);
        let mut last = self.look(true, &mut Stop::default()).await.unwrap_or_else(|_| Look::again());
        while let Ok(event) = follow.next().await {
            // Nothing is asked of a run or a turn that ends while nothing is owed.
            let again = match event.topic.as_str() {
                "run.finished" if !last.owed.is_empty() => {
                    last.waiting || self.heard_one(&event, &last).await
                }
                "run.finished" => false,
                "agent.turn.finished" => !last.owed.is_empty(),
                _ => true,
            };
            if again {
                last = self.look(false, &mut Stop::default()).await.unwrap_or_else(|_| Look::again());
            }
        }
    }

    /// Whether the run that ended was set off by a comment whose words are
    /// still owed: one begun since the last look, by a handler that was behind.
    async fn heard_one(&self, event: &kernel::Event, last: &Look) -> bool {
        let Some(run) = event.source.run.clone() else { return false };
        let named: Vec<String> = last.owed.iter().map(|(_, seq)| format!("\"seq\":{seq}")).collect();
        for journal in self.journal.every() {
            let run = run.clone();
            let kept =
                journal.db().call(move |connection| {
                    if !connection.table_exists(None, "runs")? {
                        return Ok(None);
                    }
                    optional(connection.query_row("SELECT event FROM runs WHERE id = ?1", [&run], |row| {
                        row.get::<_, String>(0)
                    }))
                });
            if let Ok(Some(kept)) = kept.await {
                let one = named.iter().any(|named| kept.contains(named.as_str()));
                if one {
                    self.settled.lock().expect("removed lock").clear();
                }
                return one;
            }
        }
        false
    }

    /// Looks at everything owed and does what can be done of it. `starting`
    /// is whether nothing can hold a comment it heard any more: what is
    /// then found done is owed no longer.
    pub async fn look(&self, starting: bool, stop: &mut Stop) -> Result<Look> {
        let mut look = Look::default();
        for journal in self.journal.every() {
            let kept = journal
                .db()
                .call(|connection| {
                    connection
                        .prepare("SELECT key, value FROM kv WHERE namespace = ?1 ORDER BY key")?
                        .query_map([OWED], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)))?
                        .collect::<rusqlite::Result<Vec<_>>>()
                })
                .await?;
            for (key, value) in kept {
                let value: Value = serde_json::from_str(&value).unwrap_or_default();
                if key.starts_with("named/") {
                    if stop.here() {
                        look.stopped = true;
                        return Ok(look);
                    }
                    self.tell(&journal, &key, &value).await?;
                    continue;
                }
                let Some(removal) = Removal::read(&journal, &key, value) else { continue };
                let which = format!("{key}@{}", removal.at);
                if !starting && self.settled.lock().expect("removed lock").contains(&which) {
                    look.owed.push((removal.record.clone(), removal.seq));
                    continue;
                }
                match self.remove(&removal, stop).await? {
                    None => {
                        look.stopped = true;
                        return Ok(look);
                    }
                    Some(true) if starting => self.forget(&removal.journal, &removal.key).await?,
                    Some(done) => {
                        look.waiting |= !done;
                        // Looked at again until nothing it was shown to a moment after can be queued any more.
                        if done && self.journal.now_ms() > removal.at + A_MOMENT_MS {
                            self.settled.lock().expect("removed lock").insert(which);
                        }
                        look.owed.push((removal.record.clone(), removal.seq));
                    }
                }
            }
        }
        Ok(look)
    }

    /// Clears what a removal can clear now: whether nothing is left, and
    /// nothing at all where it was stopped.
    async fn remove(&self, removal: &Removal, stop: &mut Stop) -> Result<Option<bool>> {
        if stop.here() {
            return Ok(None);
        }
        let seq = removal.seq;
        let events = self.journal.of(Some(&removal.project));
        events.write(move |writing| clear_events(writing, seq)).await?;
        if removal.deleted {
            if stop.here() {
                return Ok(None);
            }
            self.studio.channels.inbox.forget_comment(&removal.record, seq).await?;
        }
        if stop.here() {
            return Ok(None);
        }
        // Turns before runs: a run is what its words are known by.
        let turns = self.turns(removal).await?;
        if stop.here() {
            return Ok(None);
        }
        let Some(runs) = self.runs(removal, stop).await? else { return Ok(None) };
        Ok(Some(turns && runs))
    }

    async fn forget(&self, journal: &Journal, key: &str) -> Result<()> {
        let key = key.to_string();
        journal.write(move |writing| writing.forget(OWED, &key)).await?;
        Ok(())
    }

    /// Tells the people an edit newly named, once, and that it is told.
    async fn tell(&self, journal: &Journal, key: &str, owed: &Value) -> Result<()> {
        let text = |name: &str| owed[name].as_str().unwrap_or_default().to_string();
        let names: Vec<String> = owed["named"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(|name| format!("@{name}"))
            .collect();
        if let Ok((collection, record)) = self.studio.collections.record(&text("record")).await {
            let muted = match collection.model.as_deref() == Some(studio::models::CARD.name) {
                true => studio::named::notified(&record.data).1,
                false => Vec::new(),
            };
            let comment = talk::commented::Comment {
                record: record.id,
                seq: owed["seq"].as_u64().unwrap_or_default(),
                from: text("from"),
                by: text("by"),
                body: names.join(" "),
                takes: collection.reading(),
                at: owed["at"].as_i64().unwrap_or_default(),
                followers: Vec::new(),
                above: Vec::new(),
                every: Vec::new(),
                muted,
            };
            self.studio.channels.tell_commented(comment).await?;
        }
        self.forget(journal, key).await
    }

    /// Blanks the turns that were shown the words, and those that said
    /// them: whether each is over and blanked.
    async fn turns(&self, removal: &Removal) -> Result<bool> {
        let threads = self.threads(removal).await?;
        let mut done = true;
        for journal in self.agents.every_turns() {
            let (removal, threads) = (removal.clone(), threads.clone());
            let found = journal.db().call(move |connection| turns_of(connection, &removal, &threads)).await?;
            for Turn { id, over, prompt, reply } in found {
                if !over {
                    done = false;
                    continue;
                }
                let turn = id.clone();
                // Its log first: a turn blanked is not looked at again.
                self.logs.remove(RUNS, &agents::doing::log_of(&id));
                journal
                    .db()
                    .call(move |connection| {
                        connection.execute(
                            "UPDATE turns SET prompt = CASE WHEN ?3 THEN ?2 ELSE prompt END,
                                    reply = CASE WHEN ?4 THEN ?2 ELSE reply END, error = NULL
                             WHERE id = ?1",
                            params![turn, BLANK, prompt, reply],
                        )
                    })
                    .await?;
            }
        }
        Ok(done)
    }

    /// The conversations the words are part of, each a turn's own or that
    /// and a seat.
    async fn threads(&self, removal: &Removal) -> Result<Vec<String>> {
        let record = &removal.record;
        if removal.project == kernel::place::FACTORY && removal.collection == kernel::topics::TOPICS {
            let lines = self.studio.collections.history(record).await?;
            let tree: Vec<(u64, Option<u64>)> = lines
                .iter()
                .filter(|line| line.topic == COMMENTED)
                .map(|line| (line.seq, line.data.get(studio::PARENT).and_then(Value::as_u64)))
                .collect();
            let top = kernel::topics::chain(&tree, removal.seq).first().copied().unwrap_or(removal.seq);
            return Ok(vec![format!("topic:{record}:{top}")]);
        }
        let mut threads = deciding::spent::conversations(record);
        threads.push(format!("{}{record}", agents::carded::THREAD));
        Ok(threads)
    }

    /// Clears what runs kept of the words, in every journal: whether each
    /// that holds any has ended and been cleared, and nothing at all where
    /// it was stopped.
    async fn runs(&self, removal: &Removal, stop: &mut Stop) -> Result<Option<bool>> {
        let Some((found, words)) = self.led_to(removal).await? else { return Ok(Some(true)) };
        // Which were handed the words is kept before what says so is cleared.
        if found.iter().any(|(_, run)| !removal.led.contains(run)) {
            let mut led: BTreeSet<String> = removal.led.iter().cloned().collect();
            led.extend(found.iter().map(|(_, run)| run.clone()));
            let (key, mut owed) = (removal.key.clone(), removal.owed.clone());
            owed["led"] = json!(led);
            removal.journal.write(move |writing| writing.keep(OWED, &key, &owed)).await?;
        }
        for (journal, run) in &found {
            if stop.here() {
                return Ok(None);
            }
            let (run, words) = (run.clone(), words.clone());
            journal.write(move |writing| clear_said(writing, &run, &words)).await?;
        }
        let mut left = false;
        // What was led to before what led to it, the run that heard the comment last.
        for (journal, run) in found.into_iter().rev() {
            if stop.here() {
                return Ok(None);
            }
            let id = run.clone();
            let ended = journal.db().call(move |connection| {
                let asked = "SELECT finished FROM runs WHERE id = ?1";
                optional(connection.query_row(asked, [&id], |row| row.get::<_, Option<i64>>(0)))
            });
            // One under way is left, and so is whatever led to it.
            if ended.await?.flatten().is_none() || left {
                left = true;
                continue;
            }
            self.logs_of(&run, &words);
            let words = words.clone();
            journal.write(move |writing| clear_run(writing.transaction(), &run, &words)).await?;
        }
        Ok(Some(!left))
    }

    /// The runs the words were handed to, those the comment set off first,
    /// each with the journal that keeps it, and the words: nothing where no
    /// run has them.
    async fn led_to(&self, removal: &Removal) -> Result<Option<(Vec<(Journal, String)>, String)>> {
        let (seq, since) = (removal.seq, removal.said_at);
        let mut runs: Vec<(Journal, String)> = Vec::new();
        let mut words = None;
        for journal in self.journal.every() {
            let mut after = 0i64;
            loop {
                let piece = journal.db().call(move |connection| {
                    if !connection.table_exists(None, "runs")? {
                        return Ok((Vec::new(), None));
                    }
                    roots(connection, seq, since, after)
                });
                let (rows, last) = piece.await?;
                for (run, said) in rows {
                    words = words.or(Some(said));
                    runs.push((journal.clone(), run));
                }
                match last {
                    Some(last) => after = last,
                    None => break,
                }
            }
        }
        let Some(words) = words else { return Ok(None) };
        let mut at = 0;
        // Those found before are among them, whether or not what led to them still says so.
        let mut led: Vec<String> = removal.led.clone();
        while at < runs.len() || !led.is_empty() {
            for run in std::mem::take(&mut led) {
                if runs.iter().any(|(_, known)| *known == run) {
                    continue;
                }
                for journal in self.journal.every() {
                    if is_in(&journal, &run).await? {
                        runs.push((journal, run.clone()));
                        break;
                    }
                }
            }
            let Some((journal, run)) = runs.get(at).cloned() else { break };
            at += 1;
            let words = words.clone();
            let said = journal.db().call(move |connection| carried(connection, &run, &words)).await?;
            for seq in said {
                for journal in self.journal.every() {
                    led.extend(
                        journal.db().call(move |connection| set_off_by(connection, seq, since)).await?,
                    );
                }
            }
        }
        Ok(Some((runs, words)))
    }

    /// Removes the logs of a run's steps that hold the words.
    fn logs_of(&self, run: &str, words: &str) {
        for folder in self.logs.folders(RUNS) {
            for entry in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
                let name = entry.file_name().to_string_lossy().into_owned();
                let of_run = name.strip_prefix(run).is_some_and(|rest| rest.starts_with('.'));
                let holds =
                    of_run && std::fs::read_to_string(entry.path()).is_ok_and(|text| holds(&text, words));
                if let Some(id) = name.split(".log").next().filter(|_| holds) {
                    self.logs.remove(RUNS, id);
                }
            }
        }
    }
}

impl Removal {
    fn read(journal: &Journal, key: &str, owed: Value) -> Option<Removal> {
        let text = |name: &str| owed[name].as_str().map(str::to_string);
        Some(Removal {
            journal: journal.clone(),
            key: key.to_string(),
            record: text("record")?,
            project: text("project")?,
            collection: text("collection")?,
            seq: owed["seq"].as_u64()?,
            author: text("author").unwrap_or_default(),
            said_at: owed["said_at"].as_i64()?,
            at: owed["at"].as_i64()?,
            deleted: owed["deleted"].as_bool().unwrap_or_default(),
            led: owed["led"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect(),
            owed,
        })
    }
}

/// A turn that was shown the words or said them.
struct Turn {
    id: String,
    over: bool,
    /// Whether it was asked with the words.
    prompt: bool,
    /// Whether it said them.
    reply: bool,
}

fn turns_of(
    connection: &mut Connection,
    removal: &Removal,
    threads: &[String],
) -> rusqlite::Result<Vec<Turn>> {
    let mut found: BTreeMap<String, Turn> = BTreeMap::new();
    let slot = removal.author.strip_prefix("agent:").unwrap_or_default();
    let read = |row: &rusqlite::Row<'_>| {
        let status: String = row.get(1)?;
        Ok((row.get::<_, String>(0)?, !["queued", "running", "answered"].contains(&status.as_str())))
    };
    for thread in threads {
        // Those it was shown to: the conversation's, from the comment to a moment after it was removed.
        let mut later = connection.prepare(
            "SELECT id, status FROM turns
             WHERE (thread = ?1 OR (thread > ?1 || ':' AND thread < ?1 || ';'))
               AND created >= ?2 AND created <= ?3 AND prompt <> ?4",
        )?;
        for turn in
            later.query_map(params![thread, removal.said_at, removal.at + A_MOMENT_MS, BLANK], read)?
        {
            let (id, over) = turn?;
            found.insert(id.clone(), Turn { id, over, prompt: true, reply: false });
        }
        // And the agent's own turn there that answered with it.
        let mut said = connection.prepare(
            "SELECT id, status FROM turns
             WHERE (thread = ?1 OR (thread > ?1 || ':' AND thread < ?1 || ';')) AND slot = ?2
               AND created <= ?3 AND (finished IS NULL OR finished >= ?3 - ?4) AND reply <> ?5",
        )?;
        let asked = params![thread, slot, removal.said_at, ANSWERED_MS, BLANK];
        for turn in said.query_map(asked, read)? {
            let (id, over) = turn?;
            found.entry(id.clone()).or_insert(Turn { id, over, prompt: false, reply: true }).reply = true;
        }
    }
    // And whatever else the agent was doing as it said it, whose log has it said.
    let mut doing = connection.prepare(
        "SELECT id, status FROM turns WHERE slot = ?1 AND started <= ?2
           AND (finished IS NULL OR finished >= ?2) AND reply <> ?3",
    )?;
    for turn in doing.query_map(params![slot, removal.said_at, BLANK], read)? {
        let (id, over) = turn?;
        found.entry(id.clone()).or_insert(Turn { id, over, prompt: false, reply: true }).reply = true;
    }
    Ok(found.into_values().collect())
}

/// A run that has the words, by its id, and the words as it has them.
type Root = (String, String);

/// The runs of a piece of the runs that the comment at `seq` set off, or
/// that waited for it, with its words as each has them, and where the next
/// piece begins: nothing after the last.
fn roots(
    connection: &mut Connection,
    seq: u64,
    since: i64,
    after: i64,
) -> rusqlite::Result<(Vec<Root>, Option<i64>)> {
    let named = format!("\"seq\":{seq}");
    let mut piece = connection.prepare(
        "SELECT max(rowid) FROM (SELECT rowid FROM runs WHERE rowid > ?1 ORDER BY rowid LIMIT ?2)",
    )?;
    let last: Option<i64> = piece.query_row([after, AT_A_TIME], |row| row.get(0))?;
    let Some(last) = last else { return Ok((Vec::new(), None)) };
    let mut holding = connection.prepare(
        "SELECT id, event FROM runs WHERE rowid > ?1 AND rowid <= ?2 AND (finished IS NULL OR finished >= ?3)
         AND (instr(event, ?4) > 0
              OR EXISTS (SELECT 1 FROM steps WHERE steps.run = runs.id AND instr(steps.output, ?4) > 0))",
    )?;
    let mut found = Vec::new();
    let rows = holding
        .query_map(params![after, last, since, named], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut outputs =
        connection.prepare("SELECT output FROM steps WHERE run = ?1 AND instr(output, ?2) > 0")?;
    for (id, event) in rows {
        let mut kept = vec![event];
        kept.extend(
            outputs
                .query_map([&id, &named], |row| row.get::<_, String>(0))?
                .collect::<rusqlite::Result<Vec<_>>>()?,
        );
        let words = kept.iter().find_map(|kept| said_in(&serde_json::from_str(kept).ok()?, seq));
        found.extend(words.map(|words| (id, words)));
    }
    Ok((found, Some(last)))
}

/// What the comment at `seq` said, where `value` holds its event.
fn said_in(value: &Value, seq: u64) -> Option<String> {
    match value {
        Value::Object(map) => {
            let its = map.get("seq").and_then(Value::as_u64) == Some(seq)
                && map.get("topic").and_then(Value::as_str) == Some(COMMENTED);
            let words =
                map.get("data").and_then(|data| data["body"].as_str()).filter(|body| its && !body.is_empty());
            words.map(str::to_string).or_else(|| map.values().find_map(|one| said_in(one, seq)))
        }
        Value::Array(all) => all.iter().find_map(|one| said_in(one, seq)),
        _ => None,
    }
}

/// Whether `journal` keeps the run `run`.
async fn is_in(journal: &Journal, run: &str) -> Result<bool> {
    let run = run.to_string();
    let asked = journal.db().call(move |connection| {
        if !connection.table_exists(None, "runs")? {
            return Ok(false);
        }
        connection.query_row("SELECT EXISTS (SELECT 1 FROM runs WHERE id = ?1)", [&run], |row| row.get(0))
    });
    asked.await
}

/// The numbers of what the run `run` said that carries the words.
fn carried(connection: &mut Connection, run: &str, words: &str) -> rusqlite::Result<Vec<u64>> {
    Ok(carrying(connection, run, words)?.into_iter().map(|(seq, _, _)| seq).collect())
}

/// The runs that what was said at `seq` set off.
fn set_off_by(connection: &mut Connection, seq: u64, since: i64) -> rusqlite::Result<Vec<String>> {
    if !connection.table_exists(None, "runs")? {
        return Ok(Vec::new());
    }
    let mut asked =
        connection.prepare("SELECT id, event FROM runs WHERE started >= ?1 AND instr(event, ?2) > 0")?;
    let rows = asked
        .query_map(params![since, format!("\"seq\":{seq}")], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let its = |event: &str| {
        serde_json::from_str::<Value>(event).is_ok_and(|event| event["seq"].as_u64() == Some(seq))
    };
    Ok(rows.into_iter().filter(|(_, event)| its(event)).map(|(id, _)| id).collect())
}

/// What the run `run` said that carries the words, each with its number
/// and topic: but a comment, which is removed by itself.
fn carrying(connection: &Connection, run: &str, words: &str) -> rusqlite::Result<Vec<(u64, String, Value)>> {
    let said: Vec<(u64, String, String)> = connection
        .prepare("SELECT seq, topic, data FROM events WHERE run = ?1 AND topic <> ?2")?
        .query_map([run, COMMENTED], |row| Ok((row.get::<_, i64>(0)? as u64, row.get(1)?, row.get(2)?)))?
        .collect::<rusqlite::Result<_>>()?;
    let read = said
        .into_iter()
        .map(|(seq, topic, data)| (seq, topic, serde_json::from_str(&data).unwrap_or_default()));
    Ok(read.filter(|(_, _, data): &(u64, String, Value)| !carried_in(data, words).is_empty()).collect())
}

/// The texts of an event's data that hold the words, by name.
fn carried_in(data: &Value, words: &str) -> Vec<String> {
    let texts = data.as_object().into_iter().flatten();
    texts
        .filter(|(_, value)| value.as_str().is_some_and(|text| holds(text, words)))
        .map(|(name, _)| name.clone())
        .collect()
}

/// Clears the words from what the run `run` said, and from the line a
/// table keeps of it (an answer on a card).
fn clear_said(writing: &mut journal::Writing<'_>, run: &str, words: &str) -> rusqlite::Result<()> {
    let transaction = writing.transaction();
    for (seq, topic, data) in carrying(transaction, run, words)? {
        let fields = carried_in(&data, words);
        writing.clear_words(seq, &topic, &fields.iter().map(String::as_str).collect::<Vec<_>>())?;
        if !transaction.table_exists(None, "record_history")? {
            continue;
        }
        let record = data["card"].as_str().or(data["id"].as_str()).unwrap_or_default();
        let asked = "SELECT data FROM record_history WHERE record = ?1 AND seq = ?2";
        let kept: Option<String> =
            optional(transaction.query_row(asked, params![record, seq as i64], |row| row.get(0)))?;
        if let Some(kept) = kept {
            transaction.execute(
                "UPDATE record_history SET data = ?3 WHERE record = ?1 AND seq = ?2",
                params![record, seq as i64, cleared(&kept, words)],
            )?;
        }
    }
    Ok(())
}

/// Clears the words from what a run that has ended kept: of its steps
/// first, its own event last.
fn clear_run(transaction: &rusqlite::Savepoint<'_>, run: &str, words: &str) -> rusqlite::Result<()> {
    type Step = (String, String, Option<String>, String, Option<String>, Option<String>);
    let steps: Vec<Step> = transaction
        .prepare("SELECT step, output, error, saved, hooks, decided FROM steps WHERE run = ?1")?
        .query_map([run], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?, row.get(5)?))
        })?
        .collect::<rusqlite::Result<_>>()?;
    for (step, output, error, saved, hooks, decided) in steps {
        transaction.execute(
            "UPDATE steps SET output = ?3, error = ?4, saved = ?5, hooks = ?6, decided = ?7 WHERE run = ?1 AND step = ?2",
            params![
                run,
                step,
                cleared(&output, words),
                error.map(|text| cleared(&text, words)),
                cleared(&saved, words),
                hooks.map(|text| cleared(&text, words)),
                decided.map(|text| cleared(&text, words)),
            ],
        )?;
    }
    let (event, outputs, error, hooks): (String, String, Option<String>, Option<String>) = transaction
        .query_row("SELECT event, outputs, error, hooks FROM runs WHERE id = ?1", [run], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
        })?;
    transaction.execute(
        "UPDATE runs SET event = ?2, outputs = ?3, error = ?4, hooks = ?5 WHERE id = ?1",
        params![
            run,
            cleared(&event, words),
            cleared(&outputs, words),
            error.map(|text| cleared(&text, words)),
            hooks.map(|text| cleared(&text, words)),
        ],
    )?;
    Ok(())
}

/// A kept text without the words: a value written as JSON with each of its
/// texts that holds them emptied, or a plain text emptied.
fn cleared(kept: &str, words: &str) -> String {
    match serde_json::from_str::<Value>(kept) {
        Ok(value) => without(&value, words).to_string(),
        Err(_) if holds(kept, words) => String::new(),
        Err(_) => kept.to_string(),
    }
}

fn without(value: &Value, words: &str) -> Value {
    match value {
        Value::String(text) if holds(text, words) => json!(""),
        Value::Array(all) => Value::Array(all.iter().map(|one| without(one, words)).collect()),
        Value::Object(map) => {
            Value::Object(map.iter().map(|(name, one)| (name.clone(), without(one, words))).collect())
        }
        other => other.clone(),
    }
}

/// Whether `text` holds `words` whole: not as part of a longer word.
fn holds(text: &str, words: &str) -> bool {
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
