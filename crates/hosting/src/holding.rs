//! The programs of a project's steps, ended as its work is held (decision
//! 0047) and begun again as that goes on.
//!
//! A step's program is the step's own place to be taken up from: it outlives
//! a daemon that stops, and the next finds it. Held, it is to give back what
//! it uses, so it is ended, and the step's record says it was ([`cut`]): the
//! step taken up runs its command again from its start, where a program that
//! was gone for another reason is a step that failed. A step that says
//! `finish: true` was waited for before this.
//!
//! The services a project started are stopped with it, where its hold says so
//! (`keeps_services` not set), and started again as it goes on. Which were
//! stopped is kept beside the factory's rows before they are, so that a
//! daemon started in between starts each again once: one stopped by a person
//! meanwhile is not among them.

use std::time::Duration;

use kernel::BoxFut;
use runner::{AroundHold, Downgraded, Engine, InHand};
use serde_json::{Value, json};

use crate::Hosting;
use crate::proc::Proc;

/// What a step whose program was ended so is taken up from: that it was, and which program it is, for a daemon that
/// starts with this said and the program still there.
fn cut(program: &Value) -> Value {
    json!({ "held": true, "was": program })
}

/// Whether what a step had kept says its program was ended as its project's work was held.
pub(crate) fn was_cut(saved: &Value) -> bool {
    saved["held"] == true
}

/// What is asked as a project's work is held.
pub(crate) struct Holds {
    pub hosting: Hosting,
    pub engine: Downgraded,
}

/// What a step had kept, of one it is for or of the element of a list it is at; and the same with another in its place.
fn own(saved: &Value) -> &Value {
    saved.get("each").map_or(saved, |each| &each["saved"])
}

fn with_own(saved: &Value, own: Value) -> Value {
    let mut saved = saved.clone();
    match saved.get_mut("each") {
        Some(each) => each["saved"] = own,
        None => saved = own,
    }
    saved
}

impl AroundHold for Holds {
    fn quiet(&self, project: String, quiet: Option<&runner::Quieted>) {
        self.hosting.turned_down(&project, quiet.map(|quiet| quiet.nice));
    }

    fn at_work(&self, project: String) -> BoxFut<'static, Vec<String>> {
        let (hosting, engine) = (self.hosting.clone(), self.engine.upgrade());
        Box::pin(async move {
            let Some(engine) = engine else { return Vec::new() };
            hosting.steps_at_work(&engine, &project).await.into_iter().map(|(step, _)| step).collect()
        })
    }

    fn ended(&self, project: String) -> BoxFut<'static, Vec<String>> {
        let (hosting, engine) = (self.hosting.clone(), self.engine.upgrade());
        Box::pin(async move {
            let Some(engine) = engine else { return Vec::new() };
            let mut ended = hosting.end_steps_of(&engine, &project).await;
            if !engine.hold_of(&project).is_some_and(|hold| hold.keeps_services) {
                ended.extend(hosting.stop_services_of(&project).await);
            }
            ended
        })
    }

    fn goes_on(&self, project: String) -> BoxFut<'static, ()> {
        // Each step's program is begun by the step, as it is taken up; the services are begun here.
        let hosting = self.hosting.clone();
        Box::pin(async move { hosting.services_go_on(&project).await })
    }
}

impl Hosting {
    /// The steps of `project` whose program is alive, each said in plain words, with it.
    async fn steps_at_work(&self, engine: &Engine, project: &str) -> Vec<(String, (InHand, Proc))> {
        let mut alive = Vec::new();
        for step in engine.in_hand_of(project).await.unwrap_or_default() {
            let kept = own(&step.saved);
            let saved = if was_cut(kept) { &kept["was"] } else { kept };
            // A program's, by what it is found again by.
            if saved["pid"].as_u64().is_none() || saved["exit"].as_str().is_none() {
                continue;
            }
            // One that ended by itself meanwhile has its answer there, and is taken up with it.
            if let Some(proc) = Proc::adopt(saved, self.watch())
                && proc.is_alive()
            {
                alive.push((format!("the command of the step `{}`", step.step), (step, proc)));
            }
        }
        alive
    }

    async fn end_steps_of(&self, engine: &Engine, project: &str) -> Vec<String> {
        let mut ended = Vec::new();
        for (said, (step, mut proc)) in self.steps_at_work(engine, project).await {
            let kept = own(&step.saved);
            let saved = if was_cut(kept) { &kept["was"] } else { kept };
            // Said first: stopped in between, the daemon that starts finds it said, and what is left of it ended.
            let _ = engine.take_up_from(project, &step, with_own(&step.saved, cut(saved))).await;
            proc.stop(Duration::from_secs(2)).await;
            proc.clean();
            ended.push(format!("{said}, begun again from its start"));
        }
        ended
    }

    /// Stops the services `project` started, each said in words; which they were is kept first.
    async fn stop_services_of(&self, project: &str) -> Vec<String> {
        let up: Vec<String> = self
            .services()
            .into_iter()
            .filter(|service| service.project.as_deref() == Some(project) && service.status.is_up())
            .map(|service| service.name)
            .collect();
        if up.is_empty() {
            return Vec::new();
        }
        let mut kept = self.held_services(project).await;
        kept.extend(up.iter().cloned());
        kept.sort();
        kept.dedup();
        let _ = self.inner.journal.kv_set(HELD_SERVICES, project, &json!(kept)).await;
        let mut stopped = Vec::new();
        for name in up {
            if self.stop_service(&name).await {
                stopped.push(format!("the service `{name}`, started again as it goes on"));
            }
        }
        stopped
    }

    /// The services stopped with `project`'s work, by name.
    async fn held_services(&self, project: &str) -> Vec<String> {
        let kept = self.inner.journal.kv_get(HELD_SERVICES, project).await.ok().flatten();
        kept.and_then(|kept| serde_json::from_value(kept).ok()).unwrap_or_default()
    }

    /// Starts again the services stopped with `project`'s work, as they were started; then nothing more is kept of them.
    async fn services_go_on(&self, project: &str) {
        for name in self.held_services(project).await {
            let Some(service) = self.service(&name).filter(|service| !service.state.borrow().status.is_up())
            else {
                continue;
            };
            let (process, cwd) = (service.process.clone(), service.cwd.clone());
            let project = service.project.clone();
            if let Err(err) =
                self.start_service(&name, &process, project.as_deref(), service.spec.clone(), cwd).await
            {
                let why = format!(
                    "it was stopped with its project's work, and did not start again: {}",
                    err.message
                );
                self.announce(&service, "service.failed", json!({ "reason": why })).await;
            }
        }
        let _ = self.inner.journal.kv_set(HELD_SERVICES, project, &Value::Null).await;
    }
}

/// Where the services stopped with a project's work are kept, by the project.
const HELD_SERVICES: &str = "services.held";
