//! Who a step's work goes to: the agent it names, whoever a conversation
//! was held with, or whichever agent is available, as `agent.task`,
//! `agent.consult` and a council's seats choose (`crate::actions`).
//!
//! Chosen by role, an agent is one the asker may ask: one holding what
//! whoever applied the step does not, or running commands unasked where
//! they may not, is passed over and the next chosen, before the factory's
//! rule for who work goes to sees any (card 870, A2). Those passed over
//! are said, so that a step that finds nobody can say why and not that
//! there is nobody. A run of no project asks by role only agents of no
//! project: a project's agent is its project's, and asked for other work
//! only where it is named.

use kernel::Fields;
use runner::{ActionCx, ActionError};
use serde_json::{Value, json};

pub(crate) use kernel::named::{named_by_the_step, named_in};

use crate::actions::{listed, text};
use crate::{Agents, Candidate, Order, Slot, dispatch};

/// Who was chosen, and who was passed over on the way, each as what it
/// holds that the asker does not: said by a step that finds nobody.
#[derive(Default)]
pub(crate) struct Picked {
    pub slot: Option<Slot>,
    pub passed: Vec<Value>,
}

/// The agent whose work a seat looks at, and the program it runs on (`program_apart`, card 1337): no seat goes to
/// an agent on that program, nor to that agent. An external agent's program is not known to the factory (it enrols
/// with none), so where the worker is one, there is no program to skip and only the worker itself is skipped; and an
/// external agent in a seat is on no program a worker the factory starts is on.
pub(crate) struct Apart {
    pub worker: String,
    pub program: Option<String>,
}

impl Apart {
    /// What a step says of whose work it looks at, where it says so: the agent by its name, or as a card names who
    /// it is given to (`agent:<name>`). A person or nobody named is no agent, and nothing is kept apart.
    pub(crate) async fn of(agents: &Agents, args: &Fields) -> Option<Apart> {
        let said = text(args, "program_apart")?;
        let worker = said.strip_prefix("agent:").unwrap_or(&said).trim().to_string();
        if worker.is_empty() || (said.contains(':') && !said.starts_with("agent:")) {
            return None;
        }
        let program = match agents.find(&worker).await.ok().flatten() {
            Some(slot) if !slot.external() => Some(slot.adapter),
            _ => None,
        };
        Some(Apart { worker, program })
    }

    /// Whether `slot` is kept out of the seat: the worker itself, or an agent the factory starts on its program.
    pub(crate) fn keeps_out(&self, slot: &Slot) -> bool {
        slot.name == self.worker
            || (!slot.external() && self.program.as_deref() == Some(slot.adapter.as_str()))
    }

    /// Why nobody of `role` was left once those on the worker's program were kept out, naming them.
    fn nobody(&self, role: Option<&str>, kept_out: &[String]) -> String {
        let of = match role {
            Some(role) => format!("of the role `{role}` "),
            None => String::new(),
        };
        let on = match &self.program {
            Some(program) => {
                format!("runs on another program than `{program}`, the one `{}` worked this on", self.worker)
            }
            None => format!("is another than `{}`, who worked this", self.worker),
        };
        format!(
            "no agent {of}{on}: {} {} kept out, as a seat here is never given to the program that did the work \
             (`another_program`); one of another program, or a person, looks at it",
            kept_out.join(", "),
            if kept_out.len() == 1 { "is" } else { "are" }
        )
    }
}

impl Picked {
    /// Those passed over, as a step's output says them: nothing where
    /// nobody was.
    pub(crate) fn said(&self, output: &mut Value) {
        if !self.passed.is_empty() {
            output["passed"] = json!(self.passed);
        }
    }
}

