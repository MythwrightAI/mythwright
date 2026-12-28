//! Which agents a message said in a channel is for, and the turn each is
//! given for it.

use behaviour::Labels;
use journal::optional;
use kernel::Event;

use crate::filed::NTH;
use crate::{Agents, Slot, TurnRequest, prompts};

/// Where an agent's turn in hand in a channel is ([`Agents::asking_in`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AskingIn {
    /// The channel, by its id, or by its name where a step said so.
    pub channel: String,
    /// The message it answers.
    answers: Option<String>,
    /// The conversation it goes on with (`thread:<message>`, `channel:<id>`).
    conversation: String,
}

impl Agents {
    /// What an agent asked in a channel that is not its project's own is
    /// told first: that it answers for its own project there, since the
    /// fleets of others may report there too. Nothing in its project's own.
    fn told_whose(&self, agent: &str, projects: &[(String, String)], channel: Option<&str>) -> String {
        match projects.iter().find(|(name, _)| name == agent) {
            Some((_, project)) if Some(project.as_str()) != channel => {
                let with = [("agent", agent), ("project", project.as_str())];
                format!("{} ", self.told(&prompts::WHOSE, Some(project), &with))
            }
            _ => String::new(),
        }
    }

    /// Each of `listening` with the project it is of, by its id and by
    /// what it is called; one of no project is of none here. Read only
    /// where there are several to choose among.
    async fn listening(
        &self,
        listening: &[&str],
        projects: &[(String, String)],
    ) -> Vec<(String, String, String)> {
        let mut heard = Vec::new();
        for agent in listening {
            let project = projects.iter().find(|(name, _)| name == agent).map(|(_, project)| project.clone());
            let project = project.unwrap_or_default();
            let called = match (listening.len() > 1, project.is_empty()) {
                (true, false) => {
                    self.inner.studio.projects.get(&project).await.map(|one| one.name).unwrap_or_default()
                }
                _ => String::new(),
            };
            heard.push((agent.to_string(), project, called));
        }
        heard
    }

    /// Whether `slot` has a turn for `message` already, in any file that
    /// holds a turn of its. An agent has one turn for a message however
    /// many times the message is seen, which the database holds for the
    /// turns of one file; an agent given to another project has turns in
    /// two, so each is asked before one is queued. Messages are heard by
    /// one listener, one at a time: nothing queues a second in between.
    pub(crate) async fn has_turn_for(&self, slot: &str, message: &str) -> bool {
        let (lookup, message) = (slot.to_string(), message.to_string());
        let asked = move |connection: &mut rusqlite::Connection| {
            optional(connection.query_row(
                "SELECT 1 FROM turns WHERE slot = ?1 AND reply_to = ?2 AND kind = 'message'",
                [&lookup, &message],
                |row| row.get::<_, i64>(0),
            ))
        };
        let found = self.of_each(self.may_hold(slot), asked).await;
        found.is_ok_and(|found| found.into_iter().any(|found| found.is_some()))
    }

