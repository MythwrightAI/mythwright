//! `day.after`: the day so many days after today, in a zone, as a day is
//! written (`2026-11-30`). A behaviour has no clock, so a day it is to
//! write that is counted from today is asked for: today is the factory's
//! clock's as the step is done, and kept with the step, so a run asked
//! again after a stop is shown the same day. What a day is in a zone is
//! `behaviour::at::days_from`, with its cases.

use behaviour::{ActionSpec, ValueType};
use conductor::{ActionError, ActionResult, Registry};
use kernel::BoxFut;
use serde_json::{Value, json};

/// The zone a day is counted in where none is said.
const USUAL: &str = "UTC";

/// Adds `day.after` to what a behaviour can do.
pub fn register(registry: &mut Registry) {
    let spec = ActionSpec::new(
        "day.after",
        "Say what day it is today in a zone, and the day so many days after it, each written as a day is (`2026-11-30`).",
    )
    .required("days", ValueType::Int, "how many days after today; none for today, and fewer than none for a day before it")
    .arg("zone", ValueType::String, "the zone the days are of, by its name in the zone database (`Europe/Zagreb`); `UTC` where none is said")
    .output("today", "the day it is now in the zone")
    .output("day", "the day so many days after it")
    .idempotent();
    registry.add_fn(spec, |cx, args| -> BoxFut<'static, ActionResult> {
        Box::pin(async move {
            let days = args.get("days").and_then(Value::as_i64).unwrap_or(0);
            let zone =
                args.get("zone").and_then(Value::as_str).map(str::trim).filter(|zone| !zone.is_empty());
            let now = cx.clock().now_ms();
            let (today, day) =
                behaviour::at::days_from(now, days, zone.unwrap_or(USUAL)).map_err(ActionError::new)?;
            Ok(json!({ "today": today, "day": day }))
        })
    });
}
