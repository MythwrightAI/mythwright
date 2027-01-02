//! An agent this factory does not start.
//!
//! Work is done on a factory from outside it too: by a program somebody
//! runs for themselves, on this device or another, that changes files
//! and moves cards with the factory's own command line. Signed in as
//! the person who runs it, everything it does says that person did it,
//! and no card it works shows anybody given it. An **external** agent
//! is such a program given a name of its own: a slot like any agent's,
//! listed with the others, given cards, in channels, acting as
//! `agent:<name>` with a credential that holds what the slot says.
//!
//! What it is not is started. The factory runs no program for it, holds
//! no wall round one, keeps it no home and no token, and gives it no
//! work: a turn is a program started, so it has none, ever. Every place
//! that gives work leaves it out or refuses it by name
//! ([`not_given`]): [`Agents::could_take`] and so `available` and what
//! a role is asked; a step that names it (`agent.task`, `agent.consult`);
//! [`Agents::enqueue_chosen`], which is where every turn is queued; a
//! message that names it, which starts nothing, is answered by nobody
//! and is put in its box for it to find ([`Agents::tell_named`]); `agent.ensure`, since it is never a row of a fleet's;
//! `agent try`, since there is nothing to try. In a channel kept to its
//! members, and so in a conversation, it is as a person is: it reads
//! what it is in with its own credential (`crate::kept`), and what is
//! said to it there is put in its box.
//!
//! That it is external is what its slot says runs it (`adapter`:
//! [`EXTERNAL`]), which no package and no program set up on a device
//! may be called. An agent is one or the other from when it is made.
//!
//! **Its credential** is this factory's, made for the slot, an agent's
//! like any (`people`): it names the slot and holds the slot's scopes.
//! The factory keeps its hash and nothing else, where a started agent's
//! is also in a file its program reads: nothing here is started to read
//! one. So it is come by with an invitation (`people::enrolled`), made
//! by whoever may add agents and holds what the agent is to hold
//! ([`Agents::invite`]), and handed over once by whoever holds it
//! ([`Agents::join`]), with no session: the invitation is what lets it
//! in. It opens no more than whoever invites it: what it is given as it
//! is made is held to them (`membered::Whole`), and one there already is
//! invited again only by whoever opens all it does. Made with a key, the
//! invitation is the key's, and goes with it, as the credential it came to
//! does (card 1517). What it holds is changed where any agent's is, and since its
//! token cannot be written again, the credential it has is given the
//! new list where it is ([`studio::Identity::rescope`]): the bearer
//! holds that from its next request. Stopping it, or taking it away,
//! withdraws the credential and whatever invitation waits; an
//! invitation made again lets it in again, and the credential made as
//! that one is used replaces the one before.

use kernel::{Error, Principal, PrincipalKind, Result, Source};
use serde_json::json;
use studio::CredentialKind;

use crate::{Agents, Slot, SlotSpec};

/// What the slot of an agent this factory does not start says runs it
/// (`extensions::EXTERNAL`, which a package is read against).
pub use extensions::EXTERNAL;

pub use slotted::external::{
    GRACE, Invitation, Invite, Joined, Standing, ago, away_note, grace_of, grace_said, not_given, usual,
};
pub(crate) use slotted::external::{may_give, started};

