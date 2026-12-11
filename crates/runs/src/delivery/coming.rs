//! Handlers that are to listen and are not on the index yet.
//!
//! An instance is said to be active once the places its handlers begin
//! from are fixed, and each handler puts itself on the index later, from
//! a task of its own (after taking up what it had under way, or once the
//! one it takes the place of has ended). Whoever waits for the handlers
//! an event is for to have done with it ([`super::Delivery::done_with`])
//! looked only at the index, so a write that came in that moment was
//! answered at once, before anything had heard it: a pipeline set on a
//! project whose keeper had just begun was answered with nothing yet
//! there to fill it, and what was said next was never filled. So each
//! such handler is said to be coming from before the instance is said to
//! be active until it is on the index, or has ended, and is waited for.
//!
//! What it will hear is known by its topic or pattern alone; what its
//! `for:` comes to is not worked out until it listens, so one coming is
//! waited for whatever an event of its topic is addressed to. Nothing of
//! this is kept: a daemon that starts again has nobody waiting.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use kernel::event::topic_matches;
use tokio::sync::Notify;

/// The handlers coming to one journal's index.
#[derive(Default)]
pub(super) struct Coming {
    each: Mutex<HashMap<u64, One>>,
    made: AtomicU64,
    /// Told each time one comes or is no longer coming.
    pub(super) changed: Notify,
}

struct One {
    process: String,
    handler: String,
    /// What it will hear: a topic or a pattern; nothing where that is not
    /// known yet, and it is taken to hear everything.
    hears: Option<String>,
}

/// A handler said to be coming, until this is dropped: once it is on the
/// index, or it has ended without coming to it.
pub struct Expected {
    coming: Arc<Coming>,
    id: u64,
}

impl Coming {
    pub(super) fn expect(self: &Arc<Self>, process: &str, handler: &str, hears: Option<&str>) -> Expected {
        let id = self.made.fetch_add(1, Ordering::SeqCst);
        let one = One { process: process.into(), handler: handler.into(), hears: hears.map(str::to_string) };
        self.each.lock().expect("coming lock").insert(id, one);
        Expected { coming: self.clone(), id }
    }

    /// Those coming that an event on `topic` may be for, each an instance
    /// and a handler's name.
    pub(super) fn for_topic(&self, topic: &str) -> Vec<(String, String)> {
        let each = self.each.lock().expect("coming lock");
        let hears =
            |one: &&One| one.hears.as_deref().is_none_or(|it| it == topic || topic_matches(it, topic));
        each.values().filter(hears).map(|one| (one.process.clone(), one.handler.clone())).collect()
    }
}

impl Drop for Expected {
    fn drop(&mut self) {
        self.coming.each.lock().expect("coming lock").remove(&self.id);
        self.coming.changed.notify_waiters();
    }
}
