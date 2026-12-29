//! An agent in a channel kept to its members.
//!
//! A channel may be kept to its members (`talk::kept`), and an agent that
//! is in one is a way out of it unless it is held: anybody who may ask
//! it elsewhere could have it read the channel out, what it was asked
//! there and what it answered are its turns', and its key reads whatever
//! it is in. What holds it is here.
//!
//! **Its key opens the channel only while a turn asked there is in
//! hand.** A turn is of a kept channel where its conversation is that
//! channel's: it was asked there, it says its answer there, or it goes
//! on with a conversation held there ([`Agents::kept_of`]). Which that
//! is, is written on the turn as it is queued (`turns.kept`) and is
//! never another afterwards. While such a turn is in hand this crate
//! remembers it ([`Hand`]): from just before the write that says it
//! began, so that whoever hears that it began finds the channel open to
//! its agent (given back where that write did not begin it), until just
//! before the write that says it ended. That memory is what `talk` asks
//! each time the agent reads the channel or is handed an event of it
//! (`Channels::asked_with`). It is filled from the turns' rows as agents are
//! opened, so a daemon that comes back opens the channel to an agent
//! again only for the turn it finds in hand. An agent does one thing at
//! a time, so while its program is at work on something asked elsewhere
//! no turn of a kept channel is in hand, and its key opens none.
//!
//! **An agent the factory does not start is in one as a person is.**
//! It is somebody's program outside the factory, as a person with a key
//! is: nothing is started for it, so nothing of what holds a started
//! agent's program applies to it (no wall, no home, no sign-in, no turn),
//! and what it reads there it reads as whoever runs it does. Its own
//! credential opens a kept channel it is in whenever it asks, holding
//! the channels' scope, and no other; which agents are such is
//! remembered here too ([`Hand::outside`]), from the slots as agents
//! are opened and as one is invited or taken away, and is what `talk`
//! asks beside whether a turn is in hand (`Channels::outside_with`).
//!
//! **An agent with no wall is in no kept channel.** Its program sees
//! this device as whoever runs the daemon does, and what it read there
//! is in the one home every turn of its has. It is refused where it
//! would be brought into one, an agent that is in one and is then told
//! to work with no wall leaves it, which is said there, and so does
//! every agent of a factory that is started holding no walls.
//!
//! **An agent may be one kept channel's alone.** A channel may say that
//! its agents are asked nowhere else (`talk::kept`), and an agent that
//! is in such a one is given no work anywhere but there: not by a
//! message said to it in another channel, where the factory says why
//! it was not asked, not by a step that names it, and not as whichever
//! agent of a role is free ([`Agents::alone_in`], asked where work is
//! queued and where those who could take it are listed). An agent is
//! brought into no second kept channel while one holds it so, nor into
//! one that would while it is in another.
//!
//! **Its program has a home of its own for each kept channel.** Behind
//! its wall an agent's program is shown a home of its own where the home
//! of whoever runs the daemon is (`crate::walled`), and that is where a
//! program keeps what it was asked and what it made of it. A turn of a
//! kept channel is shown the home that is that channel's
//! ([`Agents::home_for`]), and a turn of anything else the one it always
//! had, so neither finds what the other left; an agent that works in no
//! project works in a folder of that channel's too. Its sign-in is
//! carried: a key or a token the factory holds is a value it is handed
//! each turn, and one that signs in as whoever runs the daemon is shown,
//! in every home, what its package says is its sign-in
//! (`agent.wall.signin`), where it is, so that a sign-in its program
//! renews in one home is the one every other reads.
//!
//! **An agent whose sign-in cannot be told from what it is asked is in
//! no kept channel.** A program that keeps its sign-in and its
//! conversations in one place keeps both there whatever home it is
//! shown, and that place is not the agent's alone: every agent signed
//! in the same way is shown it. Such is one that signs in as whoever
//! runs the daemon while its package does not say which of what it
//! keeps is its sign-in, one the daemon's own environment names a
//! folder for, and one that may be handed a folder the factory holds
//! ([`Agents::unparted`], asked as things stand each time). It is
//! refused where it would be brought in, in a sentence that says the
//! ways out, and one that comes to be so while it is in a kept channel
//! (what it signs in with was changed, its package was replaced by one
//! that says less, a folder was added to what it may draw, the daemon
//! was started another way) leaves it, which is said there, as one told
//! to work with no wall does ([`Agents::settle_kept`]).
//!
//! **What it kept of a channel goes with its place in it.** When an
//! agent leaves a kept channel ([`Agents::leave_channel`], or by being
//! told to work with no wall), when the channel is taken away
//! ([`Agents::forget_kept`]) and when the agent is (`crate::removed`),
//! the folder that was its own for that channel goes, and so does what
//! its program remembered of the conversations held there
//! (`agent.session`); with a turn of the channel still in hand, when
//! that turn has ended. Of a channel that is taken away, the turns that
//! stay as work a step asked for keep when they were and what they
//! cost, and none of their words. A copy of a factory takes none of
//! these folders: no agent's folder is in one.
//!
//! **What is said of such a turn is said to the channel's members.**
//! That it was queued, began and ended, and what its program prints as
//! it works, take being a member, as what is said in the channel does.
//! Somebody who does not read the channel is shown of the turn when it
//! was, how long it took and what it cost, and none of its words
//! ([`Agents::turns_for`]).
//!
//! **A turn of a project not opened is not there**, nor one of no project
//! asked in a channel not read. That is asked of each turn before any of
//! the above, by whose its row says it is and never by whose its agent is
//! now ([`opened`]): an agent may have been taken away or moved since, or
//! be of no project and only have been asked there. What lists turns, what
//! says what is in hand (`crate::athand`) or worked at (`crate::plans`)
//! and what stops one (`crate::calledoff`) all ask it.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::ffi::OsString;
use std::path::{Path, PathBuf};

