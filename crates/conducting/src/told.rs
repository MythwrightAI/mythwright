//! What a conductor does with a failure it looks after: what it owes
//! deciding (the sweep's reads 2 and 3, `Conducting::failures`), and the
//! actions that decide it (`process.decided`), say it in its project's
//! channel (`conductor.say`) and tell whoever applied it
//! (`conductor.tell`). Each is held to the installed conductor, and to a
//! failure that is its own: of its place, at the top, and looked after by
//! it, by a conductor that is not live, or by nothing since conductors
//! first ran here. A failure from before then that nothing looked after is
//! never decided: it is listed as failed before it was looked after.
//!
//! The reason a process failed can say what a private table holds, so it
//! is said only in the inbox of whoever applied it, read from the row then
//! and never kept; the channel is told its name, that it failed and the
//! run to open.

use behaviour::ActionSpec;
use behaviour::ValueType as T;
use behaviours::conducts::policy::{NOTHING, TOLD, UNSAID};
use behaviours::conducts::{KEY, NAME};
use kernel::{BoxFut, Principal};
use runner::{ActionCx, ActionError, ActionResult, Engine, ProcessFilter, ProcessInfo, Registry};
use serde_json::{Value, json};

use crate::Conducting;
use crate::actions::{failed, text};
use crate::answer::named;

pub fn register(registry: &mut Registry, conducting: &Conducting) {
    let it = conducting.clone();
    registry.add_fn(
        ActionSpec::new(
            "process.decided",
            "Write what the conductor asking decided of a failure of its own: `told`, `nothing`, or `unsaid`, \
             to be told with its word in the channel kept as owed, which `told` written later makes final once \
             it is said. It takes over one that a conductor no longer live looked after, or that nothing did \
             since conductors first ran here. The same asked twice writes once.",
        )
        .required("instance", T::String, "the process that failed, by its instance's id")
        .required("decided", T::String, "`told`, `nothing` or `unsaid`")
        .arg("why", T::String, "with `unsaid`, why its word could not be said, as `conductor.say` gave it")
        .output("decided", "whether it wrote: false where it was decided already")
        .idempotent(),
        move |cx, args| -> BoxFut<'static, ActionResult> {
            let it = it.clone();
            Box::pin(async move {
                let me = it.installed(&cx).await?;
                let decided = (text(&args, "decided"), text(&args, "why"));
                it.decide(&cx, &me, &text(&args, "instance"), &decided.0, &decided.1).await
            })
        },
    );

    let it = conducting.clone();
    registry.add_fn(
        ActionSpec::new(
            "conductor.say",
            "Say in its project's channel, as the conductor there, that a failure of its own failed: only where \
             it is a member; the factory's says it in its own channel. Or, for the factory's alone, say \
             something once ever in its own channel, with what it offers to begin (`once`, `offers`). The same \
             done again finds what it said.",
        )
        .arg("instance", T::String, "the process that failed; nothing for what is said once")
        .required("body", T::String, "what is said: of a failure its name and that it failed, never why")
        .arg("about_run", T::String, "the run that failed, opened from the message")
        .arg("once", T::String, "for the factory's, what is said once ever, by a word of its own: `greeting` or `note`")
        .arg(
            "offers",
            T::List,
            "with `once`, what the message offers to begin: each `{ key, title, says, blueprint, with }`, a button \
             that applies the blueprint as whoever presses it",
        )
        .output("said", "the message's id; nothing where it is in no channel to say it in")
        .output(
            "unsaid",
            "why it could not be said where its project has a channel to say it in (the conductor is no member \
             there); nothing where it was said or there is no such channel",
        )
        .idempotent(),
        move |cx, args| -> BoxFut<'static, ActionResult> {
            let it = it.clone();
            Box::pin(async move {
                let me = it.installed(&cx).await?;
                let (instance, once) = (text(&args, "instance"), text(&args, "once"));
                if instance.is_empty() {
                    if once.is_empty() || me.project.is_some() {
                        return Err(ActionError::new(
                            "`conductor.say` says of a failure (`instance`), or, for the factory's conductor \
                             alone, something once ever (`once`)",
                        ));
                    }
                    let offers = args.get("offers").cloned().unwrap_or(Value::Null);
                    return it.say_once(&said_by(&cx, ""), &once, &text(&args, "body"), &offers).await.map_err(failed);
                }
                let row = it.own(&cx, &me, &instance, false).await?;
                it.say(&cx, &row, &text(&args, "body"), &text(&args, "about_run")).await
            })
        },
    );

    let it = conducting.clone();
    registry.add_fn(
        ActionSpec::new(
            "conductor.reply",
            "Answer an agent's message under it, in its thread, as the conductor of the message's place (card \
             1480): a project's in that project's channels, the factory's in channels of none. Only a message an \
             agent said. The same done again finds what it said.",
        )
        .required("message", T::String, "the agent's message, by its id")
        .required("body", T::String, "what is said")
        .output("said", "the message's id")
        .idempotent(),
        move |cx, args| -> BoxFut<'static, ActionResult> {
            let it = it.clone();
            Box::pin(async move {
                let me = it.installed(&cx).await?;
                it.reply(&cx, &me, &text(&args, "message"), &text(&args, "body")).await
            })
        },
    );

    let it = conducting.clone();
    registry.add_fn(
        ActionSpec::new(
            "conductor.tell",
            "Tell whoever applied a failure of its own that it failed, and why, in their inbox; the factory's \
             owner where nobody holds what applied it now. Told once, whoever asks again.",
        )
        .required("instance", T::String, "the process that failed")
        .required("body", T::String, "what is told before why")
        .output("told", "who was told")
        .idempotent(),
        move |cx, args| -> BoxFut<'static, ActionResult> {
            let it = it.clone();
            Box::pin(async move {
                let me = it.installed(&cx).await?;
                let row = it.own(&cx, &me, &text(&args, "instance"), false).await?;
                it.tell(cx.engine(), &row, &text(&args, "body")).await
            })
        },
    );
}

