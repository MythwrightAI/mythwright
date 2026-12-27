//! Durable state of instances, runs and steps: the tables, the shapes
//! read from them, and what is asked of an instance's own row.
//!
//! Listings are in insertion order (`rowid`), not by timestamp: two rows made
//! in the same millisecond still have a definite order.
//!
//! Every transition is written before anything acts on it. After a crash the
//! rows are the truth: an instance that says `active` is brought back, a run
//! that says `running` is picked up where it stopped, and a step that says
//! `running` is resumed or re-run by its action's rules.

use crate::apart::of_process;
use crate::processes::ProcessFilter;
pub(crate) use crate::read::{
    INSTANCE_COLUMNS, INSTANCE_WRITTEN, RUN_COLUMNS, STEP_COLUMNS, collect, read_process, read_run, read_step,
};
use crate::schema::SCHEMA;
use crate::together::{Done, Say, said};
use behaviour::Labels;
use journal::{Db, Journal, Prepared, optional};
use kernel::{Cancel, Error, Fields, Principal, Result};
use rusqlite::{Connection, OptionalExtension, params};
use serde::Serialize;
use serde_json::Value;

macro_rules! status_enum {
    ($name:ident { $($variant:ident => $text:literal),+ $(,)? }) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
        #[serde(rename_all = "lowercase")]
        pub enum $name { $($variant),+ }

        impl $name {
            pub fn as_str(self) -> &'static str {
                match self { $(Self::$variant => $text),+ }
            }

            pub(crate) fn parse(text: &str) -> Self {
                match text {
                    $($text => Self::$variant,)+
                    // An unknown status is a row written by a newer build;
                    // treating it as failed is the conservative reading.
                    _ => Self::Failed,
                }
            }
        }
    };
}

status_enum!(InstanceStatus {
    Starting => "starting",
    Active => "active",
    Done => "done",
    Failed => "failed",
    Stopped => "stopped",
});

status_enum!(RunStatus {
    Running => "running",
    Ok => "ok",
    Failed => "failed",
    Cancelled => "cancelled",
});

status_enum!(StepStatus {
    Running => "running",
    Ok => "ok",
    Failed => "failed",
    Skipped => "skipped",
    Cancelled => "cancelled",
});

impl InstanceStatus {
    /// Whether the instance is still doing or holding something.
    pub fn is_live(self) -> bool {
        matches!(self, InstanceStatus::Starting | InstanceStatus::Active)
    }
}

