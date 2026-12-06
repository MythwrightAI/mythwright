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
//!   it, with what that run said and whatever that set off. A run is found
//!   by the number of what it heard, and the words by what its copy of
//!   that holds and the event, cleared, no longer does; what it said that
//!   carries them is kept as owed by number before it is cleared. A run
//!   under way is asked again by what it keeps, so it is left until it has
//!   ended;
//! - the prompts and logs of the later turns of its conversation, each
//!   whole, and what the turn that said it answered. One not over is left
//!   until it is.
//!
//! A run may still be begun with what carried the words while a handler
//! that heard it holds it, and a turn while the agents' dispatch is behind
//! it, so a removal found done is owed no longer once every handler
//! listening for those events has done with them (`Engine::handled`,
//! waited for, not looked for), the dispatch has come past the comment, and
//! no run that was under way as it was removed is at a step that may be a
//! `wait`; it is then said (`comment.settled`). What is still under way is
//! looked at again as each run and turn ends, and a start settles whatever
//! a stop left.
//!
//! The index of search is put right by the change being heard
//! (`search::rows`), and holds its own stamp of it for a start.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::sync::{Arc, Mutex};

use agents::Agents;
use journal::logs::RUNS;
use journal::{EventQuery, Journal, optional};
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
    /// What runs that heard the words said that carried them, by number.
    said: Vec<u64>,
    /// As it is kept.
    owed: Value,
}

/// What a look found.
#[derive(Clone, Default)]
pub struct Look {
    /// What is still owed, by its record and number.
    pub owed: Vec<(String, u64)>,
    /// Whether any of it waits for a run or a turn to end.
    pub waiting: bool,
    /// Whether it was stopped where a test had it stop.
    pub stopped: bool,
    /// The numbers whose words are still owed: each comment's, and what
    /// runs that heard it said.
    pub said: Vec<u64>,
    /// The removals found done, each by its key and when it was made, with
    /// the events whose handlers are to be waited for before it is owed no more.
    pub handling: Vec<(String, Vec<(Journal, kernel::Event)>)>,
}

impl Look {
    /// One that could not be made: something may be owed, and the next run
    /// or turn that ends has it looked for again.
    fn again() -> Look {
        Look { owed: vec![(String::new(), 0)], waiting: true, ..Look::default() }
    }
}

/// Does what is owed of comments changed.
#[derive(Clone)]
pub struct Removed {
    journal: Journal,
    studio: Studio,
    agents: Agents,
    engine: runner::Engine,
    logs: journal::Logs,
    /// The removals every handler listening for what carried their words
    /// has done with, by their key and when they were made.
    handled: Arc<Mutex<HashSet<String>>>,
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
    pub fn of(journal: &Journal, studio: &Studio, agents: &Agents, engine: &runner::Engine) -> Removed {
        Removed {
            journal: journal.clone(),
            studio: studio.clone(),
            agents: agents.clone(),
            engine: engine.clone(),
            logs: engine.logs().clone(),
            handled: Arc::default(),
        }
    }

    /// Does what is owed, as the daemon starts and from then on as
    /// comments are changed, what was waited for ends, and the handlers
    /// that hear what carried the words have done with it.
    pub async fn keep(self) {
        let topics = "comment.*,run.finished,agent.turn.finished";
        let mut follow = self.journal.follow_every(self.journal.now(), topics);
        let mut last = self.look(true, &mut Stop::default()).await.unwrap_or_else(|_| Look::again());
        let mut handling = futures_util::stream::FuturesUnordered::new();
        let mut asked: HashSet<String> = HashSet::new();
        loop {
            for (which, events) in std::mem::take(&mut last.handling) {
                if asked.insert(which.clone()) {
                    let engine = self.engine.clone();
                    handling.push(async move {
                        for (journal, event) in events {
                            engine.handled(&journal, &event).await;
                        }
                        which
                    });
                }
            }
            let again = tokio::select! {
                event = follow.next() => {
                    let Ok(event) = event else { return };
                    // Nothing is asked of a run or a turn that ends while nothing is owed.
                    match event.topic.as_str() {
                        "run.finished" if !last.owed.is_empty() => last.waiting || self.heard_one(&event, &last).await,
                        "run.finished" => false,
                        "agent.turn.finished" => !last.owed.is_empty(),
                        _ => true,
                    }
                }
                Some(which) = futures_util::StreamExt::next(&mut handling) => {
                    self.handled.lock().expect("removed lock").insert(which);
                    true
                }
            };
            if again {
                last = self.look(false, &mut Stop::default()).await.unwrap_or_else(|_| Look::again());
            }
        }
    }

