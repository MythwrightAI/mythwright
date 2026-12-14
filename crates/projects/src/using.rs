//! What is at work in a project's folder just now, so that the folder is
//! not moved from under it, and what waits while it is being moved.
//!
//! Whatever starts something that works in a project's folder holds a
//! [`Use`] of the folder for as long as it works there. What may go on
//! for as long as it likes (an agent's turn, a step's program) takes one
//! with [`Projects::using`], and a move of the folder is refused while it
//! is held, saying what holds it. What is over in a moment (git asked for
//! a piece of work, a file written through the factory, a look over the
//! files) takes one with [`Projects::briefly`], and a move waits for it,
//! for a while ([`PATIENCE`]), and is refused, saying what, only past
//! that. Once a move has begun, whatever asks for a use waits until the
//! folder is where it is going, and then works there. So nothing is
//! begun in the old place as the folder leaves it, and nothing at work
//! there has the folder taken away.
//!
//! It is kept in memory alone: at a start nothing is at work yet, and a
//! move a stop cut off is finished before anything is begun
//! ([`Projects::finish_moves`]).

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::{Arc, Mutex};

use tokio::sync::Notify;

use crate::Projects;

/// How long a move waits for what is over in a moment to be over.
pub const PATIENCE: std::time::Duration = std::time::Duration::from_secs(30);

#[derive(Default)]
pub(crate) struct Uses {
    held: Mutex<Held>,
    /// Told whenever a move ends, for whatever waits to begin.
    moved: Notify,
    /// Told whenever a use is given back, for a move that waits.
    given_back: Notify,
}

#[derive(Default)]
struct Held {
    /// The projects whose folders are being moved.
    moving: HashSet<String>,
    /// What holds a use of each project's folder, by a number of its own,
    /// and whether it is over in a moment.
    held: HashMap<String, BTreeMap<u64, (String, bool)>>,
    next: u64,
}

/// A use of a project's folder, given back when it is dropped.
#[must_use = "a use of a project's folder is held only while it is kept"]
pub struct Use {
    uses: Arc<Uses>,
    project: String,
    number: u64,
}

impl Drop for Use {
    fn drop(&mut self) {
        let mut held = self.uses.held.lock().expect("uses lock");
        if let Some(of) = held.held.get_mut(&self.project) {
            of.remove(&self.number);
            if of.is_empty() {
                held.held.remove(&self.project);
            }
        }
        drop(held);
        self.uses.given_back.notify_waiters();
    }
}

impl std::fmt::Debug for Use {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "a use of `{}`'s folder", self.project)
    }
}

impl Uses {
    /// Closes the folder of `project` to new uses, for a move: refused,
    /// with what holds a use of it, where anything does.
    /// What is over in a moment is waited for afterwards ([`Uses::drained`]).
    pub(crate) fn close(&self, project: &str) -> Result<(), Vec<String>> {
        let mut held = self.held.lock().expect("uses lock");
        let long: Vec<String> = held
            .held
            .get(project)
            .into_iter()
            .flat_map(|of| of.values())
            .filter(|(_, brief)| !brief)
            .map(|(what, _)| what.clone())
            .collect();
        if !long.is_empty() {
            return Err(long);
        }
        if !held.moving.insert(project.to_string()) {
            return Err(vec!["another move of it".to_string()]);
        }
        Ok(())
    }

    /// Waits, once the folder is closed to new uses, until nothing holds
    /// one: what still does after [`PATIENCE`] where anything does.
    pub(crate) async fn drained(&self, project: &str) -> Result<(), Vec<String>> {
        let waited = tokio::time::timeout(PATIENCE, async {
            loop {
                let told = {
                    let held = self.held.lock().expect("uses lock");
                    if held.held.get(project).is_none_or(BTreeMap::is_empty) {
                        return;
                    }
                    let mut told = Box::pin(self.given_back.notified());
                    told.as_mut().enable();
                    told
                };
                told.await;
            }
        });
        match waited.await {
            Ok(()) => Ok(()),
            Err(_) => {
                let held = self.held.lock().expect("uses lock");
                Err(held
                    .held
                    .get(project)
                    .into_iter()
                    .flat_map(|of| of.values())
                    .map(|(what, _)| what.clone())
                    .collect())
            }
        }
    }

    /// Opens it again, and lets whatever waited go on.
    pub(crate) fn open(&self, project: &str) {
        self.held.lock().expect("uses lock").moving.remove(project);
        self.moved.notify_waiters();
    }
}

impl Projects {
    /// A use of `project`'s folder, for `what` (said where a move is
    /// refused for it: "shop-worker-1's turn turn-…"), held until it is
    /// dropped. Where the folder is being moved, it waits until the move
    /// is over: the folder is then where it went, and [`Projects::dir_of`]
    /// says so. A project that is not there is held as any is.
    pub async fn using(&self, project: &str, what: impl Into<String>) -> Use {
        self.held_for(project, what.into(), false).await
    }

    /// The same, for what is over in a moment, which a move waits for.
    pub async fn briefly(&self, project: &str, what: impl Into<String>) -> Use {
        self.held_for(project, what.into(), true).await
    }

    async fn held_for(&self, project: &str, what: String, brief: bool) -> Use {
        loop {
            let waited = {
                let mut held = self.uses.held.lock().expect("uses lock");
                if !held.moving.contains(project) {
                    held.next += 1;
                    let number = held.next;
                    held.held.entry(project.to_string()).or_default().insert(number, (what, brief));
                    return Use { uses: self.uses.clone(), project: project.to_string(), number };
                }
                // Told before the lock is let go: a move that ends at once is not missed.
                let mut told = Box::pin(self.uses.moved.notified());
                told.as_mut().enable();
                told
            };
            waited.await;
        }
    }

    /// What holds a use of `project`'s folder now.
    pub fn in_use(&self, project: &str) -> Vec<String> {
        let held = self.uses.held.lock().expect("uses lock");
        held.held.get(project).into_iter().flat_map(|of| of.values()).map(|(what, _)| what.clone()).collect()
    }

    /// What holds a use of `project`'s folder now that may go on for as
    /// long as it likes: not what is over in a moment.
    pub fn in_use_long(&self, project: &str) -> Vec<String> {
        let held = self.uses.held.lock().expect("uses lock");
        held.held
            .get(project)
            .into_iter()
            .flat_map(|of| of.values())
            .filter(|(_, brief)| !brief)
            .map(|(what, _)| what.clone())
            .collect()
    }

    /// Whether `project`'s folder is being moved just now.
    pub fn is_moving(&self, project: &str) -> bool {
        self.uses.held.lock().expect("uses lock").moving.contains(project)
    }
}
