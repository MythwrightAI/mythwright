//! `std/conductor`: what looks after the processes of a project, or of
//! nobody's (the factory's conductor), decided in Rust.
//!
//! There is one for the factory, applied at every start, and one for each
//! project, applied by the factory's; each under the key `conductor`,
//! which nothing else may be applied under. What a conductor does is done
//! by actions only an installed conductor may call (`conducting`): it
//! reads what it owes (`process.owed`, which writes nothing), takes up
//! what nothing live looks after (`process.adopt`), and the factory's
//! gives each project its conductor (`conductor.ensure`) and stops the
//! conductor of a project that is gone (`conductor.stop`). It decides
//! nothing else: never `start`, `call`, `stop` or `emit` (its cases hold
//! it), so that whatever it is, it begins nothing that holds anything.
//!
//! Every decision is the same done twice, so a run taken up half way
//! goes on as it began: what was made is found, what was taken up is
//! looked after by it already. One project's conductor that cannot be
//! made leaves the others made: each is a decision of its own that may
//! fail, never one the run must do.

use behaviour::{Case, Meta, View};
use serde_json::{Value, json};

use crate::stage::{Handler, handler};
use crate::stepped::{Stands, Steps, ended, takes};

pub const NAME: &str = "std/conductor";
pub const VERSION: &str = "1";
/// The key every conductor is applied under, and nothing else.
pub const KEY: &str = "conductor";

/// What it does: its own actions. (`wait` is the runner's and no action: it is
/// never named here, and nothing it does waits.)
pub const DOES: &[&str] = &["process.owed", "process.adopt", "conductor.ensure", "conductor.stop"];

fn heard_by() -> Vec<Handler> {
    // A project's coming and going names the project, so it is that
    // project's: the factory's conductor, of none, hears it from every one.
    let fleet = |name, on| Handler { scope: Some("fleet"), ..handler(name, on, json!({})) };
    vec![
        handler("started", "system.started", json!({})),
        fleet("created", "project.created"),
        fleet("removed", "project.removed"),
    ]
}

pub fn behaviour() -> Stands {
    let takes = takes(&[(
        "project",
        "text",
        Some(json!("")),
        "The project it looks after what is applied for; empty for the factory's own, which looks after what is \
         nobody's and each project's conductor.",
    )]);
    let meta = Meta {
        name: NAME.into(),
        version: VERSION.into(),
        description:
            "Looks after what is applied at the top of a project, or of nobody's: takes up what nothing \
                      live looks after, and, for the factory, gives each project its conductor."
                .into(),
        takes,
        hears: heard_by().iter().map(Handler::hears).collect(),
        does: DOES.iter().map(|one| one.to_string()).collect(),
        ends: vec!["on".into()],
        // Its runs take turns: what one read is not read again by another under way.
        one_at_a_time: true,
        // Taken up where it was: every decision is the same done twice.
        keeps_nothing: false,
        cases: cases(),
        ..Meta::default()
    };
    Stands { meta, next }
}

/// What is next for `view`.
pub fn next(view: &View) -> Value {
    let mut steps = Steps::new(view);
    let factory = steps.text("project").is_empty();
    let came = match view.by.as_str() {
        // Its first run: the factory's gives each project its conductor, and each sweeps.
        "" => owed(&mut steps).and_then(|owed| {
            if factory {
                for_each(&mut steps, &owed, "/projects", "ensure", "conductor.ensure", "project")?;
            }
            for_each(&mut steps, &owed, "/adopt", "adopt", "process.adopt", "instance")
        }),
        // What the runner settled at a start, before any conductor ran, is swept; the factory's reconciles too.
        "started" => owed(&mut steps).and_then(|owed| {
            if factory {
                reconciled(&mut steps, &owed)?;
            }
            for_each(&mut steps, &owed, "/adopt", "adopt", "process.adopt", "instance")
        }),
        "created" | "removed" if factory => owed(&mut steps).and_then(|owed| reconciled(&mut steps, &owed)),
        // A project's own hears no project come or go.
        _ => Some(()),
    };
    match came {
        Some(()) => ended(json!({})),
        None => steps.answer(),
    }
}

