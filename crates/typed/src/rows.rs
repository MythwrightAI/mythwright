//! A table read as what its rows come to, asked as `rows.read`. What it
//! comes to is a function of the table's cells, its rows and what is asked,
//! and is the kernel's (`kernel::rows`), offered here under the names it
//! always had; what is here reads it of the table's fields and rows (the
//! actions are `acting`'s), and leaves out a column somebody added: that is how the table is
//! looked at, and steers nothing (it says no `takes`, so what it holds is
//! held to nothing of what whoever reads the rows does with them). It is
//! not handed, and a cell that `fill` names is never taken from one called
//! the same: a behaviour reads what it declares.
//!
//! `rows.keyed` is the other way to ask: the rows whose one cell says one
//! thing, read a window at a time as a page reads a filtered view (the
//! column indexed where the table is large, and the rows it names gathered
//! by it), and handed back alone. What finds the row a key names (a
//! pipeline's round, `std/fill` 3) asks so, and never has the table whole
//! in hand: a table of any size is kept in sync by its key (card 843).

pub use kernel::rows::{Asked, Cell};
use runs::acted::ActionError;
use serde_json::{Map, Value};

use crate::fields::Field;

/// The rows of a table as they are taken, and what is asked of them
/// together ([`kernel::rows::read`]), but for the columns somebody added.
pub fn read(
    table: &str,
    fields: &[Field],
    records: &[(String, Map<String, Value>)],
    asked: &Asked<'_>,
) -> Result<Value, ActionError> {
    let cells: Vec<Cell<'_>> = fields
        .iter()
        .filter(|field| !field.added)
        .map(|field| Cell { name: &field.name, kind: &field.kind })
        .collect();
    kernel::rows::read(table, &cells, records, asked).map_err(ActionError::new)
}

/// The same asked with everything written out as a behaviour writes it:
/// the table's fields each with its `name` and `kind`, and what is asked
/// by the names `rows.read` takes it under. For whoever holds this to a
/// table of cases.
pub fn told(
    table: &str,
    fields: &Value,
    records: &[(String, Map<String, Value>)],
    asked: &Map<String, Value>,
) -> Result<Value, String> {
    let fields: Vec<Field> = serde_json::from_value(fields.clone()).map_err(|err| err.to_string())?;
    read(table, &fields, records, &asked_as(asked)).map_err(|err| err.message)
}

/// What is asked, out of what an action was handed.
pub fn asked_as(args: &Map<String, Value>) -> Asked<'_> {
    let cell = |key: &str| args.get(key).and_then(Value::as_str).filter(|cell| !cell.is_empty());
    let table = |key: &str| args.get(key).and_then(Value::as_object);
    Asked {
        fill: table("fill"),
        once: cell("once"),
        had: args.get("had"),
        adding: cell("adding"),
        counting: table("counting"),
        saying: table("saying"),
        giving: table("giving"),
        gathering: table("gathering"),
        only: args.get("only"),
    }
}
