//! The rule for choosing a sign-in: which of those a slot may draw a turn
//! is handed, or that it waits, or that it gives up.
//!
//! [`crate::signins`] is the mechanism: it knows what the factory holds,
//! who has which and what is set aside, and it holds, gives back and hands
//! over. It decides nothing. Before each turn of a slot that draws
//! sign-ins it asks here, with everything a choice could turn on
//! ([`Asked`]), and does what it is told ([`Decision`]), having checked
//! that what was chosen is one of the free sign-ins it offered.
//!
//! The rule is the program's own ([`shipped`]), and its owner's to change:
//! a factory that keeps a behaviour called `signin` (JavaScript, loaded
//! with `mw behaviour load`) is asked that, once. It is asked and not run,
//! so asking it starts nothing and needs nobody's authority: whatever it
//! says, the most it can do is choose among the sign-ins its slot may draw
//! anyway, or make its slot wait.

use serde::Serialize;
use serde_json::Value;

use crate::{Agents, Slot};

/// What the rule was called while it was a text.
pub const RULE: &str = "std/signin";

/// A sign-in a slot may draw, as the rule is shown it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Offered {
    pub name: String,
    /// `key`, `token` or `folder`.
    pub kind: &'static str,
    /// Which of the slot's choices it comes under, the first being 0.
    pub choice: usize,
    /// How many turns may hold it at once, and how many do.
    pub at_once: u32,
    pub held: usize,
    /// Whether it can be taken now: held by fewer than may, and not set aside.
    pub free: bool,
    /// When it was last handed out, in milliseconds since 1970; 0 if never.
    pub last_used: i64,
    /// Set aside until then, if it is.
    pub aside_until: Option<i64>,
}

/// What the rule is asked: the `params` of the behaviour.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Asked {
    /// The slot whose turn is about to start, and the package it runs on.
    pub slot: String,
    pub package: String,
    pub turn: String,
    /// The sign-in under which the conversation this turn would carry on
    /// was held, if there is one: a conversation is carried on only there.
    pub conversation: Option<String>,
    /// Now, in milliseconds since 1970.
    pub now: i64,
    /// Every sign-in the slot may draw; never empty.
    pub signins: Vec<Offered>,
}

/// Those of the offered that can be taken now, in the order the rule that
/// ships takes them: the earliest choice first, and of one choice whichever
/// was handed out longest ago. Equals stay in the order they were offered.
///
/// The rule is handed this beside everything it could choose by
/// (`params.in_turn`), so that the one that ships names the first and
/// works nothing out; a rule of somebody's own may go by it or not.
pub fn in_turn(signins: &[Offered]) -> Vec<Offered> {
    let mut free: Vec<Offered> = signins.iter().filter(|one| one.free).cloned().collect();
    free.sort_by_key(|one| (one.choice, one.last_used));
    free
}

/// What the rule says: the `outputs` of the behaviour.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Decision {
    /// Hand the turn this one, by name (`take`).
    Take(String),
    /// Wait until one is given back or is good again, and ask again (`wait`).
    Wait,
    /// Fail the turn, with this sentence (`says`).
    GiveUp(String),
}

/// What the rule the program has of its own says: of the first of the
/// slot's choices that has a sign-in free, the one handed out longest ago;
/// with none free, wait.
pub fn shipped(asked: &Asked) -> Decision {
    match in_turn(&asked.signins).first() {
        Some(first) => Decision::Take(first.name.clone()),
        None => Decision::Wait,
    }
}

/// What a factory's own rule is called among the behaviours it keeps.
pub const KEPT: &str = "signin";

/// What a rule's answer (`gave`, its `take`, `wait` and `says`) comes to:
/// what a behaviour said as it ended.
fn decided(gave: &Value, asked: &Asked) -> Result<Decision, String> {
    Ok(match (&gave["take"], &gave["wait"]) {
        (Value::String(name), _) if !name.is_empty() => Decision::Take(name.clone()),
        (Value::Null | Value::String(_), Value::Bool(true)) => Decision::Wait,
        (Value::Null | Value::String(_), _) => Decision::GiveUp(
            gave["says"].as_str().filter(|says| !says.trim().is_empty()).map(str::to_string).unwrap_or_else(
                || {
                    format!(
                        "says that `{}` is to be handed no sign-in, and is not to wait for one",
                        asked.slot
                    )
                },
            ),
        ),
        (other, _) => return Err(format!("gave `take` as {other}, which is not the name of a sign-in")),
    })
}

impl Agents {
    /// Asks the rule that holds for `slot`: the behaviour the factory
    /// keeps as its rule (`signin`), asked once; else the program's own
    /// ([`shipped`]).
    pub(crate) fn decide(&self, slot: &Slot, asked: &Asked) -> Decision {
        let _ = slot;
        let engine = self.inner.engine.get().and_then(conductor::Downgraded::upgrade);
        let about = serde_json::to_value(asked).ok().and_then(|about| about.as_object().cloned());
        let mut about = about.unwrap_or_default();
        if let Ok(free) = serde_json::to_value(in_turn(&asked.signins)) {
            about.insert("in_turn".to_string(), free);
        }
        let (said, of) = match engine.and_then(|engine| engine.ask_once(KEPT, about)) {
            Some(said) => {
                (said.and_then(|said| decided(&said, asked)), format!("`{KEPT}`, as the factory keeps it"))
            }
            None => return shipped(asked),
        };
        match said {
            Ok(Decision::GiveUp(why)) if why.starts_with("says that") => {
                Decision::GiveUp(format!("the rule for choosing a sign-in, {of}, {why}"))
            }
            Ok(decision) => decision,
            Err(why) => Decision::GiveUp(format!("the rule for choosing a sign-in, {of}, {why}")),
        }
    }
}
