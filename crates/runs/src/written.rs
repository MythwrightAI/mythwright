//! Handlers of one instance that take turns with each other taking what
//! they hear in the order it was said, and one event in the order they
//! are written in the text.
//!
//! Each handler is a task of its own, handed what it hears apart from the
//! others. Where two handlers of an instance take turns with each other
//! (both by a key, `turn:`; or both by none, under `one_at_a_time`), which
//! had its turn first went by which task got there first: one that had
//! more to read before it came to its event came after one that was said
//! later, and of two that hear one event, either might go first. So a
//! handler, before it takes its turn for an event, waits until each other
//! that takes turns with it has done with everything of that journal it
//! was handed before the event, and each written before it in the text,
//! with that event too: put it in its turn by the key (begun or waiting
//! behind what came to the key before it), run it, or passed it over.
//! What each still owes is said by its inbox, journal by journal
//! ([`crate::delivery::Owes`]), and is found here by where the handler is
//! written.
//!
//! One is made for the handlers started together for one text
//! (`trigger::listen` in the runner); the handlers of the next text have
//! another. Until a handler has begun to listen to a journal it hears, it
//! is taken to owe everything there, so one that waits for it waits for it
//! to begin: after a restart it first takes up what it had under way, and
//! only then reads on from its place.

use std::collections::HashMap;

use tokio::sync::watch;

use crate::delivery::Owes;

/// What each of the handlers started for one text still owes.
pub struct Written {
    handlers: watch::Sender<Vec<Listens>>,
}

/// What one handler listens to.
#[derive(Clone, Default)]
struct Listens {
    /// By journal: what it still owes there.
    journals: HashMap<String, Owes>,
    /// It listens no more, and so owes nothing.
    ended: bool,
}

impl Written {
    /// For the `handlers` of a text, in the order they are written.
    pub fn new(handlers: usize) -> Self {
        Self { handlers: watch::Sender::new(vec![Listens::default(); handlers]) }
    }

    /// The `nth` handler listens to `journal`, and `owes` says what it
    /// still owes there.
    pub fn listens(&self, nth: usize, journal: &str, owes: Owes) {
        self.handlers.send_modify(|handlers| {
            if let Some(one) = handlers.get_mut(nth) {
                one.journals.insert(journal.to_string(), owes);
            }
        });
    }

    /// The `nth` handler listens no more: nobody waits for it.
    pub fn ended(&self, nth: usize) {
        self.handlers.send_modify(|handlers| {
            if let Some(one) = handlers.get_mut(nth) {
                one.ended = true;
            }
        });
    }

    /// Waits until the `nth` handler owes nothing of `journal` before
    /// `seq`. One that `hears` it and has not begun to listen to it yet
    /// is waited for; one that does not hear it owes nothing there.
    pub async fn none_before(&self, nth: usize, journal: &str, seq: u64, hears: bool) {
        let mut handlers = self.handlers.subscribe();
        loop {
            let one = handlers.borrow_and_update().get(nth).cloned();
            let Some(one) = one.filter(|one| !one.ended) else { return };
            match one.journals.get(journal) {
                Some(owes) => tokio::select! {
                    () = owes.none_before(seq) => return,
                    changed = handlers.changed() => if changed.is_err() { return },
                },
                None if !hears => return,
                None => {
                    if handlers.changed().await.is_err() {
                        return;
                    }
                }
            }
        }
    }
}

/// Says that a handler has ended however its task ends, a panic included:
/// one that stopped listening is waited for by nobody.
pub struct Ends {
    pub written: std::sync::Arc<Written>,
    pub nth: usize,
}

impl Drop for Ends {
    fn drop(&mut self) {
        self.written.ended(self.nth);
    }
}
