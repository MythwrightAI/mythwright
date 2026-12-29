//! What is said to whoever names an external agent while it is away (decision 0023; `docs/design/external-agents.md`,
//! §1.6, card 1156): the channel's speaker, its project's conductor or the factory's bot in a channel of no project,
//! says in the message's thread, once a thread for each time it is away, that nothing answers for it until it
//! connects again (`slotted::external::away_note`). An agent working with no stream open (decision 0045, card 1490) is
//! not away, and nothing is said of it.
//!
//! Said where [`Agents::tell_named`] has just told the agent, so only where it may read the channel and not in a
//! conversation it is in; and only for what a person or another agent said, never what the factory said itself (the
//! speaker answering an ask, its bot, a blueprint's step), where nobody waits on an answer. Not for a message said
//! before this daemon began counting who is connected: whether the agent was then is not known here, and such a
//! message is heard again after a stop that came before its note. Nor where it has been connected since the message
//! was said, which the listener may hear a moment after: it left after it, so it was there to be told. Nor for a
//! message said within the grace after its last stream closed (card 1373), however late the listener comes to it.
//! Once a thread is asked of what was said there already, as an ask's answer is (`talk::Channels::said_already`):
//! the note says, as its run, which agent and which time away it is about, and, as its step, which thread.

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
        if !waits
            || heard.ts < self.inner.presence.began
            || self.inner.presence.there_at(&slot.name, heard.ts)
        {
            return;
        }
        let mut standing = Standing::default();
        if self.presence_of(&slot.name, &mut standing).await.is_err() {
            return;
        }
        // Connected or working after the message was said, and so when it was or since: it has been told, and nothing
        // is said. A stop with no word says only when it connected, which was before a message said under this daemon.
        let left = standing.last_connected.filter(|_| !standing.until_stopped).max(standing.last_worked);
        if standing.connected.is_some()
            || standing.working.is_some()
            || left.is_some_and(|left| left > heard.ts)
        {
            return;
        }
        let (mut note, run) = away_note(&slot.name, &standing, slot.active, self.inner.journal.now_ms());
        if let Some(project) = within.project.as_deref()
            && let Ok(team) = self.team(project).await
            && team["root"] == slot.name
            && let Ok(slots) = self.slots().await
            && let Some(architect) = slots.iter().find(|s| {
                s.project.as_deref() == Some(project)
                    && s.role == "architect"
                    && s.active
                    && !s.leaving
                    && within.members.iter().any(|m| m.actor == format!("agent:{}", s.name))
            })
        {
            note.push_str(&format!(" You can ask the architect explicitly by naming {}.", architect.name));
        }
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
