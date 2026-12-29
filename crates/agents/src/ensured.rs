//! Bringing an agent in: its slot made, or brought in line with what is
//! said of it.
//!
//! One place makes a slot and changes one ([`Agents::ensure`], and
//! [`Agents::give`] for what an agent holds and nothing else of it), and
//! everything that may be said of an agent is held there to what whoever
//! says it holds: what it may ask of the factory, how freely its program
//! runs, whether it has a wall and what it is shown behind one, what it
//! signs in with and the keys it is handed, and the channel it is
//! brought into.

use kernel::principal::AGENT_SCOPES;
use kernel::{Error, Principal, Result, Source};
use rusqlite::{OptionalExtension, params};
use serde_json::json;

use crate::external::{EXTERNAL, may_give};
use crate::{Agents, PERMISSIONS, SLOT, Slot, SlotSpec, keys, repository};

/// What a slot that is said comes to before anything is written.
enum Ready<'a> {
    Slot(Box<Said<'a>>),
    /// One this factory does not start, said of another way.
    Outside(
        Box<(String, SlotSpec, Option<Slot>, Option<studio::Reader>)>,
        Option<tokio::sync::MutexGuard<'a, ()>>,
    ),
}

struct Said<'a> {
    slot: Slot,
    existing: Option<Slot>,
    into: Option<studio::Reader>,
    channel: Option<String>,
    /// The turn at choosing, held from the reading to the writing: by
    /// what writes it, and not by what only asks what would be.
    turn: Option<tokio::sync::MutexGuard<'a, ()>>,
}

impl Agents {
    /// A step can resume long after its caller lost the right to set up
    /// a slot. The runner already checks what the process held at apply.
    pub(crate) async fn may_bring_now(&self, cx: &runner::ActionCx) -> Result<()> {
        use kernel::PrincipalKind;
        let by = cx.principal();
        if by.kind == PrincipalKind::System
            || (by.kind == PrincipalKind::Bot && by.id.starts_with("conductor:"))
        {
            return Ok(());
        }
        let actor = by.key.as_ref().map_or_else(|| by.actor(), |key| format!("key:{key}"));
        if self.inner.studio.identity.holder(&actor).await?.is_some_and(|now| now.can("agents:write")) {
            return Ok(());
        }
        // A failed child may be gone by the time the person reads the
        // refusal. Reapply the process that set up the team or interview.
        let mut process = cx.engine().process(cx.process()).await?;
        while let Some(parent) = &process.parent {
            if kernel::text::unversioned(&process.behaviour) == deciding::setups::FLEET_SHIPS {
                break;
            }
            process = cx.engine().process(parent).await?;
        }
        Err(Error::denied(format!(
            "`{actor}`, who started this process, does not currently hold `agents:write` in this factory. Somebody who does can read its blueprint and its parameters, and then run `{} apply --process {} --force`, which runs all of it again in their name.",
            brand::CLI,
            process.id
        )))
    }

    /// Creates a slot, or brings an existing one in line with `spec`, and
    /// sees that an agent this factory starts has a credential that holds
    /// what its slot says.
    ///
    /// An agent from outside is only brought in line, and is issued none:
    /// what the credential it has may do is changed where it is, and one
    /// that was stopped has none until it is invited again.
    pub async fn ensure(&self, spec: SlotSpec, by: &Principal) -> Result<Slot> {
        self.brought(spec, by, false, None, None).await
    }

    /// Changes what an agent that is there holds, and nothing else of it:
    /// one that was stopped stays stopped, which bringing it in again
    /// would not leave it. Whoever asks is held to what `ensure` holds
    /// them to: nobody gives what they do not hold. Its credential is
    /// replaced, and its program reads that each time it asks the factory
    /// anything, so what it holds is the new list from then on, in a turn
    /// it has in hand as in its next.
    pub async fn give(&self, name: &str, scopes: Vec<String>, by: &Principal) -> Result<Slot> {
        let spec = SlotSpec { name: name.to_string(), scopes: Some(scopes), ..SlotSpec::default() };
        self.brought(spec, by, true, None, None).await
    }

