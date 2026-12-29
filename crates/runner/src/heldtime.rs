//! The time a project's work was held, kept so that a wait of the project counts only the time its work went on
//! (decision 0048): a wait taken up after a hold has its kept time moved on by the holds since it began. Nothing kept
//! is rewritten, so a time is never moved twice, whatever restart comes in between.

use serde_json::json;

use crate::engine::Engine;

/// Where the spans a project's work was held are kept, in its own journal: each from when it was stopped to when it
/// was started again, in milliseconds since 1970.
pub(crate) const SPANS: (&str, &str) = ("project", "held_spans");

/// How many spans are kept: the latest. A wait that began before the oldest of them is moved on by those kept.
const MOST: usize = 64;

impl Engine {
    async fn spans(&self) -> Vec<(i64, i64)> {
        let kept = self.inner.own.kv_get(SPANS.0, SPANS.1).await.ok().flatten();
        kept.and_then(|kept| serde_json::from_value(kept).ok()).unwrap_or_default()
    }

    /// The spans this conductor's project was held, with one more from `since` to `now`, as they are to be kept.
    pub(crate) async fn spans_with(&self, since: i64, now: i64) -> serde_json::Value {
        let mut spans = self.spans().await;
        // A failed start left this same hold open. Extend its span on
        // retry, even if the journal could not record the failure.
        if spans.last().is_some_and(|&(from, _)| from == since) {
            spans.pop();
        }
        spans.push((since, now));
        let from = spans.len().saturating_sub(MOST);
        json!(spans[from..])
    }

    /// `kept`, when a wait of this conductor's project was to come, which was to last `lasting` from when it began:
    /// moved on by how long the project's work was held since then.
    pub(crate) async fn moved_on(&self, kept: i64, lasting: u64) -> i64 {
        let began = kept - lasting as i64;
        let held: i64 = self.spans().await.iter().map(|&(from, to)| (to - from.max(began)).max(0)).sum();
        kept + held
    }
}
