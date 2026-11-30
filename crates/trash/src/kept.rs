//! What keeps the Trash: what a stop left half done finished, and what has
//! been there long enough emptied, as the daemon starts and once an hour
//! by its clock after that; and how long what is deleted is kept, as the
//! owner says it. It came out of the daemon (`api`), which hands it the
//! Trash of the factory it is, when that crate was at its ceiling.

use journal::Journal;
use kernel::{Error, Result};
use serde_json::{Value, json};

use crate::Trash;

/// How often what has been in the Trash long enough is looked for.
const EVERY: std::time::Duration = std::time::Duration::from_secs(3600);

/// Finishes what a stop left half done, then empties what is due, as the
/// daemon starts and once an hour after that. One that cannot is said once.
pub async fn keep(trash: impl Fn() -> Trash, journal: Journal) {
    if let Err(err) = trash().settle().await {
        degraded(&journal, &err).await;
    }
    let mut told = false;
    loop {
        if let Err(err) = empty(&trash(), &journal).await
            && !told
        {
            told = true;
            degraded(&journal, &err).await;
        }
        journal.clock().sleep(EVERY).await;
    }
}

async fn degraded(journal: &Journal, err: &Error) {
    let effect = "what is in the Trash is kept however long it has been there";
    let data = json!({ "what": "emptying the Trash", "reason": err.message, "effect": effect });
    let _ = journal.emit("system.degraded", kernel::Source::actor("system"), data).await;
}

/// Empties what is due, and measures how long that took: quietly, since
/// it is asked whether or not anything is happening.
pub async fn empty(trash: &Trash, journal: &Journal) -> Result<usize> {
    let began = std::time::Instant::now();
    let gone = trash.empty().await;
    let took = began.elapsed().as_secs_f64() * 1000.0;
    journal.measure_quietly("trash.emptied", &[], took, gone.is_ok());
    gone
}

/// How long what is deleted is kept, as `days` says it: a number of days,
/// nought to delete at once, or `always` (nothing).
pub fn days_said(asked: &Value) -> Result<Option<u32>> {
    match asked.get("days") {
        Some(Value::String(always)) if always == "always" => Ok(None),
        Some(Value::Number(days)) => {
            Ok(Some(days.as_u64().map_or(u32::MAX, |days| days.min(u32::MAX.into()) as u32)))
        }
        _ => Err(Error::invalid("`days` is a number of days, nought to delete at once, or `always`")),
    }
}
