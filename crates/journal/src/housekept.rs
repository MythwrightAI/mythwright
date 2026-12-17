//! What a daemon does with its journals as it runs, by the clock: what
//! was measured written out as it is due, and what is too old to matter
//! taken out, from every journal, each keeping its newest whatever their
//! age.
//!
//! It came out of `api` when that was at its ceiling: it needs nothing of
//! a node but the journal it is handed.

use std::time::Duration;

use kernel::Source;
use serde_json::json;

use crate::Journal;

/// How often measurements are written to disk, where any are worth a
/// write (`Journal::flush_metrics_when_due`).
const FLUSH_EVERY: Duration = Duration::from_secs(10);
/// Events older than this are dropped, though the newest are always kept.
const KEEP_EVENTS_MS: i64 = 14 * 24 * 3600 * 1000;
const KEEP_EVENTS_MIN: u64 = 50_000;
/// How often what is too old to matter is taken out.
const PRUNE_EVERY_MS: i64 = 3600 * 1000;
/// Measurements older than this are dropped.
const KEEP_METRICS_MS: i64 = 90 * 24 * 3600 * 1000;

/// Writes measurements out regularly and drops what is too old to matter.
pub async fn keep(journal: Journal) {
    let clock = journal.clock().clone();
    // By the clock, which is what says an hour has gone by.
    let mut pruned = journal.now_ms();
    let mut said = false;
    loop {
        clock.sleep(FLUSH_EVERY).await;
        let _ = journal.flush_metrics_when_due().await;
        let now = journal.now_ms();
        if now - pruned >= PRUNE_EVERY_MS {
            pruned = now;
            // One that fails would fail every hour, with the journal
            // growing and nobody told: it is said, once for a daemon.
            // Each journal's own: a project's keeps its newest, however
            // old, as the factory's does.
            let mut taken = Ok(0);
            for each in journal.every() {
                // Asked again in an hour, and by the next that is taken.
                let _ = each.let_go_of_taken().await;
                let done = each.prune_events(now - KEEP_EVENTS_MS, KEEP_EVENTS_MIN).await;
                taken = taken.and(done);
            }
            if let Err(err) = taken
                && !said
            {
                said = true;
                let effect = "events are kept however old they are, and the journal goes on growing";
                let data = json!({
                    "what": "taking old events out of the journal", "reason": err.message, "effect": effect,
                });
                let _ = journal.emit("system.degraded", Source::actor("system"), data).await;
            }
            let _ = journal.prune_metrics(now - KEEP_METRICS_MS).await;
        }
    }
}
