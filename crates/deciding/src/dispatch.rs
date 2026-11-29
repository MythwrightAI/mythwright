//! The rule for who work goes to, of those that could take it.
//!
//! `agents::picking` is the mechanism: it knows who is in a role, who has
//! what in hand and who was given what, and it puts those who could take a
//! piece of work in the order the asker's word says (`pick`). It decides
//! nothing beyond that order. Where work is asked of a role and nobody is
//! named, it asks here, with everything a choice could turn on
//! (`Asked`), and gives the work to whoever it is told, having checked
//! that the one chosen is one of those it offered.
//!
//! The rule is its owner's to change: a behaviour the factory keeps called
//! `dispatch` (written in JavaScript, loaded with `mw behaviour load`),
//! asked once and saying `take` as it ends; it is asked and not run, so it
//! starts nothing, and whatever it says, the most it can do is choose among
//! the agents that could have been given the work anyway. With none, the
//! rule is the program's own, which is the first of them ([`first`]).
//!
//! It uses no agent: what the rule is shown is plain values, and the
//! agents' crate offers it as `agents::dispatch`, making each `Offered`
//! from one of those who could take the work.

use serde::Serialize;
use serde_json::Value;

/// What the rule was called while it was a text, which some rows still name.
pub const RULE: &str = "std/dispatch";

/// One who could take the work, as the rule is shown them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Offered {
    pub name: String,
    pub role: String,
    pub rank: i64,
    pub model: String,
    pub adapter: String,
    /// How many turns it has in hand, how many it was ever given, and
    /// which was the last of them (0 for none).
    pub in_hand: usize,
    pub given: i64,
    pub last: i64,
    /// Whether a conversation beside this one is held with it.
    pub apart: bool,
}

/// What the rule is asked: the `params` of the behaviour.
#[derive(Clone, Debug, Serialize)]
pub struct Asked {
    pub project: String,
    pub role: String,
    /// The asker's word for the order (`pick`): `agents` is in it.
    pub picks: String,
    /// What the asker says the work is: a card, its title, its labels.
    pub about: Value,
    /// Everyone who could take it, the one the order puts first first; never empty.
    pub agents: Vec<Offered>,
}

/// Who a rule's answer (`gave`, its `take`) says the work goes to, of
/// those `asked` offered: what a behaviour said as it ended.
pub fn taken(gave: &Value, asked: &Asked) -> Result<Option<String>, String> {
    match &gave["take"] {
        Value::Null => Ok(None),
        Value::String(name) if name.is_empty() => Ok(None),
        Value::String(name) if asked.agents.iter().any(|one| one.name == *name) => Ok(Some(name.clone())),
        Value::String(name) => {
            Err(format!("gave the work to `{name}`, who is not one of those who could take it"))
        }
        other => Err(format!("gave `take` as {other}, which is not the name of an agent")),
    }
}

/// What the rule the program has of its own says: the first of those who
/// could take the work, as the asker's word put them; nobody where none could.
pub fn first(asked: &Asked) -> Option<String> {
    asked.agents.first().map(|one| one.name.clone())
}

/// What a factory's own rule is called among the behaviours it keeps.
pub const KEPT: &str = "dispatch";