/// Which step of which run says what a conductor says.
pub(crate) fn said_by(cx: &ActionCx, about_run: &str) -> talk::SaidBy {
    talk::SaidBy {
        behaviour: cx.behaviour().to_string(),
        instance: cx.process().to_string(),
        run: cx.run().to_string(),
        step: cx.step().to_string(),
        at: cx.at(),
        doing: Some(cx.doing().to_string()),
        detail: None,
        about_run: Some(about_run.to_string()).filter(|run| !run.trim().is_empty()),
    }
}

/// Whether `row` is a conductor (`std/conductor` at its key).
pub(crate) fn a_conductor(row: &ProcessInfo) -> bool {
    named(&row.behaviour) == NAME && row.key == KEY
}

/// How a failure was found: looked after by the one deciding, by one no
/// longer live (taken over), or by nothing since conductors first ran
/// here (taken over).
pub(crate) enum Found {
    Its,
    Over(Option<String>),
}

impl Conducting {
    /// Whether `row` is of the place of the conductor of `project` (None:
    /// the factory's): a project's own, never a conductor; the factory's,
    /// what is nobody's and each project's conductor.
    fn of_place(project: Option<&str>, row: &ProcessInfo) -> bool {
        match project {
            Some(_) => row.project.as_deref() == project && !a_conductor(row),
            None => row.project.is_none() || a_conductor(row),
        }
    }

    /// The failure `id` if it is one `me` may decide (`undecided` asked),
    /// or say or tell of: failed, at the top, of its place, and looked
    /// after by it, by one no longer live, or by nothing since conductors
    /// first ran here (but a conductor, which something always looked
    /// after).
    pub(crate) async fn found(
        &self,
        engine: &Engine,
        me: &ProcessInfo,
        row: &ProcessInfo,
    ) -> Result<Found, String> {
        let project = me.project.as_deref();
        if row.status != runner::InstanceStatus::Failed || row.parent.is_some() {
            return Err("it is no failure at the top".into());
        }
        if !Self::of_place(project, row) || row.id == me.id {
            return Err("it is not of this conductor's place".into());
        }
        match row.supervisor.as_deref() {
            Some(by) if by == me.id => Ok(Found::Its),
            Some(by) if !engine.is_there(by).await => Ok(Found::Over(Some(by.to_string()))),
            Some(_) => Err("a live conductor looks after it".into()),
            None if a_conductor(row) && row.project.is_some() => Err("nothing looked after it".into()),
            None => match self.since.get() {
                Some(since) if row.updated >= *since => Ok(Found::Over(None)),
                _ => Err("it failed before it was looked after, which is listed and never decided".into()),
            },
        }
    }

