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

use deciding::signin::decided;
pub use deciding::signin::{Asked, Decision, KEPT, Offered, RULE, in_turn, shipped};

use crate::{Agents, Slot};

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
