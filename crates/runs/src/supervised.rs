//! Who looks after an instance (`supervisor`, the instance that does) and
//! what was decided of its failure (`decided`): each written in one write
//! with what is said of it, and the reads a supervisor makes of what it
//! looks after, each by an index of its own (`conductor 26`).
//!
//! The row is the truth and an event is a prompt: a supervisor reads
//! what is written here, so that what failed while nothing listened is
//! found all the same. What is written here is never written back but
//! once: an instance fails at most once, and once its failure is decided
//! it is out of `instances_undecided` in the write that decides it. A
//! decision that waits on something (a conductor's word not said yet) is
//! made final once, over what it was (`decide_again`), found meanwhile by
//! what it was decided as and its project (`instances_decided`).

use kernel::Result;
use rusqlite::params;

use crate::apart::of_table;
use crate::read::{INSTANCE_COLUMNS, collect, read_process};
use crate::store::{ProcessInfo, Store};
use crate::together::{Say, said};

impl Store {
    /// Writes `by` as what looks after `id`, where nothing does or what
    /// did is `was` (found not to be live by whoever asks), and says
    /// `says` in the same write: whether it wrote. Written already as
    /// `by`, or since taken by another, nothing is written.
    pub async fn supervise(&self, id: &str, by: &str, was: Option<String>, says: Vec<Say>) -> Result<bool> {
        let (id, by) = (id.to_string(), by.to_string());
        let wrote = self.journal.write(move |writing| {
            let written = writing.transaction().execute(
                "UPDATE instances SET supervisor = ?2
                 WHERE id = ?1 AND supervisor IS NOT ?2 AND (supervisor IS NULL OR supervisor = ?3)",
                params![id, by, was],
            )?;
            if written == 1 {
                said(writing, &says)?;
            }
            Ok(written == 1)
        });
        Ok(wrote.await?.0)
    }

    /// Writes what was decided of the failure of `id`, and `supervisor`
    /// as what looks after it where one is handed, saying `says` in the
    /// same write: whether it wrote. Only a failure not decided yet is
    /// written, so that the same decision made twice writes once.
    pub async fn decide(
        &self,
        id: &str,
        decided: &str,
        supervisor: Option<String>,
        says: Vec<Say>,
    ) -> Result<bool> {
        let (id, decided) = (id.to_string(), decided.to_string());
        let wrote = self.journal.write(move |writing| {
            let written = writing.transaction().execute(
                "UPDATE instances SET decided = ?2, supervisor = coalesce(?3, supervisor)
                 WHERE id = ?1 AND status = 'failed' AND decided IS NULL",
                params![id, decided, supervisor],
            )?;
            if written == 1 {
                said(writing, &says)?;
            }
            Ok(written == 1)
        });
        Ok(wrote.await?.0)
    }

    /// Writes `decided` over what was decided of the failure of `id`
    /// where that is `was`, and `supervisor` as what looks after it where
    /// one is handed, saying `says` in the same write: whether it wrote. A decision that waits on something (a word not said yet) is
    /// so made final once, and the same asked twice writes once.
    pub async fn decide_again(
        &self,
        id: &str,
        was: &str,
        decided: &str,
        supervisor: Option<String>,
        says: Vec<Say>,
    ) -> Result<bool> {
        let (id, was, decided) = (id.to_string(), was.to_string(), decided.to_string());
        let wrote = self.journal.write(move |writing| {
            let written = writing.transaction().execute(
                "UPDATE instances SET decided = ?3, supervisor = coalesce(?4, supervisor)
                 WHERE id = ?1 AND status = 'failed' AND decided = ?2",
                params![id, was, decided, supervisor],
            )?;
            if written == 1 {
                said(writing, &says)?;
            }
            Ok(written == 1)
        });
        Ok(wrote.await?.0)
    }

    /// What looks after the live instances at the top of `project` (none:
    /// what is nobody's), each once: for whoever asks which of them are
    /// still live.
    pub async fn supervisors_alive(&self, project: Option<&str>) -> Result<Vec<String>> {
        let project = crate::apart::said(project);
        self.db
            .call(move |connection| {
                let mut statement = connection.prepare_cached(
                    "SELECT DISTINCT instances.supervisor FROM alive INDEXED BY alive_project
                     CROSS JOIN instances ON instances.id = alive.instance
                     WHERE alive.project = ?1 AND instances.parent IS NULL AND instances.supervisor IS NOT NULL",
                )?;
                let rows = statement.query_map([project], |row| row.get::<_, String>(0))?;
                rows.collect()
            })
            .await
    }

