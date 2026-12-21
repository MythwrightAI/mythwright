//! What a factory takes on disk (card 1629, `docs/working/storage.md`, decision 0053): counted when somebody
//! asks, never on a timer and never by watching, as one whole count of every project's folder, what the factory
//! keeps for each and its own data folder ([`walked`]), each byte once and in one line (`kernel::storage`).
//!
//! **Asking and walking are two things.** A walk is begun by an ask and goes on by itself to its end, whoever stays
//! for it: it is a task of its own, holding the one place a walk may be under way, and every ask while it walks is
//! answered by it. An ask within the floor the settings say of the last count, under the same names of build
//! output, is answered by the last and begins nothing.
//!
//! **What is kept.** The last whole count is kept in the factory's journal with when it began and when it ended,
//! after what it read and walked, in the write that says it was counted (`storage.counted`). A try that could not
//! read everything keeps nothing of what it found, says so (`storage.failed`), and is kept as the last try beside the
//! last count, which stays with its age. A count knows what it counted: each project by when it was made and its
//! folder, and the names it took as build output; the route serves none of it where they differ now.
//!
//! **Whose things are.** What is attached and what is in the Trash are said in bulk by the crates that keep them
//! (`talk`, `studio`), by their own rules of who reads what, and a project's private folders by `projects`, all
//! before the walk; nothing is asked of a database while it walks. A run that ends marks its project changed since
//! ([`Storage::follow_runs`]), which walks nothing. Nothing here deletes: freeing is held (decision 0053).

mod walked;

pub mod events;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use journal::Journal;
use kernel::storage::{COUNTED, COUNTED_KEY, Count, Heard, Line, SETTINGS, SETTINGS_KEY, Settings};
use kernel::{Error, Principal, Result, Source};
use projects::Projects;
use serde_json::{Value, json};
use tokio::sync::watch;

use crate::walked::{Asked, Known, Missed, Root};

/// What stands for every project where runs went by unheard (the follower fell behind): no project's id.
const EVERY: &str = "";

/// The key of the last try in [`COUNTED`], whether it came to a count or not.
const TRIED_KEY: &str = "tried";

/// How many instances are kept in memory at most, of those a run of which ended and of those whose project is known.
const MOST_KEPT: usize = 100_000;

/// The counts of a factory, and what keeps them.
#[derive(Clone)]
pub struct Storage {
    inner: Arc<Inner>,
}

/// How a walk ended, as every ask that waited for it is told.
type Ended = Option<std::result::Result<Count, Failed>>;

#[derive(Clone, Debug)]
enum Failed {
    /// Cut as the daemon stops.
    Cut,
    /// It could not read everything; the sentence says what.
    Incomplete(String),
    /// Something inside went wrong, in the error's own words: said only to whoever manages the factory, everybody
    /// else being told [`INSIDE`].
    Wrong(String),
}

struct Inner {
    journal: Journal,
    projects: Projects,
    data: PathBuf,
    /// When this daemon began keeping the counts: work may have run before it unseen.
    started: i64,
    /// The walk under way, if one is: what each ask while it walks waits on.
    walking: tokio::sync::Mutex<Option<Walking>>,
    /// When a run of each project last ended, as heard.
    ran: Mutex<HashMap<String, i64>>,
    /// Instances a run of which ended, with when, not yet known as a project's: heard in memory and asked of
    /// nothing, so that a run costs the factory nothing here; whose each is, is asked only as figures are read.
    ended: Mutex<Heard>,
    /// Whose each instance asked of was, kept: an instance's project never changes.
    whose: Mutex<HashMap<String, Option<String>>>,
    /// What says whose an instance is, as the runs are followed.
    engine: std::sync::OnceLock<runner::Engine>,
    /// Said as the daemon stops: a walk under way ends and keeps nothing.
    cut: Arc<AtomicBool>,
    /// What the last try could not read, handed from the walk to what keeps the try.
    unread: Mutex<Vec<String>>,
}

/// What a count asked came to: the count, and whether this ask began the walk that made it.
pub struct Counted {
    pub count: Count,
    pub walked: bool,
}

/// What an ask began: nothing, answered by the last count; or a walk, begun by it or under way already.
pub enum Begun {
    Last(Count),
    Walking(Walking),
    /// The last try, which came to no count within the floor: why.
    Tried(String),
}

