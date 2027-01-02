//! `std/conductor` 10: as 9, and each project's conductor has the cards that
//! go past the project's gates checked (`ready.keep`): what the gates' rows
//! name in `ready` (`std/ready` where a row names none) applied as itself and
//! looked after by it, while a row of `segments` guards a column. It is asked
//! as the conductor first runs, at each start and once it listens, as 5 keeps
//! its runs, and again whenever the project's fleet is arranged again, as it
//! is once a row of its tables is written: a gate added or changed is checked
//! from then on with nothing begun again.
//! The factory's conductor checks nothing. What is checked, and what is done
//! with a card that is not ready, are that blueprint and the rows' cells.

use behaviour::{Case, View};
use serde_json::{Value, json};

use super::{again, case, done, next_then};
use crate::stage::{Handler, handler};
use crate::stepped::{Stands, Steps};

pub const VERSION: &str = "10";
/// What it asks of its own: the checkers of its project's gates, applied or stopped.
const READY: &str = "ready.keep";
/// What it hears beside: its project's fleet arranged again, as it is once a row of its tables (its gates among
/// them) is written. A conductor reads no table's rows, so it hears what the fleet says of them, not the rows.
fn heard_gates() -> Handler {
    handler("gates", "fleet.arranged", json!({ "project": "${params.project}" }))
}

/// Version 10: version 9, and a project's gates checked.
pub fn behaviour() -> Stands {
    let mut stands = again::behaviour();
    stands.meta.version = VERSION.into();
    stands.meta.hears.push(heard_gates().hears());
    stands.meta.does.push(READY.into());
    // What 9 ended on for a project as it first ran, at a start or once it listened, 10 ends on once it has had
    // its gates checked.
    stands.meta.cases.retain(|case| {
        let project = case.view["about"]["project"].as_str().unwrap_or_default();
        project.is_empty() || !matches!(case.view["by"].as_str(), None | Some("" | "started" | "listening"))
    });
    stands.meta.cases.extend(cases());
    stands.next = next;
    stands
}

/// What is next for `view`, in version 10: as it first runs, at a start, once it listens and as its fleet is
/// arranged again, as in 5 (which 6 to 9 hand those to) with the project's gates checked last; anything else as in 9.
pub fn next(view: &View) -> Value {
    if !matches!(view.by.as_str(), "" | "started" | "listening" | "gates") {
        return again::next_ninth(view);
    }
    next_then(view, checked)
}

/// A project's gates checked, as it first runs, at a start, once it listens and as its fleet is arranged again:
/// a decision that may fail, one not done being done at the next.
pub(super) fn checked(steps: &mut Steps, by: &str) -> Option<()> {
    if steps.text("project").is_empty() || !matches!(by, "" | "started" | "listening" | "gates") {
        return Some(());
    }
    steps.step("ready", READY, json!({}))?;
    Some(())
}

/// Version 10's: a project's has its gates checked after keeping its runs, and as a row of its gates is written;
/// the factory's checks none.
fn cases() -> Vec<Case> {
    let read = json!({ "key": "owed", "do": "process.owed", "with": {}, "must": true });
    let keep = json!({ "key": "keep", "do": "runs.keep", "with": {} });
    let ready = json!({ "key": "ready", "do": READY, "with": {} });
    let shop = json!({ "project": "shop", "group_choices": true });
    let factory = json!({ "project": "", "offers": [], "group_choices": true });
    let nothing = json!({ "adopt": [], "owed": [] });
    let all = json!({ "projects": [], "adopt": [], "owed": [], "unconducted": [], "gone": [], "greet": "" });
    vec![
        case(
            "a project's has its gates checked once it has kept its runs, as it first runs",
            json!({ "about": shop, "done": [
                done("owed", "process.owed", nothing.clone()), done("keep", "runs.keep", json!({})),
            ] }),
            json!({ "do": [read.clone(), keep.clone(), ready.clone()] }),
        ),
        case(
            "a project's has its gates checked again as its fleet is arranged again, and nothing else is done",
            json!({ "about": shop, "by": "gates" }),
            json!({ "do": [ready.clone()] }),
        ),
        case(
            "gates that cannot be checked keep nothing else from being done, and are checked at the next",
            json!({ "about": shop, "by": "started", "done": [
                done("owed", "process.owed", nothing), done("keep", "runs.keep", json!({})),
                { "key": "ready", "do": READY, "status": "failed", "why": "no" },
            ] }),
            json!({ "end": "on", "said": {} }),
        ),
        case(
            "the factory's checks no gates",
            json!({ "about": factory, "by": "started", "done": [
                done("owed", "process.owed", all), done("keep", "runs.keep", json!({})),
            ] }),
            json!({ "end": "on", "said": {} }),
        ),
    ]
}