impl Agents {
    /// Brings an agent in that this factory does not start, or invites
    /// one that is there again: its slot, and an invitation whoever is
    /// to be that agent hands over for its credential ([`Agents::join`]).
    ///
    /// Whoever asks may add agents and gives nothing they do not hold,
    /// as for any agent. One that was stopped is in again. An invitation
    /// that waited is withdrawn for this one. A local place key ends
    /// immediately. An ordinary credential works until this invitation
    /// is used and replaces it.
    pub async fn invite(&self, asked: Invite, by: &Principal) -> Result<Invitation> {
        by.require("agents:write")?;
        let name = kernel::text::slug(&asked.name);
        if name.is_empty() {
            return Err(Error::invalid("an agent needs a name with at least one letter or digit"));
        }
        crate::own::not_its_own(&name, by)?;
        let _held = self.inner.choosing.lock().await;
        let existing = self.find(&name).await?;
        match &existing {
            // Before which sort it is: saying that one is started here says that it is there.
            Some(slot) if !slot.shown_to(by) => return Err(crate::found::no_agent(&name)),
            Some(slot) if !slot.external() => return Err(Error::conflict(started(slot))),
            Some(_) => {}
            None => self.not_the_speakers(&name)?,
        }
        let scopes =
            asked.scopes.or_else(|| existing.as_ref().map(|slot| slot.scopes.clone())).unwrap_or_else(usual);
        may_give(&scopes, by)?;
        if let Some(project) = asked.project.as_ref().filter(|project| !project.is_empty()) {
            // One whoever asks does not open is answered as one that is not there (decision 0012, D8).
            if !by.opens(project) {
                return Err(Error::not_found(format!("there is no project `{project}`")));
            }
            self.inner.studio.projects.get(project).await?;
        }
        if let Some(slot) = &existing {
            self.may_invite_again(slot, by)?;
        }
        let now = self.inner.journal.now_ms();
        let slot = Slot {
            name: name.clone(),
            adapter: EXTERNAL.to_string(),
            model: existing.as_ref().and_then(|slot| slot.model.clone()),
            project: asked.project.or_else(|| existing.as_ref().and_then(|slot| slot.project.clone())),
            instructions: String::new(),
            scopes,
            // Said of a program, and there is none: the least of each.
            permission_mode: "read".to_string(),
            signins: Vec::new(),
            // A word a seat of that role is given it by, and nothing else: no work is given by role to one.
            role: asked
                .role
                .map(|role| role.trim().to_string())
                .or_else(|| existing.as_ref().map(|slot| slot.role.clone()))
                .unwrap_or_default(),
            rank: 0,
            wall: false,
            reads: Vec::new(),
            changes: Vec::new(),
            git: "off".to_string(),
            secrets: Default::default(),
            outlives: false,
            web: false,
            // Nothing it is told is the factory's: it tells itself.
            steps: false,
            commands: Vec::new(),
            // Invited again, it hears what it heard: the row's alone, and no invitation says it.
            hears: existing.as_ref().map(|slot| slot.hears.clone()).unwrap_or_default(),
            // The program it works with, as whoever invites it says (card 1346); unsaid, as it was.
            program: asked
                .program
                .map(|program| program.trim().to_string())
                .or_else(|| existing.as_ref().map(|slot| slot.program.clone()))
                .unwrap_or_default(),
            // Invited again, its grace is what it was: the row's alone, as `hears` is.
            grace: existing.as_ref().and_then(|slot| slot.grace),
            on_stop: "fail".into(),
            order: "oldest".into(),
            active: true,
            leaving: false,
            created: existing.as_ref().map_or(now, |slot| slot.created),
            updated: now,
            since: match &existing {
                Some(slot) => slot.since,
                None => self.last_of_name(&name).await?,
            },
            // Nothing is handed to a program the factory does not start.
            environment: String::new(),
            // Nor is it walled anywhere: it works wherever its program is.
            works: crate::placed::OWN.to_string(),
            placed: false,
        };
        // Said as the key's, where it was made with one: it goes with it (decision 0043).
        let actor = by.key.as_ref().map_or_else(|| by.actor(), |key| format!("key:{key}"));
        // The invitation before the slot: one that cannot be made (it
        // was to work for too long) leaves nothing behind.
        let identity = &self.inner.studio.identity;
        let (invitation, expires) =
            identity.invite_to_enrol(CredentialKind::Agent, &name, &actor, asked.lasts).await?;
        self.write_slot_with(slot.clone(), by, studio::projects::local::end).await?;
        identity.rescope(CredentialKind::Agent, &name, &slot.scopes).await?;
        let topic = if existing.is_some() { "agent.slot.updated" } else { "agent.slot.created" };
        let mut said = json!({ "slot": name, "adapter": EXTERNAL, "project": slot.project, "wall": false });
        if !slot.program.is_empty() {
            said["program"] = json!(slot.program);
        }
        let _ = self.inner.journal.emit(topic, Source::actor(actor.clone()), said).await;
        let invited = self.of_slot(&name, json!({ "slot": name, "expires": expires })).await;
        let _ = self.inner.journal.emit("agent.slot.invited", Source::actor(actor), invited).await;
        Ok(Invitation { agent: slot, invitation, expires })
    }