    /// Whether `spec` could be brought about by `by` as things stand,
    /// refused in the sentence `ensure` would refuse it in, with nothing
    /// written. `standing`: only of one that is there, as [`Agents::give`].
    pub async fn may_ensure(&self, spec: SlotSpec, by: &Principal, standing: bool) -> Result<()> {
        self.said(spec, by, standing, false).await.map(drop)
    }

    /// Resolve once before applying the blueprint so it keeps the same choices as the slot.
    pub async fn resolved(&self, spec: &mut SlotSpec, by: &Principal) -> Result<()> {
        if let Ready::Slot(said) = self.said(spec.clone(), by, false, false).await? {
            spec.model = said.slot.model;
            spec.permission_mode = Some(said.slot.permission_mode);
            spec.adapter = Some(said.slot.adapter);
        }
        Ok(())
    }

    /// What `spec` would make of the slot that is there, held to what `by`
    /// holds as `ensure` holds it, with nothing written; nothing, of one
    /// this factory does not start.
    pub async fn would_be(&self, spec: SlotSpec, by: &Principal) -> Result<Option<Slot>> {
        // Not held for the turn at choosing: nothing is written, and a start asks it of every agent
        // while their workers choose (`setup::followed`), behind each of whom it waited (card 862).
        // Of one from outside there is nothing to say, whoever asks.
        if self.find(&kernel::text::slug(&spec.name)).await?.is_some_and(|slot| slot.external()) {
            return Ok(None);
        }
        Ok(match self.said(spec, by, true, false).await? {
            Ready::Slot(said) => Some(said.slot),
            Ready::Outside(..) => None,
        })
    }

    /// The agents a migration noted as owed a text of their own, which a
    /// start looks at once (`api::adopted`).
    pub async fn owed_texts(&self) -> Result<Vec<String>> {
        let asked = |connection: &mut rusqlite::Connection| {
            let mut statement =
                connection.prepare("SELECT name FROM slots WHERE owes != '' ORDER BY name")?;
            let rows = statement.query_map([], |row| row.get(0))?;
            rows.collect::<rusqlite::Result<Vec<String>>>()
        };
        self.inner.journal.db().call(asked).await
    }

    /// Takes the note off an agent that has been looked at.
    pub async fn owes_no_text(&self, name: &str) -> Result<()> {
        let name = name.to_string();
        let written = move |c: &mut rusqlite::Connection| {
            c.execute("UPDATE slots SET owes = '' WHERE name = ?1", [name])
        };
        self.inner.journal.db().call(written).await?;
        Ok(())
    }

