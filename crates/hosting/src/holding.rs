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
//! What a project hosts is left as it is: a service is what its work made, and
//! goes on as it does without the daemon.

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
            hosting.end_steps_of(&engine, &project).await
        })
    }

    fn goes_on(&self, _project: String) -> BoxFut<'static, ()> {
        // Each step's program is begun by the step, as it is taken up.
        Box::pin(async {})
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
}