    /// Refuses inviting `slot`'s agent again to whoever does not open all it does: whoever is let in by it reads that.
    /// Nothing of the agent is changed by being refused (card 1517).
    fn may_invite_again(&self, slot: &Slot, by: &Principal) -> Result<()> {
        let its = self.principal_of(slot).opens;
        if by.opens.covers(&its) {
            return Ok(());
        }
        Err(Error::denied(format!(
            "`{0}` is there already and opens more than you do, and whoever this let in would open that: have somebody \
             who opens all it does invite it, or narrow it to its own project first (`{1} agent narrow {0}`), or choose \
             another name",
            slot.name,
            brand::CLI
        )))
    }

    /// Says of each of `names`, agents whose credential went with the key it came of, that it is let in no more, as
    /// `by`: what one that gives its own up says (`unjoin`).
    pub async fn went_with_key(&self, names: &[String], by: &str) {
        for name in names {
            let said = self.of_slot(name, json!({ "slot": name })).await;
            let _ = self.inner.journal.emit("agent.slot.unjoined", Source::actor(by), said).await;
        }
    }

    /// Lets in whoever hands over `invitation`: the credential of the
    /// agent it was made for, shown only now. It is asked with no
    /// session, since the invitation is what lets its bearer in, and it
    /// answers one thing for an invitation that is not one, that was
    /// used or withdrawn, that stopped working, and whose agent is
    /// stopped or gone: nobody learns which from asking.
    ///
    /// One at a time: an invitation handed over twice at once lets in
    /// once. The credential is made before the invitation is used up,
    /// so a stop between the two leaves an invitation that still works,
    /// and using it replaces a credential nobody was handed.
    pub async fn join(&self, invitation: &str) -> Result<Joined> {
        self.join_saying(invitation, None).await
    }

    /// The same, the agent saying the program it works with (card 1346): kept on its slot where the invitation gave
    /// none, and otherwise the word whoever invited it gave stands, since it is theirs to say what keeps a seat off a
    /// program (`another_program`); what is kept is answered either way.
    pub async fn join_saying(&self, invitation: &str, program: Option<&str>) -> Result<Joined> {
        self.join_with_model(invitation, program, None).await
    }

    pub async fn join_with_model(
        &self,
        invitation: &str,
        program: Option<&str>,
        model: Option<&str>,
    ) -> Result<Joined> {
        let started = std::time::Instant::now();
        let joined =
            self.let_in(invitation, model, program.map(str::trim).filter(|said| !said.is_empty())).await;
        let took = started.elapsed().as_secs_f64() * 1000.0;
        self.inner.journal.measure("agent.join", &[], took, joined.is_ok());
        joined
    }

    async fn let_in(&self, invitation: &str, model: Option<&str>, program: Option<&str>) -> Result<Joined> {
        let refused = || {
            Error::denied(format!(
                "that invitation lets no agent in: it is not one this factory made, it was used or withdrawn, \
                 or it stopped working. One is good once and for a while. Ask whoever made it for another \
                 (`{} agent invite <name>`)",
                brand::CLI
            ))
        };
        let _held = self.inner.choosing.lock().await;
        let identity = &self.inner.studio.identity;
        let Some((name, with)) = identity.enrolling(CredentialKind::Agent, invitation).await? else {
            return Err(refused());
        };
        let slot = self.find(&name).await?.filter(|slot| slot.external() && slot.active);
        let Some(slot) = slot else { return Err(refused()) };
        let scopes = Some(slot.scopes.clone());
        let token = identity.issue_with(CredentialKind::Agent, &slot.name, &slot.name, scopes, with).await?;
        identity.enrolled(invitation).await?;
        let mut slot = match program {
            Some(program) if slot.program.is_empty() => self.works_with_said(slot, program, None).await?,
            _ => slot,
        };
        if slot.model.is_none()
            && let Some(id) = model.map(str::trim).filter(|id| crate::models::named(id))
        {
            self.name_missing(&slot, id).await?;
            slot.model = Some(id.to_string());
        }
        let said = self.of_slot(&slot.name, json!({ "slot": slot.name })).await;
        let _ =
            self.inner.journal.emit("agent.slot.joined", Source::actor(slot.principal().actor()), said).await;
        let program = Some(slot.program.clone()).filter(|program| !program.is_empty());
        Ok(Joined {
            agent: slot.name,
            token,
            scopes: slot.scopes,
            project: slot.project,
            program,
            model: slot.model,
        })
    }

