//! What a card's moment is counted by (`costed.rs`): what the databases
//! did and what was said, from the factory at rest to the factory at rest
//! again, and what is counted apart from what the card asked for itself.
//! The tests, and what they say as they fail, are beside this file.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use journal::FollowEvery;
use serde_json::{Value, json};

use crate::Rig;
use crate::lanes::move_card;

/// How long the factory waits for an event before it is looked at again.
const LULL: Duration = Duration::from_millis(40);
/// How long nothing has to be said, and nothing asked of any database,
/// with nothing under way, for the factory to be at rest.
const REST: Duration = Duration::from_millis(400);
/// How long a card may take to be at rest at all.
const PATIENCE: Duration = Duration::from_secs(60);

/// What the databases have counted so far.
#[derive(Clone, Default)]
pub(super) struct Counts {
    pub(super) done: u64,
    pub(super) writes: u64,
    pub(super) commits: u64,
    pub(super) frames: u64,
    /// The databases' own steps, by journal, where they are counted (`stepping`).
    pub(super) steps: BTreeMap<String, u64>,
    /// How often the test looked again, having found the factory quiet and
    /// not at rest, and the steps its looks took: in none of the others.
    pub(super) again: u64,
    pub(super) looks: u64,
}

impl Counts {
    /// What was counted after `before` was.
    pub(super) fn since(&self, before: &Counts) -> Counts {
        let steps = |(name, now): (&String, &u64)| (name.clone(), now - before.steps.get(name).unwrap_or(&0));
        Counts {
            done: self.done - before.done,
            writes: self.writes - before.writes,
            commits: self.commits - before.commits,
            frames: self.frames - before.frames,
            steps: self.steps.iter().map(steps).collect(),
            again: self.again - before.again,
            looks: self.looks - before.looks,
        }
    }
}

fn counts(rig: &Rig) -> Counts {
    let journal = &rig.node().app.journal;
    let mut all = Counts::default();
    for db in journal.dbs() {
        all.done += db.done();
        all.writes += db.writes();
        all.commits += db.commits();
    }
    all.frames = journal.of(Some("shop")).db().logged();
    all
}

/// The factory is followed once, from before the first card, so that
/// following it asks no database anything while a card is measured. A
/// run and an agent's turn say when they begin and end, so what is under
/// way is known from what was said, and no database is asked that either.
pub(super) struct Watching {
    follow: FollowEvery,
    runs: BTreeSet<String>,
    turns: BTreeSet<String>,
    /// The databases' own steps by journal, counted only once `stepping` is asked.
    steps: BTreeMap<String, Arc<AtomicU64>>,
    /// The steps any piece of work takes beside what it asks, its
    /// transaction begun and kept (`stepping`).
    bare: u64,
    /// The pieces of work the test's own looks at what was under way did,
    /// and the steps they took by journal: no card's, and taken from what
    /// is counted (`look`). Counted in, what a card came to went by whether
    /// it was looked at once or twice, which is how the machine's work fell
    /// and nothing the card asked for.
    looked: u64,
    looks: BTreeMap<String, u64>,
    /// How many looks found the factory quiet and not at rest.
    again: u64,
    /// The cards heard moved to done, by title.
    done: BTreeSet<String>,
}

impl Watching {
    pub(super) fn new(rig: &Rig) -> Watching {
        let journal = &rig.node().app.journal;
        Watching {
            follow: journal.follow_every(journal.now(), ""),
            runs: BTreeSet::new(),
            turns: BTreeSet::new(),
            steps: BTreeMap::new(),
            bare: 0,
            looked: 0,
            looks: BTreeMap::new(),
            again: 0,
            done: BTreeSet::new(),
        }
    }

