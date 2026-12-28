//! The cells of a row that name a blueprint which is begun as the row's time comes: a trigger's pipeline, what a
//! stage reviews, merges and routes by, what a segment does, what an agent activates, what judges an a/b test and
//! what shapes a contract's rows. What a name with its version finds is asked of whoever writes it, as it is written
//! (`studio`'s `Collections::may_begin`): the row is begun later by the factory, which asks nobody.

use kernel::text::display;
use serde_json::{Map, Value};

use crate::Collection;
use crate::contract;

/// What a field that says it offers the project's blueprints says (`offers`).
const OFFERS: &str = "blueprints";
/// The area a list's words are held under where each is a blueprint applied (`takes: { each: run }`).
const RUN: &str = "run";
/// The cells of the tables the program ships that name one and declare neither.
const CELLS: &[(&str, &[&str])] = &[
    ("stages", &["does", "review", "proposal", "merges", "routes"]),
    ("segments", &["does", "ready"]),
    ("agents", &["activates"]),
    ("triggers", &["pipeline"]),
    ("contests", &["judging"]),
];

/// Each blueprint named with its version that `data` newly says, with the cell it is in: in what `was` holds what
/// each changed cell held before, a cell left as it is, and a name its cell had already, are not new.
pub fn versions(
    collection: &Collection,
    data: &Map<String, Value>,
    was: Option<&Map<String, Value>>,
) -> Vec<(String, String)> {
    let mut found = Vec::new();
    for cell in cells(collection) {
        let had = match was {
            None => Vec::new(),
            Some(was) => match was.get(cell) {
                Some(held) => named(collection, cell, held),
                None => continue,
            },
        };
        let now = data.get(cell).map(|value| named(collection, cell, value)).unwrap_or_default();
        let new = now.into_iter().filter(|name| behaviour::split(name).is_some() && !had.contains(name));
        found.extend(new.map(|name| (cell.to_string(), name)));
    }
    found
}

/// The cells of `collection` that name one.
fn cells(collection: &Collection) -> Vec<&str> {
    let ships = CELLS.iter().find(|(table, _)| *table == collection.name).map_or(&[][..], |(_, cells)| cells);
    let says = |field: &&crate::fields::Field| {
        let held = field.takes_named.as_ref().is_some_and(|named| named.area == RUN);
        let fills = collection.model.as_deref() == Some(contract::MODEL) && field.name == contract::CONTRACT;
        held || fills
            || field.described.offers.as_deref() == Some(OFFERS)
            || ships.contains(&field.name.as_str())
    };
    collection.fields.iter().filter(says).map(|field| field.name.as_str()).collect()
}

/// The names `value` says in `cell`: each of a list, or the one that shapes a contract's rows.
fn named(collection: &Collection, cell: &str, value: &Value) -> Vec<String> {
    if collection.model.as_deref() == Some(contract::MODEL) && cell == contract::CONTRACT {
        let shape = contract::read(value.as_str().unwrap_or_default()).ok().and_then(|read| read.shape);
        return shape.map(|shape| shape.blueprint).into_iter().collect();
    }
    let words = match value {
        Value::Null => Vec::new(),
        Value::Array(each) => each.iter().map(display).collect(),
        one => display(one).split(',').map(str::to_string).collect(),
    };
    words.into_iter().map(|word| word.trim().to_string()).filter(|word| !word.is_empty()).collect()
}
