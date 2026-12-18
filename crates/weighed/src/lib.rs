//! What a factory takes on disk (card 1629, `docs/working/storage.md`, decision 0053): counted when somebody
//! asks, never on a timer and never by watching, as one whole count of every project's folder, what the factory
//! keeps for each and its own data folder ([`walked`]), each byte once and in one line (`kernel::storage`).
//!
//! The last whole count is kept in the factory's journal with when it began and ended, in the write that says it
//! was counted (`storage.counted`), so that it is read with its age after a start. A count cut before its end keeps
//! nothing, and the last stays with its age. A count asked within the floor the settings say of the last is
//! answered by the last, and one asked while another walks waits for it and is answered by it: nobody keeps the
//! disk walking. A run that ends marks its project as changed since ([`Weighed::follow_runs`]), which walks nothing.
//!
//! Nothing here deletes: what Free up space would free is held (decision 0053).

mod walked;

pub mod events;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use journal::Journal;
use kernel::storage::{COUNTED, COUNTED_KEY, Count, Line, SETTINGS, SETTINGS_KEY, Settings};
use kernel::{Error, Principal, Result, Source};
use projects::Projects;
use serde_json::{Value, json};

use crate::walked::{Asked, Known, Root};

/// The counts of a factory, and what keeps them.
#[derive(Clone)]
pub struct Weighed {
    inner: Arc<Inner>,
}

struct Inner {
    journal: Journal,
    projects: Projects,
    data: PathBuf,
    /// When this daemon began keeping the counts: work may have run before it unseen.
    started: i64,
    /// Held by the count that walks: one at a time.
    counting: tokio::sync::Mutex<()>,
    /// When a run of each project last ended, as heard.
    ran: Mutex<HashMap<String, i64>>,
    /// Said as the daemon stops: a walk under way ends and keeps nothing.
    cut: Arc<AtomicBool>,
}

/// What a count asked came to: the count, and whether it walked or was answered by the last.
pub struct Counted {
    pub count: Count,
    pub walked: bool,
}

impl Weighed {
    pub fn new(journal: Journal, projects: Projects, data: PathBuf) -> Weighed {
        let started = journal.now_ms();
        let inner = Inner {
            journal,
            projects,
            data,
            started,
            counting: tokio::sync::Mutex::new(()),
            ran: Mutex::default(),
            cut: Arc::default(),
        };
        Weighed { inner: Arc::new(inner) }
    }

    /// The factory's settings of its counts, each default where nobody said otherwise.
    pub async fn settings(&self) -> Settings {
        let kept = self.inner.journal.kv_get(SETTINGS, SETTINGS_KEY).await.ok().flatten();
        kept.and_then(|kept| serde_json::from_value(kept).ok()).unwrap_or_default()
    }

    /// Changes the settings as `who` says, in the write that says so (`storage.set`): the factory's owner's, or
    /// whoever manages it.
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

    /// Whether work ran in `project` since `count` began: none where that is not known, since the count is from
    /// before this daemon began keeping what ended.
    pub fn changed(&self, project: &str, count: &Count) -> Option<bool> {
        let ran = self.inner.ran.lock().expect("weighed lock").get(project).copied();
        match ran {
            Some(at) if at >= count.began => Some(true),
            _ if count.began < self.inner.started => None,
            _ => Some(false),
        }
    }

