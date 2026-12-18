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
    /// Whether the instance `id` is alive and paused by its settings, and nothing of it at work: each of its handlers
    /// has found that it is paused and is at rest (`Live::paused`), and no run of it is under way, of any flow or
    /// text (a run that takes its turn by a key is not waited for as it takes another text, and goes on beside),
    /// read whole from what keeps the runs under way. Said only of what is positively so: one whose pause cannot
    /// be worked out, not started yet, not known here, or whose runs cannot be read, is not paused. So what asks
    /// whether it is at work (a table it writes, removed) may let it be only then.
    pub async fn is_paused(&self, id: &str) -> bool {
        let Some(live) = self.live(id) else {
            return match self.elsewhere(id).await {
                Some(other) if !std::sync::Arc::ptr_eq(&other.inner, &self.inner) => {
                    Box::pin(other.is_paused(id)).await
                }
                _ => false,
            };
        };
        let shape = live.shape();
        let rests = {
            let at_rest = live.paused.lock().expect("live lock");
            !shape.triggers.is_empty() && shape.triggers.iter().all(|trigger| at_rest.contains(&trigger.name))
        };
        rests && matches!(self.inner.store.under_way_count(id).await, Ok(0))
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
        // What cannot be read is said possibly: the side to be wrong on.
        for journal in self.journal().every() {
            let place = match self.inner.store.least_place(id, journal.name()).await {
                Ok(Some(place)) => place,
                Ok(None) => continue,
                Err(_) => return true,
            };
            if place >= journal.taken() {
                continue;
            }
            let first = journal::EventQuery { limit: 1, ..journal::EventQuery::default() };
            match journal.read(first).await {
                Ok(kept) if kept.first().is_some_and(|oldest| oldest.seq > place + 1) => return true,
                Ok(_) => {}
                Err(_) => return true,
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
        let _at_rest = AtRest::of(&self.live, &self.trigger.name);
        // An observer woken by this must already see the handler in is_paused.
        let data = serde_json::json!({ "handler": self.trigger.name });
        self.engine.emit("handler.paused", kernel::Source::process(&self.live.id), data).await;
        tokio::select! {
            () = self.cancel.cancelled() => {}
            () = self.heard.retire.cancelled() => {}
        }
        true
    }
}

/// A handler at rest because it is paused, said so on its instance for as long as it is ([`Engine::is_paused`]),
/// and no longer once it is told to take no more, however its task ends.
struct AtRest {
    live: std::sync::Arc<Live>,
    name: String,
}

impl AtRest {
    fn of(live: &std::sync::Arc<Live>, name: &str) -> AtRest {
        live.paused.lock().expect("live lock").insert(name.to_string());
        AtRest { live: live.clone(), name: name.to_string() }
    }
}

impl Drop for AtRest {
    fn drop(&mut self) {
        self.live.paused.lock().expect("live lock").remove(&self.name);
    }
}