use hosting::opened::{Folder, Is};
use journal::Prepared;
use kernel::{Error, Opens, Principal, Result};
use rusqlite::params;

use crate::{Agents, Slot, TurnInfo};

pub(crate) use slotted::kept::{Hand, PLACES, Theirs, theirs};

/// Where a turn's row says it was asked (`TurnInfo`), which says whose it is.
#[derive(Clone, Copy)]
pub(crate) struct Asked<'a> {
    pub project: Option<&'a str>,
    pub channel: Option<&'a str>,
    pub kept: Option<&'a str>,
}

impl<'a> Asked<'a> {
    fn of(turn: &'a TurnInfo) -> Asked<'a> {
        let (project, channel) = (turn.project.as_deref(), turn.channel.as_deref());
        Asked { project, channel, kept: turn.kept.as_deref() }
    }
}

/// How a turn's agent stands to somebody who asks for the turn.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Shown {
    /// Nobody has the name, or whoever has it is not shown to them, which is the same to them.
    NotThere,
    /// Shown to them, and of no project.
    OfNone,
    /// Shown to them, and of a project.
    OfOne,
}

impl Shown {
    pub(crate) fn of(agent: Option<&Slot>, by: &Principal) -> Shown {
        match agent.filter(|agent| agent.shown_to(by)) {
            None => Shown::NotThere,
            Some(agent) if agent.project.as_deref().is_none_or(str::is_empty) => Shown::OfNone,
            Some(_) => Shown::OfOne,
        }
    }
}

/// The leave somebody has for each channel asked about so far: none, where they do not read it.
pub(crate) type Leave = HashMap<String, Option<studio::Reader>>;

/// Whether `leave` holds leave for the channel whose id is `channel`, which is what a turn may be there by. A turn from
/// before a step's kept the id may keep the channel's name, and a name is whatever channel has it now: that opens
/// nothing.
fn reads_by_id(leave: &Leave, channel: &str) -> bool {
    leave.get(channel).and_then(Option::as_ref).is_some_and(|reader| reader.channel() == Some(channel))
}

/// Whether a turn is there for somebody who opens `opens` and reads the channels `reads` says:
///
/// - a project's, where they open that project now;
/// - one from before a turn said whose it is, as its agent's own project's, where that is shown to them;
/// - any other, for whoever opens every project, and besides: one asked in a channel, where they read the channel,
///   whatever has become of its agent; and one asked in none, where its agent is shown to them. So is one of a channel
///   kept to its members, which is then without its words to who does not read it.
pub(crate) fn opened(whose: Asked<'_>, agent: Shown, opens: &Opens, reads: impl Fn(&str) -> bool) -> bool {
    match whose.project {
        Some(project) if !project.is_empty() => return opens.project_opened(project),
        None if agent == Shown::OfOne => return true,
        _ => {}
    }
    let there = agent != Shown::NotThere;
    opens.every()
        || match (whose.kept, whose.channel) {
            (Some(kept), _) => there || reads(kept),
            (None, Some(channel)) => reads(channel),
            (None, None) => there,
        }
}