    /// The row of `id`, where it is a failure of `me`'s own; a refusal saying why it is not.
    async fn own(
        &self,
        cx: &ActionCx,
        me: &ProcessInfo,
        id: &str,
        undecided: bool,
    ) -> Result<ProcessInfo, ActionError> {
        let refused =
            |why: &str| ActionError::new(format!("`{id}` is not this conductor's to decide: {why}"));
        let row = cx.engine().process(id).await.map_err(|_| refused("there is no such process"))?;
        if undecided && row.decided.is_some() {
            return Ok(row);
        }
        self.found(cx.engine(), me, &row).await.map_err(|why| refused(&why))?;
        Ok(row)
    }

    /// What `me` owes deciding, the oldest first: failures it looks after,
    /// those of its place a conductor no longer live looked after, and those
    /// nothing looked after since conductors first ran here; for the
    /// factory's, also each project's conductor that failed. Each with what
    /// is decided by: whether it had stood, and whether a newer one is under
    /// its key. At most `page` of them where one is said, and whether more
    /// are owed than that: what is not handed now is kept by the runner,
    /// undecided, for the next page.
    pub(crate) async fn failures(
        &self,
        engine: &Engine,
        project: Option<&str>,
        me: &ProcessInfo,
        page: Option<usize>,
    ) -> kernel::Result<(Vec<Value>, bool)> {
        let mut rows = engine.undecided_of(&me.id).await?;
        rows.extend(engine.undecided_left(project).await?);
        if project.is_none() {
            for one in self.projects.list().await? {
                rows.extend(engine.undecided_left(Some(&one.id)).await?.into_iter().filter(a_conductor));
            }
        }
        if let Some(since) = self.since.get() {
            rows.extend(engine.unlooked(project, *since).await?);
        }
        rows.sort_by_key(|row| row.updated);
        let mut seen = std::collections::HashSet::new();
        let mut owed = Vec::new();
        let mut more = false;
        // The processes of each project, read once however many of its failures are handed: what a newer one under a
        // key is looked for in.
        let mut of_project: std::collections::HashMap<Option<String>, Vec<ProcessInfo>> =
            std::collections::HashMap::new();
        for row in rows {
            if !seen.insert(row.id.clone()) || self.found(engine, me, &row).await.is_err() {
                continue;
            }
            if page.is_some_and(|page| owed.len() >= page) {
                more = true;
                break;
            }
            // A conductor is always followed by a newer one under its key, applied in its place: that is no
            // reason to let its failure be.
            let newer = if a_conductor(&row) {
                false
            } else {
                if !of_project.contains_key(&row.project) {
                    let filter = ProcessFilter {
                        project: row.project.clone(),
                        roots_only: true,
                        limit: 100_000,
                        ..ProcessFilter::default()
                    };
                    of_project.insert(row.project.clone(), engine.processes(filter).await?);
                }
                of_project.get(&row.project).into_iter().flatten().any(|one| {
                    one.key == row.key
                        && one.project == row.project
                        && one.id != row.id
                        && one.created > row.created
                })
            };
            let run = engine.runs(&row.id, 1).await?.first().map(|run| run.id.clone());
            owed.push(json!({
                "instance": row.id, "name": row.key, "project": row.project, "updated": row.updated,
                "stood": engine.ever_stood(&row.id).await?, "newer": newer, "run": run,
            }));
        }
        Ok((owed, more))
    }

