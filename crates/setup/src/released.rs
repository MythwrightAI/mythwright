//! A board made by an earlier version, given the table of the releases
//! its cards may go out in, as the daemon starts.
//!
//! A board `std/board` makes now has a table beside it of its releases
//! (`releases`), with none in it, and a card's `release` names one of its
//! rows. A board an earlier version made has no such table: so it is
//! declared for it here, empty as a new board's is, before the board is
//! grown (`setup::grown`) and given the field. Nothing on the board
//! changes until somebody makes a release. A board whose instance runs
//! anything but the board that ships is left alone, as the growing leaves
//! it.

use behaviours::board::{NAME, RELEASES, releases_table};
use conductor::Engine;
use kernel::Principal;
use studio::Studio;

/// Gives every board `std/board` made the table of its releases, where it
/// has none.
pub async fn take_up(engine: &Engine, studio: &Studio) {
    let Ok(projects) = studio.projects.list().await else { return };
    for project in projects {
        let id = project.id.as_str();
        let Ok(Some(board)) = studio.collections.find(id, studio::board::BOARD).await else { continue };
        let Some(owner) = board.owner.as_deref() else { continue };
        let Ok(instance) = engine.instance(owner).await else { continue };
        if instance.behaviour.split('@').next() != Some(NAME) {
            continue;
        }
        if !matches!(studio.collections.find(id, RELEASES).await, Ok(None)) {
            continue;
        }
        let table = releases_table();
        let Some(args) = table.as_object() else { continue };
        let Ok(spec) = studio::declared(args, NAME) else { continue };
        let _ = studio.collections.ensure(id, RELEASES, spec, Some(owner), &Principal::system()).await;
    }
}