/// The agent to use: the one named, else whichever is available for the
/// instance's project, of the role asked for if one was. No slot means
/// none is, and the caller said that is acceptable.
pub(crate) async fn pick(agents: &Agents, cx: &ActionCx, args: &Fields) -> Result<Picked, ActionError> {
    let optional = args.get("if_available").and_then(Value::as_bool).unwrap_or(false);
    // A seat may be given to an agent this factory does not start, its turn waiting in its box (`crate::seated`).
    let outside = args.get("external").and_then(Value::as_bool).unwrap_or(false);
    let apart = Apart::of(agents, args).await;
    let role = text(args, "role");
    // Said of the step whoever it comes to: a word that names no way of
    // choosing is wrong the first time, and not only once there is a choice.
    let order = Order::named(&text(args, "pick").unwrap_or_default())?;
    // Agents the step says may not take it, whoever names them.
    let not = listed(args, "not").unwrap_or_default();
    // One that is leaving takes nothing new, named or not.
    let named = match named_in(args) {
        Some(name) if not.contains(&name) => {
            return match optional {
                true => Ok(Picked::default()),
                false => Err(ActionError::new(format!(
                    "`{name}` is named for this, and is one of those that may not take it (`not`)"
                ))),
            };
        }
        Some(name) => {
            let slot = agents.slot(&name).await.ok();
            // Nor does one this factory does not start, but for a seat
            // (`external`): what names it is its own to take up and nobody
            // else's, so the work goes to nobody, said by name where that
            // fails the step.
            if let Some(unasked) = slot.as_ref().filter(|slot| slot.external() && !outside) {
                return match optional {
                    true => Ok(Picked::default()),
                    false => Err(ActionError::new(crate::external::not_given(&unasked.name))),
                };
            }
            Some(slot.filter(|slot| slot.active && !slot.leaving))
        }
        None => None,
    };
    // Named beside a role, it is that one where it is of the role and of
    // this project. One a record names that is of another role is another
    // stage's (whoever planned a card is not whoever works it); one the
    // step itself names is meant whatever its role (a card's A/B test
    // hands its rounds to the winner's agent so). One of another project
    // is nobody's here: the work then goes as if nobody was named.
    let ours = |slot: &Slot| cx.project().is_none() || slot.project.as_deref() == cx.project();
    let meant = named_by_the_step(args);
    // Named on the program whose work it looks at, it is not given it, as one chosen is not.
    if let (Some(Some(slot)), Some(apart)) = (&named, &apart)
        && apart.keeps_out(slot)
    {
        return match optional {
            true => Ok(Picked::default()),
            false => Err(ActionError::new(apart.nobody(None, std::slice::from_ref(&slot.name)))),
        };
    }
    let named = match named {
        Some(Some(slot)) if role.is_some() && !ours(&slot) => None,
        Some(Some(slot)) if !meant && role.as_ref().is_some_and(|role| slot.role != *role) => None,
        other => other,
    };
    let mut passed = Vec::new();
    let mut kept_out: Vec<String> = Vec::new();
    let found = match named {
        Some(found) => found,
        // No agent named. A conversation is carried on where it was held,
        // so one that is named and has been held is its agent's, while
        // that agent is still of the role asked for; anything else is
        // whichever agent is available.
        None => {
            let holder = match text(args, "thread") {
                Some(thread) => agents.holding(&thread).await?,
                None => None,
            };
            let holder = holder.filter(|slot| !not.contains(&slot.name));
            let holder = holder.filter(|slot| !apart.as_ref().is_some_and(|apart| apart.keeps_out(slot)));
            match holder.filter(|slot| role.as_ref().is_none_or(|role| slot.role == *role)) {
                Some(slot) => Some(slot),
                None => {
                    // Asked with others about one thing, it is not one of
                    // the agents the others are held with.
                    let beside = match (text(args, "apart"), text(args, "thread")) {
                        (Some(prefix), Some(thread)) => agents.beside(&prefix, &thread).await?,
                        _ => Vec::new(),
                    };
                    // Those held apart are passed over while there is anyone
                    // else; those that may not take it are never given it.
                    let mut could =
                        agents.could_sit(cx.project(), role.as_deref(), &beside, order, outside).await?;
                    could.retain(|one| !not.contains(&one.slot.name));
                    // Nor on the program whose work it looks at (card 1337).
                    if let Some(apart) = &apart {
                        could.retain(|one| match apart.keeps_out(&one.slot) {
                            true => {
                                kept_out.push(one.slot.name.clone());
                                false
                            }
                            false => true,
                        });
                    }
                    // Work that hands a folder goes only to an agent that can
                    // work in it: one of no project works in its own (`workdir`)
                    // unless it works where it is asked (`crate::placed`).
                    if text(args, "cwd").is_some() {
                        let place = cx.project().unwrap_or_default();
                        // One this factory does not start reads what it is shown wherever its program is.
                        could.retain(|one| {
                            one.slot.project.is_some()
                                || one.slot.external()
                                || agents.can_work_in(&one.slot, place)
                        });
                    }
                    // A run of no project is answered by agents of no project:
                    // a project's agent is asked for its own project's work.
                    if cx.project().is_none() {
                        could.retain(|one| one.slot.project.is_none());
                    }
                    passed = passed_over(cx, &mut could);
                    dispatched(cx, args, role.as_deref(), could).await
                }
            }
        }
    };
    // Work is given by somebody who could do it: an agent that holds more
    // than whoever asks, or that runs commands where they may not, is not
    // a way round what they hold.
    if let Some(slot) = &found {
        let by = cx.principal();
        if let Some(holds) = by.lacks_for(&slot.scopes, slot.permission_mode == "full") {
            return Err(ActionError::new(beyond(by, &json!({ "agent": slot.name, "holds": holds }))));
        }
    }
    match found {
        Some(slot) => Ok(Picked { slot: Some(slot), passed }),
        None if optional => Ok(Picked { slot: None, passed }),
        // Each passed over, as a step on it alone always said it.
        None if !passed.is_empty() => Err(ActionError::new(
            passed.iter().map(|one| beyond(cx.principal(), one)).collect::<Vec<_>>().join("; "),
        )),
        None if !kept_out.is_empty() => Err(ActionError::new(
            apart.as_ref().map(|apart| apart.nobody(role.as_deref(), &kept_out)).unwrap_or_default(),
        )),
        None => Err(ActionError::new(match (named_in(args), role) {
            (None, Some(role)) => format!(
                "no agent in the role `{role}` is active; bring some up with `agent.ensure` and `role: {role}`, \
                 or pass `if_available: true`"
            ),
            (Some(name), _) => format!("there is no active agent called `{name}`"),
            (None, None) => {
                "no agent is available; bring one in with `agent.ensure`, or pass `if_available: true`"
                    .to_string()
            }
        })),
    }
}

