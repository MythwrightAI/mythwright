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
//!
//! A board's kinds made before a kind had a description are given the
//! field, and the kinds that ship their descriptions, once ([`described`]).

use behaviours::board::{KINDS, NAME, kind_fields, kinds, kinds_table};
use conductor::Engine;
use kernel::Principal;
use serde_json::{Map, Value, json};
use studio::Studio;
use studio::defaults::BY;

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

/// What is kept of a board's kinds being given their descriptions, by
/// project, in the project's journal: `pending` from before the table is
/// grown until the kinds that ship are described and it is said, then
/// `done`. A board made with descriptions is never pending.
pub const DESCRIBED: &str = "board.kinds.described";

/// Gives every board's kinds that `std/board` made before a kind had a
/// description (19 and before) the field, and each kind that ships and
/// says nothing of it the description it ships with now, once, and says
/// so where the project reports. A row a person added is given none, and
/// the table is otherwise as it was. Asked before the tables are grown
/// (`setup::grown`), which would say it was given an empty field.
///
/// Said to be pending before the growing, so that a start stopped
/// anywhere between finishes it at the next and does it no second time;
/// a description somebody took away after that is theirs.
pub async fn described(engine: &Engine, studio: &Studio) {
    let Ok(projects) = studio.projects.list().await else { return };
    for project in projects {
        let id = project.id.as_str();
        let Ok(Some(table)) = studio.collections.find(id, KINDS).await else { continue };
        let Some(owner) = table.owner.as_deref() else { continue };
        let Ok(instance) = engine.instance(owner).await else { continue };
        if instance.behaviour.split('@').next() != Some(NAME) {
            continue;
        }
        let kept = studio.collections.journal_of(id);
        let lacking = table.field("description").is_none();
        let pending = matches!(kept.kv_get(DESCRIBED, id).await, Ok(Some(said)) if said == "pending");
        if !lacking && !pending {
            continue;
        }
        if lacking {
            if kept.kv_set(DESCRIBED, id, &json!("pending")).await.is_err() {
                continue;
            }
            let worded = kinds_table()["history"].clone();
            if studio.collections.grow(id, KINDS, (&kind_fields(), &worded), NAME).await.is_err() {
                continue;
            }
        }
        let described = describe(studio, id).await;
        // What the growing owes to be said is said here, in its place.
        let _ = kept.kv_set(studio::grown::OWED, &studio::grown::owed_key(id, KINDS), &Value::Null).await;
        let body = match described.is_empty() {
            true => format!(
                "`{id}`'s kinds of card were made by an earlier version, and were given a description, which \
                 none of them has yet. Every kind is otherwise as it was."
            ),
            false => format!(
                "`{id}`'s kinds of card were made by an earlier version, and were given a description: each \
                 that ships is described as it ships ({}), and any other has none yet. Every kind is otherwise \
                 as it was.",
                described.join("; ")
            ),
        };
        crate::grown::post(engine, studio, id, &body).await;
        let _ = kept.kv_set(DESCRIBED, id, &json!("done")).await;
    }
}

/// Describes each of `project`'s kinds that ships and has never said
/// anything of its description, as it ships: each as it is now called.
async fn describe(studio: &Studio, project: &str) -> Vec<String> {
    let system = Principal::system();
    let Ok(rows) = studio.records.list(project, KINDS, &system).await else { return Vec::new() };
    let shipped = kinds();
    let mut described = Vec::new();
    for row in rows.iter().filter(|row| !row.data.contains_key("description")) {
        let Some(word) = row.data.get(BY).and_then(Value::as_str) else { continue };
        let found = shipped.as_array().into_iter().flatten().find(|one| one[BY] == word);
        let Some(said) = found.and_then(|one| one["description"].as_str()) else { continue };
        let mut fields = Map::new();
        fields.insert("description".into(), json!(said));
        if studio.records.update(&row.id, fields, &system, None).await.is_ok() {
            let title = row.data.get("title").and_then(Value::as_str).unwrap_or(word);
            described.push(format!("{title}: {said}"));
        }
    }
    described
}