impl StepStatus {
    pub fn is_settled(self) -> bool {
        self != StepStatus::Running
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct ProcessInfo {
    pub id: String,
    #[serde(rename = "blueprint")]
    pub behaviour: String,
    pub revision: String,
    #[serde(skip)]
    pub source: String,
    pub params: Fields,
    pub state: Fields,
    pub status: InstanceStatus,
    pub parent: Option<String>,
    /// Its name within its parent; re-applying a behaviour with the same key
    /// updates this instance rather than starting another.
    pub key: String,
    /// The instance this one is attached to, when it was started by `uses`.
    pub target: Option<String>,
    pub project: Option<String>,
    /// What all measured under it carries (a step's `labels:`), said as `measured`, apart from its labels.
    #[serde(rename = "measured")]
    pub labels: Labels,
    #[serde(skip)]
    pub principal: Principal,
    /// Things this instance owns that outlive its runs, e.g. services.
    pub holds: Vec<String>,
    pub error: Option<String>,
    pub created: i64,
    pub updated: i64,
    /// The definition to fall back to if the update in progress fails.
    #[serde(skip)]
    pub previous: Option<Definition>,
    /// How its text reads a handler or a wait that says no `scope`
    /// (`runner::whose`): `project` in one taken by a program that has
    /// the word; nothing in one from before, which hears the whole
    /// factory, as it did, until somebody applies it again.
    pub heard: Option<String>,
    /// The environment of its project's it was applied under, the empty
    /// text for none: its own for its life, written as it is made and
    /// never another afterwards, and its children's.
    #[serde(default)]
    pub environment: String,
    /// The instance that looks after it, where one does (a conductor):
    /// written as it is made, by what the runner is installed to ask, or
    /// taken over later ([`Store::supervise`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supervisor: Option<String>,
    /// What was decided of its failure, where it failed and that was
    /// decided ([`Store::decide`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decided: Option<String>,
    /// What a person added to its labels and took ([`Store::label`]).
    #[serde(default, skip_serializing_if = "crate::labelled::Labelled::is_empty")]
    pub labelled: crate::labelled::Labelled,
}

/// A behaviour's text, the params it was applied with, and who applied it.
#[derive(Clone, Debug, PartialEq, Serialize, serde::Deserialize)]
pub struct Definition {
    /// When authority changes, its restrictions change and revert in the same write.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub labels: Option<Labels>,
    pub revision: String,
    pub source: String,
    pub params: Fields,
    /// Whoever applied it. A definition kept before authority was recorded
    /// uses the authority of its instance.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub principal: Option<Principal>,
    /// The state to go back to with it, where going back to a definition
    /// is going back to its state too (`runner::carry`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<Fields>,
    /// In one kept to go back to: what the instance held and which
    /// instances there were when the update began, so that going back
    /// hands back whatever the update started since ([`Started`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<Started>,
    /// How it reads a handler or a wait that says no `scope`
    /// (`runner::whose`). `None` in one written down before the word
    /// `project` was there: it hears the whole factory, as it was meant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heard: Option<String>,
}

/// Where an instance stood as an update of it began: what tells what the
/// update started from what was there.
#[derive(Clone, Debug, PartialEq, Serialize, serde::Deserialize)]
pub struct Started {
    /// What it held.
    pub holds: Vec<String>,
    /// The newest instance there was, as the table counts them. A child of
    /// its that comes after was made by the update.
    pub newest: i64,
    /// What is under it was owed a look, for an apply somebody asked for
    /// before: gone back to, it is owed still. Written with the text the
    /// update took ([`Store::update_process_definition`]).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub below: bool,
}

/// One of the definitions an instance has been given.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Version {
    /// Counted from 1, in the order they were applied.
    pub version: u32,
    pub revision: String,
    pub source: String,
    pub params: Fields,
    /// Who applied it, as an actor and by name. Empty for one from before
    /// this was kept.
    pub by: String,
    pub by_name: String,
    pub applied: i64,
    /// `applied`, or `reverted` for an update that failed and was undone:
    /// the instance went back to the version before it.
    pub outcome: String,
    /// On whose authority it ran. For a version from before each apply
    /// took the authority of whoever asked, that is whoever applied the
    /// instance first, and need not be `by`.
    #[serde(skip)]
    pub principal: Option<Principal>,
}

fn principal_text(principal: &Principal) -> String {
    // What an instance runs with is never what is held only while
    // elevated: a dangerous act is a person's, done directly.
    serde_json::to_string(&principal.for_later()).unwrap_or_default()
}

/// Writes down a definition an instance was given, after the ones before
/// it, and says which version it is: the one that keeps the text the
/// instance runs from now (`instances.text`), which its own row then
/// leaves out. `held` is an instance of the project (the one named, and
/// the project it is to be of) that may keep the same text already, for
/// one being made: where the version that instance runs keeps, or names,
/// one that keeps that very text, compared whole and not by its
/// revision alone, this version names that one and keeps none of its own.
/// An instance of a behaviour is called by the behaviour and its version
/// (`std/review@12`): given another as its definition (somebody's own, or
/// what ships again), it is called by that one from then.
pub(crate) fn called_after(
    connection: &rusqlite::Connection,
    id: &str,
    source: &str,
) -> rusqlite::Result<()> {
    if let Some((name, version)) = behaviour::of_source(source) {
        connection.execute_kept(
            "UPDATE instances SET behaviour = ?2 WHERE id = ?1",
            params![id, behaviour::named(name, version)],
        )?;
    }
    Ok(())
}

pub(crate) fn record_version(
    connection: &Connection,
    process: &str,
    held: Option<(&str, Option<&str>)>,
    definition: &Definition,
    now: i64,
) -> rusqlite::Result<i64> {
    let by = definition.principal.as_ref();
    let (candidate, project) = held.unzip();
    connection.query_row_kept(
        "INSERT INTO instance_versions
             (instance, version, revision, source, params, actor, actor_name, applied, principal, held_by, held_at)
         SELECT ?1, (SELECT coalesce(max(version), 0) + 1 FROM instance_versions WHERE instance = ?1), ?2,
                CASE WHEN keeper.instance IS NULL THEN ?3 ELSE '' END, ?4, ?5, ?6, ?7, ?8,
                keeper.instance, keeper.version
         FROM (SELECT 1) LEFT JOIN (
             SELECT kept.instance, kept.version
             FROM instances whose
             JOIN instance_versions runs ON runs.instance = whose.id AND runs.version = whose.text
             JOIN instance_versions kept ON kept.instance = coalesce(runs.held_by, runs.instance)
                                        AND kept.version = coalesce(runs.held_at, runs.version)
             WHERE whose.id = ?9 AND whose.revision = ?2 AND coalesce(whose.project, '') = coalesce(?10, '')
               AND kept.held_by IS NULL AND kept.source = ?3 AND ?3 <> '') keeper
         RETURNING version",
        params![
            process,
            definition.revision,
            definition.source,
            Value::Object(definition.params.clone()).to_string(),
            by.map(Principal::actor).unwrap_or_default(),
            by.map(|by| by.name.clone()).unwrap_or_default(),
            now,
            by.map(principal_text),
            candidate,
            project.flatten(),
        ],
        |row| row.get(0),
    )
}

#[derive(Clone, Debug, Serialize)]
pub struct RunInfo {
    pub id: String,
    pub instance: String,
    /// `main`, `on.<handler>`, or `on_update`.
    pub flow: String,
    pub revision: String,
    pub status: RunStatus,
    /// The event that fired the handler; `null` for the main flow.
    pub event: Value,
    pub outputs: Value,
    pub error: Option<String>,
    pub started: i64,
    pub finished: Option<i64>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub steps: Vec<StepInfo>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub archived: Option<crate::archive::Archived>,
    /// What of it the journal refuses to keep, while it is asked again:
    /// said by the conductor that runs it, and in no row.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unwritten: Option<crate::unwritten::Unwritten>,
}

#[derive(Clone, Debug, Serialize)]
pub struct StepInfo {
    pub run: String,
    pub step: String,
    pub status: StepStatus,
    pub attempt: u32,
    /// Failed, but the run was allowed to carry on.
    pub tolerated: bool,
    pub output: Value,
    pub error: Option<String>,
    #[serde(skip)]
    pub saved: Value,
    pub started: i64,
    pub finished: Option<i64>,
    /// What a behaviour decided the step as (its key, action and
    /// arguments), where it was one of a behaviour's decisions (`asked`):
    /// what it is taken up as after a stop. None for a text's step.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decided: Option<Value>,
}

/// What each reading of one instance's or run's row is measured as that
/// is asked for want of it being in hand (its parent, whose it is, or the
/// behaviour it runs), by what was read (`kind`: `parent`, `project`,
/// `run`, and `behaviour`, read by the keeper of a record's history in
/// each journal in turn: `studio::through`). Whoever asks looks
/// in hand first, so whether one is read goes by whether the instance had
/// been let go of in that moment, as it ends: what one piece of work cost
/// the factory is read without them (`costed.rs` in the API suite).
pub const LOOKED_UP: &str = "instance.looked_up";

/// The behaviour an instance runs, by the name it was made with, read
/// from its row in `db`: nothing where `db` keeps no row of it, or keeps
/// no instances at all. It makes nothing and opens no store, so that
/// what reads it with no runner in hand (a record's history,
/// `studio::through`) may ask it of any journal's database.
pub async fn behaviour_kept(db: &Db, id: &str) -> Option<String> {
    let id = id.to_string();
    let read = db.call(move |connection| {
        optional(
            connection
                .query_row_kept("SELECT behaviour FROM instances WHERE id = ?1", [&id], |row| row.get(0)),
        )
    });
    read.await.ok().flatten()
}

#[derive(Clone)]
pub struct Store {
    pub(crate) db: Db,
    /// For what is written and said as one write (`together`).
    pub(crate) journal: Journal,
    /// Which instance was last made with each text, by project.
    holders: crate::holders::Holders,
}

impl Store {
    pub async fn open(journal: &Journal) -> Result<Store> {
        let db = journal.db().clone();
        // Under `conductor`, the runner crate's name when they were made: every journal knows its
        // steps by it (`contract/steps.txt`), so it stays now the crate is `runner`.
        db.migrate("conductor", SCHEMA).await?;
        // What a journal from before still has that nothing reads, where
        // taking it away is nothing.
        db.call(|connection| crate::schema::shed(connection)).await?;
        Ok(Store { db, journal: journal.clone(), holders: Default::default() })
    }