    /// Writes what `me` decided of the failure `id` ([`process.decided`]).
    async fn decide(
        &self,
        cx: &ActionCx,
        me: &ProcessInfo,
        id: &str,
        decided: &str,
        why: &str,
    ) -> ActionResult {
        if ![TOLD, NOTHING, UNSAID].contains(&decided) {
            return Err(ActionError::new(format!(
                "`decided` is `{TOLD}`, `{NOTHING}` or `{UNSAID}`; it was `{decided}`"
            )));
        }
        let row = self.own(cx, me, id, true).await?;
        // A word kept as owed, said since, is told over it: once, whoever asks again.
        let owed = row.decided.as_deref() == Some(UNSAID) && decided == TOLD;
        if row.decided.is_some() && !owed {
            return Ok(json!({ "decided": false }));
        }
        let found = self.found(cx.engine(), me, &row).await.map_err(ActionError::new)?;
        let mut said = json!({ "process": row.id, "conductor": me.id, "project": row.project });
        let topic = match decided {
            TOLD => crate::events::TOLD,
            UNSAID => {
                said["why"] =
                    json!(if why.trim().is_empty() { "it could not be said in its channel" } else { why });
                crate::events::UNSAID
            }
            _ => crate::events::LET_BE,
        };
        let mut says = vec![runs::to_say(topic, cx.source(), said.clone())];
        let taking = match found {
            Found::Its => None,
            Found::Over(was) => {
                let mut over = said;
                over["was"] = json!(was);
                says.push(runs::to_say(crate::events::TAKEN_OVER, cx.source(), over));
                Some(me.id.clone())
            }
        };
        let wrote = if owed {
            cx.engine().decide_again(&row.id, UNSAID, TOLD, taking, says).await
        } else {
            cx.engine().decide(&row.id, decided, taking, says).await
        };
        let wrote = wrote.map_err(failed)?;
        Ok(json!({ "decided": wrote }))
    }

    /// Says `body` of `row` in its project's channel, as its conductor, where
    /// that is a member ([`conductor.say`]). A process of no project, or a
    /// project's conductor, is said in the factory's own channel once there
    /// is one (`greeted`), and until then in no channel. Where its project
    /// has a channel and the conductor is no member, nothing is said and why
    /// is given back (`unsaid`), for the word to be kept as owed.
    async fn say(&self, cx: &ActionCx, row: &ProcessInfo, body: &str, about_run: &str) -> ActionResult {
        let own =
            talk::Channels::daemon("a conductor says in its project's channel, or its own, what failed");
        let project = row.project.as_deref().filter(|_| !a_conductor(row));
        let channel = match self.speaks_in(project).await.map_err(failed)? {
            crate::unsaid::Speaks::In(channel) => channel,
            crate::unsaid::Speaks::Nowhere => return Ok(json!({ "said": null })),
            crate::unsaid::Speaks::NoMember(why) => return Ok(json!({ "said": null, "unsaid": why })),
        };
        let said_by = said_by(cx, about_run);
        if cx.again()
            && let Some(said) = self.channels.said_already(&own, &said_by).await.map_err(failed)?
        {
            return Ok(json!({ "said": said.id }));
        }
        let place = talk::Place { said_by: Some(&said_by), about: project, ..talk::Place::default() };
        let said = self.channels.post_speaker(&own, &channel, body, place).await.map_err(failed)?;
        Ok(json!({ "said": said.id }))
    }

    /// Answers the agent's message `id` under it, as `me`, the conductor of its channel's place
    /// ([`conductor.reply`]): refused for a message no agent said, or one of another place's channel.
    async fn reply(&self, cx: &ActionCx, me: &ProcessInfo, id: &str, body: &str) -> ActionResult {
        let own = talk::Channels::daemon("a conductor answers an agent's message of its own place under it");
        let message = self.channels.message(&own, id).await.map_err(failed)?;
        let channel = self.channels.get(&own, &message.channel).await.map_err(failed)?;
        if !message.author.starts_with("agent:") {
            return Err(ActionError::new(format!(
                "`{id}` was said by no agent: a conductor answers an agent's alone"
            )));
        }
        if channel.project != me.project {
            return Err(ActionError::new(format!(
                "`{id}` is in a channel of another place, whose conductor answers it"
            )));
        }
        let said_by = said_by(cx, "");
        if cx.again()
            && let Some(said) = self.channels.said_already(&own, &said_by).await.map_err(failed)?
        {
            return Ok(json!({ "said": said.id }));
        }
        let under = message.thread.as_deref().unwrap_or(&message.id);
        let place = talk::Place {
            said_by: Some(&said_by),
            thread: Some(under),
            about: channel.project.as_deref(),
            ..talk::Place::default()
        };
        let said = self.channels.post_speaker(&own, &channel.id, body, place).await.map_err(failed)?;
        Ok(json!({ "said": said.id }))
    }

