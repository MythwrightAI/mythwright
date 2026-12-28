//! A seat of a review or a council given to an external agent (card 1336), and any step's work given to one (card
//! 1421): a step of a guided process says what it asks in place of a seat (`work` of `agent.task`).
//!
//! Nothing is started for an agent this factory does not start, so a seat given to one is a turn that waits in its
//! queue, as any agent's does, with no worker to take it up: whoever asks for a seat says it may be such an agent's
//! (`external` of `agent.task` and `agent.draw`, which the shipped reviews and councils say), and then it is chosen
//! by role, by a list or by name as any agent is. It is told in its box, one line a seat ([`Agents::tell_seat`], a
//! `told` line, `why: seat`), and answers with the factory's command (`agent seats`, `agent answer`, over
//! [`Agents::asked_of`] and [`Agents::answer_seat`]): its words, and the choice it ends on where the seat offers one,
//! which is written into the turn as a program's reply would be, and goes on from there as any turn's does (said
//! where it was asked, counted by the council or the review).
//!
//! **Its time.** A program the factory starts ends, one way or another; an agent outside may never answer. So a
//! seat of one is held to a time ([`WAITS`] where the asker says none, `waits` of `agent.task`, the review row's
//! `seat_waits` and a council's `waits`): when it runs out with the turn still waiting, the turn is ended as called
//! off, saying so, and the seat has chosen neither, as one whose agent could not do it. Everything else that ends a
//! seat ends this one as it does anybody's: the card moved out of the column, the council decided without it, the
//! agent stopped or taken away. The time is kept on the turn (`until`), so a daemon started again keeps it to the
//! same, a time that ran out meanwhile ending the seat at once.
//!
//! **Its reminder.** Once three quarters of its time have gone by with the seat still waiting, the agent is reminded
//! in its box, once ([`NUDGED_AT`]): a line of its own (`why: nudged`), said by the turn as `<turn>:nudged`, so a
//! daemon started again past that point says it as it comes back, and never twice.

use std::time::Duration;

use kernel::{Error, Principal, PrincipalKind, Result};
use rusqlite::params;
use serde_json::json;
use studio::inbox::{Kind, Tell};

use crate::together::{Answer, Unbegun, say};
use crate::turns::{TURN, read_turn};
use crate::{Agents, Slot, TurnInfo};

/// How long a seat given to an external agent is waited for where nothing says how long.
pub const WAITS: &str = "1d";

/// Why a line of a seat is in a box.
const WHY: &str = "seat";

/// Why a line that reminds an agent of a seat still waiting is in its box.
const NUDGED: &str = "nudged";

/// How far through the time a seat is waited for its agent is reminded of it, as a share of that time: three quarters.
pub const NUDGED_AT: (i64, i64) = (3, 4);

/// What a seat of an external agent is told with, beside the turn it is.
pub(crate) struct Told<'a> {
    /// What opens the line: the card it looks at, or the channel it answers in, where either is said.
    pub place: String,
    pub by: &'a Principal,
    pub options: &'a [String],
    pub until: Option<i64>,
    /// What it is asked to do, in place of sitting in a seat (`work a step of Brief`), where the asker says.
    pub work: Option<&'a str>,
}

impl Agents {
    /// Tells the external agent `slot` of the seat that is its turn `id`: one line in its box, once, however often
    /// it is asked (the line is said by the turn). What it is asked is read whole with `agent seats`.
    pub(crate) async fn tell_seat(&self, slot: &Slot, id: &str, told: Told<'_>) {
        let now = self.inner.journal.now_ms();
        let within = match told.until {
            Some(until) => format!(" within {}", kernel::duration::format((until - now).max(0) as u64)),
            None => String::new(),
        };
        let choose = match told.options {
            [] => String::new(),
            options => format!(" {}", options.join("|")),
        };
        let asks = told.work.map(str::trim).filter(|work| !work.is_empty()).unwrap_or("sit in a seat");
        let says = format!(
            "{} asks you to {asks} ({id}): `{cli} agent seats` shows what, and `{cli} agent answer {id}{choose} \
             <why>` answers it{within}",
            told.by.name,
            cli = brand::CLI
        );
        let tell = Tell {
            owner: slot.principal().actor(),
            kind: Kind::Told,
            about: id.to_string(),
            place: told.place,
            from: told.by.actor(),
            why: WHY.to_string(),
            says: Some(says),
            said_by: Some(id.to_string()),
            parts: None,
            agent: None,
            noticed: None,
            project: None,
        };
        let inbox = self.inner.studio.channels.inbox.clone();
        let _ = self.inner.journal.write(move |writing| inbox.tell_in(writing, &tell, now)).await;
    }