impl Agents {
    /// Asks once whether `by` reads `channel`, and keeps the answer in `leave`.
    pub(crate) async fn ask_leave(&self, channel: &str, by: &Principal, leave: &mut Leave) {
        if !leave.contains_key(channel) {
            let reader = self.inner.studio.channels.may_read(channel, by).await.ok();
            leave.insert(channel.to_string(), reader);
        }
    }

    /// Whether `turn` is there for `by` ([`opened`]), where `agent` has its slot's name now, if anybody has. A turn of
    /// an earlier agent of the name is none of that one's.
    pub(crate) async fn there_for(
        &self,
        turn: &TurnInfo,
        agent: Option<&Slot>,
        by: &Principal,
        leave: &mut Leave,
    ) -> bool {
        let whose = Asked::of(turn);
        // Asked only where the answer goes by it.
        let by_channel = !by.opens.every() && whose.project.is_none_or(str::is_empty);
        if let Some(channel) = whose.kept.or(whose.channel).filter(|_| by_channel) {
            self.ask_leave(channel, by, leave).await;
        }
        let agent = Shown::of(agent.filter(|agent| turn.nth > agent.since), by);
        opened(whose, agent, &by.opens, |channel| reads_by_id(leave, channel))
    }

    /// Why `slot`'s program works with no wall, where it does: its own
    /// row says so, or this factory holds none whatever a row says.
    fn unwalled(&self, slot: &str, wall: bool) -> Option<String> {
        if !wall {
            return Some(format!(
                "`{slot}` works with no wall, where its program sees this device as whoever runs the daemon does"
            ));
        }
        (self.inner.hosting.walls() == hosting::Walls::Open).then(|| {
            format!(
                "this factory was started holding no walls, so the program of `{slot}` sees this device as \
                 whoever runs the daemon does"
            )
        })
    }

    /// Why the sign-in of `slot`'s program cannot be told from what it
    /// is asked, where it cannot, and what would let it be: its program
    /// then keeps both in one place whatever home it is shown, and every
    /// agent signed in the same way is shown that place. Not one that
    /// no package runs (the built-in assistant, a program set up on
    /// this device), which is shown nothing but what is its own; not
    /// one handed a key or a token, which is a value; and not one whose
    /// package says which of what it keeps is its sign-in. Asked as
    /// things stand: a sign-in added, a package taken or the daemon
    /// started another way may change it.
    pub(crate) fn unparted(&self, slot: &Slot) -> Option<(String, String)> {
        let package = self.extension(&slot.adapter).filter(|package| package.agent)?;
        let (cli, name, adapter) = (brand::CLI, &slot.name, &slot.adapter);
        let a_value = format!(
            "the agent draws a key or a token the factory holds, which is a value it is handed and keeps \
             nowhere (`{cli} signin add <name> --for {adapter} --kind key`, then `{cli} agent add {name} \
             --signin <name>`; `{cli} help signin`)"
        );
        if !slot.signins.is_empty() {
            return self.may_draw_a_folder(slot).then(|| {
                let why = format!(
                    "`{name}` may be handed a sign-in that is a folder the factory holds, where its program \
                     keeps what it is asked beside its sign-in, for every agent that is handed the folder"
                );
                let way = format!(
                    "Have it draw a key or a token by its name, and no folder (`{cli} agent add {name} --signin \
                     <name>`; `{cli} help signin`)"
                );
                (why, way)
            });
        }
        // Signing in as whoever runs the daemon.
        match theirs(&package)? {
            Theirs::Named(variable) => {
                let why = format!(
                    "the daemon was started with `{variable}` naming a folder for the program of `{name}`, \
                     where it keeps what it is asked beside its sign-in, for every agent signed in that way"
                );
                Some((why, format!("Either the daemon is started without `{variable}`, or {a_value}")))
            }
            Theirs::Unsaid => {
                let why = format!(
                    "`{name}` signs in as whoever runs the daemon, and its package `{adapter}` does not say which \
                 of what its program keeps there is its sign-in, so what it is asked is kept beside its \
                 sign-in, for every agent signed in that way"
                );
                // The copy installed here may be from before the package said so.
                let came = self.came_all().remove(adapter);
                let newer = match came.is_some_and(|came| !came.wall.signin.is_empty()) {
                    true => format!(
                        ". The package `{adapter}` that came with this installation says it, and the one installed \
                     here is an earlier copy: `{cli} package update {adapter}` takes the one that came"
                    ),
                    false => String::new(),
                };
                let way = format!(
                    "Either its package says which of what it keeps is its sign-in (`agent.wall.signin`; `{cli} \
                 help wall`), or {a_value}{newer}"
                );
                Some((why, way))
            }
        }
    }

