//! What an agent does beyond the hard rules is blueprints its slot
//! activates (decision 0026), and the first of them shows on what it was
//! asked that it took it and is at work on it, by reactions of its own
//! (`std/agent-reactions`, card 1177).
//!
//! **What a slot activates** is `activates` of `std/agent`, handed to
//! `agent.ensure`: each blueprint by its name, `usual` for those that
//! ship for every agent ([`BASE`]), and `none` alone for nothing. Said as
//! nothing, it is the usual: so an agent from before is given them as the
//! daemon starts ([`Agents::activate_owed`]), and a blueprint added to
//! [`BASE`] reaches every agent at the next start. Each is an instance
//! under what brings the agent up, keyed by the agent and the blueprint,
//! applied as whoever applied that and handed `slot`, the agent's name:
//! it stops with it, and one no longer named is stopped as it is applied
//! again. It carries what its parent is under, so that where the agent is
//! brought up on rights lent for what ships alone, it runs what ships
//! alone too. Nothing of what one does is decided here.
//!
//! **Whose a reaction is.** `agent.react` puts the agent's own emoji,
//! credited to it (decision 0024), on what one of its turns answers: the
//! message it was asked in, or the comment on a card or a page, and
//! nowhere else. Whoever runs the step may change agents (`agents:write`)
//! and holds everything the agent holds, as asking it work takes: an
//! agent is no way round what somebody holds. Its reaction is put on the
//! leave its answer is said on there: it may read what it was asked and
//! react to it, though its own credential may hold neither (an agent
//! added by hand holds nothing unless given it), and nothing more.

use std::collections::BTreeMap;

use behaviour::ValueType as T;
use behaviour::{ActionSpec, Labels};
use kernel::{Error, Principal, Result};
use runner::{ActionError, Apply, Engine, ProcessFilter, ProcessInfo, Registry};
use serde_json::{Value, json};

use crate::Agents;
use crate::actions::{add, text};

/// What every agent the factory starts activates unless its slot says otherwise.
pub const BASE: &[&str] = &["std/agent-reactions"];
/// In `activates`, the blueprints of [`BASE`].
pub const USUAL: &str = "usual";
/// `activates` that names this alone activates nothing.
pub const NONE: &str = "none";
/// How the instance of what a slot activates is keyed under what brings the agent up: then the agent and the blueprint.
const KEYED: &str = "activates:";

/// The blueprints `activates` names, in order and each once: [`BASE`] where
/// it says nothing, and nothing where it says [`NONE`] alone.
pub fn activated(said: Option<&Value>) -> Result<Vec<String>> {
    let said = named(said)?;
    if said.iter().any(|one| one == NONE) {
        return match said.len() {
            1 => Ok(Vec::new()),
            _ => Err(Error::invalid(format!(
                "`activates` names `{NONE}` beside other blueprints: say `{NONE}` alone for nothing, or leave it out"
            ))),
        };
    }
    let mut all: Vec<String> = Vec::new();
    let usual = BASE.iter().map(|one| one.to_string());
    let named = if said.is_empty() { usual.collect() } else { said };
    for one in named {
        let more: Vec<String> = match one.as_str() {
            USUAL => BASE.iter().map(|one| one.to_string()).collect(),
            _ => vec![one],
        };
        for one in more {
            if !all.contains(&one) {
                all.push(one);
            }
        }
    }
    Ok(all)
}

/// What `activates` names as it is said, each once it is trimmed, with
/// nothing for the usual.
pub fn named(said: Option<&Value>) -> Result<Vec<String>> {
    let said: Vec<String> = match said {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::Array(items)) => items.iter().map(kernel::text::display).collect(),
        Some(Value::String(one)) => one.split(',').map(|one| one.trim().to_string()).collect(),
        Some(other) => {
            return Err(Error::invalid(format!("`activates` is a list of blueprints, not `{other}`")));
        }
    };
    Ok(said.into_iter().map(|one| one.trim().to_string()).filter(|one| !one.is_empty()).collect())
}

