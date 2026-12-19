//! A row that guards a column, read from its record: the cells a row of a
//! project's `segments` says of the gate it is (`guards`, `who`, `closes`,
//! `because`, `refused`) and of what a card must have written on it to come
//! there (`requires`), as the board reads them at every move
//! (`kernel::guarded`). The words are the row's: nothing here knows a
//! column, a stage or a mover by its name.

use kernel::guarded::{Required, Written};
use serde_json::{Map, Value};

/// The model a guard's rows are, and the table that is one without saying.
pub const MODEL: &str = "guard";
pub const HOME: &str = "segments";

/// The cells, by name.
pub const GUARDS: &str = "guards";
pub const FINISH_PARTS: &str = "finish_parts";
pub const WHO: &str = "who";
pub const CLOSES: &str = "closes";
pub const BECAUSE: &str = "because";
pub const REFUSED: &str = "refused";
pub const REQUIRES: &str = "requires";
/// Whether what a card is refused for is kept from its comments.
pub const UNSAID: &str = "unsaid";
/// The blueprint the project's conductor runs to check a card that went past
/// the gate (`std/ready` where the row names none), and where it is put back.
pub const READY: &str = "ready";
pub const BACK_TO: &str = "back_to";
/// The checker where a row names none.
pub const CHECKER: &str = "std/ready";

/// The checker a guard's row names, or [`CHECKER`].
pub fn checker(data: &Map<String, Value>) -> String {
    let said = data.get(READY).map(kernel::text::display).unwrap_or_default().trim().to_string();
    if said.is_empty() { CHECKER.to_string() } else { said }
}

/// Whether a cell of a guard's row may hold what it is given: `requires`,
/// each a field and the least it holds. Asked at every door that writes one.
pub fn fits(row: &Map<String, Value>, name: &str) -> Result<(), String> {
    match name {
        REQUIRES => listed(row, name).iter().try_for_each(|one| Required::read(one).map(|_| ())),
        _ => Ok(()),
    }
}

/// What a card's own fields are called in a sentence, where that is not their name.
const CALLED: &[(&str, &str)] = &[("body", "details")];

/// What a card holds under `field`, as a guard that requires it reads it: nothing where the board has no such field.
pub fn written(field: &str, card: &Map<String, Value>, fields: &[crate::Field]) -> Option<Written> {
    let value = card.get(field);
    if value.is_none() && !fields.iter().any(|one| one.name == field) {
        return None;
    }
    let called = CALLED.iter().find(|(name, _)| *name == field).map_or(field, |(_, called)| called);
    let holds = match value {
        // A list of none is nothing written, whatever its text is.
        None | Some(Value::Null) => 0,
        Some(Value::Array(all)) => {
            all.iter().map(|one| kernel::text::display(one).trim().chars().count()).sum()
        }
        Some(value) => kernel::text::display(value).trim().chars().count(),
    };
    Some(Written { called: called.to_string(), holds })
}

/// The words of a cell that lists some: a list, or one line with commas between.
fn listed(data: &Map<String, Value>, name: &str) -> Vec<String> {
    match data.get(name) {
        Some(Value::Array(all)) => {
            all.iter().map(kernel::text::display).filter(|one| !one.trim().is_empty()).collect()
        }
        Some(Value::String(one)) => {
            one.split(',').map(str::trim).filter(|one| !one.is_empty()).map(str::to_string).collect()
        }
        _ => Vec::new(),
    }
}

/// The guard a row is: its id, and what its record holds of the model's
/// fields; one whose `guards` says nothing guards nothing.
pub fn read(id: &str, data: &Map<String, Value>) -> kernel::guarded::Guard {
    let text = |name: &str| data.get(name).map(kernel::text::display).unwrap_or_default().trim().to_string();
    kernel::guarded::Guard {
        row: id.to_string(),
        title: text("title"),
        stage: text("stage"),
        column: text(GUARDS),
        who: listed(data, WHO),
        closes: listed(data, CLOSES),
        because: text(BECAUSE),
        refused: text(REFUSED),
        // One that cannot be read was refused as it was written (`fits`).
        requires: listed(data, REQUIRES).iter().filter_map(|one| Required::read(one).ok()).collect(),
        unsaid: data.get(UNSAID).and_then(Value::as_bool).unwrap_or_default(),
    }
}
