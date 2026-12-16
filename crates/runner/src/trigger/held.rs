//! A handler that meets the hold on new work ([`crate::Engine::hold_new_work`]):
//! it begins nothing, asks nothing, and takes nothing more.
//!
//! What set it off is left as it was, to be come to again by the next
//! daemon: an event's place unmoved, a poll's last reading, the time an
//! `at:` last fired. So nothing it would have kept is written before the
//! run it is for (`Store::insert_run_beside`): kept first and the run held
//! after, a time of day was taken for fired and that day's run was lost.
//! It says it is held, once, so that what waits can be seen, and by a test
//! that stops the daemon there.

use serde_json::{Value, json};

use super::Handler;

/// What a handler that goes by the clock keeps beside its instance in the
/// write that makes its run: the name it is kept under
/// (`runs::beside::POLL`, `runs::beside::AT`) and the value.
pub(super) type Kept<'a> = (&'static str, &'a Value);

impl Handler {
    /// Says that this handler is held before it would `waits` (`run`, a
    /// run begun; `poll`, its source asked), and waits for good: the
    /// daemon is draining to stop, and ends it.
    pub(super) async fn held<T>(&self, waits: &str) -> T {
        let data = json!({ "handler": self.trigger.name, "waits": waits });
        self.engine.emit("handler.held", kernel::Source::process(&self.live.id), data).await;
        std::future::pending().await
    }
}