/// Refuses what `activates` says where it could not be activated for an
/// agent of `project`: `none` beside others, or a blueprint found by no
/// name here. Asked before the agent is set up, so that nothing of it is
/// changed for a list that would fail (card 1204).
///
/// `names` is who says the list and what the agent's said until now, where
/// somebody does: a version that is not there for them is no blueprint
/// here either, but for one the agent activates already. A step that
/// brings an agent up says nobody: its list is a row's, asked of whoever
/// wrote it.
///
/// `limited` is the instance that brings the agent up and the agent's name,
/// where that instance runs what ships alone, on rights it was lent
/// ([`Engine::SHIPPED_ONLY`]): a blueprint somebody loaded is then refused
/// too, unless the agent has the one that ships of that name running, which
/// goes on ([`goes_on`]).
pub async fn may_activate(
    engine: &Engine,
    project: Option<&str>,
    said: Option<&Value>,
    limited: Option<(&str, &str)>,
    names: Option<(&Principal, Option<&Value>)>,
) -> Result<()> {
    let had = names.map(|(_, had)| named(had)).transpose()?.unwrap_or_default();
    let there = match limited {
        Some((under, slot)) => activated_under(engine, under, slot).await?,
        None => BTreeMap::new(),
    };
    for name in activated(said)? {
        let hidden = names.is_some_and(|(who, _)| !had.contains(&name) && engine.hides(&name, who));
        let found = if hidden { None } else { engine.source_named(&name, project).await };
        let Some(found) = found else {
            return Err(Error::invalid(format!(
                "`activates` names `{name}`, which is no blueprint here: `{cli} blueprint list` says which there are, \
                 `{USUAL}` is those that ship for every agent, and `{NONE}` alone is nothing",
                cli = brand::CLI
            )));
        };
        if let Some((under, _)) = limited
            && engine.loaded_source(&found)
            && !there.get(&name).is_some_and(|had| goes_on(engine, had, &found))
        {
            return Err(engine.refuses_loaded(&name, under, project).await);
        }
    }
    Ok(())
}

/// What runs under the instance `under` for the agent `slot`, by the
/// blueprint `activates` names.
async fn activated_under(engine: &Engine, under: &str, slot: &str) -> Result<BTreeMap<String, ProcessInfo>> {
    let keyed = format!("{KEYED}{slot}:");
    let filter = ProcessFilter {
        live_only: true,
        parent: Some(under.to_string()),
        limit: 1000,
        ..ProcessFilter::default()
    };
    let children = engine.processes(filter).await?.into_iter();
    Ok(children.filter_map(|child| Some((child.key.strip_prefix(&keyed)?.to_string(), child))).collect())
}

/// Whether `had`, activated under a limit to what ships, goes on with the
/// version it runs: its name finds one somebody loaded since, which the
/// limit does not let it be carried to, as a stage at work is not
/// (`Engine::held_to`).
fn goes_on(engine: &Engine, had: &ProcessInfo, found: &str) -> bool {
    engine.loaded_source(found) && !engine.loaded_source(&had.source)
}

impl Agents {
    /// What each agent something here brings up activates, by its name:
    /// what its slot says (`said`, nothing for the usual), what that comes
    /// to (`blueprints`) and what runs for it now (`running`, each
    /// `blueprint` and its `instance`). Read from what runs and nothing else,
    /// as whose an agent is is (`bringing`).
    pub async fn activating(&self, engine: &Engine) -> Result<BTreeMap<String, Value>> {
        Ok(Self::activating_of(&crate::removed::alive(engine).await?))
    }

