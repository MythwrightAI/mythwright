//! A project's work turned down while an application is in use (decision 0048, *Quiet*): its work goes on, but no
//! heavy work begins (a step whose action runs a command waits), and the programs begun for it run at a low priority.
//! It lasts until a time, which whoever asked for it moves on while they are at work, and then it is back on by
//! itself and says so.
//!
//! How low, and whether commands wait, is what the press said, from `std/pause`'s parameters (philosophy 0004). The
//! row is its project's journal's, written with its event in one write; a daemon that starts reads it, and is back on
//! at its time as before.

use kernel::{Error, Result, Source};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::engine::Engine;

/// Where a project's Quieted is kept, in its own journal.
const KEPT: (&str, &str) = ("project", "quiet");

/// Until when, by whom and how a project's work is turned down.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Quieted {
    pub since: i64,
    /// When it is back on by itself, unless it is asked for again before.
    pub until: i64,
    pub by: String,
    pub by_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub through: Option<String>,
    /// The priority the programs begun for it run at: 0 to 19, the higher the lower.
    pub nice: i32,
    /// Whether a step whose action runs a command waits until it is back on.
    pub heavy_waits: bool,
    /// How many of its agents' turns that work asked for are begun at once; none where nothing is said.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at_once: Option<u32>,
}

impl Engine {
    /// How this conductor's project is turned down, as its row said when the conductor was made.
    pub(crate) async fn read_quiet(&self) -> Result<()> {
        let kept = self.inner.own.kv_get(KEPT.0, KEPT.1).await?;
        let quiet: Option<Quieted> = kept.and_then(|kept| serde_json::from_value(kept).ok());
        *self.inner.holding.quiet.lock().expect("holding lock") = quiet;
        Ok(())
    }

    /// How `project`'s work is turned down; nothing where it is not, or its time has come.
    pub fn quiet_of(&self, project: &str) -> Option<Quieted> {
        let one = self.inner.set.of(project)?;
        let quiet = one.inner.holding.quiet.lock().expect("holding lock").clone()?;
        (quiet.until > self.journal().now_ms()).then_some(quiet)
    }

    /// How many times how `project` is turned down was written since its conductor was made: what a press waits to see
    /// grow.
    pub fn quiet_written(&self, project: &str) -> u64 {
        let Some(one) = self.inner.set.of(project) else { return 0 };
        one.inner.holding.quiet_writes.load(std::sync::atomic::Ordering::SeqCst)
    }

    /// Turns `project`'s work down, or moves its time on where it is: said, and each part beside the conductor told.
    pub async fn turn_down(&self, project: &str, quiet: Quieted) -> Result<()> {
        let one = self.holds_quiet(project).await?;
        let was = one.inner.holding.quiet.lock().expect("holding lock").clone();
        let data =
            json!({ "project": project, "until": quiet.until, "by": quiet.by, "by_name": quiet.by_name });
        one.keep_quiet(Some(&quiet), "project.quiet", data).await?;
        for beside in self.beside_work() {
            beside.quiet(project.to_string(), Some(&quiet));
        }
        // One that was turned down already is back on at the time it has now, by the one wait begun with it.
        if was.is_none() {
            let (front, project) = (self.front(), project.to_string());
            self.front().spawn(async move { front.back_on_in_time(&project).await });
        }
        Ok(())
    }

    /// Has `project`'s work back on before its time, for `by`, as an actor and by name. Whether it was turned down.
    pub async fn turn_up(&self, project: &str, by: (&str, &str)) -> Result<bool> {
        let one = self.holds_quiet(project).await?;
        if one.inner.holding.quiet.lock().expect("holding lock").is_none() {
            return Ok(false);
        }
        let data = json!({ "project": project, "by": by.0, "by_name": by.1, "pressed": true });
        one.keep_quiet(None, "project.quiet_over", data).await?;
        for beside in self.beside_work() {
            beside.quiet(project.to_string(), None);
        }
        Ok(true)
    }

