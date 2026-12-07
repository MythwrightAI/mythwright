//! Who a step's work is named for (`agent.task`, `agent.consult`, a
//! council's seats): read from what the step says, before any agent is
//! looked for. It was the agents' (`agents::chosen`) until card 1025 made
//! room in that crate.

use serde_json::{Map, Value};

fn text(args: &Map<String, Value>, key: &str) -> Option<String> {
    args.get(key).and_then(Value::as_str).map(str::to_string).filter(|text| !text.is_empty())
}

/// Who the work is named for, where anyone is: whoever the step names
/// (`slot`), and where it names nobody, whoever the work is given to
/// (`given`), so that a text hands on both and chooses between neither.
/// A record names an agent as `agent:<name>` and a person otherwise
/// (`user:<id>`): a step may hand on what a record says as it is, and one
/// given to a person names no agent.
pub fn named_in(args: &Map<String, Value>) -> Option<String> {
    let said = text(args, "slot").or_else(|| text(args, "given"))?;
    match said.split_once(':') {
        Some(("agent", name)) => Some(name.to_string()).filter(|name| !name.is_empty()),
        Some(_) => None,
        None => Some(said),
    }
}

/// Whether the step itself names the agent (`slot`), and not only a
/// record it hands on (`given`): one the step names is meant, of
/// whichever role, where the role a record's agent is of is the stage's
/// to hold it to.
pub fn named_by_the_step(args: &Map<String, Value>) -> bool {
    text(args, "slot").is_some()
}