    /// Says the role an external agent sits in: the word a seat of a review or a council of that role is given it
    /// by, and nothing else, since no work is given to one by role. Its row's alone, as `hears` is: set by whoever
    /// may change agents and never by the agent itself; empty for none. The row and `agent.slot.updated` are one
    /// write.
    pub async fn sits_as(&self, name: &str, role: &str, by: &Principal) -> Result<Slot> {
        by.require("agents:write")?;
        let name = kernel::text::slug(name);
        crate::own::not_its_own(&name, by)?;
        let role = role.trim().to_string();
        let _held = self.inner.choosing.lock().await;
        let slot = self.slot(&name).await?;
        if !slot.external() {
            return Err(Error::conflict(format!(
                "`{name}` is an agent this factory starts: its role is what brings it up says (its row of `agents`, \
                 or `{} agent add --role`)",
                brand::CLI
            )));
        }
        let updated = self.inner.journal.now_ms();
        let mut said = json!({ "slot": name, "adapter": crate::EXTERNAL, "role": role });
        if let Some(project) = &slot.project {
            said["project"] = json!(project);
        }
        let (source, word) = (kernel::Source::actor(by.actor()), role.clone());
        self.inner
            .journal
            .write(move |writing| {
                writing.transaction().execute(
                    "UPDATE slots SET role = ?2, updated = ?3 WHERE name = ?1",
                    params![name, word, updated],
                )?;
                writing.say("agent.slot.updated", source, said)?;
                Ok(())
            })
            .await?;
        Ok(Slot { role, updated, ..slot })
    }

    /// The external agent `who` asks as, by its own credential: anybody else is refused, in a sentence.
    async fn own_outside(&self, who: &Principal) -> Result<Slot> {
        let slot = match who.kind {
            PrincipalKind::Agent => self.find(&who.id).await?.filter(Slot::external),
            _ => None,
        };
        slot.ok_or_else(|| {
            Error::invalid(format!(
                "only an external agent is asked for its seats, asking with its own credential (`{} --as <name>`): \
                 an agent this factory starts answers its own turns",
                brand::CLI
            ))
        })
    }

    /// The seats waiting for the external agent `who` to answer, the oldest first.
    pub async fn asked_of(&self, who: &Principal) -> Result<Vec<TurnInfo>> {
        let slot = self.own_outside(who).await?;
        let mut waiting = self.of_status(&slot.name, "status = 'queued'").await;
        waiting.sort_by_key(|turn| turn.nth);
        Ok(waiting)
    }

    /// The turns of `slot` whose status `which` says, of every file that may hold one, after it was last made.
    pub(crate) async fn of_status(&self, slot: &str, which: &str) -> Vec<TurnInfo> {
        let (lookup, which) = (slot.to_string(), which.to_string());
        let asked = move |connection: &mut rusqlite::Connection| {
            let mut statement =
                connection.prepare(&format!("SELECT {TURN} FROM turns WHERE slot = ?1 AND {which}"))?;
            let rows = statement.query_map([&lookup], read_turn)?;
            rows.collect::<rusqlite::Result<Vec<_>>>()
        };
        let found = self.of_each(self.may_hold(slot), asked).await.unwrap_or_default();
        let since = self.since(slot).await;
        found.into_iter().flatten().filter(|turn| turn.nth > since).collect()
    }

