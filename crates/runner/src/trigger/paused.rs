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
    /// Whether the instance `id` is alive and paused by its settings: it has handlers, each is paused (`paused` of
    /// what it hears), and no run of one is under way. Such an instance takes nothing until it is applied again, so what asks whether it is at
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
        if shape.triggers.is_empty()
            || !shape.triggers.iter().all(|trigger| holds(trigger, &scope).unwrap_or(true))
        {
            return false;
        }
        // Given its settings paused while a run of a handler was under way, that run ends on what it began with:
        // until it has, it is still at work.
        let ran = self.inner.store.runs(id, 50).await.unwrap_or_default();
        !ran.iter().any(|run| run.status == runs::RunStatus::Running && run.flow.starts_with("on."))
    }
}

impl Engine {
    /// Whether what `id`'s handlers have yet to take may have gone from a journal before they take it: a handler's
    /// place is below what the journal has taken out (`Journal::taken`) and the oldest event it still keeps comes
    /// after that place. Possibly, and never how much: what the journal says it took includes the last event there
    /// was as it was opened, and numbers have gaps. For whoever turns on something paused, to say so (card 1637).
    pub async fn possibly_missed(&self, id: &str) -> bool {
        if self.live(id).is_none()
            && let Some(other) = self.elsewhere(id).await
            && !std::sync::Arc::ptr_eq(&other.inner, &self.inner)
        {
            return Box::pin(other.possibly_missed(id)).await;
        }
        for journal in self.journal().every() {
            let Ok(Some(place)) = self.inner.store.least_place(id, journal.name()).await else { continue };
            if place >= journal.taken() {
                continue;
            }
            let first = journal::EventQuery { limit: 1, ..journal::EventQuery::default() };
            let oldest = journal.read(first).await.ok().and_then(|kept| kept.first().map(|event| event.seq));
            if oldest.is_some_and(|oldest| oldest > place + 1) {
                return true;
            }
        }
        false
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
