//! `std/conductor` 7: as 6, and a word it could not say in its project's
//! channel is kept as owed, never marked told. Where the channel named
//! after its project is there and the conductor is no member of it,
//! `conductor.say` says nothing and why; the failure is decided `unsaid`
//! (`process.unsaid`, with why), not `told`. Each sweep after says what is
//! owed once `process.owed` lists it, which it does only while the
//! conductor may speak there, and decides it `told` over `unsaid`. It
//! also hears itself added to a channel, so what is owed is said as soon
//! as it may be.
//!
//! Its own setting `keep_unsaid` (true where nobody says) turns it off,
//! and a failure whose word could not be said is decided `told` as
//! version 6 did. A word said nowhere because its project has no channel
//! to say it in is not owed: the inbox line is the word.

use behaviour::{Case, View};
use serde_json::{Value, json};

use super::{case, done, grouped, policy};
use crate::stage::{Handler, handler};
use crate::stepped::{Did, Stands, Steps, ended, takes};

pub const VERSION: &str = "7";
/// Its setting: whether a word it could not say is kept as owed.
pub const KEEPS_UNSAID: &str = "keep_unsaid";

/// What it hears beside: itself added to a channel of its project.
fn heard_joining() -> Handler {
    handler("joined", "channel.joined", json!({ "member": "conductor:${params.project}" }))
}

/// Version 7: version 6, and a word it could not say kept as owed.
pub fn behaviour() -> Stands {
    let mut stands = grouped::behaviour();
    stands.meta.version = VERSION.into();
    stands.meta.hears.push(heard_joining().hears());
    stands.meta.takes.extend(takes(&[(
        KEEPS_UNSAID,
        "bool",
        Some(json!(true)),
        "Whether a failure whose word it could not say in its project's channel (it is no member there) is kept \
         as owed, decided `unsaid` and said once it may be; off, it is decided `told` all the same.",
    )]));
    stands.meta.cases.extend(cases());
    stands.next = next_seventh;
    stands
}

/// What is next for `view`, in version 7: added to a channel, what is owed
/// is said; anything else as in version 6, whose sweeps say it too.
pub fn next_seventh(view: &View) -> Value {
    if view.by != "joined" {
        return grouped::next_sixth(view);
    }
    let mut steps = Steps::new(view);
    let came = super::owed(&mut steps).and_then(|owed| said_owed(&mut steps, &owed));
    match came {
        Some(()) => ended(json!({})),
        None => steps.answer(),
    }
}

/// Why `said` (a `conductor.say` that is over) said nothing where it should
/// have: its project has a channel the conductor is no member of, or it
/// failed. None where it was said, or there is nowhere to say it.
pub fn unsaid(said: &Did) -> Option<String> {
    if said.failed {
        return Some(said.error.clone().unwrap_or_else(|| "saying it failed".into()));
    }
    said.out["unsaid"].as_str().map(str::to_string)
}

/// Each failure whose word was kept as owed and may be said now (`process.owed`'s `unsaid`), said and then decided
/// `told` over it, one after another: one still not said is left owed.
pub fn said_owed(steps: &mut Steps, owed: &Value) -> Option<()> {
    let all = owed.pointer("/unsaid").and_then(Value::as_array).cloned().unwrap_or_default();
    for (nth, one) in all.iter().enumerate() {
        let (instance, name) = (&one["instance"], one["name"].as_str().unwrap_or_default());
        let said =
            json!({ "instance": instance, "body": format!("`{name}` failed."), "about_run": one["run"] });
        let said = steps.step(&format!("owed-say-{nth}"), "conductor.say", said)?;
        if unsaid(&said).is_some() || said.out["said"].is_null() {
            continue;
        }
        let with = json!({ "instance": instance, "decided": policy::TOLD });
        steps.step(&format!("owed-decided-{nth}"), "process.decided", with)?;
    }
    Some(())
}

/// Version 7's: a word not said kept as owed, said once it may be, and the setting that turns it off.
fn cases() -> Vec<Case> {
    let about = json!({ "project": "shop", KEEPS_UNSAID: true });
    let owing = json!({ "adopt": [], "unsaid": [], "owed": [
        { "instance": "in-a", "name": "std/board", "stood": true, "newer": false, "run": "run-a" },
    ] });
    let why = "the conductor of `shop` is no member of #shop";
    let read = json!({ "key": "owed", "do": "process.owed", "with": {}, "must": true });
    let say = json!({ "key": "say-0", "do": "conductor.say", "with": { "instance": "in-a", "body": "`std/board` failed.", "about_run": "run-a" } });
    let tell = json!({ "key": "tell-0", "do": "conductor.tell", "with": { "instance": "in-a", "body": "`std/board` failed, and nothing begins it again." } });
    let swept = |said: Value, about: Value| {
        json!({ "about": about, "by": "failed", "done": [
            done("owed", "process.owed", owing.clone()), done("say-0", "conductor.say", said),
            done("tell-0", "conductor.tell", json!({ "told": ["person:ada"] })),
        ] })
    };
    let decided = |with: Value| json!({ "do": [read.clone(), say.clone(), tell.clone(), { "key": "decided-0", "do": "process.decided", "with": with }] });
    let owed_now = json!({ "adopt": [], "owed": [], "unsaid": [{ "instance": "in-a", "name": "std/board", "run": "run-a" }] });
    let say_again = json!({ "key": "owed-say-0", "do": "conductor.say", "with": { "instance": "in-a", "body": "`std/board` failed.", "about_run": "run-a" } });
    vec![
        case(
            "a word it could not say in its channel is kept as owed and never decided told",
            swept(json!({ "said": null, "unsaid": why }), about.clone()),
            decided(json!({ "instance": "in-a", "decided": "unsaid", "why": why })),
        ),
        case(
            "a word said is decided told",
            swept(json!({ "said": "m1" }), about.clone()),
            decided(json!({ "instance": "in-a", "decided": "told" })),
        ),
        case(
            "a word said nowhere, its project having no channel, is told in the inbox alone and decided told",
            swept(json!({ "said": null }), about.clone()),
            decided(json!({ "instance": "in-a", "decided": "told" })),
        ),
        case(
            "with the setting off a word it could not say is decided told, as version 6 did",
            swept(json!({ "said": null, "unsaid": why }), json!({ "project": "shop", KEEPS_UNSAID: false })),
            decided(json!({ "instance": "in-a", "decided": "told" })),
        ),
        case(
            "added to its channel, it says what is owed and decides it told",
            json!({ "about": about, "by": "joined", "done": [
                done("owed", "process.owed", owed_now.clone()), done("owed-say-0", "conductor.say", json!({ "said": "m2" })),
            ] }),
            json!({ "do": [read.clone(), say_again.clone(), { "key": "owed-decided-0", "do": "process.decided", "with": { "instance": "in-a", "decided": "told" } }] }),
        ),
        case(
            "a word still not said when it is said again is left owed",
            json!({ "about": about, "by": "joined", "done": [
                done("owed", "process.owed", owed_now), done("owed-say-0", "conductor.say", json!({ "said": null, "unsaid": why })),
            ] }),
            json!({ "end": "on", "said": {} }),
        ),
    ]
}