    /// Writes a new instance down and says that it started (`says`), as
    /// one write, and says whether it did. One asked for under an
    /// instance of another project is refused, and nothing is written.
    ///
    /// `under` is what is cancelled when the instance it is started under
    /// stops. It is looked at here, on the database's own thread, where
    /// work is done in the order it was asked for: whoever stops an
    /// instance cancels first and counts its children afterwards, so a
    /// child is either written down before the count and stopped with the
    /// rest, or comes after the cancelling and is not written down at all.
    /// Looked at anywhere else, one could be written down between the two
    /// and go on with nothing above it.
    pub async fn insert_process(
        &self,
        info: ProcessInfo,
        under: Option<Cancel>,
        says: Vec<Say>,
    ) -> Result<bool> {
        let (project, revision, id) = (info.project.clone(), info.revision.clone(), info.id.clone());
        let holder = self.holders.of(project.as_deref(), &revision);
        let wrote = self
            .journal
            .write(move |writing| {
                let connection = writing.transaction();
                if under.as_ref().is_some_and(Cancel::is_cancelled) {
                    return Ok(Ok(false));
                }
                // A tree of instances never spans two projects: what is
                // started under something is of its project. Asked here,
                // of the parent's own row, since everything that tells
                // rows apart by project rests on it (`crate::apart`).
                if let Some(parent) = &info.parent {
                    let of: Option<String> = optional(connection.query_row_kept(
                        &format!("SELECT {} WHERE EXISTS (SELECT 1 FROM instances WHERE id = ?1)", of_process(1)),
                        [parent],
                        |row| row.get(0),
                    ))?;
                    if let Some(of) = of.filter(|of| *of != crate::apart::said(info.project.as_deref())) {
                        return Ok(Err(spans(&info, &of)));
                    }
                }
                // Its first version is what it starts with.
                let first = Definition {
                    labels: None,
                    revision: info.revision.clone(),
                    source: info.source.clone(),
                    params: info.params.clone(),
                    principal: Some(info.principal.clone()),
                    state: None,
                    before: None,
                    heard: info.heard.clone(),
                };
                let held = holder.as_deref().map(|holder| (holder, info.project.as_deref()));
                let text = record_version(connection, &info.id, held, &first, info.created)?;
                connection.execute_kept(
                    &format!(
                        "INSERT INTO instances ({INSTANCE_WRITTEN})
                         VALUES (?1, ?2, ?3, '', ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, NULL, ?16, ?17, ?18, ?19, ?20)"
                    ),
                    params![
                        info.id,
                        info.behaviour,
                        info.revision,
                        Value::Object(info.params).to_string(),
                        Value::Object(info.state).to_string(),
                        info.status.as_str(),
                        info.parent,
                        info.key,
                        info.target,
                        info.project,
                        principal_text(&info.principal),
                        serde_json::to_string(&info.holds).unwrap_or_default(),
                        info.error,
                        info.created,
                        info.updated,
                        serde_json::to_string(&info.labels).unwrap_or_default(),
                        info.heard,
                        text,
                        info.environment,
                        info.supervisor,
                    ],
                )?;
                said(writing, &says)?;
                Ok(Ok(true))
            })
            .await?;
        if matches!(wrote.0, Ok(true)) {
            self.holders.made(project.as_deref(), &revision, &id);
        }
        wrote.0.map_err(Error::invalid)
    }

