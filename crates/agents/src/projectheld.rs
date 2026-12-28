//! What a project's agents have in hand as its work is held, and after
//! (decision 0048): a turn that work asked for is ended where it is, its
//! program with it, and waits in its agent's queue to be begun again as the
//! project goes on; and one queued meanwhile waits with it.
//!
//! **A person's own asking is no work of the project's.** A turn asked for by
//! what a person themself said (to an agent in a channel, on a card, on a
//! page) is begun and goes on, held or not. Which of the two a turn is, is
//! said by who wrote what asked for it, written with the turn as it is
//! queued ([`crate::TurnRequest::person`]), and never by its words: what an
//! agent wrote is an agent's, said for a person under a grant or not
//! (decision 0029), and what a step asks is work. One queued by a program
//! from before says neither, and is work.
//!
//! A turn ended so is not one a daemon's stop cut off: nothing is counted
//! against how often it is begun again, and one that was to be left after
//! such a stop is begun again all the same. Its agent goes on in the
//! conversation it is part of, where its program had kept one.

use std::collections::BTreeSet;

use kernel::BoxFut;
use runner::AroundHold;
use rusqlite::params;
use serde_json::json;

use crate::together::say;
use crate::{Agents, TurnInfo};

/// What is asked as a project's work is held, and as it goes on.
pub(crate) struct Holds(pub Agents);

impl AroundHold for Holds {
    fn quiet(&self, project: String, quiet: Option<&runner::Quieted>) {
        let at_once = quiet.and_then(|quiet| quiet.at_once);
        let mut quiet = self.0.inner.quiet_projects.lock().expect("agents lock");
        let was = match at_once {
            Some(most) => quiet.insert(project.clone(), most),
            None => quiet.remove(&project),
        };
        drop(quiet);
        // Back on, or let more at once: what waited is begun.
        if was.is_some() && at_once.is_none_or(|most| was.is_some_and(|was| most > was)) {
            let agents = self.0.clone();
            tokio::spawn(async move { agents.turns_wake(&project).await });
        }
    }

    fn stopping(&self, project: String) {
        // From the write that says it is being stopped, no worker begins one.
        self.0.hold_turns_of([project]);
    }

    fn at_work(&self, project: String) -> BoxFut<'static, Vec<String>> {
        let agents = self.0.clone();
        Box::pin(async move {
            let turns = agents.turns_that_wait(&project).await;
            let working = turns.iter().filter(|turn| turn.status == "running");
            working.map(|turn| format!("{} is working{}", turn.slot, about(turn))).collect()
        })
    }

    fn ended(&self, project: String) -> BoxFut<'static, Vec<String>> {
        let agents = self.0.clone();
        Box::pin(async move { agents.end_turns_of(&project).await })
    }

    fn goes_on(&self, project: String) -> BoxFut<'static, ()> {
        let agents = self.0.clone();
        Box::pin(async move { agents.turns_go_on(&project).await })
    }
}

impl Agents {
    /// Begins no turn that work asked for of `projects`: those held as the daemon starts.
    pub(crate) fn hold_turns_of(&self, projects: impl IntoIterator<Item = String>) {
        self.inner.held_projects.lock().expect("agents lock").extend(projects);
    }

    /// The projects whose work is held, as a list in JSON, for what picks a turn to read beside its rows.
    pub(crate) fn held_projects(&self) -> String {
        let held: BTreeSet<String> = self.inner.held_projects.lock().expect("agents lock").clone();
        json!(held).to_string()
    }

    /// Whether `turn` is ended, or is not to be begun, since work asked for it and its project's is held.
    pub(crate) fn held_with_its_project(&self, turn: &TurnInfo) -> bool {
        !turn.person
            && turn.project.as_deref().is_some_and(|project| {
                self.inner.held_projects.lock().expect("agents lock").contains(project)
            })
    }