    /// Says the program the external agent `name` works with (card 1346), a word of the person's (a package's name,
    /// or any other); empty for none known. By whoever may change agents and never the agent itself, which says it
    /// only as it joins. What keeps a seat off the program that did the work reads it (`chosen::Apart`).
    pub async fn works_with(&self, name: &str, program: &str, by: &Principal) -> Result<Slot> {
        by.require("agents:write")?;
        let name = kernel::text::slug(name);
        crate::own::not_its_own(&name, by)?;
        let _held = self.inner.choosing.lock().await;
        let slot = self.slot(&name).await?;
        if !slot.external() {
            return Err(Error::conflict(format!(
                "`{name}` is an agent this factory starts: its program is what runs it (`{}`), which its row of \
                 `agents` or `{} agent set --adapter` says",
                slot.adapter,
                brand::CLI
            )));
        }
        self.works_with_said(slot, program.trim(), Some(by)).await
    }

    /// Writes the program `slot` works with: the row and `agent.slot.updated` one write, said by `by`, or by the
    /// agent itself as it joins.
    async fn works_with_said(&self, slot: Slot, program: &str, by: Option<&Principal>) -> Result<Slot> {
        let (name, program, updated) = (slot.name.clone(), program.to_string(), self.inner.journal.now_ms());
        let mut said = json!({ "slot": name, "adapter": EXTERNAL, "program": program });
        if let Some(project) = &slot.project {
            said["project"] = json!(project);
        }
        let source = Source::actor(by.map_or_else(|| slot.principal().actor(), Principal::actor));
        let word = program.clone();
        self.inner
            .journal
            .write(move |writing| {
                writing.transaction().execute(
                    "UPDATE slots SET program = ?2, updated = ?3 WHERE name = ?1",
                    rusqlite::params![name, word, updated],
                )?;
                writing.say("agent.slot.updated", source, said)?;
                Ok(())
            })
            .await?;
        Ok(Slot { program, updated, ..slot })
    }

    /// An external agent gives its own credential up: it is nobody's
    /// from now, and the agent is let in again by an invitation. Asked
    /// by the agent itself, with the credential that goes.
    pub async fn unjoin(&self, who: &Principal) -> Result<()> {
        let external = match who.kind {
            PrincipalKind::Agent => self.find(&who.id).await?.filter(Slot::external),
            _ => None,
        };
        let Some(slot) = external else {
            return Err(Error::invalid(
                "only an external agent leaves, and it asks with its own credential: a person signs out, a \
                 key is withdrawn, and an agent this factory starts is stopped",
            ));
        };
        self.inner.studio.identity.revoke_subject(CredentialKind::Agent, &slot.name).await?;
        let said = self.of_slot(&slot.name, json!({ "slot": slot.name })).await;
        let _ = self.inner.journal.emit("agent.slot.unjoined", Source::actor(who.actor()), said).await;
        Ok(())
    }

    /// How an external agent stands: whether it has joined, whether
    /// an invitation waits for it, and whether it is connected or when
    /// it last was (`crate::connected`).
    pub async fn standing(&self, slot: &Slot) -> Result<Standing> {
        let identity = &self.inner.studio.identity;
        let mut standing = Standing {
            joined: identity.has_credential(CredentialKind::Agent, &slot.name).await?,
            invited_until: identity.invited_until(CredentialKind::Agent, &slot.name).await?,
            ..Standing::default()
        };
        if !standing.joined
            && let Some(key) = self.inner.journal.kv_get("agent.local.names", &slot.name).await?
            && let Some(key) = key.as_str()
        {
            standing.joined = self.paired(key).await.is_ok();
        }
        self.presence_of(&slot.name, &mut standing).await?;
        Ok(standing)
    }

