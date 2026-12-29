//! Who an event may be handed to, by what the event says hearing it
//! takes ([`kernel::Source::takes`]).
//!
//! An event of something that is not everybody's to read says so. What
//! it says is a scope, held by whoever may read the thing (a record of a
//! table that is kept private), or `member:<what>`, for something kept
//! to those who are of it, which no scope answers for: holding
//! everything is not being one of them
//! ([`kernel::principal::covers`]). Who is of a thing is not the
//! journal's to know. It asks what was installed
//! ([`Journal::members_with`]) by whoever keeps that, at the moment the
//! event is handed over, and with nothing installed it answers no. One
//! thing it answers itself: what is one actor's alone
//! (`member:own:<actor>`, [`kernel::principal::own`]: somebody's own
//! themes) is handed to that actor and to nobody else.
//!
//! This is the one place `takes` is read. Whatever hands an event to
//! somebody (a stream, a handler, a count, what a run kept of the event
//! that set it off) asks [`Journal::may_tell`], and beside it whatever
//! the event's topic takes, which is its own to know; a test of the API
//! suite reads the source for anything that reads `takes` for itself.
//!
//! **What an event is of** ([`Journal::whose`]) is asked beside what it
//! takes, of whoever does not open everything. What is said of a channel
//! (`channel.*`) is asked for as the channel is, by where it is now
//! ([`crate::channels`]), whatever the event says of a project. Anything
//! else that says a channel (an agent's turn that answers in one, whose
//! words are the channel's) is asked for as its channel is and as its
//! project is, both. A name said that was an agent's (`agent.named`) is asked
//! for by the agent's own project too. What a process said of neither is its project's, and
//! what says a workspace is the workspace's members'. Anything else is the
//! factory's own only where it is listed ([`crate::FACTORYS`]); what is
//! not is kept back, and told only to whoever opens everything.

use std::any::Any;
use std::sync::{Arc, OnceLock};

use kernel::place::AGENT_PROJECT;
use kernel::principal::{OWN, covers, kept_to};
use kernel::{Event, Opens, Principal};

/// What an event is of, for who is told it (`Journal::whose`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Whose {
    /// The factory's own: everybody's who may hear its topic.
    Factory,
    Project(String),
    /// A page's place, or a workspace, whose own a channel is.
    Place(kernel::topics::Place),
    /// Not known: told only to whoever opens everything.
    Unknown,
}

use crate::Journal;

/// What answers whether somebody is one of those a thing is kept to. It
/// is handed what follows `member:` in what the event takes, who asks as
/// an actor (a key is its maker's), and what they hold; it is asked each
/// time an event is handed over, so it answers from what it has in hand
/// and waits for nothing.
pub type Members = Arc<dyn Fn(&str, &str, &[String]) -> bool + Send + Sync>;

/// What an answer for `member:` answers from, where whoever said the
/// answer keeps that for a later saying to be handed back.
type From = Arc<dyn Any + Send + Sync>;

/// The project of a process, by its id (`Opened::process`).
pub type ProcessOf = dyn Fn(&str) -> Option<Option<String>> + Send + Sync;

/// What answers, for what is told, who opens what (decision 0012, D6): what an actor opens now, and the project a
/// process is of. Each is asked as an event is handed over, from what is kept in memory, and waits for nothing.
#[derive(Clone)]
pub struct Opened {
    /// What the actor of `may_tell_as` opens now.
    pub actor: Arc<dyn Fn(&str) -> Opens + Send + Sync>,
    /// The project of a process, by its id: `Some(None)` for one of no project (the factory's), `None` for one not
    /// known.
    pub process: Arc<ProcessOf>,
}

/// Whether `opens` opens what is `whose`.
fn opened(opens: &Opens, whose: &Whose) -> bool {
    match whose {
        _ if opens.every() => true,
        Whose::Factory => true,
        Whose::Project(project) => opens.project_opened(project),
        Whose::Place(place) => opens.place_opened(Some(place)),
        Whose::Unknown => false,
    }
}

/// What every journal of a factory asks, held once for all of them.
#[derive(Default)]
pub(crate) struct Told {
    members: OnceLock<(Members, Option<From>)>,
    opened: OnceLock<Opened>,
    pub(crate) channels: crate::channels::Channels,
}

/// What `event` says under `key`, where it says anything.
fn said<'a>(event: &'a Event, key: &str) -> Option<&'a str> {
    event.data.get(key).and_then(serde_json::Value::as_str).filter(|one| !one.is_empty())
}

/// What hearing `event` takes.
fn takes(event: &Event) -> Option<&str> {
    event.source.takes.as_deref()
}

/// Whether `event` is said to somebody alone (`member:own:`): it is theirs whatever it is of, and that they are who it
/// is said to is asked with what it takes.
fn to_somebody(event: &Event) -> bool {
    takes(event).and_then(kept_to).is_some_and(|of| of.starts_with(OWN))
}