    async fn end_turns_of(&self, project: &str) -> Vec<String> {
        // From here no worker begins one.
        self.hold_turns_of([project.to_string()]);
        let turns = self.turns_that_wait(project).await;
        let mut ended = Vec::new();
        for turn in &turns {
            if turn.status == "running" {
                ended.push(format!("{}'s turn{}, begun again as it goes on", turn.slot, about(turn)));
            }
            let cancel = self.inner.running.lock().expect("agents lock").get(&turn.id).cloned();
            if let Some(cancel) = cancel {
                cancel.cancel();
            }
        }
        // Each is written as waiting by its own worker, once its program has ended (`Agents::put_back`).
        for turn in &turns {
            loop {
                // Listening before looking, so that one let go of in between is heard.
                let told = self.inner.put_back.notified();
                tokio::pin!(told);
                told.as_mut().enable();
                if !self.inner.running.lock().expect("agents lock").contains_key(&turn.id) {
                    break;
                }
                told.await;
            }
        }
        // And what a daemon stopped in the middle of this left: a program still there, or a turn still in hand.
        for turn in self.turns_that_wait(project).await {
            let files = self.inner.hosting.kept(&format!("turn.{}", turn.id));
            if let Some(mut process) = hosting::kept::KeptProgram::found(&files, self.inner.hosting.watch()) {
                process.stop().await;
                process.forget();
                hosting::kept::clean(&files);
            }
            if turn.status == "running" {
                self.put_back(&turn).await;
            }
        }
        ended
    }

    /// The turns of `project` that work asked for, in hand or waiting.
    async fn turns_that_wait(&self, project: &str) -> Vec<TurnInfo> {
        let project = project.to_string();
        let asked = move |connection: &mut rusqlite::Connection| {
            let mut statement = connection.prepare_cached(&format!(
                "SELECT {} FROM turns WHERE status IN ('running', 'queued') AND project = ?1 AND NOT person",
                crate::turns::TURN
            ))?;
            let turns = statement.query_map(params![project], crate::turns::read_turn)?;
            turns.collect::<rusqlite::Result<Vec<_>>>()
        };
        self.of_each(self.every_turns(), asked).await.unwrap_or_default().into_iter().flatten().collect()
    }

    /// Writes a turn in hand as waiting again, and says so, in one write: its program has ended, and its project's work
    /// is held.
    pub(crate) async fn put_back(&self, turn: &TurnInfo) {
        let (id, slot, kept) = (turn.id.clone(), turn.slot.clone(), turn.kept.clone());
        let wrote = self.keeps(turn).write(move |writing| {
            let back = writing.transaction().execute(
                "UPDATE turns SET status = 'queued', started = NULL WHERE id = ?1 AND status = 'running'",
                params![id],
            )?;
            if back == 1 {
                say(
                    writing,
                    (&id, &slot, kept.as_deref()),
                    "agent.turn.held",
                    json!({ "slot": slot, "turn": id }),
                )?;
            }
            Ok(())
        });
        let _ = wrote.await;
        self.inner.hand.gives_back(&turn.id);
        self.inner.at_work.ended(&turn.id);
    }

    async fn turns_go_on(&self, project: &str) {
        self.inner.held_projects.lock().expect("agents lock").remove(project);
        self.turns_wake(project).await;
    }

    /// Wakes each slot with a turn of `project` that waits.
    pub(crate) async fn turns_wake(&self, project: &str) {
        let slots: BTreeSet<String> =
            self.turns_that_wait(project).await.into_iter().map(|turn| turn.slot).collect();
        for slot in slots {
            self.wake(&slot);
        }
    }

    /// The projects turned down with as many of their turns that work asked for running as they let at once, as a
    /// list in JSON: no queued turn of theirs is begun.
    pub(crate) async fn quiet_full(&self) -> String {
        let quiet: Vec<(String, u32)> = self
            .inner
            .quiet_projects
            .lock()
            .expect("agents lock")
            .iter()
            .map(|(p, n)| (p.clone(), *n))
            .collect();
        let mut full = BTreeSet::new();
        for (project, most) in quiet {
            let turns = self.turns_that_wait(&project).await;
            let running = turns.iter().filter(|turn| turn.status == "running").count();
            if running >= most as usize {
                full.insert(project);
            }
        }
        json!(full).to_string()
    }

    /// Whether `turn` was one that work asked for of a project turned down with a limit: its ending lets another begin.
    pub(crate) fn of_a_quiet_project(&self, turn: &TurnInfo) -> bool {
        !turn.person
            && turn.project.as_deref().is_some_and(|project| {
                self.inner.quiet_projects.lock().expect("agents lock").contains_key(project)
            })
    }
}

/// Whether what `actor` asked is a person's own asking, which goes on while its project's work is stopped: a person's
/// (`user:`), and nobody else's, a conductor's among them.
pub(crate) fn a_persons(actor: &str) -> bool {
    actor.starts_with("user:")
}

/// What a turn is about, for a sentence: its card, where its conversation is one's, or its lane's.
fn about(turn: &TurnInfo) -> String {
    let card = turn.labels.get("card").map(String::as_str).filter(|card| !card.is_empty());
    let lane = turn.thread.strip_prefix("lane:");
    card.or(lane).map(|card| format!(" on {card}")).unwrap_or_default()
}