    /// Says which kinds of line of its inbox the external agent `name` is delivered (`crate::hears`; none is every
    /// kind), by whoever may change agents and never the agent itself. It is the row's alone: no text and no
    /// invitation says it. The row and what says it changed are one write, and what delivers its box asks it of
    /// each line as it hands it on, so it holds from the next line told; the box keeps every line.
    pub async fn hear(&self, name: &str, asked: &[String], by: &Principal) -> Result<Slot> {
        by.require("agents:write")?;
        let name = kernel::text::slug(name);
        crate::own::not_its_own(&name, by)?;
        let hears = crate::hears::said(asked)?;
        // Held as every write of a slot is, so that none written whole from what it read before puts it back.
        let _held = self.inner.choosing.lock().await;
        let slot = self.slot(&name).await?;
        if !slot.external() {
            return Err(Error::conflict(crate::hears::not_external(&name)));
        }
        let updated = self.inner.journal.now_ms();
        let mut said = json!({ "slot": name, "adapter": EXTERNAL, "hears": hears });
        if let Some(project) = &slot.project {
            said["project"] = json!(project);
        }
        let (source, kinds) = (Source::actor(by.actor()), serde_json::to_string(&hears).unwrap_or_default());
        self.inner
            .journal
            .write(move |writing| {
                let within = writing.transaction();
                within.execute(
                    "UPDATE slots SET hears = ?2, updated = ?3 WHERE name = ?1",
                    rusqlite::params![name, kinds, updated],
                )?;
                writing.say("agent.slot.updated", source, said)?;
                Ok(())
            })
            .await?;
        Ok(Slot { hears, updated, ..slot })
    }

    /// What is said again of an external agent by the way any agent is
    /// said (`ensure`, `give`): what it may ask, the project it is
    /// listed with, and a channel it is brought into. Anything said of
    /// a program is said of nothing, and is refused by its name.
    /// Whoever calls holds `choosing`.
    pub(crate) async fn said_of_external(
        &self,
        name: String,
        spec: SlotSpec,
        existing: Option<Slot>,
        by: &Principal,
        into: Option<studio::Reader>,
        standing: bool,
    ) -> Result<Slot> {
        let cli = brand::CLI;
        let Some(was) = existing else {
            return Err(Error::invalid(format!(
                "an external agent is invited, not added: `{cli} agent invite {name}` makes it, with the \
                 invitation it joins by (`{cli} help invite`)"
            )));
        };
        if !was.external() {
            return Err(Error::conflict(started(&was)));
        }
        let said = |list: &Option<Vec<String>>| list.as_ref().is_some_and(|list| !list.is_empty());
        let words = |word: &Option<String>| word.as_ref().is_some_and(|word| !word.is_empty());
        let of_a_program = [
            ("adapter", spec.adapter.as_deref().is_some_and(|adapter| adapter != EXTERNAL)),
            ("instructions", words(&spec.instructions)),
            (
                "permission_mode",
                spec.permission_mode.as_ref().is_some_and(|mode| *mode != was.permission_mode),
            ),
            ("signins", said(&spec.signins)),
            ("role", words(&spec.role)),
            ("rank", spec.rank.is_some_and(|rank| rank != 0)),
            ("wall", spec.wall == Some(true)),
            ("reads", said(&spec.reads)),
            ("changes", said(&spec.changes)),
            ("git", spec.git.as_ref().is_some_and(|git| *git != was.git)),
            ("secrets", said(&spec.secrets)),
            ("outlives", spec.outlives == Some(true)),
            ("web", spec.web == Some(true)),
        ];
        if let Some((what, _)) = of_a_program.iter().find(|(_, said)| *said) {
            return Err(Error::invalid(format!(
                "`{name}` is an external agent: this factory starts no program for it, so `{what}` says nothing \
                 of it. What is said of one is what it may ask of the factory (`scopes`), the project it is \
                 listed with, and a channel it is in"
            )));
        }
        let scopes = spec.scopes.unwrap_or_else(|| was.scopes.clone());
        may_give(&scopes, by)?;
        if let Some(project) = &spec.project {
            self.inner.studio.projects.get(project).await?;
        }
        let slot = Slot {
            model: spec.model.filter(|id| crate::models::named(id)).or(was.model.clone()),
            scopes,
            project: spec.project.or(was.project.clone()),
            // Brought in again, one that was stopped is in: it has no
            // credential until it is invited again. Told only what it
            // holds, it is as it was.
            active: !standing || was.active,
            updated: self.inner.journal.now_ms(),
            ..was
        };
        if let Some(into) = &into {
            self.may_be_in(into, &slot)?;
        }
        self.write_slot(slot.clone(), by).await?;
        self.inner.studio.identity.rescope(CredentialKind::Agent, &name, &slot.scopes).await?;
        if let (Some(reader), Some(channel)) = (&into, &spec.channel) {
            self.inner.studio.channels.bring(reader, channel, &name).await?;
        }
        let said = json!({ "slot": name, "adapter": EXTERNAL, "project": slot.project, "wall": false });
        let _ = self.inner.journal.emit("agent.slot.updated", Source::actor(by.actor()), said).await;
        Ok(slot)
    }
}