    /// Why `slot` may be in no channel kept to its members as things
    /// stand, where it may not: what is so of it, the rule, and the way
    /// out.
    pub(crate) fn kept_out(&self, slot: &Slot) -> Option<(String, &'static str, String)> {
        // One this factory does not start is somebody's program outside
        // it, as a person with a key is: nothing here is started that a
        // wall, a home or a sign-in could hold, and it is in one as a
        // person is.
        if slot.external() {
            return None;
        }
        if let Some(why) = self.unwalled(&slot.name, slot.wall) {
            let way = format!(
                "Give it a wall (`{} agent add {} --wall`), or bring it into a channel that is open",
                brand::CLI,
                slot.name
            );
            return Some((why, "an agent with no wall is in no channel kept to its members", way));
        }
        let (why, way) = self.unparted(slot)?;
        let rule = "an agent whose sign-in cannot be told from what it is asked is in no channel kept to its \
                    members";
        Some((why, rule, way))
    }

    /// The kept channel a turn asked in `channel`, of the conversation
    /// `thread`, is of, by its id: the one the conversation is held in,
    /// where it is one of a channel's (`channel:<id>`, or `thread:<the
    /// message it hangs from>`, as [`crate::heard`] names them), else
    /// the one it says its answer in. Nothing for a turn of no kept
    /// channel, which in a factory with none is asked of nothing but
    /// that.
    pub(crate) async fn kept_of(&self, channel: Option<&str>, thread: &str) -> Option<String> {
        let channels = &self.inner.studio.channels;
        if !channels.keeps_any() {
            return None;
        }
        // A kept channel is called its own id, so what names one is that.
        let kept = |named: &str| {
            let id = named.trim_start_matches('#');
            channels.is_kept(id).then(|| id.to_string())
        };
        let held_in = match (thread.strip_prefix("channel:"), thread.strip_prefix("thread:")) {
            (Some(named), _) => kept(named),
            (None, Some(message)) => {
                let own = studio::Channels::daemon(
                    "which channel a conversation named by the message it hangs from is held in, so that a \
                     turn that goes on with one of a kept channel is kept as that channel's",
                );
                let said = channels.message(&own, message).await.ok();
                said.and_then(|said| kept(&said.channel))
            }
            (None, None) => None,
        };
        held_in.or_else(|| channel.and_then(kept))
    }

    /// Whether whoever applied a step may have an agent go on with the
    /// conversation `thread`: one that is a channel's is read by having
    /// an agent answer in it, so it takes reading that channel, and one
    /// of a channel kept from them is not there.
    pub(crate) async fn may_go_on(&self, thread: &str, by: &Principal) -> Result<()> {
        let channels = &self.inner.studio.channels;
        if let Some(channel) = thread.strip_prefix("channel:") {
            channels.may_read(channel, by).await?;
        } else if let Some(message) = thread.strip_prefix("thread:") {
            channels.may_read_message(message, by).await?;
        }
        Ok(())
    }

    /// The folder that is `slot`'s own for the kept channel `kept`: its
    /// home there is in it, and it is where an agent that works in no
    /// project works on what it is asked there.
    pub(crate) fn place_for(&self, slot: &str, kept: &str) -> PathBuf {
        self.inner.config.home.join(slot).join(PLACES).join(kept)
    }

