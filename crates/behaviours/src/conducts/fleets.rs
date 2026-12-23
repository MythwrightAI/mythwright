//! Version 11 checks the parts of each project's fleets when it takes them
//! up, when they arrange themselves and when a part is stopped on its own.
//! A parent taking its children down is deliberately left alone.

use behaviour::View;
use serde_json::{Value, json};

use super::{case, gated, next_then};
use crate::stage::{handler, heard_text};
use crate::stepped::{Stands, Steps};

pub const VERSION: &str = "11";
const RESTORE: &str = "conductor.restore";

pub fn behaviour() -> Stands {
    let mut stands = gated::behaviour();
    stands.meta.version = VERSION.into();
    stands.meta.does.push(RESTORE.into());
    stands.meta.hears.push(handler("part", "instance.stopped", json!({"why":"asked"})).hears());
    stands.meta.cases.retain(|case| {
        case.view["about"]["project"].as_str().unwrap_or_default().is_empty()
            || case.view["by"] != "started"
            || case.answer.get("end").is_none()
    });
    stands.meta.cases.push(case(
        "a working stage stopped on its own has the project's fleets checked",
        json!({"about":{"project":"shop"}, "by":"part", "heard":{"data":{"blueprint":"std/working"}}}),
        json!({"do":[{"key":"fleets","do":RESTORE,"with":{}}]}),
    ));
    stands.next = next;
    stands
}

fn next(view: &View) -> Value {
    if !matches!(view.by.as_str(), "" | "started" | "listening" | "gates" | "part") {
        return gated::next(view);
    }
    next_then(view, checked)
}

fn checked(steps: &mut Steps, by: &str) -> Option<()> {
    if steps.text("project").is_empty() {
        return Some(());
    }
    if by == "part" {
        let name = heard_text(steps, "/data/blueprint");
        if !matches!(
            name.split('@').next()?,
            "std/arrangement" | "std/pool" | "std/working" | "std/reviewing" | "std/planning"
        ) {
            return Some(());
        }
    } else {
        gated::checked(steps, by)?;
    }
    steps.step("fleets", RESTORE, json!({}))?;
    Some(())
}
