//! Services found again as the conductor comes back, and forgotten once
//! nothing is to look after them.

use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

use serde_json::{Value, json};
use tokio::sync::watch;

use kernel::Cancel;

use super::{Service, ServiceSpec, State, Status};
use crate::Hosting;
use crate::proc::Proc;

impl Hosting {
    /// Finds the services that were running when the conductor last stopped.
    /// One whose program is still there is adopted as it is; one whose
    /// program is gone is treated as having exited.
    pub(crate) async fn resume_services(&self) -> kernel::Result<usize> {
        type Row = (String, String, String, String, u16, String, String, u32, Option<String>);
        let rows: Vec<Row> = self
            .inner
            .journal
            .db()
            .call(|connection| {
                let mut statement = connection.prepare(
                    "SELECT name, instance, spec, cwd, port, status, proc, restarts, project FROM services",
                )?;
                let rows = statement.query_map([], |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get::<_, i64>(4)? as u16,
                        row.get(5)?,
                        row.get(6)?,
                        row.get::<_, i64>(7)? as u32,
                        row.get(8)?,
                    ))
                })?;
                rows.collect::<rusqlite::Result<Vec<_>>>()
            })
            .await?;
        let mut adopted = 0;
        for (name, process, spec, cwd, port, status, proc, restarts, project) in rows {
            let status = Status::parse(&status);
            let Ok(spec) = serde_json::from_str::<ServiceSpec>(&spec) else { continue };
            let saved: Value = serde_json::from_str(&proc).unwrap_or(Value::Null);
            let alive =
                Proc::adopt(&saved, &self.inner.watch).filter(|proc| status.is_up() && proc.is_alive());
            let state = State {
                status: if alive.is_some() {
                    status
                } else if status.is_up() {
                    Status::Exited
                } else {
                    status
                },
                pid: alive.as_ref().map_or(0, |proc| proc.pid),
                restarts,
                exits: 0,
                last_exit: None,
                reason: (alive.is_none() && status.is_up())
                    .then(|| "its process was gone when the conductor came back".into()),
                since: self.inner.journal.now_ms(),
                // What it was had been said by the conductor before.
                said: true,
            };
            let service = Arc::new(Service {
                name: name.clone(),
                process,
                project,
                spec,
                cwd: PathBuf::from(cwd),
                port,
                state: watch::Sender::new(state),
                stop: Cancel::new(),
                over: Cancel::new(),
                log: self.inner.logs.path("services", &name).to_string_lossy().into_owned(),
                spoken: Mutex::default(),
                forgotten: Arc::default(),
            });
            self.inner.services.lock().expect("hosting lock").insert(name, service.clone());
            match alive {
                Some(proc) => {
                    adopted += 1;
                    // Whoever spoke for its port is gone, and its
                    // program may yet end and be started again.
                    service.speak();
                    self.supervise(service, proc, true);
                }
                None if status.is_up() => {
                    self.save(&service, &Value::Null).await;
                    self.announce(
                        &service,
                        "service.exited",
                        json!({ "code": null, "while": "the conductor was down" }),
                    )
                    .await;
                    service.over.cancel();
                }
                None => service.over.cancel(),
            }
        }
        Ok(adopted)
    }

    /// Nothing looks after `name` any more, and nothing is kept of it: not
    /// even what its supervisor, late, keeps of it after this.
    pub(crate) async fn forget_service(&self, name: &str) {
        let forgotten = self.inner.services.lock().expect("hosting lock").remove(name);
        // Marked before the row is deleted: a save asked after the delete
        // finds the mark, and one asked before it is deleted with it.
        if let Some(service) = forgotten {
            service.forgotten.store(true, Ordering::SeqCst);
        }
        let name = name.to_string();
        let _ = self
            .inner
            .journal
            .db()
            .call(move |connection| connection.execute("DELETE FROM services WHERE name = ?1", [&name]))
            .await;
    }
}