    /// The live instances at the top of `project` that nothing looks
    /// after, or that one of `gone` does (found not to be live by whoever
    /// asks), in the order they were made: what a supervisor takes up.
    pub async fn to_adopt(&self, project: Option<&str>, gone: Vec<String>) -> Result<Vec<ProcessInfo>> {
        let project = crate::apart::said(project);
        let gone = serde_json::to_string(&gone).unwrap_or_else(|_| "[]".into());
        let columns = of_table("instances", INSTANCE_COLUMNS);
        self.db
            .call(move |connection| {
                collect(
                    connection,
                    &format!(
                        "SELECT {columns} FROM alive INDEXED BY alive_project
                         CROSS JOIN instances ON instances.id = alive.instance
                         WHERE alive.project = ?1 AND instances.parent IS NULL
                           AND (instances.supervisor IS NULL
                                OR instances.supervisor IN (SELECT value FROM json_each(?2)))
                         ORDER BY instances.rowid"
                    ),
                    params![project, gone],
                    read_process,
                )
            })
            .await
    }

    /// The failures `supervisor` looks after that are not decided yet,
    /// whose taking down is over, in the order they were made.
    pub async fn undecided_of(&self, supervisor: &str) -> Result<Vec<ProcessInfo>> {
        let supervisor = supervisor.to_string();
        let columns = of_table("instances", INSTANCE_COLUMNS);
        self.db
            .call(move |connection| {
                collect(
                    connection,
                    &format!(
                        "SELECT {columns} FROM instances INDEXED BY instances_undecided
                         WHERE instances.supervisor = ?1 AND instances.supervisor IS NOT NULL
                           AND instances.status = 'failed' AND instances.decided IS NULL
                           AND instances.owes IS NULL
                         ORDER BY instances.rowid"
                    ),
                    [supervisor],
                    read_process,
                )
            })
            .await
    }

    /// The failures of `project` (none: what is nobody's) that something
    /// looks after and were decided as `decided`, in the order they were
    /// made: what waits on something still, for whoever looks after it.
    pub async fn decided_in(&self, project: Option<&str>, decided: &str) -> Result<Vec<ProcessInfo>> {
        let (project, decided) = (project.map(str::to_string), decided.to_string());
        let columns = of_table("instances", INSTANCE_COLUMNS);
        self.db
            .call(move |connection| {
                collect(
                    connection,
                    &format!(
                        "SELECT {columns} FROM instances INDEXED BY instances_decided
                         WHERE instances.decided = ?2 AND instances.project IS ?1
                           AND instances.status = 'failed' AND instances.decided IS NOT NULL
                           AND instances.supervisor IS NOT NULL
                         ORDER BY instances.rowid"
                    ),
                    params![project, decided],
                    read_process,
                )
            })
            .await
    }

    /// The failures of `project` (none: what is nobody's) that something
    /// looks after and are not decided yet, whose taking down is over:
    /// for whoever asks which of their supervisors are still live.
    pub async fn undecided_in(&self, project: Option<&str>) -> Result<Vec<ProcessInfo>> {
        let project = project.map(str::to_string);
        let columns = of_table("instances", INSTANCE_COLUMNS);
        self.db
            .call(move |connection| {
                collect(
                    connection,
                    &format!(
                        "SELECT {columns} FROM instances INDEXED BY instances_undecided
                         WHERE instances.supervisor IS NOT NULL AND instances.status = 'failed'
                           AND instances.decided IS NULL AND instances.project IS ?1
                           AND instances.owes IS NULL
                         ORDER BY instances.rowid"
                    ),
                    [project],
                    read_process,
                )
            })
            .await
    }

    /// The failures at the top of `project` (none: what is nobody's) that
    /// nothing looked after, written at `since` or after, whose taking
    /// down is over, the oldest first.
    pub async fn unlooked(&self, project: Option<&str>, since: i64) -> Result<Vec<ProcessInfo>> {
        let project = project.map(str::to_string);
        let columns = of_table("instances", INSTANCE_COLUMNS);
        self.db
            .call(move |connection| {
                collect(
                    connection,
                    &format!(
                        "SELECT {columns} FROM instances INDEXED BY instances_unlooked
                         WHERE instances.project IS ?1 AND instances.updated >= ?2
                           AND instances.status = 'failed' AND instances.supervisor IS NULL
                           AND instances.parent IS NULL AND instances.owes IS NULL
                         ORDER BY instances.updated, instances.rowid"
                    ),
                    params![project, since],
                    read_process,
                )
            })
            .await
    }

    /// Whether `id` ever stood: a run of its main flow ended well.
    pub async fn ever_stood(&self, id: &str) -> Result<bool> {
        let id = id.to_string();
        self.db
            .call(move |connection| {
                connection.query_row(
                    "SELECT EXISTS (SELECT 1 FROM runs INDEXED BY runs_instance
                                    WHERE instance = ?1 AND flow = 'main' AND status = 'ok')",
                    [id],
                    |row| row.get(0),
                )
            })
            .await
    }
}
