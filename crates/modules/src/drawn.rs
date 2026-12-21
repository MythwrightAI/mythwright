//! What draws a topic onto a page of a project's site: the client's own
//! renderer of a topic (`design::topical::SCRIPT`, built by the client's
//! build from the classic client's `src/topicsite.ts`), run by the daemon's JavaScript engine
//! kept warm ([`crate::warm`]): compiled once for the program, an engine
//! kept for each thread that draws, each topic held to its fuel.

use std::sync::{Arc, OnceLock};

use design::topical::{Drawer, FUNCTION, SCRIPT};
use serde_json::Value;

/// How much drawing one topic may spend: a page at the most a topic's body
/// holds (512 KB) is drawn well within it; one past it is stopped and its
/// page says so.
const FUEL: u64 = 8_000_000_000;

/// What draws a topic, the same for every site and every node of the program.
pub fn topics() -> Drawer {
    static DRAWER: OnceLock<Drawer> = OnceLock::new();
    DRAWER
        .get_or_init(|| {
            let warm = crate::warm::warm(SCRIPT, &[FUNCTION], FUEL);
            Arc::new(move |asked: &Value| {
                let warm =
                    warm.as_ref().map_err(|why| format!("what draws a topic does not load: {why}."))?;
                let args = serde_json::to_string(&[asked]).map_err(|err| err.to_string())?;
                let said = warm.call(FUNCTION, &args)?;
                serde_json::from_slice(&said)
                    .map_err(|err| format!("what draws a topic said what is no JSON: {err}."))
            })
        })
        .clone()
}
