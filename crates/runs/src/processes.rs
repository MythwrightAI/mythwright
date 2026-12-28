//! What else is asked of the instances as they are kept, each for one
//! thing the runner does: the text an instance takes where it is, what it
//! is called under its parent, the labels it carries, which behaviours
//! are in use where, and an instance beside the last run of its steps as
//! of one moment; and which instances a list asks for. Each was written
//! beside what asks it, in the runner, and is here because it reads or
//! writes the rows.

use std::collections::HashMap;

use behaviour::Labels;
use journal::{Prepared, optional};
use kernel::Result;
use rusqlite::params;

use crate::store::{
    Definition, INSTANCE_COLUMNS, ProcessInfo, RUN_COLUMNS, RunInfo, Store, Version, read_process, read_run,
    record_version,
};
use crate::together::{Say, said};

/// Which instances to list.
#[derive(Clone, Debug, Default)]
pub struct ProcessFilter {
    pub live_only: bool,
    pub parent: Option<String>,
    /// Only instances with no parent.
    pub roots_only: bool,
    pub project: Option<String>,
    /// Only those of no project: what the factory keeps for itself, in its own journal alone. With `project` too,
    /// nothing.
    pub nobodys: bool,
    /// Restrict before the limit, including instances that have no project.
    pub opened: Option<std::collections::BTreeSet<String>>,
    pub behaviour: Option<String>,
    /// Only those under this environment of their project's.
    pub environment: Option<String>,
    /// Only those this instance looks after.
    pub supervisor: Option<String>,
    pub limit: usize,
}

impl Store {
    /// The definitions an instance has been given, the latest first.
    pub async fn versions(&self, process: &str, limit: usize) -> Result<Vec<Version>> {
        let process = process.to_string();
        self.db
            .call(move |connection| {
                connection
                    .prepare(&format!(
                        "SELECT version, revision, {}, params, actor, actor_name, applied, outcome, principal, shipped_only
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
                            shipped_only: row.get(9)?,
                            principal: row
                                .get::<_, Option<String>>(8)?
                                .and_then(|text| serde_json::from_str(&text).ok()),
                        })
                    })?
                    .collect()
            })
            .await
    }

    /// An instance as it is written, and the last run of its steps, as
    /// of one moment: one answer of the database, which takes what is
    /// asked of it in order. Nothing, where there is no such instance.
    ///
    /// For whoever decides by the two together. Asked apart, a run that
    /// ended between the askings is read as over beside an instance read
    /// before it had become what the run made it.
    pub async fn standing(&self, id: &str) -> Result<Option<(ProcessInfo, Option<RunInfo>)>> {
        let id = id.to_string();
        self.db
            .call(move |connection| {
                let process = optional(connection.query_row_kept(
                    &format!("SELECT {INSTANCE_COLUMNS} FROM instances WHERE id = ?1"),
                    [&id],
                    read_process,
                ))?;
                let Some(process) = process else { return Ok(None) };
                let last = optional(connection.query_row_kept(
                    &format!(
                        "SELECT {RUN_COLUMNS} FROM runs WHERE instance = ?1 AND flow = 'main'
                         ORDER BY rowid DESC LIMIT 1"
                    ),
                    [&id],
                    read_run,
                ))?;
                Ok(Some((process, last)))
            })
            .await
    }

    /// Gives an instance another text where it is, and the authority of
    /// whoever applied it, written down as its next version: its params,
    /// its state and its status are left as they are, and so is what it
    /// says of itself. And says that it took it (`says`), in that write,
    /// with the place each handler the text brings begins from
    /// (`places`: the handler, the journal and the place in it), so
    /// that what is said once the text is said to be taken is after
    /// where they begin, whatever is stopped in between.
    pub async fn take_text(
        &self,
        id: &str,
        definition: Definition,
        places: Vec<(String, String, u64)>,
        now: i64,
        says: Vec<Say>,
    ) -> Result<()> {
        let id = id.to_string();
        self.journal
            .write(move |writing| {
                let transaction = writing.transaction();
                crate::runs::carried(transaction, &id)?;
                crate::store::called_after(transaction, &id, &definition.source)?;
                let text = record_version(transaction, &id, None, &definition, now)?;
                for (handler, journal, from) in places {
                    crate::places::make(transaction, &id, &handler, &journal, from)?;
                }
                transaction.execute_kept(
                    "UPDATE instances SET revision = ?2, source = '', text = ?3, updated = ?4,
                            principal = coalesce(?5, principal), heard = ?6
                     WHERE id = ?1",
                    rusqlite::params![
                        id,
                        definition.revision,
                        text,
                        now,
                        definition.principal.as_ref().and_then(|by| serde_json::to_string(by).ok()),
                        definition.heard,
                    ],
                )?;
                said(writing, &says)
            })
            .await
            .map(|_| ())
    }

    /// The live children of `parent` whose key is some name with `#` and a
    /// position after it, by that name: `(its id, the behaviour it is of)`.
    pub async fn misnamed_children(&self, parent: &str) -> Result<HashMap<String, Vec<(String, String)>>> {
        let parent = parent.to_string();
        self.db
            .call(move |connection| {
                let mut statement = connection.prepare_cached(
                    "SELECT id, key, behaviour FROM instances
                     WHERE parent = ?1 AND status IN ('starting', 'active') AND key LIKE '%#%'
                     ORDER BY rowid",
                )?;
                let rows = statement.query_map([&parent], |row| {
                    Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?, row.get::<_, String>(2)?))
                })?;
                let mut found: HashMap<String, Vec<(String, String)>> = HashMap::new();
                for row in rows {
                    let (id, key, behaviour) = row?;
                    if let Some((name, position)) = key.rsplit_once('#')
                        && !position.is_empty()
                        && position.bytes().all(|byte| byte.is_ascii_digit())
                    {
                        found.entry(name.to_string()).or_default().push((id, behaviour));
                    }
                }
                Ok(found)
            })
            .await
    }

    /// Calls an instance something else under its parent.
    pub async fn rename_process(&self, id: &str, key: &str, now: i64) -> Result<()> {
        let (id, key) = (id.to_string(), key.to_string());
        self.db
            .call(move |connection| {
                connection.execute_kept(
                    "UPDATE instances SET key = ?2, updated = ?3 WHERE id = ?1",
                    params![id, key, now],
                )
            })
            .await
            .map(|_| ())
    }

    /// Writes down the labels an instance carries from here on.
    pub async fn keep_labels(&self, id: &str, labels: &Labels, now: i64) -> Result<()> {
        let (id, labels) = (id.to_string(), serde_json::to_string(labels).unwrap_or_default());
        self.db
            .call(move |connection| {
                connection.execute_kept(
                    "UPDATE instances SET labels = ?2, updated = ?3 WHERE id = ?1",
                    rusqlite::params![id, labels, now],
                )
            })
            .await
            .map(|_| ())
    }

    /// Each project, with the name of each behaviour that has an instance
    /// alive there, at any depth. Asked of the instances as they are, so
    /// it is as true with ten thousand of them as with ten.
    pub async fn in_use(&self) -> Result<Vec<(String, String)>> {
        self.db
            .call(|connection| {
                let mut statement = connection.prepare_cached(
                    "SELECT DISTINCT alive.project, instances.behaviour
                     FROM alive CROSS JOIN instances ON instances.id = alive.instance
                     WHERE alive.project != ''
                     ORDER BY alive.project, instances.behaviour",
                )?;
                let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
                rows.collect()
            })
            .await
    }
}
