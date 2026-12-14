//! A project made and not yet set up, set up as the daemon starts (card
//! 1416).
//!
//! Adding a project writes its row, and then applies `std/project` with
//! what it was asked to be given, in the same request. A daemon stopped
//! between the two left a project with its conductor and nothing else, and
//! nothing that owed it a setup. So what it is to be given, and as whom, is
//! written with its row, in the same write (`projects::SETUP_OWED`), and
//! cleared once `std/project` is begun for it ([`paid`]). A start finds
//! each project still owed one: where `std/project` was begun for it
//! already, that is what sets it up, and only the mark goes; otherwise it is
//! begun now, as whoever added the project, and the mark goes after.

use deciding::setups;
use journal::Journal;
use kernel::Principal;
use projects::SETUP_OWED;
use runner::{Engine, ProcessFilter};
use serde_json::{Value, json};
use studio::Studio;

use crate::usual::{self, PROJECT};

/// What a project added owes of its setting up, written with its row:
/// the rows it was asked to be given, and whoever added it.
pub fn owing(rows: &[setups::Row], by: &Principal) -> Option<Value> {
    if !rows.iter().any(|row| row.on) {
        return None;
    }
    let rows: Vec<Value> = rows.iter().map(setups::Row::value).collect();
    Some(json!({ "rows": rows, "by": by }))
}

/// Clears what `project` owed of its setting up, once what sets it up is begun.
pub async fn paid(journal: &Journal, project: &str) {
    let _ = journal.kv_set(SETUP_OWED, project, &Value::Null).await;
}

/// Sets up each project still owed its setting up. Asked as the daemon
/// starts, once what was running has been taken up, so that one begun
/// before the stop is found and not begun twice.
pub async fn take_up(engine: &Engine, studio: &Studio, journal: &Journal) {
    let Ok(owed) = journal.kv_list(SETUP_OWED).await else { return };
    for (id, owed) in owed {
        let Ok(project) = studio.projects.get(&id).await else {
            paid(journal, &id).await;
            continue;
        };
        let begun = ProcessFilter {
            project: Some(id.clone()),
            behaviour: Some(PROJECT.to_string()),
            limit: 1,
            ..ProcessFilter::default()
        };
        if engine.processes(begun).await.is_ok_and(|found| !found.is_empty()) {
            paid(journal, &id).await;
            continue;
        }
        let (Ok(rows), Ok(by)) =
            (setups::rows(&owed["rows"]), serde_json::from_value::<Principal>(owed["by"].clone()))
        else {
            paid(journal, &id).await;
            continue;
        };
        if usual::begin(engine, &project, &by, &rows).await.is_ok() {
            paid(journal, &id).await;
        }
    }
}
