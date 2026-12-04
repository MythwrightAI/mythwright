//! Who looks after an instance (`supervisor`), and what was decided of its
//! failure (`decided`), as the runner keeps them: on the instance's row,
//! written in one write with what is said of them (`runs::supervised`),
//! and on what is in hand of it beside its parent.
//!
//! What looks after what is applied at the top is answered by what the
//! factory installs ([`Supervisors`]), asked as the row is made and
//! written into it. With nothing installed, nothing looks after anything,
//! and the runner runs as it did. What a supervisor does is no part of the
//! runner: it is told what it looks after as `instance.finished` says it,
//! and reads the rest from here.

use std::sync::Arc;

use kernel::Result;
use runs::{InstanceInfo, Say};

use crate::engine::Engine;

/// What says who looks after what is applied at the top: installed once
/// by whoever runs the factory ([`Engine::set_supervisors`]).
pub trait Supervisors: Send + Sync {
    /// Who looks after what is applied at the top for `project` (None:
    /// the factory), of `behaviour`; None for nobody.
    fn of(&self, project: Option<&str>, behaviour: &str) -> Option<String>;

    /// Why an apply of `behaviour` under `key` for `project` as
    /// `principal` is refused, where what answers keeps that for its own;
    /// None where it is not. `at` is whether it is at the top, and the
    /// behaviour of what is live under the key there already, if anything.
    fn refuses(
        &self,
        _project: Option<&str>,
        _behaviour: &str,
        _key: &str,
        _principal: &kernel::Principal,
        _at: (bool, Option<&str>),
    ) -> Option<String> {
        None
    }
}

/// What `instance.finished` says, with what looks after the instance
/// beside it where something does: nothing more where nothing does.
pub(crate) fn said(mut said: serde_json::Value, supervisor: Option<String>) -> serde_json::Value {
    if let (Some(supervisor), Some(fields)) = (supervisor, said.as_object_mut()) {
        fields.insert("supervisor".into(), serde_json::Value::String(supervisor));
    }
    said
}

impl Engine {
    /// Installs what says who looks after what is applied at the top, once.
    pub fn set_supervisors(&self, supervisors: Arc<dyn Supervisors>) {
        let _ = self.inner.supervisors.set(supervisors);
    }

    /// Who looks after an instance of `behaviour` applied at the top for
    /// `project`: nobody, where nothing is installed.
    pub(crate) fn supervisor_for(&self, project: Option<&str>, behaviour: &str) -> Option<String> {
        self.inner.supervisors.get()?.of(project, behaviour)
    }

    /// Why the installed answer refuses an apply, where it does.
    pub(crate) fn refused(
        &self,
        project: Option<&str>,
        behaviour: &str,
        key: &str,
        principal: &kernel::Principal,
        at: (bool, Option<&str>),
    ) -> Option<String> {
        self.inner.supervisors.get()?.refuses(project, behaviour, key, principal, at)
    }

    /// What looks after `id` as `instance.finished` says it: from what is
    /// in hand, else from its row (`row`), where nothing is.
    pub(crate) fn supervisor_of(&self, id: &str, row: Option<String>) -> Option<String> {
        match self.live(id) {
            Some(live) => live.meta().supervisor,
            None => row,
        }
    }

    /// Has `by` look after `id`, where nothing does or what did is not
    /// live ([`Engine::is_there`]), saying `says` in the same write; then
    /// what is in hand of it says so, under its turn. Whether it wrote:
    /// looked after by `by` already, or by something live, nothing is.
    pub async fn supervise(&self, id: &str, by: &str, says: Vec<Say>) -> Result<bool> {
        let keeper = self.keeper(id).await;
        let live = keeper.live(id);
        // One at a time for one instance, from reading who looks after it to what is in hand saying so.
        let _turn = match &live {
            Some(live) => Some(live.setting.lock().await),
            None => None,
        };
        let Some(row) = keeper.inner.store.instance(id).await? else { return Ok(false) };
        let was = match row.supervisor {
            Some(was) if was == by => return Ok(false),
            Some(was) if self.is_there(&was).await => return Ok(false),
            was => was,
        };
        if !keeper.inner.store.supervise(id, by, was, says).await? {
            return Ok(false);
        }
        if let Some(live) = &live {
            live.meta.lock().expect("live lock").supervisor = Some(by.to_string());
        }
        Ok(true)
    }

    /// Writes what was decided of the failure of `id`, and `supervisor` as
    /// what looks after it where one is handed, saying `says` in the same
    /// write: whether it wrote. A failure decided already writes nothing.
    pub async fn decide(
        &self,
        id: &str,
        decided: &str,
        supervisor: Option<String>,
        says: Vec<Say>,
    ) -> Result<bool> {
        self.keeper(id).await.inner.store.decide(id, decided, supervisor, says).await
    }

    /// The live instances at the top of `project` (None: the factory's)
    /// that nothing looks after, or that something not live does: what a
    /// supervisor of that project takes up, from every runner that may
    /// keep the project's rows.
    pub async fn to_adopt(&self, project: Option<&str>) -> Result<Vec<InstanceInfo>> {
        let mut found = Vec::new();
        for one in crate::routed::keeping(self, project).await? {
            let mut gone = Vec::new();
            for supervisor in one.inner.store.supervisors_alive(project).await? {
                if !self.is_there(&supervisor).await {
                    gone.push(supervisor);
                }
            }
            found.extend(one.inner.store.to_adopt(project, gone).await?);
        }
        Ok(found)
    }

    /// The failures `supervisor` looks after that are not decided yet and
    /// whose taking down is over, from every runner: a project's runner
    /// keeps its own rows wherever the supervisor's are kept.
    pub async fn undecided_of(&self, supervisor: &str) -> Result<Vec<InstanceInfo>> {
        let mut found = Vec::new();
        for one in self.every_up().await {
            found.extend(one.inner.store.undecided_of(supervisor).await?);
        }
        Ok(found)
    }

    /// The failures of `project` not decided yet whose supervisor is not
    /// live: what a supervisor of the project takes over.
    pub async fn undecided_left(&self, project: Option<&str>) -> Result<Vec<InstanceInfo>> {
        let mut found = Vec::new();
        for one in crate::routed::keeping(self, project).await? {
            for row in one.inner.store.undecided_in(project).await? {
                let looked_after = match row.supervisor.as_deref() {
                    Some(supervisor) => self.is_there(supervisor).await,
                    None => false,
                };
                if !looked_after {
                    found.push(row);
                }
            }
        }
        Ok(found)
    }

    /// The failures at the top of `project` that nothing looked after,
    /// written at `since` or after, whose taking down is over, the oldest
    /// first.
    pub async fn unlooked(&self, project: Option<&str>, since: i64) -> Result<Vec<InstanceInfo>> {
        let mut found = Vec::new();
        for one in crate::routed::keeping(self, project).await? {
            found.extend(one.inner.store.unlooked(project, since).await?);
        }
        found.sort_by_key(|one| one.updated);
        Ok(found)
    }

    /// Whether `id` ever stood: a run of its main flow ended well.
    pub async fn ever_stood(&self, id: &str) -> Result<bool> {
        self.keeper(id).await.inner.store.ever_stood(id).await
    }
}