    /// The home of its own `slot`'s program is shown for a turn: the one
    /// that is the kept channel's the turn is of, or the one it has for
    /// everything else.
    pub(crate) fn home_for(&self, slot: &str, kept: Option<&str>) -> PathBuf {
        match kept {
            Some(kept) => self.place_for(slot, kept).join("home"),
            None => self.inner.config.home.join(slot).join("home"),
        }
    }

    /// The kept channel `slot` is asked nowhere but in, by its id, where
    /// it is in one that says so of its agents. Never handed to
    /// anybody: what is said of it names no channel.
    pub(crate) fn alone_in(&self, slot: &Slot) -> Option<String> {
        let channels = &self.inner.studio.channels;
        match channels.keeps_any() {
            true => channels.alone_in(&slot.principal().actor()),
            false => None,
        }
    }

    /// Whether `slot` may be given a turn of the kept channel `kept`,
    /// or of none.
    pub(crate) fn may_ask(&self, slot: &Slot, kept: Option<&str>) -> Result<()> {
        if let Some(alone) = self.alone_in(slot)
            && kept != Some(alone.as_str())
        {
            return Err(Error::conflict(format!(
                "`{}` is in a channel kept to its members whose agents are asked nowhere else, and this is \
                 asked elsewhere: ask another agent, or ask it there",
                slot.name
            )));
        }
        let Some(kept) = kept else { return Ok(()) };
        if let Some((why, rule, way)) = self.kept_out(slot) {
            return Err(Error::conflict(format!("{why}, and {rule}: it is asked nothing in one. {way}")));
        }
        let actor = slot.principal().actor();
        if !self.inner.studio.channels.kept_with(&actor).iter().any(|within| within == kept) {
            return Err(Error::conflict(format!(
                "`{}` is not in that channel, which is kept to its members: an agent is asked there once \
                 somebody who is in it has brought it in",
                slot.name
            )));
        }
        Ok(())
    }

    /// Whether `slot`, as it is about to be written, may be brought
    /// into the channel `into` is leave for: into one kept to its
    /// members only with a wall and a sign-in that can be told from
    /// what it is asked, and only where that leaves it held to one
    /// channel at most.
    pub(crate) fn may_be_in(&self, into: &studio::Reader, slot: &Slot) -> Result<()> {
        let channels = &self.inner.studio.channels;
        let kept = into.channel().is_some_and(|channel| channels.is_kept(channel));
        if let Some((why, rule, way)) = self.kept_out(slot).filter(|_| kept) {
            return Err(Error::conflict(format!("{why}, and {rule}. {way}")));
        }
        channels.may_bring(into, &slot.name)
    }

    /// Forgets what the agent called `slot` kept of the kept channel
    /// `kept`: the folder that was its own for it, and what its program
    /// remembered of each conversation held there. Not while a turn of
    /// the channel is in hand, whose program is at work in that folder:
    /// then when the turn has ended ([`Agents::left_behind`]).
    pub(crate) async fn forget_place(&self, slot: &str, kept: &str) {
        if self.inner.hand.has(kept, &format!("agent:{slot}")) {
            return;
        }
        self.forget_said(slot, kept).await;
        // The folder last: gone, nothing of the channel is the agent's. By no
        // link: one of no project may have put one in the place of the folder
        // all of them are in, to another agent's.
        if let Some((all, name, _)) = self.of_the_channel(slot, kept) {
            let _ = all.take_away_whole(&name);
        }
        self.forget_laid(slot, Some(kept));
    }

