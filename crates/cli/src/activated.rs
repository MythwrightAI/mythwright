//! What an agent's slot activates (decision 0026, card 1204), said from
//! the terminal: `--activates` of `agent add` and `agent set`, and the
//! words `agent list` and those commands say it in.

use serde_json::{Value, json};

use crate::args::Args;
use crate::work::list;

/// What `--activates` says, said once for each or with commas, as the
/// params a request hands the agent's text: nothing where it is not said.
pub fn asked(args: &Args) -> Value {
    let said: Vec<&str> = (args.values("activates").into_iter())
        .flat_map(|said| said.split(','))
        .map(str::trim)
        .filter(|one| !one.is_empty())
        .collect();
    match said.is_empty() {
        true => Value::Null,
        false => json!({ "activates": said }),
    }
}

/// What `agent` activates in a few words (`activates std/agent-reactions,
/// the usual`), with what of it is not running now; nothing for one that
/// nothing here starts.
pub fn said(agent: &Value) -> String {
    let activates = &agent["activates"];
    if activates.is_null() {
        return String::new();
    }
    let names = |value: &Value| list(value).iter().filter_map(Value::as_str).map(str::to_string).collect();
    let (said, blueprints): (Vec<String>, Vec<String>) =
        (names(&activates["said"]), names(&activates["blueprints"]));
    let running: Vec<&str> =
        list(&activates["running"]).iter().filter_map(|one| one["blueprint"].as_str()).collect();
    let usual = said.iter().all(|one| one == "usual");
    let mut words = match (blueprints.is_empty(), usual) {
        (true, _) => "activates nothing".to_string(),
        (false, true) => format!("activates {}, the usual", blueprints.join(", ")),
        (false, false) => format!("activates {}", blueprints.join(", ")),
    };
    let missing: Vec<&str> =
        blueprints.iter().map(String::as_str).filter(|one| !running.contains(one)).collect();
    if !missing.is_empty() {
        words.push_str(&format!(" ({} not running)", missing.join(", ")));
    }
    words
}