    /// Counts the whole factory as `who` asks, or answers with the last where it ended within the floor: one
    /// count at a time, a second asker waiting for the first and answered by it.
    pub async fn count(&self, who: &Principal) -> Result<Counted> {
        who.require("projects:read")?;
        let _alone = self.inner.counting.lock().await;
        let settings = self.settings().await;
        let now = self.inner.journal.now_ms();
        if let Some(last) = self.last().await {
            let floor = i64::try_from(settings.floor_seconds).unwrap_or(i64::MAX).saturating_mul(1000);
            if now < last.ended.saturating_add(floor) {
                return Ok(Counted { count: last, walked: false });
            }
        }
        let roots: Vec<Root> = self
            .inner
            .projects
            .list()
            .await?
            .into_iter()
            .map(|project| Root {
                place: self.inner.projects.place_of(&project.id),
                dir: PathBuf::from(&project.path),
                id: project.id,
            })
            .collect();
        let known = self.known().await?;
        let (data, cut, projects) =
            (self.inner.data.clone(), self.inner.cut.clone(), self.inner.projects.clone());
        let journal = self.inner.journal.clone();
        let walked = tokio::task::spawn_blocking(move || {
            let mut folders: Vec<PathBuf> =
                roots.iter().flat_map(|root| [root.dir.clone(), root.place.clone()]).collect();
            folders.push(data.clone());
            let disks: HashMap<PathBuf, String> =
                hosting::rooms(&folders).into_iter().map(|(path, room)| (path, room.mount)).collect();
            let private = move |project: &str, path: &str| projects.takes_to_read(project, path).is_some();
            let asked = Asked {
                data: &data,
                roots: &roots,
                known: &known,
                built: &settings.built,
                private: &private,
                disks: &disks,
                cut: &cut,
            };
            let began = std::time::Instant::now();
            let count = walked::count(&asked, now);
            count.map(|mut count| {
                count.took_ms = began.elapsed().as_millis() as u64;
                count.ended = now + i64::try_from(count.took_ms).unwrap_or(i64::MAX);
                count
            })
        })
        .await
        .map_err(|err| Error::internal(format!("the count could not be finished: {err}")))?;
        let Some(count) = walked else {
            journal.measure("storage.count", &[], 0.0, false);
            return Err(Error::unavailable(
                "the count was cut as the factory stops, and the last one stays as it was: ask again once it is up",
            ));
        };
        journal.measure("storage.count", &[], count.took_ms as f64, true);
        let text = serde_json::to_string(&count).map_err(|err| Error::internal(err.to_string()))?;
        let said = json!({
            "began": count.began, "ended": count.ended, "took_ms": count.took_ms,
            "projects": count.projects.len(), "by": who.actor(),
        });
        let source = Source::actor(who.actor());
        journal
            .write(move |writing| {
                put(writing.transaction(), COUNTED, COUNTED_KEY, &text)?;
                writing.say("storage.counted", source, said)?;
                Ok(())
            })
            .await?;
        Ok(Counted { count, walked: true })
    }

