//! `std/conductor` 9: as 8, and the factory's, hearing a project's
//! conductor fail while the daemon runs, gives that project a conductor
//! again at once, once it has decided the failure. Version 8 did so only
//! at the next start, so a project whose conductor failed went without one
//! until then.
//!
//! One that fails as it begins is not made again and again: where a
//! project's conductors failed `again_most` times within `again_within`
//! (3 in `10m` where nobody says), `conductor.ensure` makes none and says
//! why (`held`), and the project has one at the next start. Its setting
//! `told_also` names who beside the factory's owner is told in their inbox
//! where the factory's own conductor fails (`conducting::answer`).

use behaviour::{Case, View};
use serde_json::{Value, json};

use super::{case, done, owing, paged};
use crate::stepped::{Stands, Steps, ended, takes};

pub const VERSION: &str = "9";
/// Its setting: who beside the factory's owner is told where the factory's conductor fails.
pub const TOLD_ALSO: &str = "told_also";
/// Its settings: how many failures of a project's conductor within how long hold it from being made again at once.
pub const AGAIN_MOST: &str = "again_most";
pub const AGAIN_WITHIN: &str = "again_within";

/// Version 9: version 8, and a project's conductor that failed given again at once.
pub fn behaviour() -> Stands {
    let mut stands = paged::behaviour();
    stands.meta.version = VERSION.into();
    stands.meta.takes.extend(takes(&[
        (
            TOLD_ALSO,
            "list",
            Some(json!([])),
            "Of the factory's: who beside its owner is told in their inbox where it fails while the daemon runs, \
             each `user:<id>` or `agent:<name>`. Nobody else, if empty.",
        ),
        (
            AGAIN_MOST,
            "number",
            Some(json!(3)),
            "Of the factory's: where a project's conductor failed so many times within `again_within`, it is not \
             made again at once, and why is said; it is at the next start. Made again however often, if 0.",
        ),
        (
            AGAIN_WITHIN,
            "text",
            Some(json!("10m")),
            "Of the factory's: how far back a project's conductor's failures are counted, as `10m`.",
        ),
    ]));
    stands.meta.cases.extend(cases());
    stands.next = next_ninth;
    stands
}

/// What is next for `view`, in version 9: the factory's, told a project's conductor failed, decides it and gives
/// the project one again; anything else as in version 8.
pub fn next_ninth(view: &View) -> Value {
    let mut steps = Steps::new(view);
    if view.by != "failed" || !steps.text("project").is_empty() {
        return paged::next_eighth(view);
    }
    let came = super::owed(&mut steps).and_then(|owed| {
        super::decide(&mut steps, &owed)?;
        given_again(&mut steps, &owed)
    });
    match came {
        Some(()) => ended(json!({})),
        None => steps.answer(),
    }
}

/// Each project of `owed` with no live conductor is given one again, as reconciling gives one, held where its
/// conductors failed `again_most` times within `again_within` (its settings); and the conductor of a project that
/// is gone is stopped, as reconciling does. Each a decision that may fail.
fn given_again(steps: &mut Steps, owed: &Value) -> Option<()> {
    let (most, within) = (steps.about(AGAIN_MOST), steps.about(AGAIN_WITHIN));
    let all = owed.pointer("/unconducted").and_then(Value::as_array).cloned().unwrap_or_default();
    for (nth, project) in all.into_iter().enumerate() {
        let with = json!({ "project": project, "again_most": most, "again_within": within });
        steps.step(&format!("ensure-{nth}"), "conductor.ensure", with)?;
    }
    let gone = owed.pointer("/gone").and_then(Value::as_array).cloned().unwrap_or_default();
    for (nth, project) in gone.into_iter().enumerate() {
        steps.step(&format!("stop-{nth}"), "conductor.stop", json!({ "project": project }))?;
    }
    Some(())
}

/// Version 9's: the factory's decides a project's conductor's failure and gives the project one again, a project's
/// own decides a failure as version 8 did, and a project gone has its conductor stopped.
fn cases() -> Vec<Case> {
    let factory = json!({ "project": "", owing::KEEPS_UNSAID: true, paged::PAGE: 2, AGAIN_MOST: 3, AGAIN_WITHIN: "10m" });
    let read = json!({ "key": "owed", "do": "process.owed", "with": { "page": 2 }, "must": true });
    let failed = json!({ "adopt": [], "unsaid": [], "more": false, "unconducted": ["shop"], "gone": ["old"],
        "projects": ["shop"],
        "owed": [{ "instance": "in-c", "name": "conductor", "stood": true, "newer": false, "run": "run-c" }] });
    let ended_of = |key: &str, does: &str| done(key, does, json!({}));
    let decided = json!({ "key": "decided-0", "do": "process.decided", "with": { "instance": "in-c", "decided": "told" } });
    let shop = json!({ "project": "shop", owing::KEEPS_UNSAID: true, paged::PAGE: 2 });
    let its_own = json!({ "adopt": [], "unsaid": [], "more": false,
        "owed": [{ "instance": "in-w", "name": "w", "stood": false, "newer": false }] });
    vec![
        case(
            "the factory's, hearing a project's conductor fail, decides it and gives the project one again at once",
            json!({ "about": factory, "by": "failed", "done": [
                done("owed", "process.owed", failed.clone()), ended_of("say-0", "conductor.say"),
                ended_of("tell-0", "conductor.tell"), ended_of("decided-0", "process.decided"),
                ended_of("ensure-0", "conductor.ensure"),
            ] }),
            json!({ "do": [
                read.clone(),
                { "key": "say-0", "do": "conductor.say", "with": { "instance": "in-c", "body": "`conductor` failed.", "about_run": "run-c" } },
                { "key": "tell-0", "do": "conductor.tell", "with": { "instance": "in-c", "body": "`conductor` failed, and nothing begins it again." } },
                decided,
                { "key": "ensure-0", "do": "conductor.ensure", "with": { "project": "shop", "again_most": 3, "again_within": "10m" } },
                { "key": "stop-0", "do": "conductor.stop", "with": { "project": "old" } },
            ] }),
        ),
        case(
            "a project's own, hearing what it looks after fail, decides it and gives nothing again",
            json!({ "about": shop, "by": "failed", "done": [
                done("owed", "process.owed", its_own), ended_of("decided-0", "process.decided"),
            ] }),
            json!({ "end": "on", "said": {} }),
        ),
    ]
}