    pub async fn process(&self, id: &str) -> Result<Option<ProcessInfo>> {
        let id = id.to_string();
        self.db
            .call(move |connection| {
                optional(connection.query_row_kept(
                    &format!("SELECT {INSTANCE_COLUMNS} FROM instances WHERE id = ?1"),
                    [&id],
                    read_process,
                ))
            })
            .await
    }

    /// The last instance started under `parent` by that name, alive or
    /// not.
    pub async fn last_process_by_key(&self, parent: &str, key: &str) -> Result<Option<ProcessInfo>> {
        let (parent, key) = (parent.to_string(), key.to_string());
        self.db
            .call(move |connection| {
                optional(connection.query_row_kept(
                    &format!(
                        "SELECT {INSTANCE_COLUMNS} FROM instances WHERE key = ?1 AND parent = ?2
                         ORDER BY rowid DESC LIMIT 1"
                    ),
                    params![key, parent],
                    read_process,
                ))
            })
            .await
    }

    /// The last instance started under `parent` by that name that is
    /// over, whatever was started by that name since.
    pub async fn last_over_by_key(&self, parent: &str, key: &str) -> Result<Option<ProcessInfo>> {
        let (parent, key) = (parent.to_string(), key.to_string());
        self.db
            .call(move |connection| {
                optional(connection.query_row_kept(
                    &format!(
                        "SELECT {INSTANCE_COLUMNS} FROM instances
                         WHERE key = ?1 AND parent = ?2 AND status NOT IN ('starting', 'active')
                         ORDER BY rowid DESC LIMIT 1"
                    ),
                    params![key, parent],
                    read_process,
                ))
            })
            .await
    }

