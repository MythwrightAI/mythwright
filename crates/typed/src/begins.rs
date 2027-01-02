//! The cells of a row that name a blueprint which is begun as the row's time comes: a trigger's pipeline, what a
//! stage reviews, merges and routes by, what a segment does, what an agent activates, what judges an a/b test and
//! what shapes a contract's rows. What a name with its version finds is asked of whoever writes it, as it is written
//! (`studio`'s `Collections::may_begin`): the row is begun later by the factory, which asks nobody.

use behaviour::naming::WITH;
use serde_json::{Map, Value};

use crate::Collection;
use crate::contract;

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

/// A blueprint a row names and hands settings of its own.
#[derive(Clone, Debug, PartialEq)]
pub struct Handed {
    /// The blueprint, with its version where one is said.
    pub name: String,
    /// What the row hands it (`with`, or what a contract's `shape` says).
    pub with: Map<String, Value>,
    /// What the row handed it before, where it named it already.
    pub had: Option<Map<String, Value>>,
}

/// Each blueprint a row names and hands settings of its own, where the cell that names it or what it is handed is
/// newly said: such a setting may name a version too, which is begun with it. `data` is the whole row, and `was` holds
/// what each changed cell held before.
pub fn handed(
    collection: &Collection,
    data: &Map<String, Value>,
    was: Option<&Map<String, Value>>,
) -> Vec<Handed> {
    let mut found = Vec::new();
    for cell in cells(collection) {
        let newly = |cell: &str| was.is_none_or(|was| was.contains_key(cell));
        if !newly(cell) && (fills(collection, cell) || !newly(WITH)) {
            continue;
        }
        let had = was.map(|was| {
            let before = |cell: &str| was.get(cell).or_else(|| data.get(cell));
            hands(collection, cell, before(cell), before(WITH))
        });
        let now = hands(collection, cell, data.get(cell), data.get(WITH));
        for (name, with) in now.into_iter().filter(|(_, with)| !with.is_empty()) {
            let had = had.iter().flatten().find(|(had, _)| *had == name).map(|(_, with)| with.clone());
            found.push(Handed { name, with, had });
        }
    }
    found
}

/// Each blueprint `value` names in `cell`, with what it is handed: what its `shape` says in a contract, else what
/// `with`, the row's own, does.
fn hands(
    collection: &Collection,
    cell: &str,
    value: Option<&Value>,
    with: Option<&Value>,
) -> Vec<(String, Map<String, Value>)> {
    let value = value.unwrap_or(&Value::Null);
    if fills(collection, cell) {
        return shape_of(value).map(|shape| (shape.blueprint, shape.with)).into_iter().collect();
    }
    let with = behaviour::naming::handed(with.unwrap_or(&Value::Null));
    named(collection, cell, value).into_iter().map(|name| (name, with.clone())).collect()
}

/// Whether `cell` holds a contract, which names what shapes its rows.
fn fills(collection: &Collection, cell: &str) -> bool {
    collection.model.as_deref() == Some(contract::MODEL) && cell == contract::CONTRACT
}

/// What shapes the rows of the contract `value` is.
fn shape_of(value: &Value) -> Option<contract::Shape> {
    contract::read(value.as_str().unwrap_or_default()).ok().and_then(|read| read.shape)
}

/// Whether a row of `collection` may name one at all.
pub fn names_some(collection: &Collection) -> bool {
    !cells(collection).is_empty()
}

/// The cells of `collection` that name one.
fn cells(collection: &Collection) -> Vec<&str> {
    let ships = CELLS.iter().find(|(table, _)| *table == collection.name).map_or(&[][..], |(_, cells)| cells);
    let says = |field: &&crate::fields::Field| {
        let held = field.takes_named.as_ref().is_some_and(|named| named.area == RUN);
        held || fills(collection, &field.name)
            || field.described.offers.as_deref() == Some(behaviour::BLUEPRINTS)
            || ships.contains(&field.name.as_str())
    };
    collection.fields.iter().filter(says).map(|field| field.name.as_str()).collect()
}

/// The names `value` says in `cell`: each of a list, or the one that shapes a contract's rows.
fn named(collection: &Collection, cell: &str, value: &Value) -> Vec<String> {
    if fills(collection, cell) {
        return shape_of(value).map(|shape| shape.blueprint).into_iter().collect();
    }
    behaviour::names_in(value)
}