    /// What each agent activates, as [`Agents::activating`] says, of the
    /// instances `live` (`removed::alive`): for whoever reads them once
    /// for several things (`GET /api/agents`, card 1319).
    pub fn activating_of(live: &[ProcessInfo]) -> BTreeMap<String, Value> {
        let mut found = BTreeMap::new();
        for one in live {
            let held = one.holds.iter().filter_map(|hold| hold.strip_prefix("agent:"));
            for name in held.filter(|name| one.key == *name) {
                let said = one.params.get("activates");
                let keyed = format!("{KEYED}{name}:");
                let running: Vec<Value> = (live.iter())
                    .filter(|child| child.parent.as_deref() == Some(one.id.as_str()))
                    .filter_map(|child| {
                        let blueprint = child.key.strip_prefix(&keyed)?;
                        Some(json!({ "blueprint": blueprint, "instance": child.id }))
                    })
                    .collect();
                let (listed, blueprints) =
                    (named(said).unwrap_or_default(), activated(said).unwrap_or_default());
                found.insert(
                    name.to_string(),
                    json!({ "said": listed, "blueprints": blueprints, "running": running }),
                );
            }
        }
        found
    }

    /// Gives the agent `slot`, brought up by the instance `under` (applied
    /// for `project` by `by`), what `said` says it activates: each applied
    /// under it, and those it no longer names stopped. Each is given
    /// `labels`, what `under` is itself under, as a step that starts another
    /// hands them on: a limit to what ships goes down with them, and one
    /// applied with none here would be let out of it, as its parent asks.
    pub(crate) async fn activate(
        &self,
        engine: &Engine,
        (under, labels): (&str, &Labels),
        by: &Principal,
        project: Option<&str>,
        (slot, said): (&str, Option<&Value>),
    ) -> Result<()> {
        let wanted = activated(said)?;
        let there = activated_under(engine, under, slot).await?;
        for (_, child) in there.iter().filter(|(named, _)| !wanted.contains(named)) {
            engine.stop(&child.id).await?;
        }
        let limited = labels.contains_key(Engine::SHIPPED_ONLY);
        for name in wanted {
            let mut apply = Apply::new(&name, by.clone());
            apply.key = Some(format!("{KEYED}{slot}:{name}"));
            apply.parent = Some(under.to_string());
            apply.target = Some(under.to_string());
            apply.project = project.map(str::to_string);
            apply.labels = labels.clone();
            // What a person told it (`apply --process`) is kept as the agent is brought up again, while it runs
            // the version its name finds now; one carried to another starts from what that one says (card 1312).
            let mut current = engine.source_named(&name, project).await;
            // A version was asked for as it was written down for the agent, and goes on (card 1892): not asked again
            // of the text that brings the agent up, which may be a project's own.
            apply.source = engine.source_written(&name, project).await;
            if let (true, Some(had), Some(found)) = (limited, there.get(&name), &current)
                && goes_on(engine, had, found)
            {
                current = Some(had.source.clone());
                apply.source = current.clone();
            }
            if let Some(had) = there.get(&name).filter(|had| current.as_deref() == Some(had.source.as_str()))
            {
                apply.params.extend(had.params.iter().map(|(key, value)| (key.clone(), value.clone())));
            }
            apply.params.insert("slot".into(), json!(slot));
            engine
                .apply_within(apply, under)
                .await
                .map_err(|why| why.context(format!("activating `{name}` for `{slot}`")))?;
        }
        Ok(())
    }