/// A walk an ask waits on: begun by it, or under way already.
#[derive(Clone)]
pub struct Walking {
    pub project: watch::Receiver<Option<String>>,
    began: bool,
    ended: watch::Receiver<Ended>,
}

/// What a try that failed inside, not for the disk, is said as to anybody but whoever manages the factory: in
/// `storage.failed`, in the last try and in the refusal kept for the floor.
pub const INSIDE: &str = "something inside the factory failed while counting, so nothing of it is kept: whoever \
                          manages the factory is told what";

impl Begun {
    /// The count the ask is answered by, once its walk has ended; a failure inside said in its own words only to
    /// whoever manages the factory.
    pub async fn counted(self, who: &Principal) -> Result<Counted> {
        let (began, mut ended) = match self {
            Begun::Last(count) => return Ok(Counted { count, walked: false }),
            Begun::Tried(why) => return Err(Error::conflict(why)),
            Begun::Walking(Walking { began, ended, .. }) => (began, ended),
        };
        let done = ended.wait_for(Option::is_some).await.map_err(|_| {
            Error::unavailable("the count stopped before its end, and nothing of it is kept: ask again")
        })?;
        match done.clone().expect("waited for its end") {
            Ok(count) => Ok(Counted { count, walked: began }),
            Err(Failed::Cut) => Err(Error::unavailable(
                "the count was cut as the factory stops, and the last one stays as it was: ask again once it is up",
            )),
            Err(Failed::Incomplete(why)) => Err(Error::conflict(why)),
            Err(Failed::Wrong(why)) => match who.can("admin") {
                true => Err(Error::internal(why)),
                false => Err(Error::internal(INSIDE)),
            },
        }
    }
}

impl Storage {
    pub fn new(journal: Journal, projects: Projects, data: PathBuf) -> Storage {
        let started = journal.now_ms();
        let inner = Inner {
            journal,
            projects,
            data,
            started,
            walking: tokio::sync::Mutex::new(None),
            ran: Mutex::default(),
            ended: Mutex::new(Heard::of(MOST_KEPT)),
            whose: Mutex::default(),
            engine: std::sync::OnceLock::new(),
            cut: Arc::default(),
            unread: Mutex::default(),
        };
        Storage { inner: Arc::new(inner) }
    }

    /// The factory's settings of its counts, each default where nobody said otherwise.
    pub async fn settings(&self) -> Settings {
        let kept = self.inner.journal.kv_get(SETTINGS, SETTINGS_KEY).await.ok().flatten();
        kept.and_then(|kept| serde_json::from_value(kept).ok()).unwrap_or_default()
    }

    /// Changes the settings as `who` says, in the write that says so (`storage.set`): for whoever manages the factory.
    pub async fn set(
        &self,
        who: &Principal,
        built: Option<Vec<String>>,
        fresh: Option<u64>,
        floor: Option<u64>,
    ) -> Result<Settings> {
        who.require("admin")?;
        let now = self.settings().await.changed(built, fresh, floor).map_err(Error::invalid)?;
        let text = serde_json::to_string(&now).map_err(|err| Error::internal(err.to_string()))?;
        let said = json!({
            "built": now.built, "fresh_minutes": now.fresh_minutes, "floor_seconds": now.floor_seconds,
            "by": who.actor(),
        });
        let source = Source::actor(who.actor());
        self.inner
            .journal
            .write(move |writing| {
                put(writing.transaction(), SETTINGS, SETTINGS_KEY, &text)?;
                writing.say("storage.set", source, said)?;
                Ok(())
            })
            .await?;
        Ok(now)
    }

    /// The last whole count, if there was one.
    pub async fn last(&self) -> Option<Count> {
        let kept = self.inner.journal.kv_get(COUNTED, COUNTED_KEY).await.ok().flatten()?;
        serde_json::from_value(kept).ok()
    }

    /// The last try to count, whether it came to a count or not: when it began and ended, whether it was whole,
    /// and what it could not read.
    pub async fn tried(&self) -> Option<Value> {
        self.inner.journal.kv_get(COUNTED, TRIED_KEY).await.ok().flatten()
    }

    /// Whether work ran in `project` since `count` began: none where that is not known, since the count is from
    /// before this daemon began keeping what ended.
    pub fn changed(&self, project: &str, count: &Count) -> Option<bool> {
        let ran = {
            let ran = self.inner.ran.lock().expect("storage lock");
            ran.get(project).copied().max(ran.get(EVERY).copied())
        };
        match ran {
            Some(at) if at >= count.began => Some(true),
            _ if count.began < self.inner.started => None,
            _ => Some(false),
        }
    }

