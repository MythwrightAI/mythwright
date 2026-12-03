//! What was measured, as the daemon hands it out. It came out of the daemon's
//! routes when that crate was at its ceiling.

use serde_json::{Value, json};

/// Series as they are handed out: each says what its values are of where
/// its name does (`unit`: `usd`, `tokens`, ...; [`behaviour::labels::unit`]),
/// so that whatever shows one adds it up and writes it as that, and
/// nothing that shows measurements keeps a list of names. One that says
/// nothing is a length of time, in milliseconds.
pub fn with_units(series: Vec<journal::MetricSeries>) -> Value {
    let said = |one: journal::MetricSeries| {
        let unit = behaviour::labels::unit(&one.name);
        let mut one = json!(one);
        if let Some(unit) = unit {
            one["unit"] = json!(unit);
        }
        one
    };
    series.into_iter().map(said).collect()
}