    /// Gives every agent something brings up, and whose activated
    /// blueprints are not all there, those it activates: an agent from
    /// before agents activated any, as the daemon starts. One there on
    /// another version than its name finds now is applied again, which
    /// carries it to that one with that one's settings (card 1312: an
    /// agent's `std/agent-reactions` 2, which put 👍, carried to 3, which
    /// puts none); one named with its version stays on it. One that cannot
    /// be given them is left as it is. Under a limit to what ships, one that
    /// goes on with its version ([`goes_on`]) is there, and one without the
    /// limit is not: it is applied again, which gives it that.
    pub async fn activate_owed(&self, engine: &Engine) {
        let filter = ProcessFilter { live_only: true, limit: 100_000, ..ProcessFilter::default() };
        let Ok(live) = engine.processes(filter).await else { return };
        for one in &live {
            for name in one.holds.iter().filter_map(|hold| hold.strip_prefix("agent:")) {
                let Ok(Some(slot)) = self.find(name).await else { continue };
                if slot.external() {
                    continue;
                }
                let said = one.params.get("activates");
                let Ok(wanted) = activated(said) else { continue };
                let keyed = format!("{KEYED}{name}:");
                let mut current = BTreeMap::new();
                for blueprint in &wanted {
                    current.insert(
                        blueprint.clone(),
                        engine.source_named(blueprint, one.project.as_deref()).await,
                    );
                }
                let limited = one.labels.contains_key(Engine::SHIPPED_ONLY);
                let there = |blueprint: &String| {
                    let now = current.get(blueprint).cloned().flatten();
                    live.iter().any(|child| {
                        child.parent.as_deref() == Some(one.id.as_str())
                            && child.key.strip_prefix(&keyed) == Some(blueprint.as_str())
                            && (!limited || child.labels.contains_key(Engine::SHIPPED_ONLY))
                            && now.as_deref().is_none_or(|now| {
                                now == child.source || limited && goes_on(engine, child, now)
                            })
                    })
                };
                if wanted.iter().all(there) {
                    continue;
                }
                let (under, given) = ((one.id.as_str(), &one.labels), (name, said));
                let holder = engine.holder_now(one);
                let _ = self.activate(engine, under, &holder, one.project.as_deref(), given).await;
            }
        }
    }

    /// Puts the agent's own `emoji` on what its turn `id` answers (`on`), or
    /// takes it off, as `by` asks: whether that changed anything, and what
    /// it is on, where the turn answers anything. Said `from`, it is the
    /// emoji of the agent the turn was handed from that is taken off, and
    /// only where it was handed from that agent (card 1204).
    pub async fn react_for(
        &self,
        id: &str,
        (emoji, on): (&str, bool),
        from: Option<&str>,
        by: &Principal,
    ) -> Result<Value> {
        let turn = self.turn(id).await?;
        let slot = match from {
            None => self.slot(&turn.slot).await?,
            Some(_) if on => {
                return Err(Error::invalid(
                    "`from` names the agent a turn was handed from, whose emoji is taken off: it puts nothing on \
                     (say `off`), and what the agent that has the turn now puts on is its own",
                ));
            }
            Some(from) if self.handed_from(id, from).await? => self.slot(from).await?,
            Some(from) => {
                return Err(Error::invalid(format!(
                    "the turn `{id}` was not handed from `{from}`, so what `{from}` put there is not this turn's to \
                     take off"
                )));
            }
        };
        if let Some(lacks) = by.lacks_for(&slot.scopes, false) {
            return Err(Error::denied(format!(
                "{} may not have `{}` react: it holds `{lacks}`, which they do not",
                by.name, slot.name
            )));
        }
        let comment = crate::carded::card_of(&turn).or_else(|| crate::topical::topic_of(&turn));
        // As the agent, on the leave its answer is said there on: to read what it was asked and react to it, and
        // to nothing else, which is all this ever reacts to.
        let mut agent = self.principal_of(&slot);
        let read = if comment.is_some() { "records:read" } else { "channels:read" };
        for scope in [studio::reacted::REACT, read] {
            if !agent.can(scope) {
                agent.scopes.push(scope.to_string());
            }
        }
        let (changed, on_what) = match (comment, &turn.reply_to, &turn.channel) {
            (Some((record, seq)), _, _) => {
                let comments =
                    topics::comments::Comments::new(self.inner.journal.clone(), self.inner.studio.clone());
                let (changed, _) = comments.react((&record, seq), emoji, on, &agent).await?;
                (changed, format!("{record}#{seq}"))
            }
            (None, Some(message), Some(_)) => {
                let (changed, _) = self.inner.studio.channels.react(message, emoji, on, &agent).await?;
                (changed, message.clone())
            }
            _ => return Ok(json!({ "changed": false })),
        };
        Ok(json!({ "changed": changed, "on": on_what, "slot": slot.name }))
    }
}