    /// Counts the whole factory as `who` asks, and answers once it is counted: see [`Storage::begin`].
    pub async fn count(&self, who: &Principal) -> Result<Counted> {
        self.begin(who).await?.counted(who).await
    }

    /// Begins a count as `who` asks, or finds what answers it: the walk under way, where one is; the last count,
    /// where it ended within the floor under the same names of build output; else a walk of its own, which goes on
    /// to its end whether or not anybody stays for it.
    pub async fn begin(&self, who: &Principal) -> Result<Begun> {
        who.require("projects:read")?;
        let mut walking = self.inner.walking.lock().await;
        // One that went with nothing said (it panicked) is under way no more: whoever waited was told so.
        if let Some(active) = walking.as_ref()
            && active.ended.borrow().is_none()
            && active.ended.has_changed().is_ok()
        {
            return Ok(Begun::Walking(Walking { began: false, ..active.clone() }));
        }
        let settings = self.settings().await;
        let floor = i64::try_from(settings.floor_seconds).unwrap_or(i64::MAX).saturating_mul(1000);
        let now = self.inner.journal.now_ms();
        let last = self.last().await.filter(|last| last.built == settings.built);
        if let Some(last) = last.as_ref().filter(|last| now < last.ended.saturating_add(floor)) {
            return Ok(Begun::Last(last.clone()));
        }
        // A try that came to no count within the floor answers too, so that nobody keeps the disk walking.
        if let Some(tried) = self.tried().await.filter(|tried| tried["whole"] == false) {
            let ended = tried["ended"].as_i64().unwrap_or(0);
            if now < ended.saturating_add(floor) {
                let why = tried["why"].as_str().unwrap_or("the last try to count came to no count");
                return Ok(Begun::Tried(why.to_string()));
            }
        }
        let (tell, ended) = watch::channel(None);
        let (progress, project) = watch::channel(None);
        let active = Walking { began: true, ended, project };
        *walking = Some(active.clone());
        let (storage, by) = (self.clone(), who.actor());
        tokio::spawn(async move {
            let came = storage.walk(settings, &by, progress).await;
            let _ = tell.send(Some(came));
        });
        Ok(Begun::Walking(active))
    }

    /// One walk, from the reads before it to the write that keeps what it came to. A try that came to no count, for
    /// whatever reason but the daemon stopping, is kept as the last try with why, and said (`storage.failed`).
    async fn walk(
        &self,
        settings: Settings,
        by: &str,
        progress: watch::Sender<Option<String>>,
    ) -> std::result::Result<Count, Failed> {
        let journal = self.inner.journal.clone();
        let began = journal.now_ms();
        let tried = self.attempt(settings, began, by, progress).await;
        let ended = journal.now_ms();
        // What is said and kept for everybody names no folder and none of an error's own words; the error's own
        // words are kept apart (`detail`), for whoever manages the factory.
        let (why, detail) = match &tried {
            Ok(_) | Err(Failed::Cut) => return tried,
            Err(Failed::Incomplete(why)) => (why.clone(), None),
            Err(Failed::Wrong(detail)) => (INSIDE.to_string(), Some(detail.clone())),
        };
        journal.measure("storage.count", &[], (ended - began) as f64, false);
        let unread = match &tried {
            Err(Failed::Incomplete(_)) => self.inner.unread.lock().expect("storage lock").clone(),
            _ => Vec::new(),
        };
        let kept =
            json!({ "began": began, "ended": ended, "whole": false, "why": why, "unread": unread, "detail": detail })
                .to_string();
        let said = json!({ "began": began, "ended": ended, "why": why, "by": by });
        let source = Source::actor(by.to_string());
        // Where even this cannot be written, the asker is still told why.
        let _ = journal
            .write(move |writing| {
                put(writing.transaction(), COUNTED, TRIED_KEY, &kept)?;
                writing.say("storage.failed", source, said)?;
                Ok(())
            })
            .await;
        tried
    }

