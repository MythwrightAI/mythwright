//! The rule for choosing a sign-in, as plain values: what it is shown
//! ([`Asked`], [`Offered`]), what it says ([`Decision`]), the one the
//! program has of its own ([`shipped`]) and how a factory's own rule's
//! answer is read ([`decided`]). Who asks it and does what it says is the
//! agents' (`agents::rule`, `agents::signins`).

use serde::Serialize;
use serde_json::Value;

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
pub fn decided(gave: &Value, asked: &Asked) -> Result<Decision, String> {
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
