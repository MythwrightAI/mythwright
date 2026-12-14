//! Who sits in each seat of a council's session, drawn once as it begins (`agent.draw`; card 1076, P7 of
//! `docs/design/councils.md`): a seat of a role (`role:<word>`) or a list (`among:<name> …`) is drawn from the agents
//! that could take work there (`Agents::could_sit`, external agents among them where the session says so), never an agent of another seat of the session nor one it is told
//! to pass over (its captain), and, for a blind council, never one that may be in no channel kept to its members (no
//! wall, a sign-in that cannot be told apart, held to another kept channel). What is drawn is `deciding::drawn`'s.
//! Drawn under the lock agents are chosen under, so two draws do not read the agents in the middle of each other; a
//! draw is not a turn, so two sessions drawn at once may draw the same agent, each a ballot in its queue. It queues
//! nothing and changes nothing: the session keeps what it drew as its step, so a stop after it draws nothing again.

use behaviour::ActionSpec;
use behaviour::ValueType as T;
use deciding::drawn::{Drawn, PICKS, drawn};
use runner::{ActionError, Registry};
use serde_json::{Value, json};

use crate::Agents;
use crate::actions::{add, listed, text};

pub(crate) fn register(registry: &mut Registry, agents: &Agents) {
    add(
        registry,
        agents,
        ActionSpec::new(
            "agent.draw",
            "Draw who sits in each seat of one session of a council: a seat of a role or a list one of those who \
             could take work there, never an agent of another seat nor one passed over; a named agent, a person or \
             a bot as it is said. Nobody where nobody is left, never waiting. Queues nothing.",
        )
        .required("seats", T::List, "each seat as `kind` and `who`, as `council.seated` reads them")
        .arg("pick", T::String, "how among those left: `random` (the usual), `first`, `turn`, `least` or `rank`")
        .arg("not", T::List, "agents never drawn, by name: the council's captain")
        .arg("blind", T::Bool, "whether each agent drawn answers in a channel kept to its members, so that one that may be in none is passed over")
        .arg("project", T::String, "the project the seats work in (default: this instance's)")
        .arg("external", T::Bool, "whether an external agent may be drawn as any agent is: its ballot then waits in its box for it to answer (`agent.task`'s `external`)")
        .capability("agents:read")
        .output("seats", "each seat as it sits: `kind` and `who`, a drawn one as `agent` with `of` what it was drawn from; nobody as `none` with `why`")
        .output("drawn", "the agents drawn, by name, in the order of the seats")
        // Changing nothing, it is drawn again after a stop inside it, harmlessly: nothing has used what it drew.
        .idempotent(),
        |agents, cx, args| async move {
            let pick = text(&args, "pick").unwrap_or_else(|| "random".into());
            if !PICKS.contains(&pick.as_str()) {
                return Err(ActionError::new(format!(
                    "`{pick}` is no way to draw a seat; there are `random`, `first`, `turn`, `least` and `rank`"
                )));
            }
            let order = deciding::picks::Order::named(if pick == "random" { "first" } else { &pick })?;
            let seats: Vec<(String, String)> = args
                .get("seats")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .map(|seat| {
                    let said = |key: &str| seat[key].as_str().unwrap_or_default().to_string();
                    (said("kind"), said("who"))
                })
                .collect();
            let not = listed(&args, "not").unwrap_or_default();
            let blind = args.get("blind").and_then(Value::as_bool).unwrap_or(false);
            let outside = args.get("external").and_then(Value::as_bool).unwrap_or(false);
            let project = text(&args, "project").or_else(|| cx.project().map(str::to_string));
            let _held = agents.inner.choosing.lock().await;
            // Who could take work for each seat of a role or a list, in the order they would be chosen.
            let mut could: Vec<Vec<String>> = Vec::with_capacity(seats.len());
            for (kind, who) in &seats {
                let role = (kind == "role").then_some(who.as_str());
                let mut names = match kind.as_str() {
                    "role" | "among" => agents.could_sit(project.as_deref(), role, &[], order, outside).await?,
                    _ => Vec::new(),
                };
                if blind {
                    names.retain(|one| agents.kept_out(&one.slot).is_none());
                }
                let mut names: Vec<String> = names.into_iter().map(|one| one.slot.name).collect();
                if kind == "among" {
                    let listed: Vec<&str> = who.split_whitespace().collect();
                    names.retain(|one| listed.contains(&one.as_str()));
                }
                could.push(names);
            }
            let came = drawn(&seats, &not, |at| could[at].clone(), |left| match pick.as_str() {
                "random" => kernel::id::random_below(left as u64) as usize,
                _ => 0,
            });
            let mut sat = Vec::with_capacity(seats.len());
            let mut names = Vec::new();
            for ((kind, who), came) in seats.iter().zip(came) {
                sat.push(match came {
                    Drawn::Sits(one) if kind == "agent" => json!({ "kind": "agent", "who": one }),
                    Drawn::Sits(one) => {
                        names.push(one.clone());
                        json!({ "kind": "agent", "who": one, "of": format!("{kind}:{who}") })
                    }
                    Drawn::AsSaid => json!({ "kind": kind, "who": who }),
                    Drawn::Nobody(why) => json!({ "kind": "none", "who": format!("{kind}:{who}"), "why": why }),
                });
            }
            if !names.is_empty() {
                cx.log('s', &format!("drew {}", names.join(", ")));
            }
            Ok(json!({ "seats": sat, "drawn": names }))
        },
    );
}
