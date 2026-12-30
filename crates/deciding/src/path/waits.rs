//! Why a card waits where it is now, as a value: one word of a closed
//! list ([`Why`]) with who, which and since when beside it. The path says
//! it as its `waits`, and what the first step says of it is worded here
//! from the same value, so that the two never differ.
//!
//! Several can hold at once, and one is given: first what holds the whole
//! project (its work is stopped), then what a person has to undo, and last
//! what passes by itself. [`Why`] is declared in that order, but for
//! `person`, which stands in more than one place by what the person is to
//! do; the walk (`super::Walk::standing`) asks in it, and the guide to the
//! fleet writes it down.

use serde_json::{Value, json};

kernel::came! {
    /// Why a card waits: the word of the field.
    pub enum Why {
        /// The work of its whole project is stopped.
        Stopped => "stopped",
        /// It is in hand, and the agent that has it was stopped.
        AgentStopped => "agent_stopped",
        /// It waits for a person ([`To`] says what for).
        Person => "person",
        /// The rule of its column is written in words it cannot be read by.
        Rule => "rule",
        /// The rule of its column is paused.
        Paused => "paused",
        /// An agent moves the cards of its column on by hand.
        Agent => "agent",
        /// A person says who works it, and has not.
        ToBeGiven => "to_be_given",
        /// Nobody is in the role whose cards these are.
        Role => "role",
        /// Its council cannot be seated, or could never pass it.
        Seats => "seats",
        /// Its column gives no places for now: somebody told it to begin nothing.
        NoPlaces => "no_places",
        /// It is behind other cards.
        Cards => "cards",
        /// As many are worked as may be at once, or it is next.
        Turn => "turn",
        /// It is in hand with nobody on it, for whoever of the role is free.
        Worker => "worker",
    }
}

kernel::came! {
    /// What a card waits for a person to do.
    pub enum To {
        /// Move it on.
        Move => "move",
        /// Answer what was asked on it.
        Answer => "answer",
        /// Press what its column offers.
        Press => "press",
        /// Whatever they do with it: it is given to them.
        Own => "own",
    }
}

/// Who stopped a project's work, since when, and until when where that was said.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Halted {
    pub by: String,
    pub by_name: String,
    pub since: i64,
    pub until: Option<i64>,
}

/// Something its column offers that is still to be pressed: its name and what it is called.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ToPress {
    pub action: String,
    pub title: String,
}

/// A card that has one of the places, and the agent it is given to; nothing where that is no agent.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Holder {
    pub card: String,
    pub agent: String,
}

/// The places its column gives: how many at once (none said, or less than 1, is as many as ask), who has them, why
/// none is given for now, where somebody said so, and whether the card asked for one and has none.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Places {
    pub limit: i64,
    pub held: Vec<Holder>,
    pub paused: String,
    pub queued: bool,
}

/// Why a card waits, with what goes with the word.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Waits {
    Stopped(Halted),
    AgentStopped {
        agent: String,
    },
    /// To move it on; `left` where it was left for them by whoever had it.
    Move {
        left: bool,
    },
    /// To answer what `asked_by` asked, where the card says who.
    Answer {
        asked_by: String,
    },
    Press {
        press: Vec<ToPress>,
    },
    /// It is given to them: as an actor, and by name.
    Own {
        who: String,
        who_name: String,
    },
    Rule {
        rule: String,
        why: String,
    },
    Paused {
        rule: String,
    },
    Agent {
        agent: String,
    },
    ToBeGiven,
    /// `person`: one may do it in the role's place, as a review nobody is there for.
    Role {
        role: String,
        person: bool,
    },
    Seats {
        role: String,
        seats: i64,
        needed: i64,
        has: i64,
    },
    NoPlaces {
        why: String,
    },
    /// Those it waits on that are not done (`done`), those worked from its column before it and not merged (`merged`),
    /// and how many more whoever asks may not read (`unread`).
    Cards {
        done: Vec<String>,
        merged: Vec<String>,
        unread: usize,
    },
    Turn {
        role: String,
        limit: i64,
        behind: Vec<Holder>,
    },
    Worker {
        role: String,
    },
}

/// Several as a sentence lists them: `a, b and c`.
fn listed(all: &[String]) -> String {
    match all.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        _ => all.concat(),
    }
}