    /// Forgets what the program of the agent called `slot` remembered
    /// of each conversation held in the kept channel `kept`: those its
    /// turns of that channel went on with, and the channel's own.
    pub(crate) async fn forget_said(&self, slot: &str, kept: &str) {
        let (lookup, of) = (slot.to_string(), kept.to_string());
        let asked = move |connection: &mut rusqlite::Connection| {
            let mut statement = connection
                .prepare_cached("SELECT DISTINCT thread FROM turns WHERE slot = ?1 AND kept = ?2")?;
            let rows = statement.query_map([&lookup, &of], |row| row.get::<_, String>(0))?;
            rows.collect::<rusqlite::Result<Vec<String>>>()
        };
        let held = self.of_each(self.may_hold(slot), asked).await.unwrap_or_default();
        let mut threads: BTreeSet<String> = held.into_iter().flatten().collect();
        threads.insert(format!("channel:{kept}"));
        let name = slot.to_string();
        // A conversation is remembered by the agent, a `/`, its name,
        // and where it was held in another folder an `@` and that.
        let forgotten = self.inner.journal.db().call(move |connection| {
            for thread in threads {
                let key = format!("{name}/{thread}");
                connection.execute_kept(
                    "DELETE FROM kv WHERE namespace = ?1 AND (key = ?2 OR (key >= ?3 AND key < ?4))",
                    params![crate::removed::SESSIONS, key, format!("{key}@"), format!("{key}A")],
                )?;
            }
            Ok(())
        });
        let _ = forgotten.await;
    }

    /// Adds to `slots` each agent that has a folder of its own for the
    /// kept channel `channel`, asked anything there or not.
    pub(crate) fn with_a_place(&self, channel: &str, slots: &mut BTreeSet<String>) {
        for folder in std::fs::read_dir(&self.inner.config.home).into_iter().flatten().flatten() {
            let slot = folder.file_name().to_string_lossy().into_owned();
            if self.of_the_channel(&slot, channel).is_some_and(|(_, _, is)| is != Is::Nothing) {
                slots.insert(slot);
            }
        }
    }

    /// What `slot` has for the kept channel `channel`, come to by no link: the
    /// folder all it has for such channels is in, the name in it and what that
    /// is. Nothing where it has no such folder.
    fn of_the_channel(&self, slot: &str, channel: &str) -> Option<(Folder, OsString, Is)> {
        Folder::at(&self.inner.config.home.join(slot)).ok()?.look(&Path::new(PLACES).join(channel))
    }

    /// What `turn`, which has ended, was of is a kept channel its agent
    /// is in no longer: what it kept of it goes now, which could not
    /// while its program was at work there.
    pub(crate) async fn left_behind(&self, turn: &TurnInfo) {
        let Some(kept) = &turn.kept else { return };
        let actor = format!("agent:{}", turn.slot);
        if !self.inner.studio.channels.kept_with(&actor).iter().any(|within| within == kept) {
            self.forget_place(&turn.slot, kept).await;
        }
    }

    /// Takes the agent called `name` out of `channel`, as `by`, who may
    /// change agents and write in that channel: of one kept to its
    /// members, one of them. What it kept of a kept one goes with it.
    pub async fn leave_channel(&self, channel: &str, name: &str, by: &Principal) -> Result<()> {
        by.require("agents:write")?;
        let channels = &self.inner.studio.channels;
        let reader = channels.may_write(channel, by).await?;
        let slot = self.slot(name).await?;
        let id = reader.channel().unwrap_or(channel).to_string();
        channels.leave(&reader, &id, &slot.principal().actor()).await?;
        self.forget_place(&slot.name, &id).await;
        Ok(())
    }

    /// Forgets what every agent kept of the channel `channel`, which
    /// has been taken away: each one's folder for it and what its
    /// program remembered of what was said there; and takes the words
    /// out of the turns of it that stay, work a step asked for, which
    /// nobody reads the channel of any more.
    pub(crate) async fn forget_kept(&self, channel: &str) -> Result<()> {
        let of = channel.to_string();
        let asked = move |connection: &mut rusqlite::Connection| {
            let mut statement =
                connection.prepare_cached("SELECT DISTINCT slot FROM turns WHERE kept = ?1")?;
            let slots = statement.query_map([&of], |row| row.get::<_, String>(0))?;
            let slots = slots.collect::<rusqlite::Result<Vec<String>>>()?;
            connection.execute_kept(
                "UPDATE turns SET prompt = '', reply = '', error = NULL, decision = NULL, options = '[]'
                 WHERE kept = ?1 AND status NOT IN ('running', 'answered')",
                [&of],
            )?;
            Ok(slots)
        };
        let asked_there = self.of_each(self.every_turns(), asked).await?;
        let mut slots: BTreeSet<String> = asked_there.into_iter().flatten().collect();
        // And whoever was in it and was never asked anything there.
        self.with_a_place(channel, &mut slots);
        for slot in slots {
            self.forget_place(&slot, channel).await;
        }
        Ok(())
    }

