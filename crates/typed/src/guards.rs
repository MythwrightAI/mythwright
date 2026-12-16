//! A row that guards a column, read from its record: the cells a row of a
//! project's `segments` says of the gate it is (`guards`, `who`, `closes`,
//! `because`, `refused`), as the board reads them at every move
//! (`kernel::guarded`). The words are the row's: nothing here knows a
//! column, a stage or a mover by its name.

use serde_json::{Map, Value};

/// The model a guard's rows are, and the table that is one without saying.
pub const MODEL: &str = "guard";
pub const HOME: &str = "segments";

/// The cells, by name.
pub const GUARDS: &str = "guards";
pub const WHO: &str = "who";
pub const CLOSES: &str = "closes";
pub const BECAUSE: &str = "because";
pub const REFUSED: &str = "refused";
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

/// The guard a row is: its id, and what its record holds of the model's
/// fields; one whose `guards` says nothing guards nothing.
pub fn read(id: &str, data: &Map<String, Value>) -> kernel::guarded::Guard {
    let text = |name: &str| data.get(name).map(kernel::text::display).unwrap_or_default().trim().to_string();
    let list = |name: &str| match data.get(name) {
        Some(Value::Array(all)) => {
            all.iter().map(kernel::text::display).filter(|one| !one.trim().is_empty()).collect()
        }
        Some(Value::String(one)) => {
            one.split(',').map(str::trim).filter(|one| !one.is_empty()).map(str::to_string).collect()
        }
        _ => Vec::new(),
    };
    kernel::guarded::Guard {
        row: id.to_string(),
        title: text("title"),
        stage: text("stage"),
        column: text(GUARDS),
        who: list(WHO),
        closes: list(CLOSES),
        because: text(BECAUSE),
        refused: text(REFUSED),
    }
}