    /// The live instance called `key`: among a parent's children, or, for
    /// one with no parent, among those applied for the same project. Two
    /// projects may each have a `fleet`; they are not the same fleet.
    /// One with no parent is looked for among what is alive of its own
    /// project, and nothing of another's is read.
    pub async fn live_process_by_key(
        &self,
        parent: Option<&str>,
        key: &str,
        project: Option<&str>,
    ) -> Result<Option<ProcessInfo>> {
        let (parent, key, project) =
            (parent.map(str::to_string), key.to_string(), project.map(str::to_string));
        self.db
            .call(move |connection| {
                optional(match parent {
                    Some(parent) => connection.query_row_kept(
                        &format!(
                            "SELECT {INSTANCE_COLUMNS} FROM instances
                             WHERE key = ?1 AND parent = ?2 AND status IN ('starting', 'active')
                             ORDER BY rowid DESC LIMIT 1"
                        ),
                        params![key, parent],
                        read_process,
                    ),
                    None => connection.query_row_kept(
                        &format!(
                            "SELECT {} FROM alive INDEXED BY alive_project
                             CROSS JOIN instances ON instances.id = alive.instance
                             WHERE alive.project = ?2 AND key = ?1 AND parent IS NULL
                             ORDER BY instances.rowid DESC LIMIT 1",
                            crate::apart::of_table("instances", INSTANCE_COLUMNS)
                        ),
                        params![key, crate::apart::said(project.as_deref())],
                        read_process,
                    ),
                })
            })
            .await
    }

    /// What an instance is a child of, whether or not it is still
    /// running; nothing for one that has no parent, or that is not known.
    pub async fn parent_of(&self, id: &str) -> Result<Option<String>> {
        let id = id.to_string();
        let began = std::time::Instant::now();
        let read = self.db.call(move |connection| {
            optional(connection.query_row_kept("SELECT parent FROM instances WHERE id = ?1", [&id], |row| {
                row.get::<_, Option<String>>(0)
            }))
        });
        let read = read.await;
        self.looked_up("parent", began, read.is_ok());
        read.map(Option::flatten)
    }

    /// Measures a reading of one row asked for want of it in hand
    /// ([`LOOKED_UP`]).
    pub(crate) fn looked_up(&self, kind: &str, began: std::time::Instant, ok: bool) {
        let took = began.elapsed().as_secs_f64() * 1000.0;
        self.journal.measure(LOOKED_UP, &[("kind", kind)], took, ok);
    }

    /// The newest instance there is, as the table counts them; 0 for none.
    pub async fn newest_process(&self) -> Result<i64> {
        self.db
            .call(|connection| {
                connection
                    .query_row_kept("SELECT coalesce(max(rowid), 0) FROM instances", [], |row| row.get(0))
            })
            .await
    }

    /// The child of `parent` called `key` that was made after `newest` was
    /// the newest instance there was, running or not; the latest, if there
    /// is more than one.
    pub async fn child_since(&self, parent: &str, key: &str, newest: i64) -> Result<Option<ProcessInfo>> {
        let (parent, key) = (parent.to_string(), key.to_string());
        self.db
            .call(move |connection| {
                optional(connection.query_row_kept(
                    &format!(
                        "SELECT {INSTANCE_COLUMNS} FROM instances
                         WHERE parent = ?1 AND key = ?2 AND rowid > ?3
                         ORDER BY rowid DESC LIMIT 1"
                    ),
                    params![parent, key, newest],
                    read_process,
                ))
            })
            .await
    }

    /// The live children of `parent` that were made after `newest` was the
    /// newest instance there was.
    pub async fn children_since(&self, parent: &str, newest: i64) -> Result<Vec<String>> {
        let parent = parent.to_string();
        self.db
            .call(move |connection| {
                let mut statement = connection.prepare_cached(
                    "SELECT id FROM instances
                     WHERE parent = ?1 AND rowid > ?2 AND status IN ('starting', 'active')
                     ORDER BY rowid",
                )?;
                let rows = statement.query_map(params![parent, newest], |row| row.get::<_, String>(0))?;
                rows.collect()
            })
            .await
    }