    /// `standing`: only one that is there, left in or stopped as it is.
    pub(crate) async fn brought(
        &self,
        spec: SlotSpec,
        by: &Principal,
        standing: bool,
        entering: Option<environments::rules::Entering<'_>>,
        instance: Option<&str>,
    ) -> Result<Slot> {
        let Said { slot, existing, into, channel, turn } = match self.said(spec, by, standing, true).await? {
            Ready::Slot(said) => *said,
            Ready::Outside(outside, _held) => {
                let (name, spec, existing, into) = *outside;
                return self.said_of_external(name, spec, existing, by, into, standing).await;
            }
        };
        let name = slot.name.clone();
        // Under an environment, the turn at changing environments is held
        // as its row is written: it is not taken away in between
        // (`environments::kept::remove`), which looks at the agents that
        // work under it holding the same turn.
        let environs = match self.inner.environs.get() {
            Some(held) => held.holding(slot.project.as_deref(), &slot.environment, entering).await?,
            None => None,
        };
        self.write_slot(slot.clone(), by).await?;
        drop(environs);
        drop(turn);
        // Added back, it takes up what was kept waiting for it as it stopped.
        if slot.active && existing.as_ref().is_some_and(|was| !was.active) {
            self.wake(&name);
        }

        // The slot keeps its credential while it still says the right thing:
        // applying a fleet again must not pull the token out from under an
        // agent in the middle of its work. It is replaced when what the agent
        // may do has changed, or when the file is gone or no longer good.
        self.credential(&slot).await?;
        if let Some(channel) = &channel {
            let reader = into.as_ref().expect("leave was asked for where a channel was said");
            self.inner.studio.channels.bring(reader, channel, &name).await?;
        }
        self.out_of_kept(&slot).await;
        let topic = if existing.is_some() { "agent.slot.updated" } else { "agent.slot.created" };
        let mut data =
            json!({ "slot": name, "adapter": slot.adapter, "project": slot.project, "wall": slot.wall });
        if !slot.role.is_empty() {
            data["role"] = json!(slot.role);
        }
        if let Some(old) = existing {
            data["changed"] = json!(Self::program_changes(&old, &slot));
            if let Some(instance) = instance {
                data["instance"] = json!(instance);
            }
        }
        let _ = self.inner.journal.emit(topic, Source::actor(by.actor()), data).await;
        Ok(slot)
    }

    /// What `spec` comes to, held to what `by` holds, with nothing
    /// written: the slot as it would be, with the turn at choosing held
    /// where it is to be written (`held`).
    async fn said(&self, spec: SlotSpec, by: &Principal, standing: bool, held: bool) -> Result<Ready<'_>> {
        by.require("agents:write")?;
        // An agent never holds what is held only while elevated, whoever
        // gives it (`kernel::principal::refuse_kept`).
        if let Some(scopes) = &spec.scopes {
            kernel::principal::refuse_kept(scopes, "an agent")?;
        }
        let channel = spec.channel.clone();

