//! A handler paused by its instance's settings (`paused` of what a behaviour
//! hears, card 1637): it takes nothing, and its place among the events stays
//! where it is. Applied again with the condition no longer holding, the
//! handler of the new text takes its name's place and is handed, in order,
//! what was said meanwhile. So pausing is never a gap in what is heard, as
//! stopping an instance and starting another of its name is: that one begins
//! from where it is started.
//!
//! Asked once, as it would begin to listen: the settings it is asked of change
//! only by an apply, which ends this handler and starts the new text's.

use kernel::Fields;
use runs::Trigger;
use runs::holes::Cond;

use super::Handler;
use crate::engine::{Engine, Live};

/// Whether `trigger` is paused in `scope` (its instance's settings), or why that cannot be worked out.
fn holds(trigger: &Trigger, scope: &Fields) -> Result<bool, String> {
    let Some(paused) = &trigger.paused else { return Ok(false) };
    Cond::parse(paused).map_err(|unread| unread.message).and_then(|cond| cond.test(scope))
}

/// What a handler's `paused` is asked of: what is fixed for as long as the handler lives.
fn scope_of(engine: &Engine, live: &Live) -> Fields {
    let mut scope = engine.base_scope(live);
    scope.retain(|name, _| matches!(name.as_str(), "params" | "instance" | "target"));
    scope
}

impl Engine {
    /// Whether the instance `id` is alive and paused by its settings: it has handlers, and each is paused (`paused`
    /// of what it hears). Such an instance takes nothing until it is applied again, so what asks whether it is at
    /// work (a table it writes, removed) may let it be.
    pub async fn is_paused(&self, id: &str) -> bool {
        let Some(live) = self.live(id) else {
            return match self.elsewhere(id).await {
                Some(other) if !std::sync::Arc::ptr_eq(&other.inner, &self.inner) => {
                    Box::pin(other.is_paused(id)).await
                }
                _ => false,
            };
        };
        let (shape, scope) = (live.shape(), scope_of(self, &live));
        !shape.triggers.is_empty()
            && shape.triggers.iter().all(|trigger| holds(trigger, &scope).unwrap_or(true))
    }
}

impl Handler {
    /// Whether its `paused` holds of its instance's settings. Where it does,
    /// it owes nothing to whatever waits on it, and waits here until it is
    /// told to take no more (applied over) or its instance is stopped; where
    /// it cannot be worked out, it hears nothing and says why. False where it
    /// is not paused, and goes on to listen.
    pub(super) async fn paused(&mut self) -> bool {
        let Some(paused) = self.trigger.paused.clone() else { return false };
        match holds(&self.trigger, &scope_of(&self.engine, &self.live)) {
            Ok(false) => return false,
            Ok(true) => {}
            Err(error) => {
                let error = format!(
                    "the handler `{}` hears nothing, because whether it is paused (`{paused}`) could not be \
                     worked out: {error}",
                    self.trigger.name
                );
                self.hears_nothing(error).await;
                return true;
            }
        }
        // Nobody waits on it for what it is not taking: a writer waiting for
        // its hearers, or a handler beside it taking turns with it.
        self.coming.clear();
        self.written.ended(self.nth);
        tokio::select! {
            () = self.cancel.cancelled() => {}
            () = self.heard.retire.cancelled() => {}
        }
        true
    }
}
