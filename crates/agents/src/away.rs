//! What is said to whoever names an external agent while it is away (decision 0023; `docs/design/external-agents.md`,
//! §1.6, card 1156): the channel's speaker, its project's conductor or the factory's bot in a channel of no project,
//! says in the message's thread, once a thread for each time it is away, that nothing answers for it until it
//! connects again (`slotted::external::away_note`).
//!
//! Said where [`Agents::tell_named`] has just told the agent, so only where it may read the channel and not in a
//! conversation it is in; and only for what a person or another agent said, never what the factory said itself (the
//! speaker answering an ask, its bot, a blueprint's step), where nobody waits on an answer. Not for a message said
//! before this daemon began counting who is connected: whether the agent was then is not known here, and such a
//! message is heard again after a stop that came before its note. Once a thread is asked of what was said there
//! already, as an ask's answer is (`talk::Channels::said_already`): the note says, as its run, which agent and which
//! time away it is about, and, as its step, which thread.

use kernel::Event;
use studio::{Place, SaidBy};

use crate::external::{Standing, away_note};
use crate::{Agents, Slot};

impl Agents {
    /// Says in the thread of the message `heard`, said in `within` and naming `slot`, that the agent is away, where it
    /// is and nothing like it was said there for this time away.
    pub(crate) async fn note_away(&self, slot: &Slot, within: &studio::Channel, heard: &Event) {
        let author = heard.data["author"].as_str().unwrap_or_default();
        let waits = author.starts_with("user:") || author.starts_with("agent:");
        if !waits || heard.ts < self.inner.presence.began || self.is_connected(&slot.name) {
            return;
        }
        let mut standing = Standing::default();
        if self.presence_of(&slot.name, &mut standing).await.is_err() {
            return;
        }
        let (note, run) = away_note(&slot.name, &standing, slot.active, self.inner.journal.now_ms());
        let Some(root) = heard.data["thread"].as_str().or(heard.data["id"].as_str()) else { return };
        let said_by = SaidBy {
            behaviour: "away".into(),
            instance: slot.name.clone(),
            run,
            step: root.into(),
            ..SaidBy::default()
        };
        let channels = &self.inner.studio.channels;
        let own =
            studio::Channels::daemon("whether the factory said in a thread that an external agent is away");
        if !matches!(channels.said_already(&own, &said_by).await, Ok(None)) {
            return;
        }
        let place = Place { thread: Some(root), said_by: Some(&said_by), ..Place::default() };
        let _ = channels.post_speaker(&own, &within.id, &note, place).await;
    }
}