impl Agents {
    /// Puts a line in the box of each of these external agents that a
    /// message names, or whose message it replies to (`replied`, told
    /// as named, card 1169) (`studio::Inbox`), where the agent may read the
    /// channel it was said in: asked of the channel as any reading of it
    /// is, with what the agent holds, so one kept to its members that it
    /// is not in tells it nothing. Not the agent that said the message,
    /// and not one that is in the conversation it was said in, whose
    /// line of that conversation the message raised as it was written.
    /// It is the same done twice: a message heard again after a stop
    /// tells nobody a second time. Where it was told and is away, whoever
    /// named it is told so in the thread (`crate::away`).
    pub(crate) async fn tell_named(
        &self,
        outside: &[Slot],
        (mentioned, replied): (&[String], Option<&str>),
        within: &studio::Channel,
        heard: &kernel::Event,
    ) {
        let channel = within.id.as_str();
        let message = heard.data["id"].as_str().unwrap_or_default();
        let author = heard.data["author"].as_str().unwrap_or_default();
        let told_of = |slot: &&Slot| mentioned.contains(&slot.name) || replied == Some(slot.name.as_str());
        for slot in outside.iter().filter(told_of) {
            let actor = format!("agent:{}", slot.name);
            // Named too, it is told as named, once.
            let tell = match mentioned.contains(&slot.name) {
                true => studio::inbox::Tell::named(&actor, message, channel, author),
                false => studio::inbox::Tell::replied(&actor, message, channel, author),
            };
            self.tell_outside(slot, tell, within, heard).await;
        }
    }

    /// Puts a line in the box of the external agent `slot` for a message
    /// that names nobody and is for it as it would be for an agent the
    /// factory starts (card 1373): the channel's one listening agent, or
    /// the one a person in a thread was already talking to
    /// (`crate::heard`). Told as one named is, why [`HEARD`], so whatever
    /// delivers a `named` line delivers it; with the same leave, once, and
    /// the away note where it is away.
    pub(crate) async fn tell_heard(&self, slot: &Slot, within: &studio::Channel, heard: &kernel::Event) {
        let (message, author) = (
            heard.data["id"].as_str().unwrap_or_default(),
            heard.data["author"].as_str().unwrap_or_default(),
        );
        let named = studio::inbox::Tell::named(&format!("agent:{}", slot.name), message, &within.id, author);
        self.tell_outside(slot, studio::inbox::Tell { why: HEARD.to_string(), ..named }, within, heard).await;
    }

