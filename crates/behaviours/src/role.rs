//! `std/role`: so many agents that do the same kind of work, as the
//! shipped blueprint of the same name does it (`blueprints/std/role.bp`,
//! version 6), decided in Rust.
//!
//! Its settings are a row of the fleet's `agents` (the team) as the
//! arrangement hands it on. Applied, it brings that many up, each an agent
//! of its own under it (`std/agent`, called by the agent's name), told
//! and allowed what the role is; applied again with fewer, or under
//! another name, those no longer counted leave. Which those are is
//! `agent.counted`, called as a function; how many it brought up and under
//! what name it keeps, as its text did.

use behaviour::View;
use serde_json::{Value, json};

use crate::stepped::{ACTIVATES_WORDS, Stands, Steps, ended, meta, naming, number, one_of, takes, wording};

pub const NAME: &str = "std/role";
/// What it is for, in a sentence: shown where blueprints are listed.
pub const DESCRIPTION: &str = "So many agents that do the same kind of work.";
pub const VERSION: &str = "7";

pub fn behaviour() -> Stands {
    let (text, list) = (|default: &str| Some(json!(default)), || Some(json!([])));
    let takes = takes(&[
        ("role", "text", None, "What the fleet calls agents of this kind: a word, such as `worker`."),
        (
            "name",
            "text",
            text(""),
            "What these are called, each with its number after it; the role's word, if empty.",
        ),
        ("count", "int", Some(json!(1)), "How many of them there are. With 0 there are none."),
        ("leave", "text", text("finish"), "What becomes of one no longer counted: `finish` or `now`."),
        ("instructions", "text", text(""), "What an agent of this role is told on every turn."),
        (
            "prompt",
            "text",
            text(""),
            "A file of the project's own words each is told first, before `instructions`.",
        ),
        ("rank", "int", Some(json!(0)), "How these are ranked among all of their role."),
        (
            "permission",
            "text",
            text("edit"),
            "Its program's own approval mode, in its words, or `read`, `edit` or `full`, the factory's words for them.",
        ),
        ("holds", "list", list(), "What each one's credential holds, as scopes."),
        ("wall", "text", text(""), "Whether each one's program works behind a wall: `on` or `off`."),
        ("reads", "list", list(), "What else each one's program may read behind its wall."),
        ("changes", "list", list(), "What else it may change there."),
        ("git", "text", text(""), "What each one's program may do with the project's repository."),
        ("secrets", "list", list(), "The keys each one's program is handed, `VARIABLE=name`."),
        (
            "outlives",
            "text",
            text(""),
            "Whether each one's program goes on without the daemon: `on` or `off`.",
        ),
        ("web", "text", text(""), "Whether each one's program may use the web unasked: `on` or `off`."),
        (
            "commands",
            "list",
            list(),
            "The commands each one's program may run unasked under `edit` (`npm test`). Takes `shell`.",
        ),
        (
            "steps",
            "text",
            text(""),
            "Whether each one is asked to list its steps before it starts: `on` or `off`.",
        ),
        (
            "on_stop",
            "text",
            text(""),
            "What stopping one does to what waits for it: `fail`, `keep` or `hand_on`.",
        ),
        (
            "order",
            "text",
            text(""),
            "The order each takes what waits in: `oldest`, `people_first` or `cards_first`.",
        ),
        ("adapter", "text", text(""), "What runs them; the device's usual, if empty."),
        ("model", "text", text(""), "Which model, where there is a choice."),
        ("channel", "text", text(""), "A channel they listen in; none, if empty."),
        (
            "reports",
            "text",
            text(""),
            "A channel each is in to say there what it is asked there; none, if empty.",
        ),
        ("signins", "list", list(), "What each draws its sign-in from, in order."),
        ("environment", "text", text(""), "The project environment each works under. If empty, the role's."),
        (
            "activates",
            "list",
            list(),
            "The blueprints each activates beyond the hard rules: `usual` for those that ship for every agent, `none` alone for nothing. If empty, the usual.",
        ),
    ]);
    let takes = crate::agent::access_and_queue(takes);
    let takes = one_of(takes, "leave", &["finish", "now"]);
    let takes = wording(naming(takes, "activates"), "activates", "activates", ACTIVATES_WORDS);
    let mut meta =
        meta(NAME, VERSION, DESCRIPTION, takes, &["text.put", "agent.stop"], &["agents", "blueprints"]);
    // Kept as it goes, as its text: how many it brought up is kept.
    meta.keeps_nothing = false;
    Stands { meta, next }
}

/// What is next for `view`.
pub fn next(view: &View) -> Value {
    let mut steps = Steps::new(view);
    match brought(&mut steps) {
        Some(agents) => ended(json!({ "role": steps.about("role"), "agents": agents })),
        None => steps.answer(),
    }
}

fn brought(steps: &mut Steps) -> Option<usize> {
    let count = steps.about("count");
    if number(&count) < 0 {
        let why = format!(
            "`count` is how many agents there are in the role, and is not less than none; it is {count}."
        );
        steps.fail("some", why);
        return None;
    }
    let kept = |name: &str| steps.view.kept.get(name).cloned().unwrap_or(Value::Null);
    let asked = json!({
        "name": steps.about("name"), "role": steps.about("role"), "count": count,
        "had": match kept("count") { Value::Null => json!(0), had => had },
        "called": match kept("named") { Value::Null => json!(""), named => named },
    });
    let counted = steps.decided("counted", "agent.counted", asked)?;
    let prompt = steps.text("prompt");
    let parts = json!([
        { "own": prompt, "if": !prompt.is_empty() },
        { "say": "\n\n", "if": !prompt.is_empty() },
        steps.about("instructions"),
    ]);
    let told = steps.must("told", "text.put", json!({ "parts": parts }))?;
    let names = counted.or("/names", json!([])).as_array().cloned().unwrap_or_default();
    let past = counted.or("/past", json!([])).as_array().cloned().unwrap_or_default();
    let instructions = told.at("/text").clone();
    steps.in_turn(names.len(), |steps, nth| {
        let a = |name: &str| steps.about(name);
        let with = json!({
            "name": names[nth], "role": a("role"), "rank": a("rank"), "instructions": instructions,
            "permission": a("permission"), "holds": a("holds"), "wall": a("wall"), "reads": a("reads"),
            "changes": a("changes"), "git": a("git"), "secrets": a("secrets"), "outlives": a("outlives"),
            "web": a("web"), "commands": a("commands"), "steps": a("steps"), "on_stop": a("on_stop"), "order": a("order"), "adapter": a("adapter"), "model": a("model"), "joins": a("channel"),
            "reports": a("reports"), "signins": a("signins"), "environment": a("environment"), "activates": a("activates"),
        });
        let called = json!({ "blueprint": crate::agent::NAME, "as": names[nth], "with": with });
        steps.must(&format!("each-{nth}"), "call", called)
    })?;
    // Those no longer counted leave, as `leave` says, and are no longer
    // held by this.
    let leave = steps.about("leave");
    steps.in_turn(past.len(), |steps, nth| {
        let with = json!({ "name": past[nth], "leave": leave });
        let called = json!({ "blueprint": crate::agent::NAME, "as": past[nth], "with": with });
        steps.must(&format!("past-{nth}"), "call", called)
    })?;
    let idle = steps.text("leave") == "finish";
    steps.in_turn(past.len(), |steps, nth| {
        steps.must(&format!("released-{nth}"), "agent.stop", json!({ "name": past[nth], "idle": idle }))
    })?;
    steps.must("kept", "set", json!({ "count": count, "named": counted.at("/named") }))?;
    Some(names.len())
}
