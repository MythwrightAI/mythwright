//! What one card costs the factory, held to a budget as a build's time
//! is (`[card]` of `build-budget.toml`; *What a card is held to* in
//! `docs/build-times.md`). Cards are worked through the fleet that ships
//! by stand-ins, reviewed and merged, one at a time, each in a factory at
//! rest before and after: one with nothing laid into its stage's lists,
//! one with a command laid into its round by a row, and one with a
//! second review of two seats laid in after the usual one. For each the
//! journal's own counts are read: what was said, what was made and run,
//! the pieces of work every journal's database did and how many of them
//! wrote (what `db.work` counts), the commits, and the frames written to
//! the project's log, with what the factory does whichever card's moment
//! it falls in counted apart (`Cost::own`), so that the pieces of work,
//! the writes and the commits are the same in every run. No time is
//! held: those are the machine's. And the
//! plain card is worked beside three cards and beside 253, with every
//! database counting its own steps, and held to costing the same: what
//! reads its board whole for one card is a cost that grows with the board.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use journal::FollowEvery;
use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::{add_row, change, remove_row, rig_told, shop};
use crate::lanes::move_card;

/// How long the factory waits for an event before it is looked at again.
const LULL: Duration = Duration::from_millis(40);
/// How long nothing has to be said, and nothing asked of any database,
/// with nothing under way, for the factory to be at rest.
const REST: Duration = Duration::from_millis(400);
/// How long a card may take to be at rest at all.
const PATIENCE: Duration = Duration::from_secs(60);
/// How big a frame of a log is: a page and its head.
const FRAME_BYTES: u64 = 2048 + 24;

/// What the databases have counted so far.
#[derive(Clone, Default)]
struct Counts {
    done: u64,
    writes: u64,
    commits: u64,
    frames: u64,
    /// The databases' own steps, by journal, where they are counted (`stepping`).
    steps: BTreeMap<String, u64>,
    /// How often the test looked again, having found the factory quiet and
    /// not at rest, and the steps its looks took: in none of the others.
    again: u64,
    looks: u64,
}