    /// What the databases have counted so far, their own steps with it, and
    /// none of the test's own looking.
    pub(super) fn counts(&self, rig: &Rig) -> Counts {
        let all = counts(rig);
        let own = |(name, counted): (&String, &Arc<AtomicU64>)| {
            (name.clone(), counted.load(Ordering::Relaxed) - self.looks.get(name).unwrap_or(&0))
        };
        Counts {
            done: all.done - self.looked,
            steps: self.steps.iter().map(own).collect(),
            again: self.again,
            looks: self.looks.values().sum(),
            ..all
        }
    }

    fn heard(&mut self, event: &kernel::Event) {
        let run = event.source.run.clone().unwrap_or_default();
        let turn = event.data["turn"].as_str().unwrap_or_default().to_string();
        match event.topic.as_str() {
            "run.started" | "run.resumed" => self.runs.insert(run),
            "run.finished" => self.runs.remove(&run),
            "agent.turn.queued" | "agent.turn.started" => self.turns.insert(turn),
            "agent.turn.finished" => self.turns.remove(&turn),
            "board.item.moved" if event.data["to"] == "done" => {
                self.done.insert(event.data["title"].as_str().unwrap_or_default().to_string())
            }
            _ => false,
        };
    }

    /// Waits for the factory to be at rest, and gives what the databases
    /// had counted then: before anything is asked to make sure of it.
    pub(super) async fn rested(&mut self, rig: &Rig) -> Counts {
        self.rested_with(rig, None).await
    }

    /// The same, and not before the card called `card` has been heard
    /// moved to done, where one is named: what it waits for being done is
    /// what says so. Taken to be at rest by quiet alone, the council's card
    /// was found still in review once, in a gate at a load of 40.
    async fn rested_with(&mut self, rig: &Rig, card: Option<&str>) -> Counts {
        let began = Instant::now();
        loop {
            let (mut quiet, mut done) = (Instant::now(), counts(rig).done);
            loop {
                assert!(
                    began.elapsed() < PATIENCE,
                    "the factory did not come to rest: {}",
                    rig.lately().await
                );
                if let Ok(event) = tokio::time::timeout(LULL, self.follow.next()).await {
                    self.heard(&event.expect("the journal is followed"));
                    quiet = Instant::now();
                    continue;
                }
                let now = counts(rig).done;
                if now != done {
                    (done, quiet) = (now, Instant::now());
                }
                let card_done = card.is_none_or(|title| self.done.contains(title));
                if quiet.elapsed() >= REST && self.runs.is_empty() && self.turns.is_empty() && card_done {
                    break;
                }
            }
            let seen = self.counts(rig);
            // What was said says nothing of a run that has its place and
            // waits its turn to begin: the rows are asked, once quiet.
            let (runs, turns) = self.look(rig).await;
            if runs == 0 && turns == 0 {
                return seen;
            }
            self.again += 1;
            println!("quiet, and not at rest: {runs} runs and {turns} turns under way, looked again");
        }
    }

    /// How many runs and turns are under way, by the rows that keep them in
    /// every file that keeps them (as `observed::at_work` reads them, and
    /// nothing more of each). The asking is the test's own, every time.
    async fn look(&mut self, rig: &Rig) -> (u64, u64) {
        let journal = &rig.node().app.journal;
        let (mut runs, mut turns) = (0, 0);
        for kept in journal.every_keeping(journal::keeps::RUNS) {
            runs += self.asked(&kept, "SELECT count(*) FROM under_way").await;
        }
        for kept in journal.every_keeping(journal::keeps::TURNS) {
            let sql = "SELECT count(*) FROM turns WHERE status IN ('running', 'answered')";
            turns += self.asked(&kept, sql).await;
        }
        (runs, turns)
    }