    /// Takes `slot` out of every kept channel it is in, where it may be
    /// in none as things stand, and says so in each, once, with what
    /// would let it back: what it kept of each goes with it.
    pub(crate) async fn out_of_kept(&self, slot: &Slot) {
        let (channels, actor) = (&self.inner.studio.channels, slot.principal().actor());
        let within = channels.kept_with(&actor);
        if within.is_empty() {
            return;
        }
        let Some((why, rule, way)) = self.kept_out(slot) else { return };
        let own = studio::Channels::daemon(
            "an agent that may be in no channel kept to its members leaves each it is in, which is said in \
             that channel",
        );
        for channel in within {
            if channels.leave(&own, &channel, &actor).await.is_err() {
                continue;
            }
            let note = format!("{why}, and {rule}: it has left this one. {way}.");
            let _ = channels.post_speaker(&own, &channel, &note, studio::Place::default()).await;
            self.forget_place(&slot.name, &channel).await;
        }
    }

    /// Takes out of every kept channel each agent that may be in none
    /// as things stand: asked when something an agent's standing rests
    /// on has changed for more than one of them (a package taken or
    /// taken away, a sign-in added, the daemon started). Asked of
    /// nothing in a factory that keeps no channel.
    /// A channel given back from the Trash, which it went into at
    /// `went`: an agent that was taken away while it was there is in it
    /// no longer (one made since under its name is no heir to it), and
    /// every agent in a kept one is asked again, as things now stand,
    /// whether it may be.
    pub async fn channel_back(&self, channel: &str, went: i64) -> Result<()> {
        let channels = &self.inner.studio.channels;
        // An agent taken away while the channel was in the Trash leaves it.
        let own = studio::Channels::daemon("who is in a channel given back from the Trash");
        let found = channels.get(&own, channel).await?;
        for member in found.members.iter().filter(|member| member.actor.starts_with("agent:")) {
            let name = member.actor.trim_start_matches("agent:");
            if !self.slot(name).await.is_ok_and(|slot| slot.created <= went) {
                channels.leave(&own, &found.id, &member.actor).await?;
            }
        }
        self.settle_kept().await;
        Ok(())
    }

    pub(crate) async fn settle_kept(&self) {
        if !self.inner.studio.channels.keeps_any() {
            return;
        }
        for slot in self.slots().await.unwrap_or_default() {
            self.out_of_kept(&slot).await;
        }
    }

    /// The channels that turns of `slot` whose row says no project go by ([`opened`]), each once.
    async fn gone_by(&self, slot: &str) -> Result<BTreeSet<String>> {
        let lookup = slot.to_string();
        let asked = move |connection: &mut rusqlite::Connection| {
            let mut statement = connection.prepare_cached(
                "SELECT DISTINCT coalesce(kept, channel) FROM turns
                 WHERE slot = ?1 AND coalesce(project, '') = '' AND coalesce(kept, channel) IS NOT NULL",
            )?;
            let rows = statement.query_map([&lookup], |row| row.get(0))?;
            rows.collect::<rusqlite::Result<Vec<String>>>()
        };
        Ok(self.of_each(self.may_hold(slot), asked).await?.into_iter().flatten().collect())
    }