/// Whether hearing `event` takes being of something (`member:`), whatever that is.
fn to_members(event: &Event) -> bool {
    takes(event).and_then(kept_to).is_some()
}

/// The families of events whose `channel` is a channel of the factory's. What a blueprint or a caller calls `channel`
/// in an event of its own is its own word.
const OF_CHANNELS: &[&str] = &["channel.", "agent.", "message.", "trash.", "inbox."];

/// The channel `event` says it was said in, or answers in.
fn channel_of(event: &Event) -> Option<&str> {
    said(event, "channel").filter(|_| OF_CHANNELS.iter().any(|family| event.topic.starts_with(family)))
}

/// The process whose project `event` is asked for by: the one that said it, where the event says no project and no
/// channel. For what can look a process up that is not in hand (`runner::Engine::hears`).
pub fn by_process(event: &Event) -> Option<&str> {
    let says = said(event, "project").is_some() || channel_of(event).is_some() || to_somebody(event);
    event.source.instance.as_deref().filter(|_| !says)
}

impl Journal {
    /// Says what answers for `member:`. Said once, by whoever keeps who
    /// is of what, as the daemon starts; until then nobody is told an
    /// event kept to its members, and what is said a second time is not
    /// taken.
    pub fn members_with(&self, members: Members) {
        let _ = self.inner.told.members.set((members, None));
    }

    /// The same, by whoever answers from something it keeps in memory
    /// (`from`: who is in what), which it changes as that changes. It is
    /// still said once: `answer` is asked for only where nothing was
    /// said, and whoever says it is handed what the answer that stands
    /// answers from. So what keeps who is of what, opened a second time
    /// over the same journal (a test's daemon "started again" on a
    /// journal in memory), changes the one memory that is asked, and
    /// not one of its own that nothing asks: a member who left through
    /// the second would go on being told. Nothing, where what stands
    /// answers from something else, or from nothing.
    pub fn members_from<T: Any + Send + Sync>(
        &self,
        from: Arc<T>,
        answer: impl FnOnce(Arc<T>) -> Members,
    ) -> Option<Arc<T>> {
        let said = self.inner.told.members.get_or_init(|| (answer(from.clone()), Some(from)));
        said.1.clone().and_then(|from| from.downcast::<T>().ok())
    }

    /// Says what answers who opens what (`Opened`). Said once, as the daemon starts; until then an event is held to
    /// what it says of itself alone: its project, and a page's place.
    pub fn opened_with(&self, opened: Opened) {
        let _ = self.inner.told.opened.set(opened);
    }

    /// Whether `who` may be handed `event`, as far as what the event
    /// itself takes goes: one that takes nothing is not kept from
    /// anybody here, and one of a project they do not open is (decision
    /// 0008, D6). What its topic takes is asked beside this.
    pub fn may_tell(&self, who: &Principal, event: &Event) -> bool {
        self.tells(event, &who.scopes, || who.actor()) && self.opens(&who.opens, event)
    }

    /// The same, of whoever is known only by the actor they were and what
    /// they held: somebody who asked for something that goes on without
    /// them. What they open is what they open now.
    pub fn may_tell_as(&self, actor: &str, held: &[String], event: &Event) -> bool {
        self.tells(event, held, || actor) && self.opened_by(actor, event)
    }

    /// Whether whoever holds `held` has what hearing something took (`takes`), where the event itself is no longer in
    /// hand: a notice, or a change somebody follows, kept with what its event took. Whose the event was is not known
    /// from that, and was asked as it was said ([`Journal::opened_by`]) or is asked of the thing that changed.
    pub fn may_take(&self, actor: &str, held: &[String], takes: Option<&str>) -> bool {
        self.covered(takes, held, || actor)
    }

    /// Whether `actor` opens now what `event` is of: the half of [`Journal::may_tell_as`] beside what it takes.
    pub fn opened_by(&self, actor: &str, event: &Event) -> bool {
        match self.inner.told.opened.get() {
            Some(opened) => self.opens(&(opened.actor)(actor), event),
            // Nothing says who opens what: a journal used alone, with no people (a conductor's own suite). The node
            // says it as it starts, before anything is run, taken up or told (`api::whose`).
            None => true,
        }
    }

    /// [`Journal::may_tell`], where whose `event` is was read already, as what hears it can, waiting for it
    /// (`runner::Engine::hears`).
    pub fn may_tell_of(&self, who: &Principal, event: &Event, whose: &Whose) -> bool {
        self.tells(event, &who.scopes, || who.actor())
            && opened(&who.opens, whose)
            && self.beside_opened(&who.opens, event)
    }

    /// What `actor` opens now, where the node said what answers it (`Opened`): what a process acts with at each step
    /// is worked out so, never trusted from what was kept of it (decision 0012, PM8).
    pub fn opens_now(&self, actor: &str) -> Option<Opens> {
        self.inner.told.opened.get().map(|opened| (opened.actor)(actor))
    }