    pub async fn processes(&self, filter: ProcessFilter) -> Result<Vec<ProcessInfo>> {
        self.db
            .call(move |connection| {
                // What is alive is read from what is kept of it, by
                // project where one is asked for (`crate::apart`), unless
                // it is a parent's children that are asked for, which are
                // found by the parent.
                let alive = filter.live_only && filter.parent.is_none();
                let mut clauses = vec!["1 = 1".to_string()];
                let mut values: Vec<rusqlite::types::Value> = Vec::new();
                let mut bind = |clause: &str, value: String| {
                    values.push(rusqlite::types::Value::Text(value));
                    clauses.push(format!("{clause} ?{}", values.len()));
                };
                if let Some(parent) = filter.parent {
                    bind("instances.parent =", parent);
                }
                if let Some(project) = filter.project {
                    bind(if alive { "alive.project =" } else { "instances.project =" }, project);
                }
                if let Some(environment) = filter.environment {
                    bind("instances.environment =", environment);
                }
                if let Some(supervisor) = filter.supervisor {
                    bind("instances.supervisor =", supervisor);
                }
                if filter.nobodys {
                    // `alive` says nobody's as the empty text (`schema.rs`).
                    clauses.push(if alive { "alive.project = ''" } else { "coalesce(instances.project, '') = ''" }.to_string());
                }
                // A name finds the behaviour of that name too, which an
                // instance names with its version (`std/pipeline@5`).
                if let Some(behaviour) = filter.behaviour {
                    values.push(rusqlite::types::Value::Text(behaviour));
                    let at = values.len();
                    clauses.push(format!(
                        "(instances.behaviour = ?{at} OR substr(instances.behaviour, 1, length(?{at}) + 1) = ?{at} || '@')"
                    ));
                }
                if filter.live_only && !alive {
                    clauses.push("instances.status IN ('starting', 'active')".into());
                }
                if filter.roots_only {
                    clauses.push("instances.parent IS NULL".into());
                }
                let limit = if filter.limit == 0 { 500 } else { filter.limit };
                let from = match alive {
                    true => "alive CROSS JOIN instances ON instances.id = alive.instance",
                    false => "instances",
                };
                collect(
                    connection,
                    &format!(
                        "SELECT {} FROM {from} WHERE {} ORDER BY instances.rowid DESC LIMIT {limit}",
                        crate::apart::of_table("instances", INSTANCE_COLUMNS),
                        clauses.join(" AND ")
                    ),
                    rusqlite::params_from_iter(values),
                    read_process,
                )
            })
            .await
    }

    /// Says `note` of a live instance beside its status, where it says
    /// nothing else; with none, takes back what it says that begins
    /// `begins`. Its status is not touched: this is not what decides it.
    pub async fn set_process_note(
        &self,
        id: &str,
        note: Option<String>,
        begins: String,
        now: i64,
    ) -> Result<()> {
        let id = id.to_string();
        self.db
            .call(move |connection| {
                connection.execute_kept(
                    "UPDATE instances SET error = ?2, updated = ?4
                     WHERE id = ?1 AND status IN ('starting', 'active')
                       AND ((?2 IS NOT NULL AND error IS NULL) OR substr(error, 1, length(?3)) = ?3)",
                    params![id, note, begins, now],
                )
            })
            .await
            .map(|_| ())
    }

    pub async fn set_process_state(&self, id: &str, state: Fields, now: i64) -> Result<()> {
        self.set_process_state_with(id, state, None, now, Vec::new()).await
    }

    /// Writes what an instance keeps and, in the one transaction, the
    /// record that the step which set it has acted ([`Done`]): after any
    /// stop both are there or neither is.
    pub async fn set_process_state_with(
        &self,
        id: &str,
        state: Fields,
        done: Option<Done>,
        now: i64,
        says: Vec<Say>,
    ) -> Result<()> {
        let id = id.to_string();
        self.journal
            .write(move |writing| {
                let transaction = writing.transaction();
                transaction.execute_kept(
                    "UPDATE instances SET state = ?2, updated = ?3 WHERE id = ?1",
                    params![id, Value::Object(state).to_string(), now],
                )?;
                match done {
                    None => {}
                    Some(Done::Step { run, step, gave }) => {
                        let acted = serde_json::json!({ "ok": true, "output": gave }).to_string();
                        transaction.execute_kept(
                            "UPDATE steps SET hooks = json_set(coalesce(hooks, '{}'), '$.acted', json(?3))
                             WHERE run = ?1 AND step = ?2",
                            params![run, step, acted],
                        )?;
                    }
                    Some(Done::Element { run, step, position, gave }) => {
                        transaction.execute_kept(
                            "INSERT OR REPLACE INTO step_elements (run, step, position, output)
                             VALUES (?1, ?2, ?3, ?4)",
                            params![run, step, position as i64, gave.to_string()],
                        )?;
                    }
                    Some(Done::Stopping { process, done }) => {
                        transaction.execute_kept(
                            "UPDATE instances SET hooks = json_set(coalesce(hooks, '{}'), '$.end', ?2)
                             WHERE id = ?1",
                            params![process, done as i64],
                        )?;
                    }
                    Some(Done::Entry { run, step, start, done }) => {
                        let path = if start { "$.start" } else { "$.end" };
                        let set = format!("hooks = json_set(coalesce(hooks, '{{}}'), '{path}', ?2)");
                        match step {
                            Some(step) => transaction.execute_kept(
                                &format!("UPDATE steps SET {set} WHERE run = ?1 AND step = ?3"),
                                params![run, done as i64, step],
                            )?,
                            None => transaction.execute_kept(
                                &format!("UPDATE runs SET {set} WHERE id = ?1"),
                                params![run, done as i64],
                            )?,
                        };
                    }
                }
                said(writing, &says)
            })
            .await
            .map(|_| ())
    }