    /// Tells the external agent `slot` of a message of `within` (`heard`), where it may read the channel: not the
    /// agent that said it, and not one in the conversation it was said in, whose line of that conversation the
    /// message raised as it was written. Where it was told and is away, whoever said it is told so in the thread.
    async fn tell_outside(
        &self,
        slot: &Slot,
        tell: studio::inbox::Tell,
        within: &studio::Channel,
        heard: &kernel::Event,
    ) {
        let actor = format!("agent:{}", slot.name);
        let author = heard.data["author"].as_str().unwrap_or_default();
        let told = within.conversation && within.members.iter().any(|member| member.actor == actor);
        // What it holds is what its slot says: its credential holds
        // that from when it has one.
        let channels = &self.inner.studio.channels;
        let Some(reader) = self.outside_reader(slot, within).await else { return };
        if actor == author || told || channels.may_read(&within.id, &reader).await.is_err() {
            return;
        }
        if channels.inbox.tell(tell).await.is_ok() {
            self.note_away(slot, within, heard).await;
        }
    }
}

impl Agents {
    /// What the agent from outside `slot` reads `within` with: what its slot holds, and of one a person let in by
    /// Allow (`crate::paired`) what its place there does. Nothing where its place is somewhere else.
    async fn outside_reader(&self, slot: &Slot, within: &studio::Channel) -> Option<Principal> {
        let mut reader = self.principal_of(slot);
        if let Some(key) = self.place_key(&slot.name).await
            && let Ok(place) = self.paired(&key).await
        {
            if place.channel.as_ref() != Some(&within.id) {
                return None;
            }
            reader.scopes = place.scopes;
        }
        Some(reader)
    }

    /// The digest of the key `name` was let in with by Allow, whether or not its place has ended since.
    async fn place_key(&self, name: &str) -> Option<String> {
        let kept = self.inner.journal.kv_get("agent.local.names", name).await.ok()??;
        kept.as_str().map(str::to_string)
    }

    /// Whether what is said in `within` to `slot`, an agent a person let in by Allow, reaches it no more: it was
    /// stopped or is leaving, or its place has ended, waits in the Trash with what it was for, or is in another
    /// channel. Nobody is talking to it there. Never so of any other agent from outside.
    ///
    /// One whose place has ended may have joined by an invitation since, and then reads what its slot holds. With no
    /// credential either, nobody is there to read anything, whatever its slot holds. What cannot be read of its key's
    /// name or its credential counts as in reach: this only picks who is asked.
    pub(crate) async fn out_of_reach(&self, slot: &Slot, within: &studio::Channel) -> bool {
        let Some(key) = self.place_key(&slot.name).await else { return false };
        if !slot.active || slot.leaving {
            return true;
        }
        let identity = &self.inner.studio.identity;
        if self.paired(&key).await.is_err()
            && matches!(identity.has_credential(CredentialKind::Agent, &slot.name).await, Ok(false))
        {
            return true;
        }
        match self.outside_reader(slot, within).await {
            Some(reader) => self.inner.studio.channels.may_read(&within.id, &reader).await.is_err(),
            None => true,
        }
    }
}

/// Refuses `by` changing or ending `slot`, an agent from outside in a project they do not open, as for a name that is
/// nobody's: nobody learns by asking that it is there. The key a person's Allow gave (`crate::paired`) ends for good
/// with its agent's place, and its slot holds nothing that would stop them.
///
/// Asked by each door that changes or ends one, holding the turn at choosing, of the slot as read there. The factory
/// stopping one by itself, and an agent ending its own place, ask nothing. Never refused of an agent this factory
/// starts. A route that says anything of an agent before it comes to one of those doors asks this there as well, once it
/// has asked for the right: otherwise what it says first tells who is there.
pub fn may_change(slot: &Slot, by: &Principal) -> Result<()> {
    if slot.external() && !slot.shown_to(by) {
        return Err(Error::not_found(format!("there is no agent called `{}`", slot.name)));
    }
    Ok(())
}

/// Why a line is in an external agent's box for a message that names nobody: it is the one talked to there (card
/// 1373), as the channel's one listening agent or the one a person in a thread was already talking to.
pub const HEARD: &str = "heard";
