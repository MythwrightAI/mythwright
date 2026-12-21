//! `std/conductor` 8: as 7, and what it owes is taken up a page at a time,
//! never past its ceiling of decisions in one run. Each run asks
//! `process.owed` for at most its `page` of failures (50 where nobody
//! says; at most 80), those to decide and those whose word is owed
//! together, the oldest first; the rest are kept by the runner, undecided,
//! as rows. Where more is owed than the page, it says so last
//! (`conductor.more`, said as `process.owing`), which it hears as its own,
//! so that the next page is a run of its own, until nothing more is owed.
//!
//! Each failure is three decisions at most (said, told, decided), so a page
//! of 80 and the reads beside stay under a run's 256. Version 7 read them
//! all at once: with 100 failures at once two of its runs failed at the
//! ceiling, with 500 ten.

use behaviour::{Case, View};
use serde_json::{Value, json};

use super::{case, done, owing};
use crate::stage::{Handler, handler};
use crate::stepped::{Stands, Steps, ended, takes};

pub const VERSION: &str = "8";
/// Its setting: how many failures a run takes up at most.
pub const PAGE: &str = "page";
/// What it asks once a page is done and more is owed.
pub const MORE: &str = "conductor.more";

/// What it hears beside: its own word that more is owed.
fn heard_owing() -> Handler {
    handler("owing", "process.owing", json!({})).own()
}

/// Version 8: version 7, a page at a time.
pub fn behaviour() -> Stands {
    let mut stands = owing::behaviour();
    stands.meta.version = VERSION.into();
    stands.meta.hears.push(heard_owing().hears());
    stands.meta.does.push(MORE.into());
    stands.meta.takes.extend(takes(&[(
        PAGE,
        "number",
        Some(json!(50)),
        "How many failures it takes up in one run at most, those to decide and those whose word is owed together; \
         the rest wait for the next page, a run of its own. At most 80, so that a run stays under its ceiling of \
         decisions.",
    )]));
    stands.meta.cases.extend(cases());
    stands.next = next_eighth;
    stands
}

/// What is next for `view`, in version 8: told more is owed, the next page is decided; anything else as in version 7,
/// a page at a time.
pub fn next_eighth(view: &View) -> Value {
    if view.by != "owing" {
        return owing::next_seventh(view);
    }
    let mut steps = Steps::new(view);
    let came = super::owed(&mut steps).and_then(|owed| super::decide(&mut steps, &owed));
    match came {
        Some(()) => ended(json!({})),
        None => steps.answer(),
    }
}

/// Version 8's: a page asked for, the next asked for where more is owed, and nothing more asked where none is.
fn cases() -> Vec<Case> {
    let about = json!({ "project": "shop", owing::KEEPS_UNSAID: true, PAGE: 2 });
    let read = json!({ "key": "owed", "do": "process.owed", "with": { "page": 2 }, "must": true });
    let failed = |nth: usize| json!({ "instance": format!("in-{nth}"), "name": format!("w{nth}"), "stood": false, "newer": false });
    let page =
        |more: bool| json!({ "adopt": [], "unsaid": [], "owed": [failed(0), failed(1)], "more": more });
    let decided = |nth: usize| json!({ "key": format!("decided-{nth}"), "do": "process.decided", "with": { "instance": format!("in-{nth}"), "decided": "nothing" } });
    let both = |more: bool| {
        vec![
            done("owed", "process.owed", page(more)),
            done("decided-0", "process.decided", json!({ "decided": true })),
            done("decided-1", "process.decided", json!({ "decided": true })),
        ]
    };
    vec![
        case(
            "it asks for a page of what it owes, and decides each of it",
            json!({ "about": about, "by": "failed", "done": [done("owed", "process.owed", page(true))] }),
            json!({ "do": [read.clone(), decided(0)] }),
        ),
        case(
            "a page decided and more owed, it asks for the next in a run of its own",
            json!({ "about": about, "by": "failed", "done": both(true) }),
            json!({ "do": [read.clone(), decided(0), decided(1), { "key": "more", "do": MORE, "with": {} }] }),
        ),
        case(
            "a page decided and nothing more owed, it ends",
            json!({ "about": about, "by": "owing", "done": both(false) }),
            json!({ "end": "on", "said": {} }),
        ),
        case(
            "told more is owed, it takes up the next page",
            json!({ "about": about, "by": "owing", "done": [] }),
            json!({ "do": [read] }),
        ),
    ]
}
