//! Whether this program is a version other than the one this factory last
//! ran: said once as the node starts (`system.upgraded`), so that whoever
//! uses the factory is told a new version is running and may see what is
//! new. Nothing is asked of anywhere else: what is newer than what is
//! installed is never looked for (the `offline` gate), only what ran.
//!
//! The version last run is kept in the factory's small durable state, in
//! the write that says it changed, so that a start stopped anywhere says
//! it once. A factory that never kept one (one a program from before
//! card 760 ran) is taken to have last run what its last `system.started`
//! before this start said; one that never started said nothing.

use journal::{EventQuery, Journal};
use kernel::Source;
use serde_json::{Value, json};

/// Where the version last run is kept.
const KEPT: (&str, &str) = ("program", "ran");

/// Says `system.upgraded` where this program's version (`version`) is not
/// the one last run, and keeps it as the one last run: `before` is the
/// journal's last event as the node began, so that its own
/// `system.started` is not taken for the one before.
pub async fn take_up(journal: &Journal, version: String, before: u64) {
    let kept = journal.kv_get(KEPT.0, KEPT.1).await.ok().flatten();
    let was = match kept.as_ref().and_then(Value::as_str) {
        Some(was) => Some(was.to_string()),
        None => last_started(journal, before).await,
    };
    if kept.is_some() && was.as_deref() == Some(version.as_str()) {
        return;
    }
    let wrote = journal.write(move |writing| {
        writing.keep(KEPT.0, KEPT.1, &json!(version))?;
        if let Some(was) = was.filter(|was| *was != version) {
            let data = json!({ "version": version, "was": was });
            writing.say("system.upgraded", Source::actor("system"), data)?;
        }
        Ok(())
    });
    let _ = wrote.await;
}

/// The version the last `system.started` at or before `before` said.
async fn last_started(journal: &Journal, before: u64) -> Option<String> {
    let query = EventQuery {
        before: before.saturating_add(1),
        topics: "system.started".into(),
        limit: 1,
        newest_first: true,
        ..EventQuery::default()
    };
    let last = journal.read(query).await.ok()?.into_iter().next()?;
    last.data.get("version").and_then(Value::as_str).map(str::to_string)
}