    /// Waits for `project`'s time, moved on as often as it is asked for again, and has it back on then.
    async fn back_on_in_time(&self, project: &str) {
        loop {
            let Some(one) = self.inner.set.of(project) else { return };
            let told = one.inner.holding.told.notified();
            tokio::pin!(told);
            told.as_mut().enable();
            let until =
                one.inner.holding.quiet.lock().expect("holding lock").as_ref().map(|quiet| quiet.until);
            let Some(until) = until else { return };
            if until <= self.journal().now_ms() {
                let data = json!({ "project": project, "by": "", "by_name": "", "pressed": false });
                if one.keep_quiet(None, "project.quiet_over", data).await.is_ok() {
                    for beside in self.beside_work() {
                        beside.quiet(project.to_string(), None);
                    }
                }
                return;
            }
            tokio::select! {
                () = &mut told => {}
                () = self.journal().clock().sleep_until(until) => {}
            }
        }
    }

    /// Has each project turned down as the daemon last stopped back on at its time, or now where that has passed.
    /// Asked as the daemon starts, beside [`Engine::finish_holds`].
    pub(crate) fn quiet_in_time(&self) {
        for one in self.every() {
            let Some(project) = one.inner.project.clone() else { continue };
            let quiet = one.inner.holding.quiet.lock().expect("holding lock").clone();
            let Some(quiet) = quiet else { continue };
            for beside in self.beside_work() {
                beside.quiet(project.clone(), Some(&quiet));
            }
            let front = self.front();
            self.front().spawn(async move { front.back_on_in_time(&project).await });
        }
    }

    /// Until when heavy work of this conductor's project waits; nothing where it does not.
    pub(crate) fn heavy_waits_until(&self) -> Option<i64> {
        let quiet = self.inner.holding.quiet.lock().expect("holding lock").clone()?;
        (quiet.heavy_waits && quiet.until > self.journal().now_ms()).then_some(quiet.until)
    }

    /// Waits while this conductor's project is turned down with heavy work waiting: asked before a step whose action
    /// runs a command begins, or is tried again.
    pub(crate) async fn until_heavy_may_begin(&self) {
        loop {
            let told = self.inner.holding.told.notified();
            tokio::pin!(told);
            told.as_mut().enable();
            let quiet = self.inner.holding.quiet.lock().expect("holding lock").clone();
            let Some(quiet) =
                quiet.filter(|quiet| quiet.heavy_waits && quiet.until > self.journal().now_ms())
            else {
                return;
            };
            tokio::select! {
                () = &mut told => {}
                () = self.journal().clock().sleep_until(quiet.until) => {}
            }
        }
    }

    /// Whether `action` is heavy work, which waits while its project is turned down: one that runs a command.
    pub(crate) fn heavy(&self, action: &str) -> bool {
        self.registry().get(action).is_some_and(|found| !found.spec().runs.is_empty())
    }

    /// The conductor of `project` and of nothing else, refused as a hold is.
    async fn holds_quiet(&self, project: &str) -> Result<Engine> {
        self.can_be_held(project).await?;
        self.inner.set.of(project).ok_or_else(|| Error::not_found(format!("there is no project `{project}`")))
    }

    /// Writes how a project is turned down, or that it is back on, and says it, in one write.
    async fn keep_quiet(&self, quiet: Option<&Quieted>, topic: &'static str, data: Value) -> Result<()> {
        let (one, quiet) = (self.clone(), quiet.cloned());
        // Back on at its time, it is the project's conductor that says so.
        let by = data["by"].as_str().filter(|by| !by.is_empty()).map(str::to_string);
        let source = Source::actor(
            by.unwrap_or_else(|| kernel::Principal::conductor(self.inner.project.as_deref()).id),
        );
        self.inner
            .own
            .write(move |writing| {
                match &quiet {
                    Some(quiet) => writing.keep(KEPT.0, KEPT.1, &json!(quiet))?,
                    None => writing.forget(KEPT.0, KEPT.1)?,
                }
                writing.once_kept(move || {
                    let holding = &one.inner.holding;
                    *holding.quiet.lock().expect("holding lock") = quiet;
                    holding.quiet_writes.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    holding.told.notify_waiters();
                    one.inner.set.told.notify_waiters();
                });
                writing.say(topic, source, data)
            })
            .await?;
        Ok(())
    }
}