    /// What `sql` counts in a journal's file, asked as the test's own. Its
    /// steps are counted on the database's thread as it is asked, so that
    /// nothing the factory does meanwhile is taken for the test's.
    async fn asked(&mut self, journal: &journal::Journal, sql: &'static str) -> u64 {
        let counted = self.steps.get(journal.name()).cloned().unwrap_or_default();
        let asked = journal.db().call(move |connection| {
            let before = counted.load(Ordering::Relaxed);
            let found = connection.query_row(sql, [], |row| row.get::<_, i64>(0))?;
            Ok((found as u64, counted.load(Ordering::Relaxed) - before))
        });
        let (found, took) = asked.await.unwrap_or_default();
        self.looked += 1;
        *self.looks.entry(journal.name().to_string()).or_default() += took + self.bare;
        found
    }
}

/// What one card cost, by what the journal counts.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Cost {
    /// Every event said in the card's moment, those passed on and not
    /// kept with them: what `cargo xtask rate` counts too, as numbered.
    pub(super) events: u64,
    /// Of them, those kept in a journal: what a card adds to the events
    /// a factory keeps, with their index.
    pub(super) stored: u64,
    /// Of those kept, those on a topic the runner says of its own steps
    /// and runs (`runner::PASSED_ON`): none, where nothing hears them.
    pub(super) stored_own: u64,
    pub(super) instances: u64,
    pub(super) runs: u64,
    pub(super) done: u64,
    pub(super) writes: u64,
    pub(super) commits: u64,
    pub(super) frames: u64,
    /// The databases' own steps, which no budget holds: they are counted
    /// only where a test asks (`stepping`). And the same by journal.
    pub(super) steps: u64,
    pub(super) stepped: BTreeMap<String, u64>,
    /// How often the test looked again, and the steps those looks took,
    /// which are not among the steps.
    pub(super) again: u64,
    pub(super) looks: u64,
    /// What is taken off what was counted, each count by itself (`own`).
    pub(super) apart: Apart,
    /// The bytes the card's steps keep of what each was decided as, once
    /// ended (`runs::received`): what a run's page shows each step
    /// received (card 904).
    pub(super) decided: u64,
}

/// What the factory does whichever card's moment it falls in, or does or
/// not by which of two things side by side came first, each measured as
/// itself.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Apart {
    /// Of the writes, those that kept a handler's place for no event of
    /// its own (`runner::PLACES_KEPT`): each is one piece of work and
    /// one commit of its own, and which card's moment it falls in goes by
    /// everything said before the card, and by how a handler's reading
    /// fell.
    kept: u64,
    /// Of the pieces of work done, those that read an instance's row for
    /// want of it in hand (`runs::LOOKED_UP`): whether one is read goes
    /// by whether the instance had been let go of in that moment.
    looked: u64,
    /// Of the writes, those of a step's record that would have been held
    /// and written with the next thing its run writes, but for another
    /// step of its run at work in that moment (`runner::WRITTEN_BESIDE`).
    beside: u64,
    /// Of the writes, the runs of numbers drawn ahead by a project's journal
    /// from the factory's giver (`journal::giver`): each falls in whichever
    /// card's moment it falls in, by how many events were said before it.
    drawn: u64,
    /// Of the pieces of work done, those that only read for want of
    /// something in hand or heard.
    read_back: ReadBack,
}

/// The reads of [`Apart::read_back`], each kind counted by itself: added
/// up before they are said, one more of the first would hide one less of
/// another.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct ReadBack {
    /// A page a follower read back from the log (`journal::READ_BACK`).
    pages: u64,
    /// The files more than one a turn was asked of by its id once it had
    /// ended (`agents::TURN_LOOKED_UP`).
    turns_looked_up: u64,
    /// A turn read by whoever waits for it, as the wait begins and as it is
    /// woken (`agents::TURN_WAITED`).
    turns_waited: u64,
    /// A journal's last kept event, looked up by whoever waits for the
    /// keeper of histories (`studio::history::LAST_READ`), which
    /// `board.measures` does as a card comes to done: whether it is goes by
    /// whether the keeper was through by then, and by whether the last event
    /// said was one passed on.
    histories: u64,
}

impl ReadBack {
    fn all(&self) -> u64 {
        self.pages + self.turns_looked_up + self.turns_waited + self.histories
    }
}