/// A moment as a sentence says it, to the minute: `2026-11-30 17:17 UTC`.
fn moment(ms: i64) -> String {
    let said = kernel::flags::moment_of(ms);
    match said.split_once('T') {
        Some((day, time)) => format!("{day} {} UTC", time.get(..5).unwrap_or(time)),
        None => said,
    }
}

impl Waits {
    pub fn why(&self) -> Why {
        match self {
            Waits::Stopped(_) => Why::Stopped,
            Waits::AgentStopped { .. } => Why::AgentStopped,
            Waits::Move { .. } | Waits::Answer { .. } | Waits::Press { .. } | Waits::Own { .. } => {
                Why::Person
            }
            Waits::Rule { .. } => Why::Rule,
            Waits::Paused { .. } => Why::Paused,
            Waits::Agent { .. } => Why::Agent,
            Waits::ToBeGiven => Why::ToBeGiven,
            Waits::Role { .. } => Why::Role,
            Waits::Seats { .. } => Why::Seats,
            Waits::NoPlaces { .. } => Why::NoPlaces,
            Waits::Cards { .. } => Why::Cards,
            Waits::Turn { .. } => Why::Turn,
            Waits::Worker { .. } => Why::Worker,
        }
    }

    /// What a person is to do, where it is a person it waits for.
    pub fn to(&self) -> Option<To> {
        match self {
            Waits::Move { .. } => Some(To::Move),
            Waits::Answer { .. } => Some(To::Answer),
            Waits::Press { .. } => Some(To::Press),
            Waits::Own { .. } => Some(To::Own),
            _ => None,
        }
    }

