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
//! again. Nothing of what one does is decided here.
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

use behaviour::ActionSpec;
use behaviour::ValueType as T;
use kernel::{Error, Principal, Result};
use runner::{ActionError, Apply, Engine, ProcessFilter, Registry};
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
    let said: Vec<String> = match said {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::Array(items)) => items.iter().map(kernel::text::display).collect(),
        Some(Value::String(one)) => one.split(',').map(|one| one.trim().to_string()).collect(),
        Some(other) => {
            return Err(Error::invalid(format!("`activates` is a list of blueprints, not `{other}`")));
        }
    };
    let said: Vec<String> = said.into_iter().filter(|one| !one.is_empty()).collect();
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

impl Agents {
    /// Gives the agent `slot`, brought up by the instance `under` (applied
    /// for `project` by `by`), what `said` says it activates: each applied
    /// under it, and those it no longer names stopped.
    pub(crate) async fn activate(
        &self,
        engine: &Engine,
        under: &str,
        by: &Principal,
        project: Option<&str>,
        (slot, said): (&str, Option<&Value>),
    ) -> Result<()> {
        let wanted = activated(said)?;
        let keyed = format!("{KEYED}{slot}:");
        let filter = ProcessFilter {
            live_only: true,
            parent: Some(under.to_string()),
            limit: 1000,
            ..ProcessFilter::default()
        };
        for child in engine.processes(filter).await? {
            let Some(named) = child.key.strip_prefix(&keyed) else { continue };
            if !wanted.iter().any(|one| one == named) {
                engine.stop(&child.id).await?;
            }
        }
        for name in wanted {
            let mut apply = Apply::new(&name, by.clone());
            apply.key = Some(format!("{keyed}{name}"));
            apply.parent = Some(under.to_string());
            apply.target = Some(under.to_string());
            apply.project = project.map(str::to_string);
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
    /// before agents activated any, as the daemon starts. One that cannot
    /// be given them is left as it is.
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
                let there = |blueprint: &String| {
                    live.iter().any(|child| {
                        child.parent.as_deref() == Some(one.id.as_str())
                            && child.key.strip_prefix(&keyed) == Some(blueprint.as_str())
                    })
                };
                if wanted.iter().all(there) {
                    continue;
                }
                let given = (name, said);
                let _ = self.activate(engine, &one.id, &one.principal, one.project.as_deref(), given).await;
            }
        }
    }

    /// Puts the agent's own `emoji` on what its turn `id` answers (`on`), or
    /// takes it off, as `by` asks: whether that changed anything, and what
    /// it is on, where the turn answers anything.
    pub async fn react_for(&self, id: &str, emoji: &str, on: bool, by: &Principal) -> Result<Value> {
        let turn = self.turn(id).await?;
        let slot = self.slot(&turn.slot).await?;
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
        .capability("agents:write")
        .output("changed", "whether it was not there and is now, or was there and is no longer")
        .output("on", "what it is on: a message by its id, or a comment as `<record>#<number>`; absent where the turn answers nothing")
        .output("slot", "the agent whose reaction it is")
        .idempotent(),
        |agents, cx, args| async move {
            let (turn, emoji) = (text(&args, "turn").unwrap_or_default(), text(&args, "emoji").unwrap_or_default());
            let off = args.get("off").and_then(Value::as_bool).unwrap_or(false);
            agents.react_for(&turn, &emoji, !off, cx.principal()).await.map_err(ActionError::from)
        },
    );
}
