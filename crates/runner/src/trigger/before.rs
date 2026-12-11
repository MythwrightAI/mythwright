//! A handler that takes turns with others of its instance waits, before it
//! takes its turn for an event, for each other that takes turns with it
//! to have done with what it was handed of that journal before the event,
//! and each written before it with that event too ([`runs::written`]): so
//! handlers that take turns take what they hear in the order it was said,
//! and one event in the order they are written in the text.

use journal::Journal;
use kernel::Event;
use runs::{Trigger, TriggerSource};

use super::{Handler, everywhere};
use crate::delivery::Inboxes;

/// What a handler that waited for those it takes turns with came to.
pub(super) enum Behind {
    /// They have taken what they owed before it: its turn is next.
    Taken,
    /// Another journal it hears has something new for it, or something
    /// whose turn has come, which may be what one it waits for waits for it
    /// to take: the event is given back, and taken again after that.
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
        if self.trigger.turn.is_none() && !self.shape.one_at_a_time {
            return Behind::Taken;
        }
        let elsewhere = async {
            match self.trigger.debounce_ms.is_none() {
                true => self.elsewhere(inbox).await,
                false => std::future::pending().await,
            }
        };
        tokio::select! {
            biased;
            () = self.cancel.cancelled() => Behind::Ended,
            () = self.heard.retire.cancelled() => Behind::Ended,
            () = self.its_turn(heard_in.name(), event.seq) => Behind::Taken,
            () = elsewhere => Behind::Elsewhere,
        }
    }

    /// Waits until each other of its text that takes turns with it has
    /// taken what it owes of the journal called `journal` before the event
    /// numbered `seq`, and each written before it that event too.
    async fn its_turn(&self, journal: &str, seq: u64) {
        for (nth, trigger) in self.shape.triggers.iter().enumerate() {
            if nth == self.nth || !self.takes_turns_with(trigger) {
                continue;
            }
            let seq = if nth < self.nth { seq + 1 } else { seq };
            self.written.none_before(nth, journal, seq, self.hears(trigger, journal)).await;
        }
    }

    /// Waits until another journal it hears has something for it that it
    /// has not in hand, or one is made ([`Inboxes::elsewhere`]), or the turn
    /// of what another has in hand (read, or given back) has come: only
    /// then is what it holds given back for that. One given back is so
    /// taken again only once those it waits for have moved, and never by
    /// turns with another that waits as it does, which held the one thread
    /// of a runtime for as long as those it waited for could not run on it
    /// (card 1250).
    async fn elsewhere(&self, inbox: &Inboxes) {
        let fronts = inbox.fronts();
        let mut turns: Vec<_> =
            fronts.iter().map(|(journal, seq)| Box::pin(self.its_turn(journal.name(), *seq))).collect();
        let mut new = Box::pin(inbox.elsewhere());
        std::future::poll_fn(|cx| {
            if turns.iter_mut().any(|turn| turn.as_mut().poll(cx).is_ready()) {
                return std::task::Poll::Ready(());
            }
            new.as_mut().poll(cx)
        })
        .await;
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
    fn hears(&self, trigger: &Trigger, heard_in: &str) -> bool {
        everywhere(trigger)
            || !everywhere(&self.trigger)
            || self.engine.hears_from(&self.live, false).iter().any(|one| one.name() == heard_in)
    }
}