    /// The external agent `who` answers its seat `id`: `words`, ending on `choice` where the seat offers a choice
    /// (or on a line `DECISION: <choice>` of the words). Written into the turn as a program's reply is, and gone on
    /// with from there. The turn as it ended.
    pub async fn answer_seat(
        &self,
        who: &Principal,
        id: &str,
        words: &str,
        choice: Option<&str>,
    ) -> Result<TurnInfo> {
        let slot = self.own_outside(who).await?;
        let none = || Error::not_found(format!("no seat `{id}` waits for `{}`", slot.name));
        let turn = self.turn(id).await.map_err(|_| none())?;
        if turn.slot != slot.name {
            return Err(none());
        }
        if turn.status != "queued" {
            let why = turn.error.as_deref().map(|why| format!(": {why}")).unwrap_or_default();
            return Err(Error::conflict(format!(
                "seat `{id}` waits for no answer: it is {}{why}",
                turn.status
            )));
        }
        let text = said(words, choice, &turn.options)?;
        let now = self.inner.journal.now_ms();
        // In hand here from now until it has ended, so that a look at what waits for this agent meanwhile (another
        // seat queued wakes it) takes it for one an earlier daemon left, and leaves it be.
        self.inner.running.lock().expect("agents lock").insert(turn.id.clone(), kernel::Cancel::new());
        let answering = Answering(self, turn.id.clone());
        // Begun only where it still waits: one that ran out of time or was called off in the meantime is not.
        let taking = self.inner.hand.taking(&turn.id, &turn.slot, turn.kept.as_deref());
        let (key, name, kept) = (turn.id.clone(), turn.slot.clone(), turn.kept.clone());
        let mut about = json!({ "slot": turn.slot, "turn": turn.id, "kind": turn.kind, "channel": turn.channel,
                                "thread": turn.thread, "reply_to": turn.reply_to, "external": true });
        crate::holding::names_card(&mut about, &turn.thread);
        let began = self.keeps(&turn).write(move |writing| {
            let begun = writing.transaction().execute(
                "UPDATE turns SET status = 'running', started = ?2 WHERE id = ?1 AND status = 'queued'",
                params![key, now],
            )?;
            if begun == 1 {
                say(writing, (&key, &name, kept.as_deref()), "agent.turn.started", about)?;
            }
            Ok(begun == 1)
        });
        if !began.await.is_ok_and(|(began, _)| began) {
            return Err(Error::conflict(format!("seat `{id}` waits for no answer any more")));
        }
        taking.begun();
        self.inner.timed.lock().expect("agents lock").remove(id);
        let chosen = deciding::chosen::decision(&text, &turn.options);
        let reply = match (&chosen, turn.kind.as_str()) {
            (Some(_), "task" | "message") => deciding::chosen::without_decision(&text, &turn.options),
            _ => text,
        };
        let answer = Answer {
            reply: crate::Reply { text: reply, ..crate::Reply::default() },
            error: None,
            chosen,
            finished: now,
        };
        let begun = TurnInfo { status: "running".into(), started: Some(now), ..turn };
        self.conclude(&begun, answer, now, false, false).await;
        drop(answering);
        self.turn(id).await
    }

    /// What waits for the external agent `slot`, as a daemon finds it: an answer kept and not yet said to have
    /// ended goes on; one begun and not kept (the daemon stopped as it was being written) waits again, for it to
    /// answer again; and every seat waiting is held to its time.
    pub(crate) async fn waits_outside(&self, slot: &str) {
        for turn in self.of_status(slot, "status IN ('answered', 'running', 'queued')").await {
            let answering = self.inner.running.lock().expect("agents lock").contains_key(&turn.id);
            match turn.status.as_str() {
                // Being answered by this daemon now: its own to end.
                _ if answering => {}
                "answered" => self.end_answered(turn).await,
                "running" => {
                    let id = turn.id.clone();
                    let again = self.keeps(&turn).db().call(move |connection| {
                        connection.execute(
                            "UPDATE turns SET status = 'queued', started = NULL WHERE id = ?1 AND status = 'running'",
                            [&id],
                        )
                    });
                    let _ = again.await;
                    self.timed(turn);
                }
                _ => self.timed(turn),
            }
        }
    }