impl Counts {
    /// What was counted after `before` was.
    fn since(&self, before: &Counts) -> Counts {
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
struct Watching {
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
    fn new(rig: &Rig) -> Watching {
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
    fn counts(&self, rig: &Rig) -> Counts {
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
    async fn rested(&mut self, rig: &Rig) -> Counts {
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
struct Cost {
    /// Every event said in the card's moment, those passed on and not
    /// kept with them: what `cargo xtask rate` counts too, as numbered.
    events: u64,
    /// Of them, those kept in a journal: what a card adds to the events
    /// a factory keeps, with their index.
    stored: u64,
    /// Of those kept, those on a topic the runner says of its own steps
    /// and runs (`runner::PASSED_ON`): none, where nothing hears them.
    stored_own: u64,
    instances: u64,
    runs: u64,
    done: u64,
    writes: u64,
    commits: u64,
    frames: u64,
    /// The databases' own steps, which no budget holds: they are counted
    /// only where a test asks (`stepping`). And the same by journal.
    steps: u64,
    stepped: BTreeMap<String, u64>,
    /// How often the test looked again, and the steps those looks took,
    /// which are not among the steps.
    again: u64,
    looks: u64,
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
    /// Of the pieces of work done, those that only read for want of
    /// something in hand or heard: a page a follower read back from the
    /// log (`journal::READ_BACK`), and the files more than one a turn was
    /// asked of by its id once it had ended (`agents::TURN_LOOKED_UP`),
    /// and a turn read by whoever waits for it, as the wait begins and as
    /// it is woken (`agents::TURN_WAITED`).
    read_back: u64,
    /// The bytes the card's steps keep of what each was decided as, once
    /// ended (`runs::received`): what a run's page shows each step
    /// received (card 904).
    decided: u64,
}

impl Cost {
    fn figures(&self) -> [(&'static str, u64); 9] {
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
    /// apart (`kept`, `looked`, `beside`, `read_back`).
    fn own(&self) -> Cost {
        Cost {
            done: self.done - self.kept - self.looked - self.beside - self.read_back,
            writes: self.writes - self.kept - self.beside,
            commits: self.commits.saturating_sub(self.kept + self.beside),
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
async fn measured(rig: &Rig, name: &str) -> u64 {
    measured_all(rig, name).await.0
}

/// How many writes have kept a handler's place for no event of its own,
/// and how many pieces of work have read an instance's row for want of
/// it in hand, so far.
async fn apart(rig: &Rig) -> (u64, u64, u64, u64) {
    let (kept, looked) = (measured(rig, runner::PLACES_KEPT).await, measured(rig, runs::LOOKED_UP).await);
    // A run of numbers drawn ahead by a project's journal from the
    // factory's giver falls in whichever card's moment it falls in, by how
    // many events were said before it (`journal::giver`): a write of the
    // factory's own, as a handler's place kept is.
    let work = work_by_whom(rig).await;
    let drawn: u64 =
        work.iter().filter(|(who, _)| who.ends_with(" write by giver")).map(|(_, one)| one.0).sum();
    let beside = measured(rig, runner::WRITTEN_BESIDE).await + drawn;
    let read_back = measured(rig, journal::READ_BACK).await
        + measured_all(rig, agents::TURN_LOOKED_UP).await.1 as u64
        + measured(rig, agents::TURN_WAITED).await;
    (kept, looked, beside, read_back)
}

/// Adds a card, makes it ready and waits for it to be worked, reviewed,
/// merged and done, and for the factory to be at rest again.
async fn card(rig: &Rig, watching: &mut Watching, title: &str) -> (Cost, Vec<Ran>) {
    let (kept, looked, beside, read_back) = apart(rig).await;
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
        kept: 0,
        looked: 0,
        beside: 0,
        read_back: 0,
        decided: decided(rig, &said).await,
    };
    let (kept_now, looked_now, beside_now, read_back_now) = apart(rig).await;
    let cost = Cost {
        kept: kept_now - kept,
        looked: looked_now - looked,
        beside: beside_now - beside,
        read_back: read_back_now - read_back,
        ..cost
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

/// A run a card's moment began: what it is a run of, and what set it
/// off, with whether that was said in the card's moment or before it.
#[derive(Clone, Debug)]
struct Ran {
    /// The behaviour and the flow, and the topic that set it off: what
    /// two cards' runs are compared by.
    kind: String,
    /// The whole of it, for saying which.
    said: String,
    /// How many of the events said in the card's moment were said of it:
    /// a run more than usual comes with so many events more.
    events: usize,
}

/// The runs said to have started in `said`, each by what it is a run of
/// and what set it off (`RunInfo.event`, as `rows.rs` tells runs apart).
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

/// A card's runs by what they were runs of and what set them off, each
/// kind with how many there were and the events said of each: kept with
/// what the card cost, so that a card that came to a run more than usual
/// says which (card 233: a council card once came to 321 events and 33
/// runs where 316 and 32 are usual, and nothing said which run it was).
fn ran_by_kind(runs: &[Ran]) -> String {
    let mut by: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for run in runs {
        by.entry(&run.kind).or_default().push(run.events);
    }
    let line =
        |(kind, events): (&str, Vec<usize>)| format!("    {kind}: {}, of {events:?} events", events.len());
    by.into_iter().map(line).collect::<Vec<_>>().join("\n")
}

/// What one card's runs had that the other's did not, by what they were
/// runs of and what set them off, each with its runs whole.
fn ran_apart(little: &[Ran], much: &[Ran]) -> String {
    let count = |runs: &[Ran]| {
        let mut by: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for run in runs {
            by.entry(run.kind.clone()).or_default().push(run.said.clone());
        }
        by
    };
    let (few, many) = (count(little), count(much));
    let mut said = Vec::new();
    for kind in few.keys().chain(many.keys()).collect::<BTreeSet<_>>() {
        let (was, now) =
            (few.get(kind).map_or(&[][..], Vec::as_slice), many.get(kind).map_or(&[][..], Vec::as_slice));
        if was.len() != now.len() {
            said.push(format!("  {kind}: {} beside four cards and {} beside 254", was.len(), now.len()));
            for (side, runs) in [("four", was), ("254", now)] {
                for run in runs {
                    said.push(format!("    beside {side}: {run}"));
                }
            }
        }
    }
    if said.is_empty() {
        "  none: the same runs by what they were of and what set them off".into()
    } else {
        said.join("\n")
    }
}

/// Has every journal's database count its own steps from here on, each
/// thing its program does (`progress_handler`), on the one connection
/// its thread asks everything on.
async fn stepping(rig: &Rig, watching: &mut Watching) {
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

/// The shop and its fleet, at rest once a first card has been worked: that
/// one pays for each table's first pages and what is first kept of each
/// text, and is held to nothing. Its clock stands still, so nothing the
/// factory does on a timer (measurements written out, a turn's time running
/// out) comes in the middle of a card. Its databases count their own steps
/// where `counting` says so.
async fn warmed(counting: bool) -> (Rig, Watching) {
    let clock = kernel::ManualClock::new();
    let (rig, _) = rig_told(move |config| config.clock = Some(Arc::new(clock))).await;
    shop(&rig, json!({ "reviewers": 2 })).await;
    change(&rig, "stages", "review", json!({ "seats": 1, "needed": 1 })).await;
    let mut watching = Watching::new(&rig);
    if counting {
        stepping(&rig, &mut watching).await;
    }
    watching.rested(&rig).await;
    card(&rig, &mut watching, "Warm the factory").await;
    (rig, watching)
}

/// The pieces of work done so far, writing or not, by database and by
/// whose work they were, each with how many and how long they took.
async fn work_by_whom(rig: &Rig) -> BTreeMap<String, (u64, f64)> {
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
async fn work_since(rig: &Rig, whom: BTreeMap<String, (u64, f64)>) -> BTreeMap<String, (u64, f64)> {
    let mut done = BTreeMap::new();
    for (who, (count, ms)) in work_by_whom(rig).await {
        let (was, was_ms) = whom.get(&who).copied().unwrap_or((0, 0.0));
        if count > was {
            done.insert(who, (count - was, ms - was_ms));
        }
    }
    done
}

/// What a card cost, with the pieces of work that were done for it by
/// whose they were, and its runs.
type Whole = (Cost, BTreeMap<String, (u64, f64)>, Vec<Ran>);

async fn whose_card(rig: &Rig, watching: &mut Watching, title: &str) -> Whole {
    let whom = work_by_whom(rig).await;
    let (cost, ran) = card(rig, watching, title).await;
    (cost, work_since(rig, whom).await, ran)
}

/// The pieces of work of `whose_card`, a line each: by database, by
/// whether they wrote and by whose, with how many and how long they took.
fn worked(done: &BTreeMap<String, (u64, f64)>) -> String {
    let line = |(who, (count, ms)): (&String, &(u64, f64))| format!("    {who}: {count}, {ms:.2} ms");
    done.iter().map(line).collect::<Vec<_>>().join("\n")
}

/// Every figure of the two cards compared, each under where it was worked.
fn came_to(at: [&str; 2], few: &Whole, many: &Whole) -> String {
    let said = |at, (cost, whose, _): &Whole| format!("  {at}: {cost:?}\n{}", worked(whose));
    format!("{}\n{}", said(at[0], few), said(at[1], many))
}

/// Cards added to the shop's board in a column, each a card nobody
/// does anything with there: their ids.
async fn many_in(rig: &Rig, column: &str, how_many: usize) -> Vec<String> {
    let mut ids = Vec::new();
    for n in 0..how_many {
        let card = json!({ "title": format!("Waits in {column}, {n}"), "status": column });
        ids.push(rig.send("/api/board/shop/items", card).await["id"].as_str().unwrap().to_string());
    }
    ids
}

/// How many of the databases' own steps reading what the card called
/// `title` cost, by round, takes (`GET /api/board/items/{id}/cost`).
async fn cost_read(rig: &Rig, watching: &Watching, title: &str) -> u64 {
    let board = rig.read("/api/board/shop").await;
    let card = board["items"].as_array().unwrap().iter().find(|card| card["title"] == title).cloned();
    let id = card.unwrap()["id"].as_str().unwrap().to_string();
    let before = watching.counts(rig);
    let cost = rig.read(&format!("/api/board/items/{id}/cost")).await;
    let steps = watching.counts(rig).since(&before).steps.values().sum();
    assert_eq!(cost["rounds"][0]["decided"]["came"], "passed", "{cost}");
    steps
}

#[tokio::test]
async fn what_a_card_costs_is_the_same_beside_three_cards_as_beside_two_hundred_and_fifty_three() {
    if crate::one_journal() {
        return;
    }
    let (rig, mut watching) = warmed(true).await;

    // Two waiting beside the one done: a card worked there is the fourth.
    many_in(&rig, "draft", 2).await;
    watching.rested(&rig).await;
    let few = whose_card(&rig, &mut watching, "Add a cart").await;
    // Then two hundred more waiting, and fifty done.
    many_in(&rig, "draft", 200).await;
    many_in(&rig, "done", 50).await;
    watching.rested(&rig).await;
    let many = whose_card(&rig, &mut watching, "Add a till").await;

    let counted = came_to(["on a board of four cards", "on one of 254"], &few, &many);
    println!("a card worked:\n{counted}");
    // What the factory does whichever card's moment it falls in is
    // counted apart (`Cost::own`): the cards added between the two bring
    // some ten keepings of handlers' places into the second card, and
    // where each falls goes by how the factory's work fell before it (a
    // card of the same board came to seven and to ten, and the two
    // windows came to 214 and 227 writes). Without it either card came to
    // 590 pieces of work and 204 writes in every run.
    println!("the runs that differ:\n{}", ran_apart(&few.2, &many.2));
    let (little, much) = (few.0.own(), many.0.own());
    let (little, much) = (&little, &much);
    let mut grew = Vec::new();
    // And what a card cost, read for one card, reads that card's turns
    // and history by their indexes and nothing of the cards beside it.
    let (cart, till) =
        (cost_read(&rig, &watching, "Add a cart").await, cost_read(&rig, &watching, "Add a till").await);
    println!("what a card cost, read: {cart} steps beside four cards and {till} beside 254");
    if till > cart + cart / 50 {
        grew.push(format!(
            "reading what a card cost: {cart} steps on a board of four cards and {till} on one of 254"
        ));
    }
    for ((figure, was), (_, now)) in little.figures().into_iter().zip(much.figures()) {
        // Frames are what was written to the log, which a board read whole
        // writes nothing to, and they move by where pages fall from one
        // card to the next: two single cards of the same board differed by
        // seven in a hundred once the runner kept less. What a
        // read of the board costs is held below, by the databases' steps.
        if figure == "frames" {
            continue;
        }
        // What a card's steps keep of what each was handed names the card
        // and its rows by their ids, which are longer on a board of 254:
        // a few bytes, of no read of the board.
        if figure == "decided" {
            continue;
        }
        // Played with gathering forced (`ways gathered`), a commit keeps
        // whatever was waiting as it was begun, so how many there are is
        // how the machine's work fell from one run to the next (the same
        // card came to 185 and to 196 on one board): what the card asked
        // for is the writes, and the databases' steps below, which hold.
        if figure == "commits" && journal::gathering_forced() {
            continue;
        }
        // The same, to the one: nothing of what is left moves from one
        // run to the next.
        if now != was {
            grew.push(format!("{figure}: {was} on a board of four cards and {now} on one of 254"));
        }
    }
    // Every step of a database's own is counted, so an index a level
    // deeper is a few more for each thing looked up in it: a board of 254
    // read whole once is some thousands.
    if much.steps > little.steps + little.steps / 50 {
        let (was, now) = (little.steps, much.steps);
        grew.push(format!(
            "the databases' own steps: {was} on a board of four cards and {now} on one of 254"
        ));
    }
    assert!(
        grew.is_empty(),
        "what a card costs is not the same with the cards beside it on its board:\n{}\n\nThe runs that differ, \
         by what they were runs of and what set them off:\n{}\n\nWhat was counted, with the pieces of work each \
         card asked for, by database, by whether they wrote and by whose they were:\n{counted}\n\nSomething \
         that reads the board whole for one card is where the time grew. Ask for one card by its id \
         (`Collections::one`), and for the cards of one column, or those that wait on others, by what they \
         say (`studio::column`).",
        grew.join("\n"),
        ran_apart(&few.2, &many.2),
    );
}

/// A table of the shop's own, nothing of the fleet's, whose rows each
/// name a card and are each written by a run of a behaviour of the
/// project's (as a table of a command's runs is, or of how long each card
/// took), with so many rows more in it.
async fn notes(rig: &Rig, from: usize, how_many: usize) {
    const NOTE: &str = "blueprint: note\npermissions: [records]\nparams:\n  title: { type: string }\nsteps:\n  kept:\n    do: record.add\n    with:\n      project: shop\n      collection: notes\n      fields: { title: \"${params.title}\", card: shop-1 }\n      declaring: { title: { type: text }, card: { type: record, of: board } }\n";
    for n in from..from + how_many {
        let body = json!({
            "source": NOTE, "project": "shop", "key": format!("note-{n}"),
            "params": { "title": format!("Note {n}") }, "wait": true,
        });
        let applied = rig.send("/api/apply", body).await;
        assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    }
}

/// The figure of `Figures` that a move is held to.
const STEPS: &str = "the databases' own steps";

/// Every figure one measurement came to, by what it is.
type Figures = BTreeMap<String, u64>;

/// What a card nobody works costs moved to done and back, in a factory at
/// rest before and after.
async fn moved(rig: &Rig, watching: &mut Watching, card: &str) -> Figures {
    let places = measured(rig, runner::PLACES_KEPT).await;
    let whom = work_by_whom(rig).await;
    let before = watching.counts(rig);
    move_card(rig, card, "done", None).await;
    move_card(rig, card, "draft", None).await;
    let spent = watching.rested(rig).await.since(&before);
    let whose = work_since(rig, whom).await;
    let mut figures = Figures::from([
        (STEPS.to_string(), spent.steps.values().sum()),
        ("pieces of work".into(), spent.done),
        ("writes".into(), spent.writes),
        ("commits".into(), spent.commits),
        ("frames".into(), spent.frames),
        ("handlers' places kept".into(), measured(rig, runner::PLACES_KEPT).await - places),
        ("times the test looked again".into(), spent.again),
        ("steps of those looks, taken out".into(), spent.looks),
    ]);
    figures.extend(spent.steps.into_iter().map(|(journal, steps)| (format!("{STEPS}, in {journal}"), steps)));
    figures.extend(whose.into_iter().map(|(who, (count, _))| (format!("pieces of work, {who}"), count)));
    figures
}

/// The same of each of `cards`, one after another: a side's measurements.
async fn each_moved(rig: &Rig, watching: &mut Watching, cards: &[String]) -> Vec<Figures> {
    let mut side = Vec::new();
    for card in cards {
        side.push(moved(rig, watching, card).await);
    }
    side
}

/// The middle of the steps a side's measurements came to.
fn middle(side: &[Figures]) -> u64 {
    let mut steps: Vec<u64> = side.iter().map(|one| one[STEPS]).collect();
    steps.sort_unstable();
    steps[steps.len() / 2]
}

/// A side's measurements in the order they were made, a line a figure.
fn measurements(side: &[Figures]) -> String {
    let line = |name: &String| {
        let each: Vec<String> = side.iter().map(|one| one.get(name).unwrap_or(&0).to_string()).collect();
        format!("    {name}: {}", each.join(", "))
    };
    let names: BTreeSet<&String> = side.iter().flat_map(BTreeMap::keys).collect();
    names.into_iter().map(line).collect::<Vec<_>>().join("\n")
}

#[tokio::test]
async fn what_a_card_costs_is_the_same_beside_a_table_of_three_rows_as_beside_one_of_sixty() {
    if crate::one_journal() {
        return;
    }
    let (rig, mut watching) = warmed(true).await;

    // Another table of the project, of three rows and then of sixty, each
    // written by a run: a card's journey reads none of it, and none of
    // the runs that wrote it.
    // And a card nobody works, moved and moved back: what one move costs,
    // where everything a move does is nearly all of what is counted. It is
    // measured five times a side and the middle figures are compared: what
    // reads the table does so all five times, and the factory's own work
    // that falls into one or two of them moves no middle. Each time it is a
    // card not moved before, so that neither side's has more moves behind it.
    let waits = many_in(&rig, "draft", 10).await;
    notes(&rig, 0, 3).await;
    watching.rested(&rig).await;
    let few = whose_card(&rig, &mut watching, "Add a cart").await;
    let few_moved = each_moved(&rig, &mut watching, &waits[..5]).await;
    notes(&rig, 3, 57).await;
    watching.rested(&rig).await;
    let many = whose_card(&rig, &mut watching, "Add a till").await;
    let many_moved = each_moved(&rig, &mut watching, &waits[5..]).await;
    let (little, much) = (measurements(&few_moved), measurements(&many_moved));
    let counted = format!("  beside three rows:\n{little}\n  beside sixty:\n{much}");
    let (was, now) = (middle(&few_moved), middle(&many_moved));
    println!("a card moved and moved back: {was} steps beside three rows, {now} beside sixty\n{counted}");
    assert!(
        now <= was + was / 50,
        "a move costs more the more rows another table of its project has: the databases' own steps of \
         a card moved and moved back were {was} beside a table of three rows and {now} beside one of sixty, \
         the middle of five each. What each of the five came to, in order:\n{counted}\nA figure higher in all \
         five beside sixty is where a move reads more; one higher in one or two is the factory's own work \
         that fell there."
    );
    let counted = came_to(["beside three rows", "beside sixty"], &few, &many);
    println!("a card worked:\n{counted}");
    let (was, now) = (few.0.steps, many.0.steps);
    assert!(
        now <= was + was / 50,
        "what a card costs grows with the rows of another table of its project: the databases' own steps \
         were {was} beside a table of three rows and {now} beside one of sixty. Something that reads that \
         table, or the runs that wrote it, whole on every move is where they grew. What was counted, with the \
         pieces of work by whose they were:\n{counted}"
    );
}

/// A row of `segments` that runs a command in a card's round, before
/// its work is kept.
fn command() -> Value {
    json!({ "title": "Check", "stage": "work", "order": 15, "does": "std/run",
        "command": crate::standin::line(&["say", "ok"]) })
}

/// A row of `segments` that lays a second review of two seats, both of
/// which have to approve, after the usual one.
fn council() -> Value {
    json!({ "title": "Second look", "stage": "review", "order": 15, "does": "std/review", "seats": 2, "needed": 2 })
}

/// What `[card]` of `build-budget.toml` allows, by name.
fn budget() -> BTreeMap<String, u64> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../build-budget.toml");
    let text = std::fs::read_to_string(&path).unwrap();
    let mut within = false;
    let mut allowed = BTreeMap::new();
    for line in text.lines().map(str::trim) {
        if line.starts_with('#') {
            continue;
        } else if line.starts_with('[') {
            within = line == "[card]";
        } else if within && let Some((key, value)) = line.split_once('=') {
            let value = value.split('#').next().unwrap_or_default().trim();
            allowed.insert(key.trim().to_string(), value.parse().expect("a whole number in [card]"));
        }
    }
    allowed
}

#[tokio::test]
async fn what_a_card_costs_the_factory_is_held_to_its_budget() {
    if crate::one_journal() {
        return;
    }
    let (rig, mut watching) = warmed(false).await;
    let mut costs = Vec::new();
    costs.push(("plain", "worked, reviewed and merged", whose_card(&rig, &mut watching, "Add a cart").await));
    add_row(&rig, "segments", command()).await;
    watching.rested(&rig).await;
    costs.push((
        "command",
        "with a command laid into its round",
        whose_card(&rig, &mut watching, "Add a till").await,
    ));
    remove_row(&rig, "segments", "Check").await;
    add_row(&rig, "segments", council()).await;
    watching.rested(&rig).await;
    let after = whose_card(&rig, &mut watching, "Add a receipt").await;
    costs.push(("council", "with a second review of two seats laid in", after));
    // Reviewed by the behaviour that ships as the review (every card above
    // was too), named by its version: held to figures of its own.
    remove_row(&rig, "segments", "Second look").await;
    change(&rig, "stages", "review", json!({ "review": "std/review@12" })).await;
    watching.rested(&rig).await;
    let behaved = whose_card(&rig, &mut watching, "Add a shelf").await;
    costs.push(("behaved", "reviewed by the blueprint `std/review@12`", behaved));

    let allowed = budget();
    let mut over = Vec::new();
    for (kind, what, (cost, whose, ran)) in &costs {
        let bytes = cost.frames * FRAME_BYTES;
        println!("a card {what} ({kind}): {cost:?}, {bytes} bytes to the project's log");
        let runs = ran_by_kind(ran);
        println!("  its runs, by what they were of and what set them off:\n{runs}");
        println!(
            "  of what its steps were decided as, {} bytes kept, {} a run",
            cost.decided,
            cost.decided / cost.runs.max(1)
        );
        // Every piece of work, reading or writing, by whose it was: a card that came to a few more than
        // usual says whose they were, where the writes alone said nothing (thirteen reads more, once).
        let whose = worked(whose);
        println!("  pieces of work, by database, by whether they wrote and by whose:\n{whose}");
        // What the factory does whichever card's moment it falls in is
        // counted apart (`Cost::own`), as beside many cards: with it a
        // card's writes came to as many as seven more or fewer from one
        // run to the next, and without it the same in every run.
        // What the runner says of its own steps and runs is half of what
        // a card says, and is passed on to whoever follows and kept only
        // where a text could be owed it (`runner::owed`): no text of the
        // fleet is, so a card keeps none of it (card 510).
        if cost.stored_own > 0 {
            over.push(format!(
                "a card {what} kept {} events on topics the runner says of its own steps and runs \
                 (`runner::PASSED_ON`), which are passed on and kept only where a text could be owed them \
                 (`runner::owed`): something the fleet runs has come to hear them, or to look as if it could",
                cost.stored_own
            ));
        }
        for (figure, now) in cost.own().figures() {
            let key = format!("{kind}_{figure}");
            let most = *allowed
                .get(&key)
                .unwrap_or_else(|| panic!("build-budget.toml says nothing of `{key}` in [card]"));
            if now > most {
                over.push(format!(
                    "a card {what} came to {now} {figure} where it may come to {most} ({}% more; `{key}` in \
                     [card] of build-budget.toml). Its pieces of work, by database, by whether they wrote and by whose: \
                     \n{whose}\nIts runs, by what they were of and what set them off:\n{runs}",
                    (now - most) * 100 / most.max(1)
                ));
            }
        }
    }
    assert!(
        over.is_empty(),
        "what a card costs has grown:\n{}\n\nFind what grew before anything else: run this test with \
         `--nocapture` before the change and after it, and read what each kind of card came to and which \
         crate's writes grew; `docs/build-times.md` (*What one card costs*, *What a card is held to*) says \
         how a card was measured whole and where its writes went. Raise the figure only for something worth \
         having, and say beside it in build-budget.toml what that was and why it is worth what it costs.",
        over.join("\n")
    );
}
