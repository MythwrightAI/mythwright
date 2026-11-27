//! A handler that takes turns with others of its instance waits, before it
//! takes its turn for an event, for each other that takes turns with it
//! to have done with what it was handed of that journal before the event,
//! and each written before it with that event too ([`runs::written`]): so
//! handlers that take turns take what they hear in the order it was said,
//! and one event in the order they are written in the text.

use blueprint::{Trigger, TriggerSource};
use journal::Journal;
use kernel::Event;

use super::{Handler, everywhere};
use crate::delivery::Inboxes;

/// What a handler that waited for those it takes turns with came to.
pub(super) enum Behind {
    /// They have taken what they owed before it: its turn is next.
    Taken,
    /// Another journal it hears has something for it, which may be what
    /// one it waits for waits for it to take: the event is given back,
    /// and taken again after that.
    Elsewhere,
    /// It was ended, or told to take no more, first: it takes no turn,
    /// and the event is left as it was handed.
    Ended,
}

impl Handler {
    /// Waits for the others of its text that take turns with it to have
    /// taken what they owe of `heard_in` before `event`, and those written
    /// before it `event` too. One that waits for quiet (`debounce`) gives
    /// nothing back, and nobody waits for it.
    pub(super) async fn behind_those_before(
        &self,
        inbox: &Inboxes,
        event: &Event,
        heard_in: &Journal,
    ) -> Behind {
        // Only those that take turns with it: by a key, or by none where
        // the text says its handlers take turns.
        if self.trigger.turn.is_none() && !self.blueprint.one_at_a_time {
            return Behind::Taken;
        }
        let gives_back = self.trigger.debounce_ms.is_none();
        for (nth, trigger) in self.blueprint.triggers.iter().enumerate() {
            if nth == self.nth || !self.takes_turns_with(trigger) {
                continue;
            }
            let seq = if nth < self.nth { event.seq + 1 } else { event.seq };
            let hears = self.hears(trigger, heard_in);
            let elsewhere = async {
                match gives_back {
                    true => inbox.elsewhere().await,
                    false => std::future::pending().await,
                }
            };
            tokio::select! {
                () = self.written.none_before(nth, heard_in.name(), seq, hears) => {}
                () = elsewhere => return Behind::Elsewhere,
                () = self.cancel.cancelled() => return Behind::Ended,
                () = self.heard.retire.cancelled() => return Behind::Ended,
            }
        }
        Behind::Taken
    }

    /// Whether `trigger`, another handler of this one's text, takes turns
    /// with it and is waited for: one that hears events, by a key where
    /// this one has one and by none where it has none, and that does not
    /// wait for quiet, since what it takes is the last of a burst, when it
    /// comes to be quiet.
    fn takes_turns_with(&self, trigger: &Trigger) -> bool {
        matches!(trigger.source, TriggerSource::Event(_))
            && trigger.debounce_ms.is_none()
            && trigger.turn.is_some() == self.trigger.turn.is_some()
    }

    /// Whether `trigger` hears the journal called `heard_in`, which this
    /// one hears: of two that hear only their project and the factory, or
    /// of one that hears everywhere, it hears whatever this one does.
    fn hears(&self, trigger: &Trigger, heard_in: &Journal) -> bool {
        everywhere(trigger)
            || !everywhere(&self.trigger)
            || self.engine.hears_from(&self.live, false).iter().any(|one| one.name() == heard_in.name())
    }
}