impl Apart {
    /// Each count, by what it is measured as.
    fn each(&self) -> [(&'static str, u64); 8] {
        [
            (runner::PLACES_KEPT, self.kept),
            (runs::LOOKED_UP, self.looked),
            (runner::WRITTEN_BESIDE, self.beside),
            ("numbers drawn ahead", self.drawn),
            (journal::READ_BACK, self.read_back.pages),
            (agents::TURN_LOOKED_UP, self.read_back.turns_looked_up),
            (agents::TURN_WAITED, self.read_back.turns_waited),
            (studio::history::LAST_READ, self.read_back.histories),
        ]
    }

    /// The counts in a line, as a test that fails says them.
    pub(super) fn said(&self) -> String {
        self.each().map(|(name, count)| format!("{name} {count}")).join(", ")
    }

    /// What was counted after `before` was.
    fn since(&self, before: &Apart) -> Apart {
        let (now, was) = (&self.read_back, &before.read_back);
        Apart {
            kept: self.kept - before.kept,
            looked: self.looked - before.looked,
            beside: self.beside - before.beside,
            drawn: self.drawn - before.drawn,
            read_back: ReadBack {
                pages: now.pages - was.pages,
                turns_looked_up: now.turns_looked_up - was.turns_looked_up,
                turns_waited: now.turns_waited - was.turns_waited,
                histories: now.histories - was.histories,
            },
        }
    }
}

impl Cost {
    pub(super) fn figures(&self) -> [(&'static str, u64); 9] {
        [
            ("events", self.events),
            ("stored", self.stored),
            ("instances", self.instances),
            ("runs", self.runs),
            ("done", self.done),
            ("writes", self.writes),
            ("commits", self.commits),
            ("frames", self.frames),
            ("decided", self.decided),
        ]
    }

    /// What the card asked for itself: its figures without what the
    /// factory does whichever card's moment it falls in, or does or not
    /// by which of two things side by side came first, which is counted
    /// apart (`Apart`).
    pub(super) fn own(&self) -> Cost {
        let Apart { kept, looked, beside, drawn, read_back } = self.apart;
        // Those that wrote: each a write and a commit of its own.
        let wrote = kept + beside + drawn;
        Cost {
            done: self.done - wrote - looked - read_back.all(),
            writes: self.writes - wrote,
            commits: self.commits.saturating_sub(wrote),
            ..self.clone()
        }
    }
}

/// How many times what is measured as `name` has been measured so far,
/// and what it came to in all.
async fn measured_all(rig: &Rig, name: &str) -> (u64, f64) {
    let journal = &rig.node().app.journal;
    journal.flush_metrics().await.unwrap();
    let query = journal::MetricQuery { name: name.into(), ..Default::default() };
    let series = journal.query_metrics(query).await.unwrap();
    (series.iter().map(|series| series.total.count).sum(), series.iter().map(|series| series.total.sum).sum())
}

/// How many times what is measured as `name` has been measured so far.
pub(super) async fn measured(rig: &Rig, name: &str) -> u64 {
    measured_all(rig, name).await.0
}

/// What is counted apart, so far.
async fn apart(rig: &Rig) -> Apart {
    let work = work_by_whom(rig).await;
    let drawn = work.iter().filter(|(who, _)| who.ends_with(" write by giver")).map(|(_, one)| one.0).sum();
    Apart {
        kept: measured(rig, runner::PLACES_KEPT).await,
        looked: measured(rig, runs::LOOKED_UP).await,
        beside: measured(rig, runner::WRITTEN_BESIDE).await,
        drawn,
        read_back: ReadBack {
            pages: measured(rig, journal::READ_BACK).await,
            turns_looked_up: measured_all(rig, agents::TURN_LOOKED_UP).await.1 as u64,
            turns_waited: measured(rig, agents::TURN_WAITED).await,
            histories: measured(rig, studio::history::LAST_READ).await,
        },
    }
}

/// Adds a card, makes it ready and waits for it to be worked, reviewed,
/// merged and done, and for the factory to be at rest again.
pub(super) async fn card(rig: &Rig, watching: &mut Watching, title: &str) -> (Cost, Vec<Ran>) {
    let apart_before = apart(rig).await;
    let journals = rig.node().app.journal.every();
    let from: Vec<u64> = journals.iter().map(journal::Journal::last_seq).collect();
    let (mark, before) = (rig.mark(), watching.counts(rig));
    let id = rig.send("/api/board/shop/items", json!({ "title": title })).await["id"]
        .as_str()
        .unwrap()
        .to_string();
    move_card(rig, &id, "ready", None).await;
    let spent = watching.rested_with(rig, Some(title)).await.since(&before);
    let until = rig.mark();

    let board = rig.read("/api/board/shop").await;
    let there = board["items"].as_array().unwrap().iter().find(|card| card["id"] == id.as_str()).cloned();
    assert_eq!(there.map(|card| card["status"].clone()), Some(json!("done")), "{title} was not done");
    let said = rig.said(journal::EventQuery {
        limit: 100_000,
        after: mark,
        before: until + 1,
        ..Default::default()
    });
    let said = said.await;
    let of = |topic: &str| said.iter().filter(|event| event.topic == topic).count() as u64;
    let stored = stored(&journals, &from).await;
    let own = |topic: &&String| runner::PASSED_ON.contains(&topic.as_str());
    let decided = decided(rig, &said).await;
    let cost = Cost {
        events: said.len() as u64,
        stored: stored.len() as u64,
        stored_own: stored.iter().filter(own).count() as u64,
        instances: of("instance.started"),
        runs: of("run.started"),
        done: spent.done,
        writes: spent.writes,
        commits: spent.commits,
        frames: spent.frames,
        steps: spent.steps.values().sum(),
        stepped: spent.steps,
        again: spent.again,
        looks: spent.looks,
        apart: apart(rig).await.since(&apart_before),
        decided,
    };
    (cost, ran(rig, &said).await)
}

/// The topics of the events each journal kept after `from`, its last
/// before the card: what the card added to what is kept, read from the
/// journals themselves and not from what the rig heard said.
async fn stored(journals: &[journal::Journal], from: &[u64]) -> Vec<String> {
    let mut topics = Vec::new();
    for (journal, after) in journals.iter().zip(from) {
        let query = journal::EventQuery { after: *after, limit: 100_000, ..Default::default() };
        topics.extend(journal.read(query).await.unwrap().into_iter().map(|event| event.topic));
    }
    topics
}

/// The bytes the steps of the runs begun in `said` keep of what each was
/// decided as.
async fn decided(rig: &Rig, said: &[kernel::Event]) -> u64 {
    let mut bytes = 0;
    for event in said.iter().filter(|event| event.topic == "run.started") {
        let run = event.source.run.clone().unwrap_or_default();
        let Ok(info) = rig.node().app.engine.run(&run).await else { continue };
        for step in &info.steps {
            bytes += step.decided.as_ref().map_or(0, |decided| decided.to_string().len() as u64);
        }
    }
    bytes
}

/// A run a card's moment began: what it is a run of, and what set it
/// off, with whether that was said in the card's moment or before it.
#[derive(Clone, Debug)]
pub(super) struct Ran {
    /// The behaviour and the flow, and the topic that set it off: what
    /// two cards' runs are compared by.
    pub(super) kind: String,
    /// The whole of it, for saying which.
    pub(super) said: String,
    /// How many of the events said in the card's moment were said of it:
    /// a run more than usual comes with so many events more.
    pub(super) events: usize,
}

/// The runs said to have started in `said`, each by what it is a run of
/// and what set it off (`RunInfo.event`, as `rows.rs` tells runs apart).
async fn ran(rig: &Rig, said: &[kernel::Event]) -> Vec<Ran> {
    let numbers: BTreeSet<u64> = said.iter().map(|event| rig.number(event.seq)).collect();
    let mut ran = Vec::new();
    for event in said.iter().filter(|event| event.topic == "run.started") {
        let (behaviour, flow) =
            (event.data["blueprint"].as_str().unwrap_or("?"), event.data["flow"].as_str().unwrap_or("?"));
        let run = event.source.run.clone().unwrap_or_default();
        let info = rig.node().app.engine.run(&run).await.ok();
        let by = info.as_ref().map(|info| info.event.clone()).unwrap_or(Value::Null);
        let topic = by["topic"].as_str().unwrap_or("nothing");
        let when = match by["seq"].as_u64() {
            None => "",
            Some(number) if numbers.contains(&number) => "",
            Some(_) => ", said before the card",
        };
        let whole = by["data"].to_string();
        let mut data: String = whole.chars().take(200).collect();
        if data.len() < whole.len() {
            data.push('…');
        }
        let instance = event.source.instance.clone().unwrap_or_default();
        let events = said.iter().filter(|one| one.source.run.as_deref() == Some(run.as_str())).count();
        ran.push(Ran {
            kind: format!("{behaviour} {flow}, set off by {topic}{when}"),
            said: format!(
                "{run} of {instance} ({behaviour} {flow}), set off by {topic}{when}, {events} events {data}"
            ),
            events,
        });
    }
    ran
}

/// Has every journal's database count its own steps from here on, each
/// thing its program does (`progress_handler`), on the one connection
/// its thread asks everything on.
pub(super) async fn stepping(rig: &Rig, watching: &mut Watching) {
    for journal in rig.node().app.journal.every() {
        let counted = watching.steps.entry(journal.name().to_string()).or_default();
        stepped(journal.db(), counted).await;
    }
    // What a piece of work takes that asks nothing, of a database nobody
    // else asks anything of: each look takes as much beside what it asks.
    let (db, counted) = (journal::Db::memory().unwrap(), Arc::default());
    stepped(&db, &counted).await;
    let before = counted.load(Ordering::Relaxed);
    db.call(|_| Ok(())).await.unwrap();
    watching.bare = counted.load(Ordering::Relaxed) - before;
}

async fn stepped(db: &journal::Db, counted: &Arc<AtomicU64>) {
    let counted = counted.clone();
    let step = move || {
        counted.fetch_add(1, Ordering::Relaxed);
        false
    };
    db.call(move |connection| connection.progress_handler(1, Some(step))).await.unwrap();
}

/// The pieces of work done so far, writing or not, by database and by
/// whose work they were, each with how many and how long they took.
pub(super) async fn work_by_whom(rig: &Rig) -> BTreeMap<String, (u64, f64)> {
    let journal = &rig.node().app.journal;
    journal.flush_metrics().await.unwrap();
    let query = journal::MetricQuery {
        name: "db.work".into(),
        group_by: vec!["db".into(), "caller".into(), "kind".into()],
        ..Default::default()
    };
    let mut by = BTreeMap::new();
    for series in journal.query_metrics(query).await.unwrap() {
        let label = |key: &str| series.labels.get(key).cloned().unwrap_or_default();
        let whom = format!("{} {} by {}", label("db"), label("kind"), label("caller"));
        by.insert(whom, (series.total.count, series.total.sum));
    }
    by
}

/// The pieces of work done since `whom` was read, by whose they were. The
/// test's own reading of it is among them, as much of it every time.
pub(super) async fn work_since(
    rig: &Rig,
    whom: BTreeMap<String, (u64, f64)>,
) -> BTreeMap<String, (u64, f64)> {
    let mut done = BTreeMap::new();
    for (who, (count, ms)) in work_by_whom(rig).await {
        let (was, was_ms) = whom.get(&who).copied().unwrap_or((0, 0.0));
        if count > was {
            done.insert(who, (count - was, ms - was_ms));
        }
    }
    done
}