        // Telling an agent to draw a sign-in hands its program a secret.
        if spec.signins.as_ref().is_some_and(|draws| !draws.is_empty()) {
            by.require("secrets:use")?;
        }
        // An agent is not a way into a channel its maker may not speak in:
        // asked of the channel before anything is written, so that one
        // kept to its members is not there for a maker who is not one.
        let into = match &spec.channel {
            Some(channel) => Some(self.inner.studio.channels.may_write(channel, by).await?),
            None => None,
        };
        let name = kernel::text::slug(&spec.name);
        if name.is_empty() {
            return Err(Error::invalid("an agent needs a name with at least one letter or digit"));
        }
        crate::own::not_its_own(&name, by)?;
        // Held while it is brought up, as it is while one is stopped: one
        // that was leaving and is counted in again is not seen out by its
        // worker between being read here and being written.
        let turn = match held {
            true => Some(self.inner.choosing.lock().await),
            false => None,
        };
        let existing = self.find(&name).await?;
        if standing && existing.is_none() {
            return Err(Error::not_found(format!("there is no agent called `{name}`")));
        }
        if existing.is_none() {
            self.not_the_speakers(&name)?;
        }
        // One this factory does not start is said of by another way, and
        // nothing below is said of it (`crate::external`): of one that is
        // there, only by whoever opens the project it is in now.
        if let Some(slot) = &existing {
            crate::external::may_change(slot, by)?;
        }
        if existing.as_ref().is_some_and(Slot::external) || spec.adapter.as_deref() == Some(EXTERNAL) {
            return Ok(Ready::Outside(Box::new((name, spec, existing, into)), turn));
        }
        let (wall, reads, changes) = self.wall_of(&spec, existing.as_ref(), by)?;
        let outlives =
            extensions::unasked::outlives(spec.outlives, existing.as_ref().is_some_and(|s| s.outlives), by)?;
        let web = extensions::unasked::web(spec.web, existing.as_ref().is_some_and(|slot| slot.web), by)?;
        let were = existing.as_ref().map(|slot| slot.commands.as_slice()).unwrap_or_default();
        let commands = extensions::unasked::commands(spec.commands.as_deref(), were, by)?;
        let git =
            repository::Git::said(spec.git.as_deref(), existing.as_ref().map(|slot| slot.git.as_str()))?;
        let adapter = spec
            .adapter
            .or_else(|| existing.as_ref().map(|slot| slot.adapter.clone()))
            .unwrap_or_else(|| self.default_adapter());
        if !self.inner.adapters.lock().expect("agents lock").contains_key(&adapter) {
            return Err(Error::invalid(format!(
                "there is no adapter called `{adapter}`; this device has: {}. Others come as packages (`{} help packages`)",
                self.adapters().join(", "),
                brand::CLI
            )));
        }
        // A mode is said in its program's own words (`plan`, `acceptEdits`), or as the factory's word it stands for
        // (`read`, `edit`, `full`), which every row written before says; it is kept as that word (card 918).
        let mut said_mode = spec.permission_mode.clone().filter(|mode| !mode.trim().is_empty());
        if let Some(asked) = said_mode.clone() {
            let (title, modes) = match self.inner.extensions.lock().expect("agents lock").get(&adapter) {
                Some(package) => (
                    if package.title.is_empty() { adapter.clone() } else { package.title.clone() },
                    package.modes(),
                ),
                None => (adapter.clone(), extensions::modes::plain(&super::every_mode())),
            };
            match extensions::modes::word_of(&modes, &asked) {
                Some(word) => said_mode = Some(word),
                None if PERMISSIONS.iter().any(|(word, _)| *word == asked) => {}
                None => return Err(Error::invalid(extensions::modes::refused(&title, &modes, &asked))),
            }
        }
        // An agent never gets more than the one creating it has.
        let wanted = spec
            .scopes
            .or_else(|| existing.as_ref().map(|slot| slot.scopes.clone()))
            .unwrap_or_else(|| AGENT_SCOPES.iter().map(|scope| scope.to_string()).collect());
        may_give(&wanted, by)?;
        if let Some(project) = spec.project.as_ref().filter(|project| !project.is_empty()) {
            self.inner.studio.projects.get(project).await?;
        }
        // A role is a word, said in behaviours and on the command line.
        let word = |role: &str| {
            role.len() <= 40 && role.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        };
        if let Some(role) = spec.role.as_deref().filter(|role| !word(role)) {
            return Err(Error::invalid(format!(
                "`{role}` cannot be a role: a role is a word of lowercase letters, digits and `-`, such as `worker`"
            )));
        }
        // An agent is never run more freely than it was meant to be. Where
        // its program cannot be held to the mode asked for (or to the usual
        // one, when none was), that is said, and it is not run.
        let mode = said_mode
            .or_else(|| existing.as_ref().map(|slot| slot.permission_mode.clone()))
            .unwrap_or_else(|| "edit".to_string());
        // Held to nothing, its program runs commands as whoever runs the
        // daemon. Making such an agent, or saying anything of one that is
        // (what it is told, what runs it), is running commands by another
        // hand: it takes being allowed to run them.
        if mode == "full" {
            by.require("shell")?;
        }
        let held = self.inner.extensions.lock().expect("agents lock").get(&adapter).map(|package| {
            (
                if package.title.is_empty() { adapter.clone() } else { package.title.clone() },
                package.permissions(),
                package.modes(),
                package.commands(),
            )
        });
        // A list of commands is held by its program or refused, never kept to no effect (card 483).
        let handed =
            held.as_ref().map_or_else(|| extensions::commands::Held::not(&adapter), |held| held.3.clone());
        let title = held.as_ref().map_or(adapter.as_str(), |held| held.0.as_str());
        if let Some(refused) = extensions::commands::refused_by(title, &handed, &commands) {
            return Err(Error::invalid(refused));
        }
        if let Some((title, held, modes, _)) = held
            && !held.contains(&mode)
        {
            return Err(Error::invalid(format!(
                "{}. Choose one of those for this agent if it is what you mean",
                extensions::modes::refused(&title, &modes, &mode)
            )));
        }
        // What it draws its sign-in from is checked when it is said, and
        // again when what runs it changes: its package has to say how its
        // program is handed one.
        let moved = existing.as_ref().is_some_and(|slot| slot.adapter != adapter);
        let signins = match (spec.signins, &existing) {
            (Some(draws), _) => self.check_draws_of(&adapter, &draws)?,
            (None, Some(slot)) if moved => self.check_draws_of(&adapter, &slot.signins)?,
            (None, Some(slot)) => slot.signins.clone(),
            (None, None) => Vec::new(),
        };
        // The keys it is handed of what the factory keeps, as said or as it had.
        let secrets = match &spec.secrets {
            Some(pairs) => keys::said(pairs)?,
            None => existing.as_ref().map(|slot| slot.secrets.clone()).unwrap_or_default(),
        };
        // One that draws a sign-in, or is handed a key, is handed a secret
        // each turn, whoever said so first: changing what it is told or
        // what runs it takes what telling it so does.
        if !signins.is_empty() || !secrets.is_empty() {
            by.require("secrets:use")?;
        }
        // Said empty, it is none: what a text applied for no project says of the agent it brings up.
        let project = match spec.project.clone() {
            Some(said) => Some(said).filter(|said| !said.is_empty()),
            None => existing.as_ref().and_then(|slot| slot.project.clone()),
        };
        let environment = match (spec.environment, &existing, project.as_deref()) {
            (Some(said), ..) => self.works_under(project.as_deref(), said)?,
            (None, Some(slot), _) => slot.environment.clone(),
            // A new one added by hand to a project that has environments
            // says which it works under, as anything applied there does.
            (None, None, Some(project)) => self.none_said(project)?,
            (None, None, None) => String::new(),
        };
        let now = self.inner.journal.now_ms();
        let keep = |new: Option<String>, old: fn(&Slot) -> Option<String>| {
            new.or_else(|| existing.as_ref().and_then(old))
        };
        let prior = existing.as_ref().filter(|_| !moved);
        let model = match spec.model.as_deref().map(str::trim) {
            Some(id) if crate::models::named(id) => Some(id.to_owned()),
            _ if prior.is_some() => {
                prior.and_then(|slot| slot.model.clone()).filter(|id| crate::models::named(id))
            }
            _ => Some(self.default_model(&adapter).await?),
        };
        let slot = Slot {
            name: name.clone(),
            adapter,
            model,
            project: project.clone(),
            instructions: keep(spec.instructions, |slot| Some(slot.instructions.clone())).unwrap_or_default(),
            scopes: wanted,
            permission_mode: mode,
            signins,
            role: keep(spec.role, |slot| Some(slot.role.clone())).unwrap_or_default(),
            rank: spec.rank.or_else(|| existing.as_ref().map(|slot| slot.rank)).unwrap_or(0),
            wall,
            reads,
            changes,
            git: git.word().to_string(),
            secrets,
            outlives,
            web,
            steps: spec.steps.or(existing.as_ref().map(|slot| slot.steps)).unwrap_or(false),
            commands,
            // Said of an external agent alone, and never by this door (`Agents::hear`): as it was.
            hears: existing.as_ref().map(|slot| slot.hears.clone()).unwrap_or_default(),
            // An external agent's word, which this door never says: as it was, and none for a program started here.
            program: existing.as_ref().map(|slot| slot.program.clone()).unwrap_or_default(),
            // Said of an external agent alone, and never by this door (`Agents::grace`): as it was.
            grace: existing.as_ref().and_then(|slot| slot.grace),
            on_stop: match spec.on_stop {
                Some(said) => kernel::queues::OnStop::of(&said).map_err(Error::invalid)?.word().to_string(),
                None => existing.as_ref().map_or_else(|| "fail".to_string(), |slot| slot.on_stop.clone()),
            },
            order: match spec.order {
                Some(said) => kernel::queues::Order::of(&said).map_err(Error::invalid)?.word().to_string(),
                None => existing.as_ref().map_or_else(|| "oldest".to_string(), |slot| slot.order.clone()),
            },
            // Brought in again, one that was stopped is in and one that
            // was leaving stays; told only what it holds, it is as it was.
            active: !standing || existing.as_ref().is_none_or(|slot| slot.active),
            leaving: standing && existing.as_ref().is_some_and(|slot| slot.leaving),
            created: existing.as_ref().map_or(now, |slot| slot.created),
            updated: now,
            // A new agent is no heir of one its name had before.
            since: match &existing {
                Some(slot) => slot.since,
                None => self.last_of_name(&name).await?,
            },
            environment,
            // A new one of no project works where it is asked (card 870, A3); one from before, and one of a
            // project, in its own folder, as ever.
            works: match (spec.works.as_deref(), &existing) {
                (Some(said), _) => crate::placed::works(said)?,
                (None, Some(slot)) => slot.works.clone(),
                (None, None) if project.is_none() => crate::placed::ASKED.to_string(),
                (None, None) => crate::placed::OWN.to_string(),
            },
            placed: false,
        };
        if let Some(into) = &into {
            self.may_be_in(into, &slot)?;
        }
        Ok(Ready::Slot(Box::new(Said { slot, existing, into, channel, turn })))
    }

    /// What a slot on `adapter` may draw its sign-in from: nothing, or
    /// what it says, checked against what its package can be handed.
    fn check_draws_of(&self, adapter: &str, draws: &[String]) -> Result<Vec<String>> {
        if draws.is_empty() { Ok(Vec::new()) } else { self.check_draws(adapter, draws) }
    }

    /// Refuses a new agent the name this factory itself speaks under.
    /// What names something in a channel is said to one thing. One that
    /// had the name before there was such a name goes on as it is: the
    /// two are then told apart by what they are, an agent and a bot.
    pub(crate) fn not_the_speakers(&self, name: &str) -> Result<()> {
        if name != self.inner.studio.channels.speaker.name() {
            return Ok(());
        }
        Err(Error::conflict(format!(
            "an agent cannot be called `{name}`: that is what this factory itself speaks as in a channel, and \
             what names it there is said to that. Choose another name for the agent, or call the factory's \
             speaker something else first (`{} channel speaker <name>`)",
            brand::CLI
        )))
    }

    /// Writes a slot's row, whole: a new one, or over the one of its name.
    /// A new one opens no more than `by`, who makes it (card 1517); what
    /// one that is there opens is not touched here.
    pub(crate) async fn write_slot(&self, row: Slot, by: &Principal) -> Result<()> {
        self.write_slot_with(row, by, |_, _| Ok(())).await
    }

    /// A new invitation ends the old place in the slot write, and so does another project, whichever door writes it
    /// (`move_to`, `said_of_external`). Ordinary edits keep it.
    pub(crate) async fn write_slot_with(
        &self,
        row: Slot,
        by: &Principal,
        also: impl FnOnce(&mut journal::Writing<'_>, &str) -> rusqlite::Result<()> + Send + 'static,
    ) -> Result<()> {
        let (name, outside, outlives) = (row.name.clone(), row.external(), row.outlives);
        self.inner.queues.is(&name, kernel::queues::Order::kept(&row.order), row.active);
        let membered = self.inner.studio.identity.membered().clone();
        let whole = self.inner.studio.identity.opener().whole_of(by);
        self.inner
            .journal
            .write(move |writing| {
                let within = writing.transaction();
                // A slot made, and not one written over, is given what it opens in the write that makes it
                // (decision 0012, §4): named on its project, and `whole` where whoever makes it is.
                let anew: bool = within
                    .query_row("SELECT NOT EXISTS (SELECT 1 FROM slots WHERE name = ?1)", [&row.name], |found| found.get(0))?;
                // A slot moved leaves the project it was named on as it was made, and is named on the one it goes to.
                let was: Option<String> = within
                    .query_row("SELECT project FROM slots WHERE name = ?1", [&row.name], |found| found.get(0))
                    .optional()?
                    .flatten()
                    .filter(|project: &String| !project.is_empty());
                // Another program finds nothing by what this one remembered
                // of a conversation: put on one, an agent begins each afresh.
                within.execute(
                    "DELETE FROM kv WHERE namespace = ?1 AND key >= ?2 AND key < ?3 \
                     AND EXISTS (SELECT 1 FROM slots WHERE name = ?4 AND adapter != ?5)",
                    params![crate::removed::SESSIONS, format!("{}/", row.name), format!("{}0", row.name), row.name, row.adapter],
                )?;
                within.execute(
                    &format!("INSERT OR REPLACE INTO slots ({SLOT}) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21, ?22, ?23, ?24, ?25, ?26, ?27, ?28, ?29, ?30, ?31)"),
                    params![
                        row.name,
                        row.adapter,
                        row.model,
                        row.project,
                        row.instructions,
                        serde_json::to_string(&row.scopes).unwrap_or_default(),
                        row.permission_mode,
                        row.active,
                        row.created,
                        row.updated,
                        serde_json::to_string(&row.signins).unwrap_or_default(),
                        row.role,
                        row.leaving,
                        row.rank,
                        row.wall,
                        serde_json::to_string(&row.reads).unwrap_or_default(),
                        serde_json::to_string(&row.changes).unwrap_or_default(),
                        row.git,
                        serde_json::to_string(&row.secrets).unwrap_or_default(),
                        row.outlives,
                        row.web,
                        row.since,
                        row.environment,
                        row.steps,
                        row.on_stop,
                        row.order,
                        row.works,
                        serde_json::to_string(&row.commands).unwrap_or_default(),
                        serde_json::to_string(&row.hears).unwrap_or_default(),
                        row.program,
                        row.grace.map(|ms| ms as i64)
                    ],
                )?;
                let now = row.project.as_deref().filter(|project| !project.is_empty());
                let source = kernel::Source::actor("system");
                if anew {
                    membered.made_slot(writing, &row.name, now, &whole, &source)?;
                } else if was.as_deref() != now {
                    let member = format!("agent:{}", row.name);
                    if let Some(was) = &was {
                        membered.take_off(writing, was, &member, &source)?;
                    }
                    if let Some(now) = now {
                        membered.name_on(writing, now, &member, &source)?;
                    }
                    // The key a person let it in with was for the project it leaves, and never works again.
                    studio::projects::local::end(writing, &row.name)?;
                }
                also(writing, &row.name)
            })
            .await?;
        // Once its row says so: what answers whether an agent is of a
        // kept channel as a person is.
        self.inner.hand.is_outside(&name, outside);
        // And what a stop does to its program from now: a turn in hand too.
        self.inner.outliving.is(&name, outlives);
        Ok(())
    }
}

impl Agents {
    /// The program settings changed by an update. History names the fields without disclosing their values.
    pub fn program_changes(slot: &Slot, would: &Slot) -> Vec<&'static str> {
        [
            ("adapter", slot.adapter != would.adapter),
            ("model", slot.model != would.model),
            ("steps", slot.steps != would.steps),
            ("permission", slot.permission_mode != would.permission_mode),
            ("wall", slot.wall != would.wall),
            ("reads", slot.reads != would.reads),
            ("changes", slot.changes != would.changes),
            ("git", slot.git != would.git),
            ("outlives", slot.outlives != would.outlives),
            ("web", slot.web != would.web),
            ("commands", slot.commands != would.commands),
        ]
        .into_iter()
        .filter_map(|(name, differs)| differs.then_some(name))
        .collect()
    }
}