    /// Holds a seat waiting for an external agent to the time it was given: once that runs out with the seat still
    /// waiting, it is ended as called off, saying why. Kept once however often it is looked at.
    fn timed(&self, turn: TurnInfo) {
        let Some(until) = turn.until else { return };
        if !self.inner.timed.lock().expect("agents lock").insert(turn.id.clone()) {
            return;
        }
        let agents = self.clone();
        self.spawn(async move {
            let clock = agents.inner.journal.clock();
            // Reminded once on the way, where it still waits then (or as a daemon finds it, past that).
            let (share, of) = NUDGED_AT;
            let nudge = turn.created + (until - turn.created).max(0) * share / of;
            clock.sleep(Duration::from_millis((nudge - clock.now_ms()).max(0) as u64)).await;
            if agents.turn(&turn.id).await.is_ok_and(|now| now.status == "queued") {
                agents.nudge(&turn, until).await;
            }
            let left = (until - clock.now_ms()).max(0) as u64;
            clock.sleep(Duration::from_millis(left)).await;
            agents.inner.timed.lock().expect("agents lock").remove(&turn.id);
            if !agents.turn(&turn.id).await.is_ok_and(|now| now.status == "queued") {
                return;
            }
            let given = kernel::duration::format((until - turn.created).max(0) as u64);
            let why = format!(
                "{} did not answer within {given}, the time a seat is waited for: it is an external agent, and \
                 nothing is started for it to answer",
                turn.slot
            );
            agents.call_off_unbegun(Unbegun::Turn(turn.id.clone()), &why).await;
            agents.notify(&turn.id);
        });
    }
}

impl Agents {
    /// Reminds the external agent of `turn` that it still waits, with how long is left: a line of its own in the
    /// agent's box, said by the turn, so that however often it is said it is told once.
    async fn nudge(&self, turn: &TurnInfo, until: i64) {
        let now = self.inner.journal.now_ms();
        let left = kernel::duration::format((until - now).max(0) as u64);
        let says = format!(
            "Still waiting for your answer ({id}): `{cli} agent seats` shows what, and `{cli} agent answer {id} <why>` \
             answers it within {left}, or it is called off",
            id = turn.id,
            cli = brand::CLI
        );
        let tell = Tell {
            owner: format!("agent:{}", turn.slot),
            kind: Kind::Told,
            about: turn.id.clone(),
            place: turn.channel.clone().unwrap_or_default(),
            from: Principal::system().actor(),
            why: NUDGED.to_string(),
            says: Some(says),
            said_by: Some(format!("{}:{NUDGED}", turn.id)),
            parts: None,
            agent: None,
            noticed: None,
            project: None,
        };
        let inbox = self.inner.studio.channels.inbox.clone();
        let _ = self.inner.journal.write(move |writing| inbox.tell_in(writing, &tell, now)).await;
    }
}

/// A seat being answered, in hand here until this is let go of, however the answering ends.
struct Answering<'a>(&'a Agents, String);

impl Drop for Answering<'_> {
    fn drop(&mut self) {
        self.0.inner.running.lock().expect("agents lock").remove(&self.1);
    }
}

/// What an answer comes to as a reply: the words, ending on the choice where one is said; refused where the seat
/// offers a choice and none of its words is said, or where nothing is said at all.
fn said(words: &str, choice: Option<&str>, options: &[String]) -> Result<String> {
    let words = words.trim();
    let offered = || options.iter().map(|one| format!("`{one}`")).collect::<Vec<_>>().join(" or ");
    let choice = match choice.map(str::trim).filter(|choice| !choice.is_empty()) {
        Some(choice) => match options.iter().find(|one| one.eq_ignore_ascii_case(choice)) {
            Some(one) => Some(one.clone()),
            None if options.is_empty() => {
                return Err(Error::invalid(format!(
                    "this seat offers nothing to choose, and `{choice}` was chosen: answer it in words alone"
                )));
            }
            None => {
                return Err(Error::invalid(format!(
                    "this seat is answered with {}, not `{choice}`",
                    offered()
                )));
            }
        },
        None => None,
    };
    let decided = deciding::chosen::decision(words, options).is_some();
    if !options.is_empty() && choice.is_none() && !decided {
        return Err(Error::invalid(format!("say which this seat comes to, {}, and why", offered())));
    }
    if words.is_empty() && choice.is_none() {
        return Err(Error::invalid("an answer says something: the words of it are empty"));
    }
    Ok(match choice {
        Some(choice) => format!("{words}\n\n{}: {choice}", deciding::chosen::DECISION).trim().to_string(),
        None => words.to_string(),
    })
}
