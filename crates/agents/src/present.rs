//! Who of a project's agents is there to be told of: which of them take
//! part in a channel, and how many there are of some roles.
//!
//! Something that has just brought agents up says so to people, and what
//! it says is only of use if it says who is there: who can be talked to
//! where this is said, and how many there are to do the work. Which roles
//! those are is its behaviour's to say (it knows what its roles are for;
//! nothing here does), and it hands them: the roles whose agents are
//! named if they take part in the channel, and the roles whose agents are
//! counted. What comes of it is [`present`], a function of the agents
//! there are and of what was handed, which a behaviour asks as
//! `agent.present` and then says its own sentences by.

use behaviour::ActionSpec;

use behaviour::ValueType as T;
use runner::Registry;
use serde_json::{Value, json};

use crate::Agents;
use crate::actions::{add, text};

pub use deciding::present::{Came, One, Present, present};

pub(crate) fn register(registry: &mut Registry, agents: &Agents) {
    outside(registry, agents);
    add(
        registry,
        agents,
        ActionSpec::new(
            "agent.present",
            "Say who of a project's agents is there: which of some roles take part in a channel, by name, and \
             how many there are of some roles.",
        )
        .arg("project", T::String, "whose agents (default: this instance's project)")
        .arg("channel", T::String, "the channel, by its name or id; with none, nobody is heard")
        .arg("here", T::List, "the roles whose agents are named where they take part in the channel")
        .arg("counted", T::List, "the roles whose agents are counted")
        .capability("agents:read")
        .output("came", &format!("{}: somebody is heard and somebody counted; only heard; only counted; or neither", Came::words()))
        .output("heard", "the agents of the roles `here` that take part in the channel, by name")
        .output("first", "the first of them; nothing where there is none")
        .output("alone", "whether the first of them is the one agent in the channel, so that what is said there with nobody named is said to it")
        .output("count", "how many agents there are of the roles `counted`")
        .idempotent(),
        |agents, cx, args| async move {
            let project = text(&args, "project").or_else(|| cx.project().map(str::to_string));
            let roles = |key: &str| -> Vec<String> {
                let listed = args.get(key).and_then(Value::as_array).into_iter().flatten();
                listed.map(kernel::text::display).filter(|role| !role.is_empty()).collect()
            };
            // Who takes part in the channel, as agents are known there.
            let members: Vec<String> = match text(&args, "channel") {
                Some(channel) => {
                    // Who takes part is the channel's to say: of one kept to
                    // its members, to whoever the instance runs as being one.
                    let channels = &agents.inner.studio.channels;
                    let reader = channels.may_find(&channel, cx.principal()).await?;
                    let channel = channels.get(&reader, &channel).await?;
                    // One there to say what it is asked takes no part in what names nobody.
                    let agent = |member: &studio::Member| member.actor.strip_prefix("agent:").map(str::to_string);
                    channel.members.iter().filter(|member| member.listens).filter_map(agent).collect()
                }
                None => Vec::new(),
            };
            let slots = agents.slots().await?;
            // Agents of another project that listen there too (a channel
            // the fleets of several projects share).
            let others = slots.iter().any(|slot| {
                slot.project.is_some() && slot.project != project && members.contains(&slot.name)
            });
            let all: Vec<One> = slots
                .into_iter()
                .filter(|slot| slot.project == project)
                .map(|slot| One {
                    in_channel: members.contains(&slot.name),
                    // One this factory does not start takes no work,
                    // and nothing said with nobody named is said to it.
                    up: slot.active && !slot.leaving && !slot.external(),
                    name: slot.name,
                    role: slot.role,
                })
                .collect();
            let mut present = present(&all, &roles("here"), &roles("counted"));
            // Where they do, what names nobody is not said to the first of these alone.
            present.alone = present.alone && !others;
            Ok(json!({
                "came": present.came.word(),
                "heard": present.heard,
                "first": present.first,
                "alone": present.alone,
                "count": present.count,
            }))
        },
    );
}

/// The external agents listed with a project that a seat of a review may be given by their role (card 1345): what
/// counts them beside the fleet's own agents of the role, so that a review whose role has only one of them opens for
/// it rather than waiting for a person. Those stopped, of no role, or a kept channel's alone are given no seat by
/// role (`Agents::could_sit`), and are not among them.
fn outside(registry: &mut Registry, agents: &Agents) {
    add(
        registry,
        agents,
        ActionSpec::new(
            "agent.outside",
            "Say which external agents listed with a project sit in a role, so that a seat of the role may be \
             given them: each by name, with its role.",
        )
        .arg("project", T::String, "whose agents (default: this instance's project)")
        .capability("agents:read")
        .output("agents", "each external agent of the project that sits in a role: its `name` and its `role`")
        .idempotent(),
        |agents, cx, args| async move {
            let project = text(&args, "project").or_else(|| cx.project().map(str::to_string));
            let slots = agents.slots().await?;
            let seated: Vec<Value> = slots
                .iter()
                .filter(|slot| slot.external() && slot.active && !slot.leaving && !slot.role.is_empty())
                .filter(|slot| project.is_some() && slot.project == project)
                .filter(|slot| agents.alone_in(slot).is_none())
                .map(|slot| json!({ "name": slot.name, "role": slot.role }))
                .collect();
            Ok(json!({ "agents": seated }))
        },
    );
}