    /// In one word what keeps the card from whoever would work it or look it over: what a person is to do, or
    /// else why it waits. Nothing where it waits for nobody but them: it is next and a place is free, or it is in
    /// hand for whoever of the role is free. It names nobody and nothing of the board.
    pub fn held(&self) -> Option<&'static str> {
        match self {
            Waits::Worker { .. } => None,
            Waits::Turn { limit, behind, .. } if *limit < 1 || (behind.len() as i64) < *limit => None,
            waits => Some(waits.to().map_or(waits.why().word(), |to| to.word())),
        }
    }

    /// The field: `for`, the word, and what goes with it. What is not known is `null`, and never left out.
    pub fn value(&self) -> Value {
        let known = |said: &str| if said.is_empty() { Value::Null } else { json!(said) };
        let mut said = match self {
            Waits::Stopped(halted) => json!({
                "by": halted.by, "by_name": halted.by_name, "since": halted.since, "until": halted.until,
            }),
            Waits::AgentStopped { agent } | Waits::Agent { agent } => json!({ "agent": agent }),
            Waits::Move { left } => json!({ "left": left }),
            Waits::Answer { asked_by } => json!({ "asked_by": known(asked_by) }),
            Waits::Press { press } => json!({
                "press": press.iter().map(|one| json!({ "action": one.action, "title": one.title })).collect::<Vec<_>>(),
            }),
            Waits::Own { who, who_name } => json!({ "who": who, "who_name": known(who_name) }),
            Waits::Rule { rule, why } => json!({ "rule": rule, "why": why }),
            Waits::Paused { rule } => json!({ "rule": rule }),
            Waits::ToBeGiven => json!({}),
            Waits::Role { role, person } => json!({ "role": role, "person": person }),
            Waits::Seats { role, seats, needed, has } => {
                json!({ "role": role, "seats": seats, "needed": needed, "has": has })
            }
            Waits::NoPlaces { why } => json!({ "why": why }),
            Waits::Cards { done, merged, unread } => {
                let until = |ids: &[String], until: &str| -> Vec<Value> {
                    ids.iter().map(|id| json!({ "card": id, "until": until })).collect()
                };
                let cards = [until(done, "done"), until(merged, "merged")].concat();
                json!({ "cards": cards, "unread": unread })
            }
            Waits::Turn { role, limit, behind } => json!({
                "role": role,
                "limit": (*limit > 0).then_some(limit),
                "behind": behind
                    .iter()
                    .map(|one| json!({ "card": one.card, "agent": known(&one.agent) }))
                    .collect::<Vec<_>>(),
            }),
            Waits::Worker { role } => json!({ "role": role }),
        };
        said["for"] = json!(self.why().word());
        if let Some(to) = self.to() {
            said["to"] = json!(to.word());
        }
        said
    }

    /// The same in a few words, as the step where the card is says it.
    pub fn says(&self) -> String {
        match self {
            Waits::Stopped(halted) => {
                let until =
                    halted.until.map(|until| format!(", until {}", moment(until))).unwrap_or_default();
                format!(
                    "waits: the project's work is stopped, by {} since {}{until}",
                    halted.by_name,
                    moment(halted.since)
                )
            }
            Waits::AgentStopped { agent } => format!("waits: {agent} is stopped"),
            Waits::Move { left: true } => "left for a person to move on".into(),
            Waits::Move { left: false } => "waits for a person to move it on".into(),
            Waits::Answer { asked_by } if asked_by.is_empty() => {
                "waits for an answer to what was asked on it".into()
            }
            Waits::Answer { asked_by } => format!("waits for an answer to what {asked_by} asked"),
            Waits::Press { press } => {
                let titles: Vec<String> = press.iter().map(|one| one.title.clone()).collect();
                format!("waits for {} to be pressed", listed(&titles))
            }
            Waits::Own { .. } => "waits: it is given to a person".into(),
            Waits::Rule { why, .. } => format!("waits: {why}"),
            Waits::Paused { .. } => "waits: its rule is paused".into(),
            Waits::Agent { agent } => format!("waits for {agent} to move it on"),
            Waits::ToBeGiven => "waits to be given to an agent".into(),
            Waits::Role { role, person: false } => format!("waits: nobody is in the {role} role"),
            Waits::Role { role, person: true } => {
                format!("waits for a person: nobody is in the {role} role")
            }
            Waits::Seats { role, seats, has, .. } if seats > has => {
                format!("waits for a person: {seats} seats, and the role has {}", super::many(*has, role))
            }
            Waits::Seats { seats, needed, .. } => {
                format!("waits for a person: {needed} to pass, of {}", super::many(*seats, "seat"))
            }
            Waits::NoPlaces { why } => format!("waits: {}", kernel::cards::turn(why, 1)),
            Waits::Cards { done, merged, unread } => {
                let mut others = done.clone();
                match unread {
                    0 => {}
                    1 => others.push("a card you may not read".into()),
                    many => others.push(format!("{many} cards you may not read")),
                }
                let mut each = Vec::new();
                if !others.is_empty() {
                    each.push(format!("for {} to be done", listed(&others)));
                }
                if !merged.is_empty() {
                    each.push(format!("for {}, worked from here before it, to be merged", listed(merged)));
                }
                format!("waits {}", each.join(", and "))
            }
            Waits::Turn { limit, behind, .. } => {
                let limit = match limit {
                    limit if *limit < 1 => return "waits its turn".into(),
                    limit => kernel::cards::turn("", *limit),
                };
                let cards: Vec<String> = behind.iter().map(|one| one.card.clone()).collect();
                let now = if cards.is_empty() { String::new() } else { format!(", now {}", listed(&cards)) };
                format!("waits its turn: {limit}{now}")
            }
            Waits::Worker { role } => format!("waits for {}", super::one(role)),
        }
    }

    /// What lets it go on to `next`, as the edge that leads there says it; `role` is whose cards these are.
    pub(super) fn then(&self, next: &str, role: &str) -> String {
        match self {
            Waits::Stopped(_) => "once the project's work is started again".into(),
            Waits::AgentStopped { agent } => format!("once {agent} is started again"),
            Waits::Move { .. } => format!("a person moves it to {next}"),
            Waits::Answer { .. } => "once it is answered".into(),
            Waits::Press { press } if press.len() == 1 => "once it is pressed".into(),
            Waits::Press { .. } => "once each is pressed".into(),
            Waits::Own { .. } => "once they move it on".into(),
            Waits::Rule { .. } => "once its rule is put right".into(),
            Waits::Paused { .. } => "once the rule is resumed".into(),
            Waits::Agent { agent } => format!("{agent} moves it to {next}"),
            Waits::ToBeGiven => "once a person gives it to an agent".into(),
            Waits::Role { role, .. } => format!("once somebody is in the {role} role"),
            Waits::Seats { .. } => "once it can be seated".into(),
            Waits::NoPlaces { .. } => "once work is begun here again".into(),
            Waits::Cards { .. } => "once nothing it is behind is left".into(),
            Waits::Turn { .. } | Waits::Worker { .. } => format!("when {} is free", super::one(role)),
        }
    }
}