    /// Whether the run that ended kept something said at a number whose
    /// words are still owed: one begun since the last look, by a handler
    /// that was behind, or one a `wait` of was handed it.
    async fn heard_one(&self, event: &kernel::Event, last: &Look) -> bool {
        let Some(run) = event.source.run.clone() else { return false };
        let named: Vec<String> = last.said.iter().map(|seq| format!("\"seq\":{seq},")).collect();
        let named = json!(named).to_string();
        for journal in self.journal.every() {
            let (run, named) = (run.clone(), named.clone());
            let kept = journal.db().call(move |connection| {
                if !connection.table_exists(None, "runs")? {
                    return Ok(None);
                }
                optional(connection.query_row(
                    "SELECT EXISTS (SELECT 1 FROM json_each(?2) seq, runs WHERE runs.id = ?1
                       AND (instr(runs.event, seq.value) > 0
                            OR EXISTS (SELECT 1 FROM steps WHERE steps.run = runs.id AND instr(steps.output, seq.value) > 0)))
                     FROM runs WHERE id = ?1",
                    [&run, &named],
                    |row| row.get::<_, bool>(0),
                ))
            });
            if let Ok(Some(kept)) = kept.await {
                return kept;
            }
        }
        false
    }

    /// Looks at everything owed and does what can be done of it. `starting`
    /// is whether nothing can hold a comment it heard any more: what is
    /// then found done is owed no longer. Otherwise one found done is owed
    /// no longer once nothing can still begin a run or a turn with what
    /// carried its words ([`Removed::behind`]), and every handler listening
    /// for that has done with it (`runner::Engine::handled`, asked for
    /// in [`Look::handling`] and waited for by [`Removed::keep`]).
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
                let done = match self.remove(&removal, stop).await? {
                    None => {
                        look.stopped = true;
                        return Ok(look);
                    }
                    Some(done) => done,
                };
                let handled = self.handled.lock().expect("removed lock").contains(&which);
                if done && (starting || (handled && !self.behind(&removal).await?)) {
                    self.settle(&removal).await?;
                    continue;
                }
                if done && !handled {
                    look.handling.push((which, self.carried_by(&removal).await?));
                }
                look.waiting |= !done;
                look.owed.push((removal.record.clone(), removal.seq));
                look.said.push(removal.seq);
                look.said.extend(removal.said.iter().copied());
            }
        }
        Ok(look)
    }

    /// Whether anything may still begin a run or a turn with the words: the
    /// agents' dispatch has not yet come past the comment, or a run that was
    /// under way as the words were removed is at a step that may be a
    /// `wait`, which may have been handed it as it was said. Each of those
    /// is looked at again as such a run or turn ends.
    async fn behind(&self, removal: &Removal) -> Result<bool> {
        if !self.dispatched(removal).await? {
            return Ok(true);
        }
        let at = removal.at;
        for journal in self.journal.every() {
            let waiting = journal.db().call(move |connection| {
                if !connection.table_exists(None, "under_way")? {
                    return Ok(false);
                }
                connection.query_row(
                    "SELECT EXISTS (SELECT 1 FROM under_way u JOIN runs r ON r.id = u.run JOIN steps s ON s.run = u.run
                     WHERE r.started <= ?1 AND s.status = 'running'
                       AND (s.decided IS NULL OR instr(s.decided, '\"wait\"') > 0))",
                    [at],
                    |row| row.get(0),
                )
            });
            if waiting.await? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Whether the agents' dispatch has come past the comment: no turn is
    /// asked from it after.
    async fn dispatched(&self, removal: &Removal) -> Result<bool> {
        let events = self.journal.of(Some(&removal.project));
        let kept = self.journal.kv_get("agents", "cursor").await?;
        let places = kept.and_then(|kept| journal::Places::from_kept(&kept));
        Ok(places.is_some_and(|places| self.journal.place_in(&places, &events) >= removal.seq))
    }

    /// The events that carried the words, each with the journal it is in:
    /// the comment's, and what runs that heard it said.
    async fn carried_by(&self, removal: &Removal) -> Result<Vec<(Journal, kernel::Event)>> {
        let mut found = Vec::new();
        for seq in std::iter::once(removal.seq).chain(removal.said.iter().copied()) {
            for journal in self.journal.every() {
                let query = EventQuery { after: seq.saturating_sub(1), limit: 1, ..EventQuery::default() };
                let said = journal.read(query).await?.into_iter().find(|event| event.seq == seq);
                if let Some(event) = said {
                    found.push((journal.clone(), event));
                    break;
                }
            }
        }
        Ok(found)
    }

    /// Owes a removal no longer, and says so in the write that forgets it.
    async fn settle(&self, removal: &Removal) -> Result<()> {
        let (key, seq) = (removal.key.clone(), removal.seq);
        let mut data = json!({
            "record": removal.record, "project": removal.project, "collection": removal.collection, "comment": seq,
        });
        // A page's says its place, by which it is told (decision 0012, D6); of one that is gone, nobody's but admins'.
        if let Ok((_, record)) = self.studio.collections.record(&removal.record).await
            && let Some(place) = studio::Records::about(&record).get("place")
        {
            data["place"] = place.clone();
        }
        let reads = self.studio.collections.get(&removal.project, &removal.collection).await.ok();
        let source = kernel::Source::actor("system").taking(reads.and_then(|table| table.reads).as_deref());
        removal
            .journal
            .write(move |writing| {
                writing.forget(OWED, &key)?;
                writing.say(topics::comments::SETTLED, source, data)
            })
            .await?;
        Ok(())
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
        // A turn is asked with the words as they were for as long as the dispatch is behind the comment.
        let upto = match self.dispatched(removal).await? {
            true => removal.at + A_MOMENT_MS,
            false => i64::MAX,
        };
        let mut done = true;
        for journal in self.agents.every_turns() {
            let (removal, threads) = (removal.clone(), threads.clone());
            let found =
                journal.db().call(move |connection| turns_of(connection, &removal, &threads, upto)).await?;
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
    /// it was stopped. A run is found by the number of what it heard, the
    /// comment or what a run that heard it said, and the words by what its
    /// copy of that holds and the event, cleared, no longer does: so each is
    /// cleared by itself, in any order, and one under way is left as it is.
    async fn runs(&self, removal: &Removal, stop: &mut Stop) -> Result<Option<bool>> {
        let mut seqs: BTreeSet<u64> = removal.said.iter().copied().collect();
        seqs.insert(removal.seq);
        let (mut done, mut seen) = (true, HashSet::new());
        loop {
            let found = self.holding(&seqs, removal.said_at).await?;
            let fresh: Vec<Holding> = found.into_iter().filter(|one| seen.insert(one.run.clone())).collect();
            if fresh.is_empty() {
                return Ok(Some(done));
            }
            for Holding { journal, run, words, ended } in fresh {
                if stop.here() {
                    return Ok(None);
                }
                // What it said that carries them is kept as owed before it is cleared: it is what finds what that set off.
                let (asked, words_now) = (run.clone(), words.clone());
                let said =
                    journal.db().call(move |connection| carried(connection, &asked, &words_now)).await?;
                if said.iter().any(|seq| !seqs.contains(seq)) {
                    seqs.extend(said);
                    let (key, mut owed) = (removal.key.clone(), removal.owed.clone());
                    owed["said"] = json!(seqs.iter().filter(|seq| **seq != removal.seq).collect::<Vec<_>>());
                    removal.journal.write(move |writing| writing.keep(OWED, &key, &owed)).await?;
                }
                let (asked, words_now) = (run.clone(), words.clone());
                journal.write(move |writing| clear_said(writing, &asked, &words_now)).await?;
                // One under way is asked again by what it keeps: left until it has ended.
                if !ended {
                    done = false;
                    continue;
                }
                self.logs_of(&run, &words);
                journal.write(move |writing| clear_run(writing.transaction(), &run, &words)).await?;
            }
        }
    }

    /// Every run, in every journal, that kept something said at one of
    /// `seqs` with words it no longer says: each with them, and whether it
    /// had ended as it was read.
    async fn holding(&self, seqs: &BTreeSet<u64>, since: i64) -> Result<Vec<Holding>> {
        let mut now: BTreeMap<u64, Value> = BTreeMap::new();
        for journal in self.journal.every() {
            let asked: Vec<u64> = seqs.iter().copied().filter(|seq| !now.contains_key(seq)).collect();
            let kept = journal.db().call(move |connection| said_now(connection, &asked)).await?;
            now.extend(kept);
        }
        let mut found = Vec::new();
        for journal in self.journal.every() {
            let mut after = 0i64;
            loop {
                let (seqs, now) = (seqs.clone(), now.clone());
                let piece =
                    journal.db().call(move |connection| holding(connection, &seqs, &now, since, after));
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

    /// Removes the logs of a run's steps that hold the words.
    fn logs_of(&self, run: &str, words: &[String]) {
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
            said: owed["said"].as_array().into_iter().flatten().filter_map(Value::as_u64).collect(),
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
    upto: i64,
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
        for turn in later.query_map(params![thread, removal.said_at, upto, BLANK], read)? {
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

/// A run that kept removed words, as it was found.
struct Holding {
    journal: Journal,
    run: String,
    words: Vec<String>,
    ended: bool,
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

fn holding(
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

/// The numbers of what the run `run` said that carries the words.
fn carried(connection: &mut Connection, run: &str, words: &[String]) -> rusqlite::Result<Vec<u64>> {
    Ok(carrying(connection, run, words)?.into_iter().map(|(seq, _, _)| seq).collect())
}

/// What the run `run` said that carries the words, each with its number
/// and topic: but a comment, which is removed by itself.
fn carrying(
    connection: &Connection,
    run: &str,
    words: &[String],
) -> rusqlite::Result<Vec<(u64, String, Value)>> {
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
fn carried_in(data: &Value, words: &[String]) -> Vec<String> {
    let texts = data.as_object().into_iter().flatten();
    texts
        .filter(|(_, value)| value.as_str().is_some_and(|text| holds(text, words)))
        .map(|(name, _)| name.clone())
        .collect()
}

/// Clears the words from what the run `run` said, and from the line a
/// table keeps of it (an answer on a card).
fn clear_said(writing: &mut journal::Writing<'_>, run: &str, words: &[String]) -> rusqlite::Result<()> {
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
fn clear_run(transaction: &rusqlite::Savepoint<'_>, run: &str, words: &[String]) -> rusqlite::Result<()> {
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
fn cleared(kept: &str, words: &[String]) -> String {
    match serde_json::from_str::<Value>(kept) {
        Ok(value) => without(&value, words).to_string(),
        Err(_) if holds(kept, words) => String::new(),
        Err(_) => kept.to_string(),
    }
}

fn without(value: &Value, words: &[String]) -> Value {
    match value {
        Value::String(text) if holds(text, words) => json!(""),
        Value::Array(all) => Value::Array(all.iter().map(|one| without(one, words)).collect()),
        Value::Object(map) => {
            Value::Object(map.iter().map(|(name, one)| (name.clone(), without(one, words))).collect())
        }
        other => other.clone(),
    }
}

/// Whether `text` holds any of `words` whole.
fn holds(text: &str, words: &[String]) -> bool {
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