    pub async fn set_process_holds(&self, id: &str, holds: Vec<String>, now: i64) -> Result<()> {
        let id = id.to_string();
        self.db
            .call(move |connection| {
                connection.execute_kept(
                    "UPDATE instances SET holds = ?2, updated = ?3 WHERE id = ?1",
                    params![id, serde_json::to_string(&holds).unwrap_or_default(), now],
                )
            })
            .await
            .map(|_| ())
    }

    /// Points an instance at a new definition, writes it down as the
    /// instance's next version, and gives the instance the authority of
    /// whoever applied it: all at once, so that after a restart the text is
    /// never found with somebody else's authority. `previous` is what to
    /// fall back to if the run that follows fails; `None` leaves it as it is.
    /// Nothing where it was not written; and otherwise whether what is
    /// under it is owed a look once its steps have settled ([`Below`]).
    pub async fn update_process_definition(
        &self,
        id: &str,
        taken: Taken,
        now: i64,
        says: Vec<Say>,
    ) -> Result<Option<Below>> {
        let id = id.to_string();
        let Taken { definition, state, previous, below, places } = taken;
        self.journal
            .write(move |writing| {
                let transaction = writing.transaction();
                let owed = "SELECT owes IS 'below' FROM instances WHERE id = ?1";
                let kept: bool =
                    transaction.query_row_kept(owed, [&id], |row| row.get(0)).optional()?.unwrap_or(false);
                // Only one that is still running takes a text: one that
                // ended as it was being applied over has said how it
                // ended, and something is given only where it was
                // written. A look owed from before is owed still, and in
                // what it would go back to.
                let written = transaction.execute_kept(
                    "UPDATE instances SET revision = ?2, source = ?3, text = NULL, params = ?4, state = ?5,
                            status = 'starting', error = NULL, updated = ?6,
                            previous = coalesce(json_set(?7, '$.before.below', json(?11)), previous),
                            principal = coalesce(?8, principal),
                            owes = CASE WHEN ?9 OR owes = 'below' THEN 'below' ELSE owes END,
                            heard = ?10, labels = coalesce(?12, labels)
                     WHERE id = ?1 AND status IN ('starting', 'active')",
                    params![
                        id,
                        definition.revision,
                        // Kept in the version written below, which the row then names.
                        "",
                        Value::Object(definition.params.clone()).to_string(),
                        Value::Object(state).to_string(),
                        now,
                        previous.map(|previous| serde_json::to_string(&previous).unwrap_or_default()),
                        definition.principal.as_ref().map(principal_text),
                        below,
                        definition.heard,
                        if kept { "true" } else { "false" },
                        definition
                            .labels
                            .as_ref()
                            .map(|labels| serde_json::to_string(labels).unwrap_or_default()),
                    ],
                )?;
                if written == 1 {
                    crate::runs::carried(transaction, &id)?;
                    called_after(transaction, &id, &definition.source)?;
                    let text = record_version(transaction, &id, None, &definition, now)?;
                    transaction
                        .execute_kept("UPDATE instances SET text = ?2 WHERE id = ?1", params![id, text])?;
                    for (handler, journal, from) in places {
                        crate::places::make(transaction, &id, &handler, &journal, from)?;
                    }
                    said(writing, &says)?;
                }
                let owes = match (kept, below) {
                    (true, _) => Below::Kept,
                    (false, true) => Below::Asked,
                    (false, false) => Below::Not,
                };
                Ok((written == 1).then_some(owes))
            })
            .await
            .map(|wrote| wrote.0)
    }