    /// Whose each thing of the data folder is, read from the rows that say so before the walk: the projects'
    /// journals, what is attached to records and posted in channels, and the Trash's entries.
    async fn known(&self) -> Result<Known> {
        let factory = self.inner.journal.clone();
        let mut known = factory
            .db()
            .call(|connection| {
                let mut known = Known::default();
                if has(connection, "journals")? {
                    let mut statement = connection.prepare("SELECT file, project FROM journals")?;
                    for row in statement.query_map([], |row| Ok((row.get::<_, String>(0)?, row.get(1)?)))? {
                        let (file, project) = row?;
                        known.journals.insert(file, project);
                    }
                }
                if has(connection, "attachments")? && has(connection, "channels")? {
                    // Posted in a channel kept to its members, or a conversation, is kept from whoever is not in it.
                    let mut statement = connection.prepare(
                        "SELECT a.id, c.project, coalesce(c.kept, 0) OR coalesce(c.conversation, 0)
                         FROM attachments a LEFT JOIN channels c ON c.id = a.channel",
                    )?;
                    let rows = statement.query_map([], |row| {
                        Ok((
                            row.get::<_, String>(0)?,
                            row.get::<_, Option<String>>(1)?,
                            row.get::<_, bool>(2)?,
                        ))
                    })?;
                    for row in rows {
                        let (id, project, kept) = row?;
                        known.attached.insert(id, (whose(project), kept, Line::Posted));
                    }
                }
                Ok(known)
            })
            .await?;
        for journal in factory.every_records() {
            let (attached, trashed) = journal
                .db()
                .call(|connection| {
                    let mut attached = Vec::new();
                    if has(connection, "record_attachments")? && has(connection, "collections")? {
                        // Attached to a row of a private table is kept from whoever may not read it.
                        let mut statement = connection.prepare(
                            "SELECT a.id, a.project, c.reads IS NOT NULL
                             FROM record_attachments a
                             LEFT JOIN records r ON r.id = a.record
                             LEFT JOIN collections c ON c.project = r.project AND c.name = r.collection",
                        )?;
                        let rows = statement.query_map([], |row| {
                            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?, row.get::<_, bool>(2)?))
                        })?;
                        attached = rows.collect::<rusqlite::Result<Vec<_>>>()?;
                    }
                    let mut trashed = Vec::new();
                    if has(connection, "trash")? {
                        let mut statement =
                            connection.prepare("SELECT id, project, reads IS NOT NULL FROM trash")?;
                        let rows = statement.query_map([], |row| {
                            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?, row.get::<_, bool>(2)?))
                        })?;
                        trashed = rows.collect::<rusqlite::Result<Vec<_>>>()?;
                    }
                    Ok((attached, trashed))
                })
                .await?;
            for (id, project, kept) in attached {
                known.attached.insert(id, (whose(Some(project)), kept, Line::Attached));
            }
            for (id, project, kept) in trashed {
                known.trashed.insert(id, (whose(Some(project)), kept));
            }
        }
        Ok(known)
    }

    /// Marks each project a run of which ends as changed since its count, as it is heard: nothing is walked.
    pub async fn follow_runs(self, engine: runner::Engine) {
        let journal = self.inner.journal.clone();
        let mut follow = journal.follow_every(journal.now(), "run.finished");
        while let Ok(heard) = follow.next_or_behind().await {
            let Some(event) = heard else {
                // Fallen behind what was said: every project may have changed.
                let now = journal.now_ms();
                for project in self.inner.projects.list().await.unwrap_or_default() {
                    self.ran(&project.id, now);
                }
                continue;
            };
            let Some(instance) = &event.source.instance else { continue };
            if let Ok(info) = engine.process(instance).await
                && let Some(project) = info.project
            {
                self.ran(&project, event.ts);
            }
        }
    }

    fn ran(&self, project: &str, at: i64) {
        let mut ran = self.inner.ran.lock().expect("weighed lock");
        let had = ran.entry(project.to_string()).or_insert(at);
        *had = (*had).max(at);
    }

    /// Said as the daemon stops: a walk under way ends where it is, and keeps nothing.
    pub fn cut(&self) {
        self.inner.cut.store(true, Ordering::SeqCst);
    }
}

/// A project's id as rows say it; none for what is the factory's own (`@`, or none said).
fn whose(project: Option<String>) -> Option<String> {
    project.filter(|project| !project.is_empty() && project != kernel::place::FACTORY)
}

fn has(connection: &rusqlite::Connection, table: &str) -> rusqlite::Result<bool> {
    connection.query_row(
        "SELECT count(*) > 0 FROM sqlite_master WHERE type = 'table' AND name = ?1",
        [table],
        |row| row.get(0),
    )
}

fn put(connection: &rusqlite::Connection, namespace: &str, key: &str, text: &str) -> rusqlite::Result<usize> {
    connection.execute(
        "INSERT INTO kv (namespace, key, value) VALUES (?1, ?2, ?3)
         ON CONFLICT (namespace, key) DO UPDATE SET value = excluded.value",
        [namespace, key, text],
    )
}

/// Each project's lines as `who` may read them: every line whole to whoever manages the factory; to anybody
/// else, what is kept from some readers taken out of its line and said once, as `kept`.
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
        lines.push((*line, shown));
    }
    let kept = match kept.bytes > 0 || kept.files > 0 {
        true => json!({ "bytes": kept.bytes, "files": kept.files, "says": "kept from you" }),
        false => Value::Null,
    };
    (lines, kept)
}