    /// Tells whoever applied `row` that it failed, with why, once
    /// ([`conductor.tell`]): the factory's owner where nobody holds what
    /// applied it now (the factory itself, a device, a person or key gone).
    async fn tell(&self, engine: &Engine, row: &ProcessInfo, body: &str) -> ActionResult {
        let why = row.error.as_deref().unwrap_or("it said nothing of why");
        let next = replacement(engine, row).await.map_err(failed)?;
        let mut says = body.to_string();
        if let Some(one) = &next {
            says.push_str(&format!(" `{}` (`{}`) took its place.", one.behaviour, one.id));
        }
        let told = self.notice(row, &row.id, format!("{says}\n\n{why}")).await?;
        if next.is_none() && told["told"].as_array().is_some_and(|who| !who.is_empty()) {
            // A keeper may start a replacement after the failure was told.
            // Listen first, then check again to close the gap while telling.
            let key = (row.project.clone(), row.key.clone());
            self.answer.waiting.lock().expect("answer lock").insert(key, row.id.clone());
            if let Some(one) = replacement(engine, row).await.map_err(failed)? {
                self.replaced(engine, row.project.as_deref(), &row.key, &one.id).await?;
            }
        }
        Ok(told)
    }

    /// Tell the original applier once, under the same notice preference,
    /// when the next root starts under this key in this project.
    pub(crate) async fn replaced(
        &self,
        engine: &Engine,
        project: Option<&str>,
        key: &str,
        id: &str,
    ) -> ActionResult {
        let place = (project.map(str::to_owned), key.to_owned());
        let old = self.answer.waiting.lock().expect("answer lock").get(&place).cloned();
        let Some(old) = old.filter(|old| old != id) else { return Ok(Value::Null) };
        // A delayed event can be for the failure itself or an older root.
        let row = engine.process(&old).await.map_err(failed)?;
        let one = engine.process(id).await.map_err(failed)?;
        if one.created < row.created
            || one.parent.is_some()
            || one.project != row.project
            || one.key != row.key
        {
            return Ok(Value::Null);
        }
        {
            let mut waiting = self.answer.waiting.lock().expect("answer lock");
            if waiting.get(&place) != Some(&old) {
                return Ok(Value::Null);
            }
            waiting.remove(&place);
        }
        let says = format!("`{}` (`{id}`) took the place of `{old}` under `{key}`.", one.behaviour);
        self.notice(&row, id, says).await
    }

    async fn notice(&self, row: &ProcessInfo, about: &str, says: String) -> ActionResult {
        let applier = row.principal.actor();
        let to = match self.identity.holder(&applier).await.map_err(failed)? {
            Some(_) => Some(applier),
            None => self.identity.owner().await.map_err(failed)?,
        };
        let Some(to) = to else { return Ok(json!({ "told": [] })) };
        let telling = talk::telling::Telling {
            to: vec![to],
            says,
            why: "failed".into(),
            about: about.into(),
            place: about.into(),
            said_by: if about == row.id {
                format!("once conductor {}", row.id)
            } else {
                format!("once conductor replaced {}", row.id)
            },
            parts: Vec::new(),
            agent: String::new(),
            notice: None,
            kind: "process.failed".into(),
        };
        let told = self.channels.tell(&Principal::system(), telling).await.map_err(failed)?;
        Ok(json!({ "told": told.told }))
    }
}

/// There is at most one live root under a key in its project.
async fn replacement(engine: &Engine, row: &ProcessInfo) -> kernel::Result<Option<ProcessInfo>> {
    let filter = ProcessFilter {
        live_only: true,
        roots_only: true,
        project: row.project.clone(),
        nobodys: row.project.is_none(),
        limit: 100_000,
        ..Default::default()
    };
    Ok(engine.processes(filter).await?.into_iter().find(|one| one.key == row.key && one.id != row.id))
}