    /// The definitions an instance has been given, the latest first.
    pub async fn versions(&self, process: &str, limit: usize) -> Result<Vec<Version>> {
        let process = process.to_string();
        self.db
            .call(move |connection| {
                connection
                    .prepare(&format!(
                        "SELECT version, revision, {}, params, actor, actor_name, applied, outcome, principal
                             FROM instance_versions kept WHERE instance = ?1 ORDER BY version DESC LIMIT ?2",
                        crate::read::KEPT_TEXT
                    ))?
                    .query_map(params![process, limit as i64], |row| {
                        let params: String = row.get(3)?;
                        Ok(Version {
                            version: row.get(0)?,
                            revision: row.get(1)?,
                            source: row.get(2)?,
                            params: serde_json::from_str(&params).unwrap_or_default(),
                            by: row.get(4)?,
                            by_name: row.get(5)?,
                            applied: row.get(6)?,
                            outcome: row.get(7)?,
                            principal: row
                                .get::<_, Option<String>>(8)?
                                .and_then(|text| serde_json::from_str(&text).ok()),
                        })
                    })?
                    .collect()
            })
            .await
    }
}

/// Whether what is under an instance that took a text is owed a look
/// once its steps have settled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Below {
    Not,
    /// Because somebody asked for this text.
    Asked,
    /// Because somebody asked for one before it, and the look is not over:
    /// no text taken since takes it away, and it is owed still where the
    /// instance goes back.
    Kept,
}

impl Below {
    /// Whether a look is owed at all.
    pub fn owed(self) -> bool {
        self != Below::Not
    }
}

/// A text an instance takes, with what goes with it: the state it then
/// has; what to go back to if the run that follows fails (nothing leaves
/// that as it is); and whether what is under it is owed a look once its
/// steps have settled (`below`), because somebody asked.
pub struct Taken {
    pub definition: Definition,
    pub state: Fields,
    pub previous: Option<Definition>,
    pub below: bool,
    /// Where each handler the text brings begins (`trigger::places`):
    /// the handler, what the journal it is a place in is called, and the
    /// place.
    pub places: Vec<(String, String, u64)>,
}

/// Ends an update, in whatever is being written. With `revert`, the
/// instance goes back to that definition and to the authority it was
/// applied with, and stays active, carrying `error` to say why.
pub(crate) fn end_update(
    connection: &Connection,
    id: &str,
    revert: Option<Definition>,
    error: Option<String>,
    now: i64,
) -> rusqlite::Result<usize> {
    let Some(definition) = revert else {
        return connection.execute_kept("UPDATE instances SET previous = NULL WHERE id = ?1", params![id]);
    };
    let kept = definition.before.as_ref().is_some_and(|before| before.below);
    // The version that was just tried did not hold.
    connection.execute_kept(
        "UPDATE instance_versions SET outcome = 'reverted'
         WHERE instance = ?1
           AND version = (SELECT max(version) FROM instance_versions WHERE instance = ?1)",
        params![id],
    )?;
    called_after(connection, id, &definition.source)?;
    // Only one that is still running goes back to running: stopped
    // meanwhile, it stays stopped.
    connection.execute_kept(
        "UPDATE instances SET revision = ?2, source = ?3, text = NULL, params = ?4, status = 'active',
                error = ?5, updated = ?6, previous = NULL,
                principal = coalesce(?7, principal), state = coalesce(?8, state),
                owes = CASE WHEN owes = 'below' AND NOT ?10 THEN NULL ELSE owes END,
                heard = ?9, labels = coalesce(?11, labels)
         WHERE id = ?1 AND status IN ('starting', 'active')",
        params![
            id,
            definition.revision,
            definition.source,
            Value::Object(definition.params).to_string(),
            error,
            now,
            definition.principal.as_ref().map(principal_text),
            definition.state.map(|state| Value::Object(state).to_string()),
            definition.heard,
            kept,
            definition.labels.as_ref().map(|labels| serde_json::to_string(labels).unwrap_or_default()),
        ],
    )
}

/// Why an instance is not written under one of another project
/// (`parents`, the empty text for one that is nobody's).
fn spans(info: &ProcessInfo, parents: &str) -> String {
    let of = |project: Option<&str>| match project.filter(|project| !project.is_empty()) {
        Some(project) => format!("the project `{project}`"),
        None => "no project".to_string(),
    };
    format!(
        "`{}` was not started: it was asked for as something of {}, under `{}`, which is of {}. What an \
         instance starts is of its own project, so that a tree of instances is never of two; apply it for \
         that project, or by itself",
        info.behaviour,
        of(info.project.as_deref()),
        info.parent.as_deref().unwrap_or_default(),
        of(Some(parents)),
    )
}