    async fn attempt(
        &self,
        settings: Settings,
        began: i64,
        by: &str,
        progress: watch::Sender<Option<String>>,
    ) -> std::result::Result<Count, Failed> {
        let journal = self.inner.journal.clone();
        let wrong = |err: Error| Failed::Wrong(format!("the count could not be made: {err}"));
        let mut roots = Vec::new();
        for project in self.inner.projects.list().await.map_err(wrong)? {
            roots.push(Root {
                place: self.inner.projects.place_of(&project.id),
                dir: PathBuf::from(&project.path),
                made: project.created,
                private: self.inner.projects.kept_folders(&project.id),
                id: project.id,
            });
        }
        let known = self.known().await.map_err(wrong)?;
        let restricted = restricted(&roots, &known);
        let (data, cut) = (self.inner.data.clone(), self.inner.cut.clone());
        let built = settings.built.clone();
        let walked = tokio::task::spawn_blocking(move || {
            let mut folders: Vec<PathBuf> =
                roots.iter().flat_map(|root| [root.dir.clone(), root.place.clone()]).collect();
            folders.push(data.clone());
            let disks: HashMap<PathBuf, String> =
                hosting::rooms(&folders).into_iter().map(|(path, room)| (path, room.mount)).collect();
            let asked =
                Asked { data: &data, roots: &roots, known: &known, built: &built, disks: &disks, cut: &cut };
            walked::count(&asked, move |project| {
                progress.send_replace(Some(project.to_owned()));
            })
        })
        .await
        .map_err(|err| Failed::Wrong(format!("the count could not be finished: {err}")))?;
        // Its time is when it ended, after what it read and walked.
        let ended = journal.now_ms();
        let took_ms = u64::try_from(ended - began).unwrap_or(0);
        let mut count = match walked {
            Ok(count) => count,
            Err(Missed::Cut) => return Err(Failed::Cut),
            Err(Missed::Unread(unread)) => {
                let since = match self.last().await {
                    Some(last) => format!("the count from {} stays", kernel::storage::ago(ended, last.ended)),
                    None => "there are no figures until a count reads everything".to_string(),
                };
                let why = format!(
                    "the count could not read everything ({} folder{} could not be read), so nothing of it is kept and \
                     {since}",
                    unread.len(),
                    if unread.len() == 1 { "" } else { "s" },
                );
                *self.inner.unread.lock().expect("storage lock") = unread;
                return Err(Failed::Incomplete(why));
            }
        };
        (count.began, count.ended, count.took_ms) = (began, ended, took_ms);
        for (project, weighed) in count.projects.iter_mut() {
            weighed.restricted = restricted.get(project).copied().unwrap_or_default();
        }
        journal.measure("storage.count", &[], took_ms as f64, true);
        let text = serde_json::to_string(&count).map_err(|err| Failed::Wrong(err.to_string()))?;
        let tried = json!({ "began": began, "ended": ended, "whole": true }).to_string();
        let said = json!({ "began": began, "ended": ended, "took_ms": took_ms, "by": by });
        let source = Source::actor(by.to_string());
        journal
            .write(move |writing| {
                put(writing.transaction(), COUNTED, COUNTED_KEY, &text)?;
                put(writing.transaction(), COUNTED, TRIED_KEY, &tried)?;
                writing.say("storage.counted", source, said)?;
                Ok(())
            })
            .await
            .map_err(wrong)?;
        Ok(count)
    }

    /// What is kept from some readers in each project now, as the owning crates say it: to hold back the detail
    /// of a count where it was otherwise when counted.
    pub async fn restrictions_now(&self) -> Result<HashMap<String, u64>> {
        let mut roots = Vec::new();
        for project in self.inner.projects.list().await? {
            roots.push(Root {
                place: PathBuf::new(),
                dir: PathBuf::new(),
                made: project.created,
                private: self.inner.projects.kept_folders(&project.id),
                id: project.id,
            });
        }
        Ok(restricted(&roots, &self.known().await?))
    }

    /// Whose each thing of the data folder is, said in bulk by the crates that keep them, before the walk.
    async fn known(&self) -> Result<Known> {
        let journal = &self.inner.journal;
        let mut known = Known { journals: journal.project_files().into_iter().collect(), ..Known::default() };
        for whose in talk::attachments::whose(journal).await? {
            known.attached.insert(whose.id.clone(), (whose, Line::Posted));
        }
        for whose in studio::attaching::whose(journal).await? {
            known.attached.insert(whose.id.clone(), (whose, Line::Attached));
        }
        for whose in studio::trash::whose(journal).await? {
            known.trashed.insert(whose.id.clone(), whose);
        }
        Ok(known)
    }