    /// Whether `opens` opens the channel of this id as it is now: its project, or the workspace it is the own of; a
    /// conversation is its people's, whatever they open. For what is kept of a channel and shown later (somebody's
    /// inbox, what they follow), as an event of it is asked for. Nothing for a channel that is not known, as one made in
    /// a write that is not kept yet is not. Answered from memory, so that it may be asked inside a write.
    pub fn opens_channel(&self, opens: &Opens, channel: &str) -> Option<bool> {
        match self.whose_channel(channel) {
            _ if opens.every() => Some(true),
            Whose::Unknown => None,
            whose => Some(opened(opens, &whose)),
        }
    }

    /// Whether `opens` opens what `event` is of.
    fn opens(&self, opens: &Opens, event: &Event) -> bool {
        opens.every() || (opened(opens, &self.whose(event)) && self.beside_opened(opens, event))
    }

    /// Whether `opens` opens what `event` is of beside what it is asked for by ([`Journal::whose`]): the channel it was
    /// said in, and the project of the agent a name said there was ([`AGENT_PROJECT`]), whose own that is to tell.
    fn beside_opened(&self, opens: &Opens, event: &Event) -> bool {
        let agents = said(event, AGENT_PROJECT).filter(|_| event.topic.starts_with("agent."));
        agents.is_none_or(|project| opens.project_opened(project)) && self.channel_opened(opens, event)
    }

    /// Whether `opens` opens the channel that something of a project says it was said in or answers in.
    fn channel_opened(&self, opens: &Opens, event: &Event) -> bool {
        if opens.every() || event.topic.starts_with("channel.") || to_somebody(event) {
            return true;
        }
        match (said(event, "project"), channel_of(event)) {
            (Some(_), Some(channel)) => opened(opens, &self.whose_channel(channel)),
            // Of no project it was asked for as its channel is already ([`Journal::whose`]).
            _ => true,
        }
    }

    /// What `event` is of: where its channel is now, for what is said of a channel; the project it says, or a page's
    /// place (said with it, `place`); the project of the process that said it; the workspace it says; or the
    /// factory's, where it is listed as that ([`crate::FACTORYS`]). An event of the factory's own place that says no place (one
    /// said before places were said) is told only to whoever opens everything, as is one of a channel or a process not
    /// known, and one that says nothing and is not listed.
    pub fn whose(&self, event: &Event) -> Whose {
        let channel = channel_of(event).map(|channel| self.whose_channel(channel));
        if event.topic.starts_with("channel.")
            && let Some(whose) = channel.as_ref().filter(|whose| **whose != Whose::Unknown)
        {
            return whose.clone();
        }
        match said(event, "project") {
            Some(place) if place == kernel::place::FACTORY => {
                let place = event.data.get("place").and_then(serde_json::Value::as_object);
                return place.and_then(kernel::topics::Place::of).map_or(Whose::Unknown, Whose::Place);
            }
            Some(project) => return Whose::Project(project.to_string()),
            None if to_somebody(event) => return Whose::Factory,
            None => {}
        }
        if let Some(process) = by_process(event) {
            return match self.inner.told.opened.get().and_then(|opened| (opened.process)(process)) {
                Some(Some(project)) => Whose::Project(project),
                Some(None) => Whose::Factory,
                None => Whose::Unknown,
            };
        }
        let workspace = || {
            let workspace = said(event, "workspace")?;
            Some(Whose::Place(kernel::topics::Place::Workspace(workspace.to_string())))
        };
        match channel {
            // One that is not known (it was removed before the daemon started): the workspace it says it was of.
            Some(Whose::Unknown) => workspace().unwrap_or(Whose::Unknown),
            Some(whose) => whose,
            // Kept to those who are of something, somebody's inbox among them: who they are is asked with what it
            // takes, and it is nobody else's to hear, so it needs no listing.
            None => workspace().unwrap_or(match to_members(event) || crate::factorys(&event.topic) {
                true => Whose::Factory,
                false => Whose::Unknown,
            }),
        }
    }

    fn tells<A: AsRef<str>>(&self, event: &Event, held: &[String], actor: impl FnOnce() -> A) -> bool {
        self.covered(takes(event), held, actor)
    }

    fn covered<A: AsRef<str>>(
        &self,
        takes: Option<&str>,
        held: &[String],
        actor: impl FnOnce() -> A,
    ) -> bool {
        let Some(takes) = takes else { return true };
        match kept_to(takes) {
            // One actor's alone, or a few actors' and whoever holds a scope it
            // names: theirs to hear and nobody else's, which asks nothing of
            // whoever keeps who is of what.
            Some(of) if of.starts_with(OWN) => {
                kernel::principal::owns(&of[OWN.len()..], actor().as_ref(), held)
            }
            Some(of) => {
                self.inner.told.members.get().is_some_and(|(members, _)| members(of, actor().as_ref(), held))
            }
            None => covers(held, takes),
        }
    }
}