/// What it owes, read: what to take up, and for the factory's what each
/// project's conductor comes to.
fn owed(steps: &mut Steps) -> Option<Value> {
    let did = steps.must("owed", "process.owed", json!({}))?;
    Some(did.out)
}

/// A project with no live conductor is given one, and one whose project
/// is gone is stopped.
fn reconciled(steps: &mut Steps, owed: &Value) -> Option<()> {
    for_each(steps, owed, "/unconducted", "ensure", "conductor.ensure", "project")?;
    for_each(steps, owed, "/gone", "stop", "conductor.stop", "project")
}

/// `does` for each of the list at `at` of `owed`, one after another, each
/// a decision of its own that may fail: `<key>-<n>`, handed it as `arg`.
fn for_each(steps: &mut Steps, owed: &Value, at: &str, key: &str, does: &str, arg: &str) -> Option<()> {
    let all = owed.pointer(at).and_then(Value::as_array).cloned().unwrap_or_default();
    for (nth, one) in all.into_iter().enumerate() {
        steps.step(&format!("{key}-{nth}"), does, json!({ arg: one }))?;
    }
    Some(())
}

fn done(key: &str, does: &str, output: Value) -> Value {
    json!({ "key": key, "do": does, "status": "ended", "output": output })
}

fn case(name: &str, view: Value, answer: Value) -> Case {
    Case { name: name.into(), view, answer }
}

/// What it answers, which holds that it decides nothing but its own
/// actions: never `start`, `call`, `stop` or `emit`.
fn cases() -> Vec<Case> {
    let shop = json!({ "project": "shop" });
    let factory = json!({ "project": "" });
    let owing = json!({ "adopt": ["in-a", "in-b"], "projects": ["shop", "yard"], "unconducted": ["yard"], "gone": ["old"] });
    let owed = done("owed", "process.owed", owing.clone());
    let read = json!({ "do": [{ "key": "owed", "do": "process.owed", "with": {}, "must": true }] });
    vec![
        case("a project's first reads what it owes", json!({ "about": shop }), read.clone()),
        case(
            "a project's takes up what it owes, one after another",
            json!({ "about": shop, "done": [owed, done("adopt-0", "process.adopt", json!({}))] }),
            json!({ "do": [
                { "key": "owed", "do": "process.owed", "with": {}, "must": true },
                { "key": "adopt-0", "do": "process.adopt", "with": { "instance": "in-a" } },
                { "key": "adopt-1", "do": "process.adopt", "with": { "instance": "in-b" } },
            ] }),
        ),
        case(
            "the factory's gives each project its conductor first, one that fails leaving the rest",
            json!({ "about": factory, "done": [owed, { "key": "ensure-0", "do": "conductor.ensure", "status": "failed", "why": "no" }] }),
            json!({ "do": [
                { "key": "owed", "do": "process.owed", "with": {}, "must": true },
                { "key": "ensure-0", "do": "conductor.ensure", "with": { "project": "shop" } },
                { "key": "ensure-1", "do": "conductor.ensure", "with": { "project": "yard" } },
            ] }),
        ),
        case(
            "the factory's reconciles as a project comes: what has none is given one, what is gone is stopped",
            json!({ "about": factory, "by": "created", "done": [owed, done("ensure-0", "conductor.ensure", json!({}))] }),
            json!({ "do": [
                { "key": "owed", "do": "process.owed", "with": {}, "must": true },
                { "key": "ensure-0", "do": "conductor.ensure", "with": { "project": "yard" } },
                { "key": "stop-0", "do": "conductor.stop", "with": { "project": "old" } },
            ] }),
        ),
        case(
            "the factory's is over once everything it owed is done",
            json!({ "about": factory, "by": "removed", "done": [
                owed, done("ensure-0", "conductor.ensure", json!({})), done("stop-0", "conductor.stop", json!({})),
            ] }),
            json!({ "end": "on", "said": {} }),
        ),
        case(
            "a project's hears no project come",
            json!({ "about": shop, "by": "created" }),
            json!({ "end": "on", "said": {} }),
        ),
        case("a start is swept as a first run is", json!({ "about": shop, "by": "started" }), read),
    ]
}