    /// The thread `slot` is being asked in just now in `channel`, if it is
    /// being asked in one: the thread the message its turn in hand there
    /// answers was said under. Nothing for an agent with nothing in hand
    /// there, one asked in the channel itself, one given work by a
    /// behaviour (which answers no message), and a channel there is not.
    ///
    /// What an agent posts for itself while it answers is said where it
    /// was asked, as its answer is: its program is told the thread, and
    /// one that posts without saying it has not thereby left the thread.
    ///
    /// `reader` is the agent's own leave to write in that channel, which
    /// whoever takes its message has asked for.
    pub async fn asked_under(&self, reader: &studio::Reader, slot: &str, channel: &str) -> Option<String> {
        let channel = self.inner.studio.channels.get(reader, channel).await.ok()?.id;
        let (lookup, held) = (slot.to_string(), self.may_hold(slot));
        let asked = move |connection: &mut rusqlite::Connection| {
            optional(connection.query_row(
                &format!(
                    "SELECT reply_to, {NTH} FROM turns WHERE slot = ?1 AND channel = ?2 AND status = 'running' \
                     AND reply_to IS NOT NULL ORDER BY rowid DESC LIMIT 1"
                ),
                [&lookup, &channel],
                |row| Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?)),
            ))
        };
        let newest = self.of_each(held, asked).await.ok()?;
        let (asked, _) = newest.into_iter().flatten().max_by_key(|(_, nth)| *nth)?;
        self.inner.studio.channels.message(reader, &asked).await.ok()?.thread
    }

    /// Where `slot` has a turn in hand in a channel just now, the newest
    /// where it has several: where what it asks for while it works is asked
    /// from, so that what comes of it is said there. Nothing where it has
    /// none in a channel (a piece of work a step gave it). Read from the
    /// turn's own row, which no agent writes: nothing it says is taken.
    pub async fn asking_in(&self, slot: &str) -> Option<AskingIn> {
        let (lookup, held) = (slot.to_string(), self.may_hold(slot));
        let in_hand = move |connection: &mut rusqlite::Connection| {
            optional(connection.query_row(
                &format!(
                    "SELECT channel, reply_to, thread, {NTH} FROM turns WHERE slot = ?1 AND status = 'running' \
                     AND channel IS NOT NULL ORDER BY rowid DESC LIMIT 1"
                ),
                [&lookup],
                |row| {
                    let turn = AskingIn { channel: row.get(0)?, answers: row.get(1)?, conversation: row.get(2)? };
                    Ok((turn, row.get::<_, i64>(3)?))
                },
            ))
        };
        let newest = self.of_each(held, in_hand).await.ok()?;
        newest.into_iter().flatten().max_by_key(|(_, nth)| *nth).map(|(turn, _)| turn)
    }

    /// The thread what `turn` answers is said under, as its answer will be
    /// (`crate::together`): nothing for one asked in the channel itself.
    pub async fn asked_in_thread(&self, reader: &studio::Reader, turn: &AskingIn) -> Option<String> {
        match &turn.answers {
            Some(asked) => self.inner.studio.channels.message(reader, asked).await.ok()?.thread,
            None => turn.conversation.strip_prefix("thread:").map(str::to_string),
        }
    }

    /// The card `slot` has a turn in hand on just now, asked there in what
    /// is said on it (`crate::carded`), the newest where it has several:
    /// where what it asks for while it works is told back.
    pub async fn card_in_hand(&self, slot: &str) -> Option<String> {
        let (thread, _) = self.record_in_hand(slot, "card:%").await?;
        thread.strip_prefix(crate::carded::THREAD).map(str::to_string)
    }

    /// The page `slot` has a turn in hand on just now, asked there in a reply (`crate::topical`), and that reply, the
    /// newest where it has several: what a visual it asks for meanwhile is asked in answer to.
    pub async fn page_in_hand(&self, slot: &str) -> Option<(String, u64)> {
        let asked = self.record_in_hand(slot, "topic:%").await?.1?;
        let (page, reply) = asked.rsplit_once('#')?;
        Some((page.to_string(), reply.parse().ok()?))
    }

    /// The conversation and what it answers of the newest turn `slot` has in hand asked in what is said on a record,
    /// whose conversations are `like` (`card:%`).
    async fn record_in_hand(&self, slot: &str, like: &'static str) -> Option<(String, Option<String>)> {
        let (lookup, held) = (slot.to_string(), self.may_hold(slot));
        let in_hand = move |connection: &mut rusqlite::Connection| {
            optional(connection.query_row(
                &format!(
                    "SELECT thread, reply_to, {NTH} FROM turns WHERE slot = ?1 AND status = 'running' AND channel IS \
                     NULL AND kind = 'message' AND thread LIKE ?2 ORDER BY rowid DESC LIMIT 1"
                ),
                [lookup.as_str(), like],
                |row| Ok(((row.get::<_, String>(0)?, row.get(1)?), row.get::<_, i64>(2)?)),
            ))
        };
        let newest = self.of_each(held, in_hand).await.ok()?;
        newest.into_iter().flatten().max_by_key(|(_, nth)| *nth).map(|(found, _)| found)
    }

    /// The model that writes what `slot` posts for itself in `channel` while
    /// a turn of it is in hand there, as its answer is put down with: what
    /// its program last said it used, else what the slot runs on as far as
    /// its provider has said. Nothing with no turn in hand there, so that a
    /// message the agent posts beside its answer says what wrote it as the
    /// answer does, and the two read as one.
    pub async fn model_in_hand(&self, reader: &studio::Reader, slot: &str, channel: &str) -> Option<String> {
        let channel = self.inner.studio.channels.get(reader, channel).await.ok()?.id;
        let (lookup, held) = (slot.to_string(), self.may_hold(slot));
        let in_hand = move |connection: &mut rusqlite::Connection| {
            optional(connection.query_row(
                "SELECT 1 FROM turns WHERE slot = ?1 AND channel = ?2 AND status IN ('running', 'answered') LIMIT 1",
                [&lookup, &channel],
                |row| row.get::<_, i64>(0),
            ))
        };
        let found = self.of_each(held, in_hand).await.ok()?;
        if !found.into_iter().any(|one| one.is_some()) {
            return None;
        }
        let said = self.inner.reported.lock().expect("agents lock").get(slot).cloned();
        match said {
            Some(said) => Some(said),
            None => self.model_name(&self.find(slot).await.ok()??),
        }
    }

    /// The model `slot`'s program last said it used, where it has said one.
    pub fn model_reported(&self, slot: &str) -> Option<String> {
        self.inner.reported.lock().expect("agents lock").get(slot).cloned()
    }

    /// The agent a person in a thread is already talking to: the one that
    /// spoke last in it; failing that, one the message it hangs from was
    /// for, by name or by having answered it in the channel.
    async fn agent_in_thread<'a>(
        &self,
        reader: &studio::Reader,
        root: &str,
        said: &[studio::Message],
        newest: &str,
        members: &[&'a str],
    ) -> Option<&'a str> {
        let member = |actor: &str| {
            let name = actor.strip_prefix("agent:")?;
            members.iter().copied().find(|one| *one == name)
        };
        if let Some(spoke) =
            said.iter().rev().filter(|message| message.id != newest).find_map(|m| member(&m.author))
        {
            return Some(spoke);
        }
        let named = said.first().map(|first| studio::channels::mentions(&first.body)).unwrap_or_default();
        if let Some(named) = members.iter().copied().find(|one| named.iter().any(|name| name == one)) {
            return Some(named);
        }
        let answered = self.inner.studio.channels.answered_by(reader, root).await.unwrap_or_default();
        answered.iter().find_map(|actor| member(actor))
    }

    /// Decides which agents, if any, a channel message is for, and queues a
    /// turn for each.
    pub(crate) async fn dispatch(&self, event: &Event) {
        let studio = &self.inner.studio;
        let text = |key: &str| event.data[key].as_str().unwrap_or_default().to_string();
        let (channel_id, author, message_id) = (text("channel"), text("author"), text("id"));
        // The daemon's own reading: which agent a message is for, and
        // what that agent is shown of where it was asked, is worked out
        // from the channel as it is, whoever said the message.
        let own = &studio::Channels::daemon(
            "which agents a message is for, what each is shown of where it was asked, and what the factory says \
             there of one that was not asked",
        );
        let Ok(channel) = studio.channels.get(own, &channel_id).await else { return };
        // Nobody is asked anything in an archived channel: nothing is said
        // there, and what was said as it was archived is answered by nobody.
        if channel.archived.is_some() {
            return;
        }
        let mentioned: Vec<String> = event.data["mentions"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|m| m.as_str().map(str::to_string))
            .collect();
        let mut members: Vec<String> = channel
            .members
            .iter()
            .filter_map(|member| member.actor.strip_prefix("agent:").map(str::to_string))
            .collect();
        // Whoever said what it replies to (what it answers, else the message its thread hangs from) is told as
        // one it names (card 1169).
        let answers = event.data["reply_to"]
            .as_str()
            .or(event.data["thread"].as_str())
            .filter(|_| author.starts_with("user:"));
        let replied = match answers {
            Some(answered) => studio.channels.message(own, answered).await.ok().map(|said| said.author),
            None => None,
        };
        let replied: Option<String> = replied
            .as_deref()
            .and_then(|actor| actor.strip_prefix("agent:"))
            .filter(|name| author != format!("agent:{name}"))
            .map(str::to_string);
        if members.is_empty() && mentioned.is_empty() && replied.is_none() {
            return;
        }
        // A council it names that does not run is said so, by the factory: nothing else would answer its name. Only of
        // what a person or an agent said, never of what the factory itself says, which names it.
        if author.starts_with("user:") || author.starts_with("agent:") {
            self.council_unheard(&channel, event, &mentioned).await;
        }
        let Ok(slots) = self.slots().await else { return };
        let from_person = author.starts_with("user:");
        let saying = self.named_in_channel(&channel, event, replied.is_some() && mentioned.is_empty()).await;
        // One a person names that is not up to be asked is said so, and why (card 1245).
        if from_person {
            self.named_not_up(&slots, &saying).await;
        }
        // A person who names an agent that is up in an open channel it is not in brings it in, as
        // their saying something brings them in, to say what it is asked there.
        if from_person && !channel.kept {
            let up = |slot: &&Slot| slot.active && !slot.leaving;
            for slot in slots.iter().filter(up).filter(|slot| mentioned.contains(&slot.name)) {
                if !members.contains(&slot.name)
                    && studio.channels.bring_asked(own, &channel.id, &slot.name).await.is_ok()
                {
                    members.push(slot.name.clone());
                }
            }
        }
        // Whose each is, for what is said naming nobody where several listen.
        let projects: Vec<(String, String)> =
            slots.iter().filter_map(|slot| Some((slot.name.clone(), slot.project.clone()?))).collect();
        // One this factory does not start is asked nothing by what is
        // said: a message that names it is there for it to read, and
        // starts nothing. What names nobody is said to it, as to an agent
        // the factory starts, where it is the one being talked to: in its
        // box, never as a turn (`crate::external::tell_heard`, card 1373).
        let outside_slots: Vec<Slot> = slots.into_iter().filter(|slot| slot.external()).collect();
        // What names it is put in its box, in the channel or not, where
        // it may read the channel: that is how it comes to hear of it.
        self.tell_named(&outside_slots, (&mentioned, replied.as_deref()), &channel, event).await;
        let outside: Vec<String> = outside_slots.iter().map(|slot| slot.name.clone()).collect();
        // Those of them in it that are up: who of them may be talked to there naming nobody.
        let up_here = |slot: &&Slot| slot.active && !slot.leaving && members.contains(&slot.name);
        let outside_here: Vec<&str> =
            outside_slots.iter().filter(up_here).map(|slot| slot.name.as_str()).collect();
        let members: Vec<&str> = members
            .iter()
            .map(String::as_str)
            .filter(|name| !outside.iter().any(|one| one == name))
            .collect();
        // One named that is up and not in a channel kept to its members is not brought in, and not asked there.
        if from_person && channel.kept {
            let kept_out = |slot: &&Slot| {
                mentioned.contains(&slot.name)
                    && Self::not_up(slot).is_none()
                    && !members.contains(&slot.name.as_str())
            };
            for slot in self.slots().await.unwrap_or_default().iter().filter(kept_out) {
                let why = "it is not in this channel, which is kept to its members";
                self.say_not_asked(&saying, slot, why).await;
            }
        }
        if members.is_empty() && outside_here.is_empty() {
            return;
        }
        // A channel that offers discussions takes what begins one, and
        // what is said in one's thread, for itself; and where it has a
        // lead, a person who names no agent is talking to the lead.
        let lead = match self.handed(&channel, event, &members).await {
            crate::discussing::Handed::Taken => return,
            crate::discussing::Handed::Lead(lead) => members.iter().copied().find(|one| *one == lead),
            crate::discussing::Handed::Not => None,
        };
        // Asked by what names nobody: those in it to listen.
        let listens = |name: &str| {
            channel.members.iter().any(|member| member.listens && member.actor == format!("agent:{name}"))
        };
        let listening: Vec<&str> = members.iter().copied().filter(|name| listens(name)).collect();
        let thread = event.data["thread"].as_str().map(str::to_string);
        let said = match &thread {
            Some(root) => studio.channels.thread(own, root).await.unwrap_or_default(),
            None => Vec::new(),
        };
        let mut targets: Vec<&str> =
            members.iter().copied().filter(|name| mentioned.iter().any(|m| m == name)).collect();
        // What names a bot, council or conductor there and no agent is its: no agent takes it up. The factory's
        // bot, as itself or a conductor, is named only outside code and quotations, as it hears (`addressed`).
        let (speaker, spoken) = (studio.channels.speaker.name(), studio::channels::addressed(&text("body")));
        let to_a_bot = channel.members.iter().any(|member| {
            let (kind, _) = member.actor.split_once(':').unwrap_or_default();
            let named = if kind == "conductor" || member.actor == format!("bot:{speaker}") {
                &spoken
            } else {
                &mentioned
            };
            matches!(kind, "bot" | "council" | "conductor")
                && named.contains(&kernel::text::slug(&member.name))
        }) || spoken.contains(&speaker);
        // An agent let in by Allow that what is said here reaches no more (it has left, or was moved): a person who
        // names nobody is not talking to it, whatever it said here before.
        let mut unreached: Vec<&str> = Vec::new();
        for slot in outside_slots.iter().filter(|_| from_person) {
            if self.out_of_reach(slot, &channel).await {
                unreached.push(slot.name.as_str());
            }
        }
        // Nor is what names an agent this factory does not start said to
        // whoever else is there: it was said to that one.
        let answered = replied.iter().filter(|name| !unreached.contains(&name.as_str()));
        let to_outside = mentioned.iter().chain(answered).any(|named| outside.contains(named));
        // A council's thread is its session's: what a person says there naming nobody is a seat's answer.
        let held = thread.is_some() && held_by_a_council(&channel, &said);
        // A person's reply to what an agent in it said asks that agent as naming it would, credited to them; not
        // in a council's session, whose thread is its seats'.
        if let Some(agent) = replied.as_deref().filter(|_| from_person && !held)
            && let Some(agent) = members.iter().copied().find(|one| *one == agent)
            && !targets.contains(&agent)
        {
            targets.push(agent);
        }
        if targets.is_empty() && from_person && !to_a_bot && !to_outside && !held {
            // With nobody named: in a thread, a person is talking to the
            // agent they were already talking to there, an external one
            // among them; in the channel, to its agent when it has only one.
            let outside_here: Vec<&str> =
                outside_here.iter().copied().filter(|name| !unreached.contains(name)).collect();
            let talking: Vec<&str> = members.iter().chain(&outside_here).copied().collect();
            let already = match (&thread, lead) {
                (_, Some(lead)) => Some(lead),
                (Some(root), None) => self.agent_in_thread(own, root, &said, &message_id, &talking).await,
                (None, None) => None,
            };
            match already {
                Some(agent) => targets.push(agent),
                // In the channel itself, its one listening agent; of
                // several (the fleets of several projects share it), the
                // one whose project it names (`kernel::shared`). An
                // external agent that listens there is listened through
                // only where no agent the factory starts listens: a
                // fleet's architect is not made one of two by an agent
                // somebody brought in from outside (card 1373).
                None => {
                    let outside_listening: Vec<&str> =
                        outside_here.iter().copied().filter(|name| listens(name)).collect();
                    let mut listening = if listening.is_empty() { outside_listening } else { listening };
                    // A project's root agent takes the ordinary listener's place, and only while it is there to
                    // hear: with none, or one out of reach, the ordinary listener hears as in any project.
                    if thread.is_none()
                        && !channel.kept
                        && let Some(project) = channel.project.as_deref()
                        && let Ok(team) = self.team(project).await
                        && team["channel"] == channel.id
                        && listening
                            .iter()
                            .all(|n| projects.iter().any(|(name, p)| name == n && p == project))
                        && let Some(root) = outside_here.iter().copied().find(|n| team["root"] == *n)
                    {
                        listening = vec![root];
                    }
                    let body = text("body");
                    let heard = self.listening(&listening, &projects).await;
                    let heard: Vec<kernel::shared::Listening> = heard
                        .iter()
                        .map(|(agent, project, called)| kernel::shared::Listening {
                            agent: agent.as_str(),
                            project: project.as_str(),
                            called: called.as_str(),
                        })
                        .collect();
                    if let Some(agent) = kernel::shared::heard_by(&body, &heard) {
                        targets.extend(listening.iter().copied().find(|one| *one == agent));
                    }
                }
            }
        }
        targets.retain(|name| author != format!("agent:{name}"));
        // One from outside is told in its box, and asked nothing.
        let (heard_outside, targets): (Vec<&str>, Vec<&str>) =
            targets.into_iter().partition(|name| outside_here.contains(name));
        for slot in outside_slots.iter().filter(|slot| heard_outside.contains(&slot.name.as_str())) {
            self.tell_heard(slot, &channel, event).await;
        }
        if targets.is_empty() {
            return;
        }
        // Agents and bots that answer one another are held back after so
        // many turns an hour, where no discussion holds them.
        if !self.may_start(&channel, &author).await {
            for name in &targets {
                if let Ok(slot) = self.slot(name).await {
                    let why = "agents answering one another here have had as many turns as an hour allows";
                    self.say_not_asked(&saying, &slot, why).await;
                }
            }
            return;
        }
        // What the agent is shown: in a thread, the thread; otherwise the
        // channel's recent messages. An agent in a thread can still read
        // the channel for itself when it needs to.
        // How a file is shown to whoever reads it: attached with this
        // program's own command. Told nothing, one said where its file
        // was, in a folder of the device the reader has no way to.
        let (name, whose) = (channel.name.as_str(), channel.project.as_deref());
        let attach = self.told(&prompts::ATTACH, whose, &[("cli", brand::CLI), ("channel", name)]);
        // How many earlier messages it is shown, as the channel says.
        let context = studio.channels.limits_of(&channel_id).await.shown.max(0) as usize;
        let (mut prompt, history) = match &thread {
            Some(root) => {
                let earlier: Vec<_> =
                    said.iter().filter(|message| message.id != message_id).cloned().collect();
                // The message the thread hangs from is always shown, with
                // the most recent of what was said under it.
                let skip = earlier.len().saturating_sub(context).max(1).min(earlier.len());
                let mut shown: Vec<_> = earlier.first().cloned().into_iter().collect();
                shown.extend(earlier.into_iter().skip(skip));
                // Which thread, and how something is put in it: its answer
                // is said here for it, and a file it has made it posts
                // itself, which lands here while it answers and in the
                // channel at any other time unless it says the thread.
                let with =
                    [("channel", name), ("cli", brand::CLI), ("attach", &attach), ("root", root.as_str())];
                (self.told(&prompts::IN_THREAD, whose, &with), shown)
            }
            None => (
                self.told(&prompts::IN_CHANNEL, whose, &[("channel", name), ("attach", &attach)]),
                studio
                    .channels
                    .messages(own, &channel_id, Some(&message_id), context)
                    .await
                    .unwrap_or_default(),
            ),
        };
        // What is attached to a message is said with the command that
        // reads it, as the agent may read the channel, since where it is on
        // this device means nothing behind a wall or on another; a
        // project's file posted as that file is said as one, with what
        // reads it as the agent may.
        let files = |attached: &[studio::Attachment]| -> String {
            attached
                .iter()
                .map(|one| match &one.file {
                    // A file of a project posted as that file: read as that project's file is.
                    Some(file) => format!(
                        "\n  attached: {} ({}), the file `{}` of `{}` (`{cli} file read {} {}`)",
                        one.name,
                        one.media,
                        file.path,
                        file.project,
                        file.project,
                        file.path,
                        cli = brand::CLI
                    ),
                    // A copy is read through this program, as whoever the agent is, wherever it runs.
                    None => format!(
                        "\n  attached: {} ({}), read with `{cli} attachment {} --out <file>`",
                        one.name,
                        one.media,
                        one.id,
                        cli = brand::CLI
                    ),
                })
                .collect()
        };
        if !history.is_empty() {
            prompt.push_str(&format!(" {}\n", self.told(&prompts::EARLIER, whose, &[])));
            for message in &history {
                let attached = files(&message.attachments);
                // A line of another project's than the channel's says whose it is.
                let of = match &message.about {
                    Some(about) if channel.project.as_ref() != Some(about) => format!(" · {about}"),
                    _ => String::new(),
                };
                prompt.push_str(&format!("[{}{of}] {}{attached}\n", message.author_name, message.body));
            }
        }
        let newest = studio.channels.message(own, &message_id).await.map(|message| message.attachments);
        let newest = format!("{}{}", text("body"), files(&newest.unwrap_or_default()));
        let author = text("author_name");
        let with = [("author", author.as_str()), ("message", newest.as_str())];
        prompt.push_str(&format!("\n{}", self.told(&prompts::NEWEST, whose, &with)));
        // A thread is a conversation of its own, and remembered as one.
        let conversation = match &thread {
            Some(root) => format!("thread:{root}"),
            None => format!("channel:{channel_id}"),
        };
        for name in targets {
            // Seeing a message a second time (after a restart) must not
            // start a second turn for it.
            if self.has_turn_for(name, &message_id).await {
                continue;
            }
            // Asked by whoever wrote it, who opens every project it opens or does not ask it (decision 0012, §3).
            let asker = event.data["author"].as_str().unwrap_or_default();
            if let Ok(slot) = self.slot(name).await
                && let Err(refused) = self.may_be_asked(&slot, asker).await
            {
                let place = studio::Place { thread: thread.as_deref(), ..studio::Place::default() };
                let note = format!("{name} was not asked: {}", refused.message);
                let _ = studio.channels.post_speaker(own, &channel_id, &note, place).await;
                self.say_not_asked(&saying, &slot, &refused.message).await;
                continue;
            }
            let request = TurnRequest {
                slot: name.to_string(),
                kind: "message".into(),
                thread: conversation.clone(),
                prompt: format!("{}{prompt}", self.told_whose(name, &projects, channel.project.as_deref())),
                channel: Some(channel_id.clone()),
                reply_to: Some(message_id.clone()),
                // Where the channel takes plans, the agent says whether its answer is one.
                options: self.plans_in(&channel_id, name),
                labels: Labels::new(),
                cwd: None,
                hidden: Vec::new(),
                again: None,
                most: None,
                until: None,
                // Asked by a message, which is itself what says which asking it is.
                asking: None,
                asked_by: None,
                place: channel.project.clone(),
                person: crate::projectheld::a_persons(asker),
            };
            // Said where the message was, when its agent will not take it
            // (it is leaving): whoever spoke to it is not left with silence.
            if let Err(refused) = self.enqueue_named(request, &saying).await {
                let place = studio::Place { thread: thread.as_deref(), ..studio::Place::default() };
                let note = format!("{name} was not asked: {}", refused.message);
                let _ = studio.channels.post_speaker(own, &channel_id, &note, place).await;
                if let Ok(slot) = self.slot(name).await {
                    self.say_not_asked(&saying, &slot, &refused.message).await;
                }
            }
        }
    }

    /// Forgets what agents were asked and what they answered in a channel
    /// that has been taken away: each such turn was kept with what had
    /// been said there. One that is in hand is left to end; what it says
    /// then has nowhere to go. Work given by a behaviour is not a
    /// channel's, and stays.
    ///
    /// Of one that was kept to its members, what each agent kept of it
    /// goes too, and the words of the work that stays (`crate::kept`).
    pub async fn forget_channel(&self, channel: &str) -> kernel::Result<usize> {
        self.forget_kept(channel).await?;
        let (channel, of) = (channel.to_string(), channel.to_string());
        let asked = move |connection: &mut rusqlite::Connection| {
            connection.execute(
                "DELETE FROM turns WHERE channel = ?1 AND kind = 'message' \
                 AND status NOT IN ('running', 'answered')",
                [&channel],
            )
        };
        let forgotten: usize = self.of_each(self.every_turns(), asked).await?.into_iter().sum();
        // Nor is anything said there kept among the agent requests (card 1245): each row of it keeps its words no more.
        let requests = requested::Requested::new(self.inner.journal.clone(), self.inner.studio.clone());
        requests.forget_words("where", &format!("/resource/channel:{of}")).await?;
        // What each agent was given is counted from the turns there are.
        self.count_given().await?;
        Ok(forgotten)
    }
}

/// Whether the thread `said` hangs from asked a council of `channel`.
fn held_by_a_council(channel: &studio::Channel, said: &[studio::Message]) -> bool {
    let named = said.first().map(|first| studio::channels::mentions(&first.body)).unwrap_or_default();
    let mut councils = channel.members.iter().filter_map(|one| one.actor.strip_prefix("council:"));
    councils.any(|called| named.iter().any(|one| one == called))
}
