//! A board made by an earlier version, given the table of the kinds its
//! cards may be, as the daemon starts.
//!
//! A board `std/board` makes now has a table beside it of the kinds a
//! card may be (`kinds`), given the kinds that ship (Feature, Task, Bug,
//! Issue) as it is made. A board an earlier version made has no such
//! table, and a card's `kind` names one of its rows: so the table is
//! declared for it here, before the board is grown (`setup::grown`) and
//! given the field. It is given no kinds: a board people have used for a
//! while that gained four kinds by itself would be given what nobody
//! asked for, so what ships is offered instead, on the board's settings
//! and by `board kinds` (`studio::defaults`, said to have been given
//! none). A board whose instance runs anything but the board that ships
//! is left alone, as the growing leaves it.

use behaviours::board::{KINDS, NAME, kinds_table};
use conductor::Engine;
use kernel::Principal;
use studio::Studio;

/// Gives every board `std/board` made the table of its kinds, where it
/// has none, saying it was given none of those that ship.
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
        if !matches!(studio.collections.find(id, KINDS).await, Ok(None)) {
            continue;
        }
        // Said before the table is: a start stopped between the two
        // declares the table at the next, and gives it nothing then either.
        if studio.records.given_none(id, KINDS).await.is_err() {
            continue;
        }
        let table = kinds_table();
        let Some(args) = table.as_object() else { continue };
        let Ok(spec) = studio::declared(args, NAME) else { continue };
        let _ = studio.collections.ensure(id, KINDS, spec, Some(owner), &Principal::system()).await;
    }
}
