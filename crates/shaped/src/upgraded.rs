//! What becomes of each part as the daemon starts, where this program ships
//! it other than it was last written from what shipped:
//!
//! - its file as it was written (or none was ever written): written again
//!   as it ships now, quietly, said once for all of them (`part.updated`);
//! - its file taken away: nothing is written, and it is used as it ships;
//! - its file changed here to what ships now: nothing is to be done;
//! - changed here, and its part left (`keep mine, stop offering`): it is
//!   left as it is, and nothing is offered;
//! - changed here otherwise: left as it is, and a card on the application
//!   project's board says what the new version changes against what was
//!   changed here, with the two put together, and waits on somebody's
//!   word ([`crate::settled`]).
//!
//! What it was last written as is written only once its file is: a start
//! stopped between the two finds the file as it ships now, which it takes
//! as changed here to that, and puts right.

use serde_json::json;

use crate::{Shaped, Standing, committed, settled};

/// Brings every part of a factory that has its workspace to what this
/// program ships, as above; says how many were written quietly.
pub async fn take_up(shaped: &Shaped) -> usize {
    if shaped.state().workspace != Standing::Given || shaped.folder().is_none() {
        return 0;
    }
    let mut updated = Vec::new();
    for part in shaped.shipped() {
        let (base, file) = (shaped.base(&part.path), shaped.file(&part.path));
        if base.as_deref() == Some(part.text.as_str()) {
            continue;
        }
        let (written, wrote) = match (&base, &file) {
            // Never written, or as it was written: what ships now.
            (None, None) => (shaped.write(&part.path, &part.text, true), true),
            (Some(base), Some(file)) if base == file => (shaped.write(&part.path, &part.text, true), true),
            // Taken away, or changed here to what ships now: only what it is beside.
            (Some(_), None) => (shaped.write_beside(&part.path, &part.text), false),
            (_, Some(file)) if *file == part.text => (shaped.write_beside(&part.path, &part.text), false),
            // Changed here, its new version offered no more: it is left as it is.
            _ if shaped.state().left.contains(&part.path) => {
                (shaped.write_beside(&part.path, &part.text), false)
            }
            (base, Some(file)) => {
                let base = base.clone().unwrap_or_default();
                settled::waits(shaped, &part, &base, file).await;
                continue;
            }
        };
        if written.is_ok() && wrote {
            updated.push(part.path.clone());
        }
    }
    if !updated.is_empty() {
        if let Some(folder) = shaped.folder() {
            let message =
                format!("The parts left as they shipped, as {} {} ships them", brand::DISPLAY, version());
            committed::commit(&shaped.walls(), &folder, &updated, &message);
        }
        let said = json!({ "paths": updated, "count": updated.len() });
        let _ = shaped.keep(|_| {}, Some(("part.updated", said))).await;
    }
    updated.len()
}

/// This program's version, as it says it.
fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