    /// A slot's last `limit` turns that are there for `by` ([`opened`]),
    /// newest first. An agent that is not shown to them is as a name
    /// nobody has: were it told apart, they would know of it. One of a
    /// kept channel `by` does not read has its words left out. And with
    /// each that a message asked for, what that message said
    /// (`TurnInfo::asked`), read by `by`'s own leave for the channel
    /// the turn answers in, in one reading a channel: a turn's row
    /// keeps the whole of what its agent was sent and names the message,
    /// and the words are the message's to say.
    pub async fn turns_for(&self, slot: &str, limit: usize, by: &Principal) -> Result<Vec<TurnInfo>> {
        // Read once, for whether it is there and which turns are its own.
        let agent = self.find(slot).await?.filter(|agent| agent.shown_to(by));
        let (standing, since) = (Shown::of(agent.as_ref(), by), agent.map_or(0, |agent| agent.since));
        // The leave `by` has for each channel a turn names, asked once
        // for each. For those that go by their channel before the turns are
        // read, since it cannot be asked in the reading: a channel first
        // named between the two is not read. Whoever opens every project is
        // shown those whatever they read.
        let mut leave = Leave::new();
        if !by.opens.every() {
            for channel in self.gone_by(slot).await? {
                self.ask_leave(&channel, by, &mut leave).await;
            }
        }
        let read = leave.keys().filter(|channel| reads_by_id(&leave, channel));
        let read: HashSet<String> = read.cloned().collect();
        let opens = by.opens.clone();
        let is = move |whose: Asked<'_>| opened(whose, standing, &opens, |channel| read.contains(channel));
        let turns = self.turns_where(slot, limit, since, is).await?;
        let channels = &self.inner.studio.channels;
        let mut shown = Vec::new();
        for turn in turns {
            for channel in turn.kept.iter().chain(&turn.channel) {
                self.ask_leave(channel, by, &mut leave).await;
            }
            let whole = turn.kept.as_ref().is_none_or(|kept| leave[kept].is_some());
            shown.push(if whole { turn } else { turn.without_its_words() });
        }
        // One left without its words names no message any more.
        let mut said: HashMap<String, String> = HashMap::new();
        for (channel, reader) in &leave {
            let Some(reader) = reader else { continue };
            let asked_by: Vec<String> = shown
                .iter()
                .filter(|turn| turn.channel.as_deref() == Some(channel.as_str()))
                .filter_map(|turn| turn.reply_to.clone())
                .collect();
            said.extend(channels.said_in(reader, &asked_by).await?);
        }
        for turn in &mut shown {
            let words = turn.reply_to.as_ref().and_then(|message| said.get(message));
            turn.asked = words.filter(|words| !words.trim().is_empty()).cloned();
        }
        Ok(shown)
    }

    /// The turns of each of `conversations`, and of every seat in one
    /// (`<conversation>:<seat>`), from every file that keeps turns, in
    /// the order they were asked, as `by` may be shown them: one of a
    /// kept channel `by` does not read has its words left out, as in
    /// [`Agents::turns_for`]; each is handed with the conversation it is
    /// part of, which is one that was asked for and says nothing that was
    /// said in it. Each is asked of the index of turns by conversation,
    /// so what is read is those turns and nothing more, however many
    /// there are of anything else. One of an agent `by` is not shown says
    /// nothing of the model it ran on (`crate::seenon`).
    pub async fn turns_in(
        &self,
        conversations: &[String],
        by: &Principal,
    ) -> Result<Vec<(String, TurnInfo)>> {
        let mut found: Vec<TurnInfo> = Vec::new();
        for conversation in conversations {
            let (whole, seats, after) =
                (conversation.clone(), format!("{conversation}:"), format!("{conversation};"));
            let asked = move |connection: &mut rusqlite::Connection| {
                let mut statement = connection.prepare_cached(&format!(
                    "SELECT {} FROM turns WHERE thread = ?1 OR (thread > ?2 AND thread < ?3)",
                    crate::turns::TURN
                ))?;
                let rows = statement.query_map([&whole, &seats, &after], crate::turns::read_turn)?;
                rows.collect::<rusqlite::Result<Vec<_>>>()
            };
            found.extend(self.of_each(self.every_turns(), asked).await?.into_iter().flatten());
        }
        found.sort_by_key(|turn| turn.nth);
        found.dedup_by(|one, other| one.id == other.id);
        let channels = &self.inner.studio.channels;
        let mut leave: HashMap<String, bool> = HashMap::new();
        let mut shown = Vec::with_capacity(found.len());
        let hidden = self.hidden_from(by).await?;
        for mut turn in found {
            if hidden.turn(&turn) {
                turn.labels.remove("model");
            }
            let whole = match turn.kept.clone() {
                None => true,
                Some(kept) => match leave.get(&kept) {
                    Some(reads) => *reads,
                    None => {
                        let reads = channels.may_read(&kept, by).await.is_ok();
                        leave.insert(kept, reads);
                        reads
                    }
                },
            };
            let thread = turn.thread.clone();
            shown.push((thread, if whole { turn } else { turn.without_its_words() }));
        }
        Ok(shown)
    }
}