    /// Hears each run that ends, keeping in memory which instance it was of and when: nothing is walked, written
    /// or read for it. Which project it was of is asked only as figures are read ([`Storage::settle`]).
    pub async fn follow_runs(self, engine: runner::Engine) {
        let _ = self.inner.engine.set(engine);
        let journal = self.inner.journal.clone();
        let mut follow = journal.follow_every(journal.now(), "run.finished");
        while let Ok(heard) = follow.next_or_behind().await {
            let Some(event) = heard else {
                // Fallen behind what was said: every project may have changed, and nothing is read to say which.
                self.ran(EVERY, journal.now_ms());
                continue;
            };
            let Some(instance) = &event.source.instance else { continue };
            self.inner.ended.lock().expect("storage lock").run(instance, event.ts);
        }
    }

    /// Says of each instance a run of which ended since this was last asked whose it is, and marks that project
    /// changed since: asked as figures are read, once for each instance, and never as a run ends.
    pub async fn settle(&self) {
        let (ended, any) = self.inner.ended.lock().expect("storage lock").taken();
        if let Some(at) = any {
            self.ran(EVERY, at);
        }
        let Some(engine) = self.inner.engine.get() else { return };
        for (instance, at) in ended {
            let known = self.inner.whose.lock().expect("storage lock").get(&instance).cloned();
            let project = match known {
                Some(project) => project,
                None => {
                    let project = engine.process(&instance).await.ok().and_then(|info| info.project);
                    let mut whose = self.inner.whose.lock().expect("storage lock");
                    // Kept for what is asked often; let go of whole where it grows past any factory's instances.
                    if whose.len() >= MOST_KEPT {
                        whose.clear();
                    }
                    whose.insert(instance, project.clone());
                    project
                }
            };
            if let Some(project) = project {
                self.ran(&project, at);
            }
        }
    }

    fn ran(&self, project: &str, at: i64) {
        let mut ran = self.inner.ran.lock().expect("storage lock");
        let had = ran.entry(project.to_string()).or_insert(at);
        *had = (*had).max(at);
    }

    /// Said as the daemon stops: a walk under way ends where it is, and keeps nothing.
    pub fn cut(&self) {
        self.inner.cut.store(true, Ordering::SeqCst);
    }
}

fn put(connection: &rusqlite::Connection, namespace: &str, key: &str, text: &str) -> rusqlite::Result<usize> {
    connection.execute(
        "INSERT INTO kv (namespace, key, value) VALUES (?1, ?2, ?3)
         ON CONFLICT (namespace, key) DO UPDATE SET value = excluded.value",
        [namespace, key, text],
    )
}

/// What is kept from some readers in each project, by the private folders and the kept things the owning crates said.
fn restricted(roots: &[Root], known: &Known) -> HashMap<String, u64> {
    let mut kept: HashMap<&str, Vec<&str>> = HashMap::new();
    let things = known.attached.values().map(|(whose, _)| whose).chain(known.trashed.values());
    for whose in things.filter(|whose| whose.kept) {
        if let Some(project) = &whose.project {
            kept.entry(project.as_str()).or_default().push(whose.id.as_str());
        }
    }
    roots
        .iter()
        .map(|root| {
            let ids = kept.get(root.id.as_str()).cloned().unwrap_or_default();
            (root.id.clone(), kernel::storage::restrictions(root.private.iter().map(String::as_str), ids))
        })
        .collect()
}

/// Each project's lines as `who` may read them: every line whole to whoever manages the factory; to anybody
/// else, what is kept from some readers taken out of its line and said once, as `kept`. A line with nothing left
/// in it is not listed: that it is there at all is something of what is kept.
pub fn as_read(
    weighed: &kernel::storage::Weighed,
    who: &Principal,
) -> (Vec<(Line, kernel::storage::Tally)>, Value) {
    let manages = who.can("admin");
    let mut lines = Vec::new();
    let mut kept = kernel::storage::Tally::default();
    for (line, tally) in &weighed.lines {
        let mut shown = *tally;
        if !manages && let Some(held) = weighed.kept.get(line) {
            shown.bytes -= held.bytes.min(shown.bytes);
            shown.files -= held.files.min(shown.files);
            kept.and(*held);
        }
        if shown.files > 0 {
            lines.push((*line, shown));
        }
    }
    let kept = match kept.files > 0 {
        true => json!({ "bytes": kept.bytes, "files": kept.files, "says": "kept from some readers" }),
        false => Value::Null,
    };
    (lines, kept)
}
