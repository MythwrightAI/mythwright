//! Handlers of one instance that take one event in the order they are
//! written in its text.
//!
//! Each handler is a task of its own, handed what it hears apart from the
//! others. Where two handlers of an instance take turns with each other
//! (both by one key, `turn:`; or all of them, under `one_at_a_time`) and
//! both hear one event, which had its turn first went by which task got
//! there first. So a handler, before it takes its turn for an event, waits
//! until each written before it in the text that takes turns with it and
//! is handed that event has done with it: put it in its turn by the key
//! (begun or waiting behind what came to the key before it), run it, or
//! passed it over. What each has done with is said here, journal by
//! journal, as it comes back for more.
//!
//! One is made for the handlers started together for one text
//! (`trigger::listen` in the runner); the handlers of the next text have
//! another. Until a handler has said where it begins in a journal, what is
//! said there is not done with by it, so one written after it waits for it
//! to begin to listen: after a restart it first takes up what it had
//! under way, and only then reads on from its place.

use std::collections::HashMap;

use tokio::sync::watch;

/// What each of the handlers started for one text has done with.
pub struct Written {
    reached: watch::Sender<Vec<Reached>>,
}

/// What one handler has done with.
#[derive(Clone, Default)]
struct Reached {
    /// By journal: everything up to here that was for it, it has done with.
    journals: HashMap<String, u64>,
    /// It listens no more, and so is done with everything.
    ended: bool,
}

impl Reached {
    fn past(&self, journal: &str, seq: u64) -> bool {
        self.ended || self.journals.get(journal).is_some_and(|reached| *reached >= seq)
    }
}

impl Written {
    /// For the `handlers` of a text, in the order they are written.
    pub fn new(handlers: usize) -> Self {
        Self { reached: watch::Sender::new(vec![Reached::default(); handlers]) }
    }

    /// The `nth` handler has done with everything up to `seq` in `journal`
    /// that was for it.
    pub fn reached(&self, nth: usize, journal: &str, seq: u64) {
        self.reached.send_if_modified(|reached| {
            let Some(one) = reached.get_mut(nth) else { return false };
            let at = one.journals.entry(journal.to_string()).or_default();
            let moved = seq > *at;
            *at = (*at).max(seq);
            moved
        });
    }

    /// The `nth` handler listens no more: nobody waits for it.
    pub fn ended(&self, nth: usize) {
        self.reached.send_modify(|reached| {
            if let Some(one) = reached.get_mut(nth) {
                one.ended = true;
            }
        });
    }

    /// Waits until the `nth` handler has done with `seq` in `journal`.
    pub async fn past(&self, nth: usize, journal: &str, seq: u64) {
        let mut reached = self.reached.subscribe();
        let _ = reached.wait_for(|reached| reached.get(nth).is_none_or(|one| one.past(journal, seq))).await;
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