/// Whoever of `could` the work goes to: the one the rule for it says
/// ([`dispatch::chosen`]), and where the rule
/// says nobody, or cannot be asked, the first of them, which is who the
/// asker's `pick` puts first. What is wrong with a rule is said in the
/// step's log, and the work is not held up for it.
pub(crate) async fn dispatched(
    cx: &ActionCx,
    args: &Fields,
    role: Option<&str>,
    could: Vec<Candidate>,
) -> Option<Slot> {
    let first = could.first()?.slot.clone();
    let asked = dispatch::Asked {
        project: cx.project().unwrap_or_default().to_string(),
        role: role.unwrap_or_default().to_string(),
        picks: text(args, "pick").unwrap_or_else(|| "first".to_string()),
        about: args.get("about").cloned().unwrap_or(Value::Null),
        agents: could.iter().map(dispatch::offered).collect(),
    };
    match dispatch::chosen(cx, &asked).await {
        (Ok(Some(name)), _) => could.into_iter().find(|one| one.slot.name == name).map(|one| one.slot),
        (Ok(None), _) => Some(first),
        (Err(why), rule) => {
            cx.log(
                'e',
                &format!("the rule for who work goes to, {rule}, {why}; it went to `{}`", first.name),
            );
            Some(first)
        }
    }
}

/// Takes out of `could` each agent the asker may not ask, and says why of
/// each: what it holds that the asker does not.
fn passed_over(cx: &ActionCx, could: &mut Vec<Candidate>) -> Vec<Value> {
    let by = cx.principal();
    let mut passed = Vec::new();
    could.retain(|one| match by.lacks_for(&one.slot.scopes, one.slot.permission_mode == "full") {
        None => true,
        Some(holds) => {
            let why = format!("`{}` holds `{holds}`, which {} does not", one.slot.name, by.name);
            passed.push(json!({ "agent": one.slot.name, "holds": holds, "why": why }));
            false
        }
    });
    passed
}

/// Why `by` may not give work to the agent `passed` says, and what it holds that they do not.
fn beyond(by: &kernel::Principal, passed: &Value) -> String {
    format!(
        "{} cannot give work to `{}`: that agent holds `{}`, and whoever applied this does not",
        by.name,
        passed["agent"].as_str().unwrap_or_default(),
        passed["holds"].as_str().unwrap_or_default()
    )
}