impl Agents {
    /// Whether the turn `id` was handed from the agent `from` as that agent
    /// was stopped: said in the write that handed it, in the journal that
    /// keeps the turn.
    async fn handed_from(&self, id: &str, from: &str) -> Result<bool> {
        let (turn, from) = (id.to_string(), from.to_string());
        let asked = move |connection: &mut rusqlite::Connection| {
            connection.query_row(
                "SELECT count(*) FROM events WHERE topic = 'agent.turn.handed' \
                 AND json_extract(data, '$.turn') = ?1 AND json_extract(data, '$.from') = ?2",
                rusqlite::params![turn, from],
                |row| row.get::<_, i64>(0),
            )
        };
        Ok(self.of_each(self.may_keep(id), asked).await?.into_iter().any(|found| found > 0))
    }

    /// What `actor` put `emoji` on, of what `reader` may read: messages
    /// across channels and comments across cards and pages, each the oldest
    /// first. An agent asks it of its own ⏳ after a restart or in a loop, to
    /// find the work it began and did not finish (card 1177).
    pub async fn marked(&self, actor: &str, emoji: &str, reader: &Principal) -> Result<Value> {
        let messages = self.inner.studio.channels.marked(actor, emoji, reader).await?;
        let comments = topics::comments::Comments::new(self.inner.journal.clone(), self.inner.studio.clone());
        let comments: Vec<Value> = (comments.marked(actor, emoji, reader).await?.into_iter())
            .map(|one| json!({ "record": one.record, "comment": one.comment, "project": one.project }))
            .collect();
        Ok(json!({ "by": actor, "emoji": emoji, "messages": messages, "comments": comments }))
    }
}

pub(crate) fn register(registry: &mut Registry, agents: &Agents) {
    add(
        registry,
        agents,
        ActionSpec::new(
            "agent.marked",
            "What an agent put an emoji of its own on and has not taken off: messages across channels and \
             comments across cards and pages, of those whoever runs this may read.",
        )
        .required("slot", T::String, "the agent, by its name")
        .required("emoji", T::String, "the emoji, as itself: ⏳")
        .capability("agents:read")
        .output(
            "messages",
            "each message: `message`, `channel`, `name` (the channel's) and `at`, the oldest first",
        )
        .output("comments", "each comment: `record`, `comment` (the number it was said at) and `project`")
        .idempotent(),
        |agents, cx, args| async move {
            let (slot, emoji) =
                (text(&args, "slot").unwrap_or_default(), text(&args, "emoji").unwrap_or_default());
            let slot = agents.slot(&slot).await.map_err(ActionError::from)?;
            let actor = format!("agent:{}", slot.name);
            agents.marked(&actor, &emoji, cx.principal()).await.map_err(ActionError::from)
        },
    );
    add(
        registry,
        agents,
        ActionSpec::new(
            "agent.react",
            "Put an agent's own emoji on what one of its turns answers, or take it off: the message it was asked in, \
             or the comment on a card or a page.",
        )
        .required("turn", T::String, "the turn, by its id")
        .required("emoji", T::String, "the emoji, as itself: ⏳")
        .arg("off", T::Bool, "take it off, where it was put on")
        .arg(
            "from",
            T::String,
            "with `off`: the agent the turn was handed from as it was stopped, whose emoji is taken off in place of \
             the agent's that has it now",
        )
        .capability("agents:write")
        .output("changed", "whether it was not there and is now, or was there and is no longer")
        .output("on", "what it is on: a message by its id, or a comment as `<record>#<number>`; absent where the turn answers nothing")
        .output("slot", "the agent whose reaction it is")
        .idempotent(),
        |agents, cx, args| async move {
            let (turn, emoji) = (text(&args, "turn").unwrap_or_default(), text(&args, "emoji").unwrap_or_default());
            let off = args.get("off").and_then(Value::as_bool).unwrap_or(false);
            let from = text(&args, "from").filter(|from| !from.is_empty());
            let said = (emoji.as_str(), !off);
            agents.react_for(&turn, said, from.as_deref(), cx.principal()).await.map_err(ActionError::from)
        },
    );
}
