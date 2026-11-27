//! A handler that takes turns with others of its instance waits, before it
//! takes its turn for an event, for each written before it that takes
//! turns with it and is handed the same event to have done with it
//! ([`runs::written`]): so handlers that hear one event take it in the
//! order they are written in the text, one after the other.

use blueprint::{Address, Trigger, TriggerSource};
use journal::Journal;
use kernel::Event;
use kernel::event::topic_matches;
use serde_json::Value;

use super::{Handler, everywhere};

impl Handler {
    /// Waits for those written before this handler that `event` (heard in
    /// `heard_in`, and `value` as a run is handed it) comes to the same
    /// turn of. False when this handler was ended, or told to take no
    /// more, first: then it takes no turn, and the event is left as it
    /// was handed.
    pub(super) async fn behind_those_before(&self, event: &Event, value: &Value, heard_in: &Journal) -> bool {
        let mine = self.key(value);
        // Only those that take turns with it: by the same key, or all of
        // them where the text says so and neither takes turns by a key.
        if mine.is_none() && !self.blueprint.one_at_a_time {
            return true;
        }
        let before = self.blueprint.triggers.iter().take(self.nth).enumerate();
        for (nth, trigger) in before {
            if !self.handed(trigger, event, heard_in) || self.key_of(trigger, value) != mine {
                continue;
            }
            tokio::select! {
                () = self.written.past(nth, heard_in.name(), event.seq) => {}
                () = self.cancel.cancelled() => return false,
                () = self.heard.retire.cancelled() => return false,
            }
        }
        true
    }

    /// Whether `trigger`, a handler of this one's text, is handed `event`:
    /// it hears events on its topic, of that journal, addressed as its
    /// `for:` says. One that waits for quiet (`debounce`) takes the last of
    /// a burst, when it comes to be quiet, and holds nobody up.
    fn handed(&self, trigger: &Trigger, event: &Event, heard_in: &Journal) -> bool {
        let TriggerSource::Event(pattern) = &trigger.source else { return false };
        if trigger.debounce_ms.is_some() || !topic_matches(pattern, &event.topic) {
            return false;
        }
        // Of two that hear only their project and the factory, or of one
        // that hears everywhere, it hears whatever this one does.
        let hears = everywhere(trigger)
            || !everywhere(&self.trigger)
            || self.engine.hears_from(&self.live, false).iter().any(|one| one.name() == heard_in.name());
        let mut scope = self.engine.base_scope(&self.live);
        scope.retain(|name, _| matches!(name.as_str(), "params" | "instance" | "target"));
        hears && Address::of(&trigger.address, &scope).is_ok_and(|address| address.carried_by(&event.data))
    }
}
