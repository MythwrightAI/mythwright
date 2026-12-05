//! The columns of a table a view is read by, and a row as a view's rules
//! read it: what a filter's conditions are asked of, wherever one is asked
//! (a window of a table, `studio::window`; what acts on a row as it is
//! written, [`crate::automations`]).

use serde_json::{Map, Value, json};
use windowed::Record;
use windowed::window::Column;

use crate::{Collection, Field};

/// A column as reading in order takes it.
pub fn column(field: &Field) -> Column {
    Column { name: field.name.clone(), kind: field.kind.clone(), of: field.of.clone(), stamp: false }
}

/// The columns of `table` a view is read by: its fields, then what every
/// row has and nobody writes (`kernel::stamped`), but where a field is
/// called the same, which is the table's.
pub fn columns_of(table: &Collection) -> Vec<Column> {
    let mut columns: Vec<Column> = table.fields.iter().map(column).collect();
    for stamp in kernel::stamped::STAMPED {
        if table.field(stamp.name).is_none() {
            columns.push(Column::stamp(stamp));
        }
    }
    columns
}

/// What a row holds, with what it has that nobody writes beside: what a
/// view's rules read of a row in hand.
pub fn stamped(table: &Collection, record: &Record) -> Map<String, Value> {
    let mut data = record.data.clone();
    let has = [
        ("created", json!(record.created)),
        ("created_by", json!(record.created_by)),
        ("edited", json!(record.edited)),
        ("edited_by", json!(record.edited_by)),
    ];
    for (name, value) in has {
        if table.field(name).is_none() {
            data.insert(name.to_string(), value);
        }
    }
    data
}
