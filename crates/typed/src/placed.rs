//! Where a table's columns stand among each other, as people put them
//! (card 1138): one order for the table, kept with it for everybody, as
//! Notion keeps a database's properties in one order. It is how the table
//! is looked at and gives nothing, as a column's label is.
//!
//! The order is the table's list of fields itself: moved, the list is
//! written in its new order, and every reader (the client's properties,
//! a row's form, a view that says no order of its own, `mw`) has it so.
//! What is chosen is also kept by name (`Shown::order_chosen`), so that a
//! declaration said again, which writes its fields in the order it
//! declares them (card 1057), stands in the order chosen instead
//! ([`arranged`], asked in the write that keeps the declaration,
//! `studio::added::carry`). A table nobody put in order keeps nothing,
//! and stands as it is declared.

use kernel::{Error, Result};
use serde_json::Value;

use crate::Collection;
use crate::chosen::no_field;
use crate::fields::Field;

/// Where a column is put.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Spot {
    /// Before every other.
    First,
    /// After every other.
    Last,
    /// Just after the column of this name.
    After(String),
}

/// A column put somewhere: where, and among which order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placed {
    pub to: Spot,
    /// The table's columns by name as they stand for whoever put it
    /// there, which is what `to` is said of: a client shows a table no
    /// one put in order otherwise than it is kept. Nothing, for the order
    /// as it is kept.
    pub standing: Vec<String>,
}

/// Whether a change asked of a column (`PATCH …/fields/{field}`) puts it
/// somewhere: it says `after`, `first` or `last`.
pub fn asks(body: &Value) -> bool {
    ["after", "first", "last"].iter().any(|key| body.get(key).is_some())
}

/// Where a change asked of a column puts it: `after` a column, `first`
/// or `last` (each `true`), one of them; with `standing`, the order it is
/// said of.
pub fn read(body: &Value) -> Result<Placed> {
    let said: Vec<&str> =
        ["after", "first", "last"].into_iter().filter(|key| body.get(key).is_some()).collect();
    let to = match said.as_slice() {
        ["after"] if body["after"].as_str().is_some_and(|after| !after.trim().is_empty()) => {
            Spot::After(body["after"].as_str().unwrap_or_default().trim().to_string())
        }
        ["first"] if body["first"] == Value::Bool(true) => Spot::First,
        ["last"] if body["last"] == Value::Bool(true) => Spot::Last,
        _ => {
            return Err(Error::invalid(
                "say where the column stands, one way: `after` (the column it stands just after, by name), \
                 `first: true` or `last: true`",
            ));
        }
    };
    let standing = match body.get("standing") {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::Array(names)) => names
            .iter()
            .map(|name| name.as_str().map(str::to_string))
            .collect::<Option<Vec<_>>>()
            .ok_or_else(|| {
                Error::invalid("`standing` is the table's columns by name, in the order they stand for you")
            })?,
        Some(_) => {
            return Err(Error::invalid(
                "`standing` is the table's columns by name, in the order they stand for you",
            ));
        }
    };
    Ok(Placed { to, standing })
}

/// `fields` in the order `chosen` names them: what it names first, as it
/// names them, each once; and each it does not name (a field declared
/// since, a column added) just after the field that stood before it in
/// `fields`, or first where none did. Nothing chosen leaves them as they are.
pub fn arranged(fields: Vec<Field>, chosen: &[String]) -> Vec<Field> {
    if chosen.is_empty() {
        return fields;
    }
    let mut placed: Vec<Field> = Vec::with_capacity(fields.len());
    for name in chosen {
        if placed.iter().any(|field| &field.name == name) {
            continue;
        }
        if let Some(field) = fields.iter().find(|field| &field.name == name) {
            placed.push(field.clone());
        }
    }
    let mut before: Option<String> = None;
    for field in fields {
        if !placed.iter().any(|one| one.name == field.name) {
            let at = before.as_ref().and_then(|name| placed.iter().position(|one| &one.name == name));
            placed.insert(at.map_or(0, |at| at + 1), field.clone());
        }
        before = Some(field.name);
    }
    placed
}

/// Puts the column `field` of `table` where `placed` says, among the
/// order it is said of, and keeps that order as the table's chosen one.
pub fn place(table: &mut Collection, field: &str, placed: &Placed) -> Result<()> {
    if table.field(field).is_none() {
        return Err(no_field(table, field));
    }
    if let Spot::After(after) = &placed.to {
        if after == field {
            return Err(Error::invalid(format!("`{field}` cannot stand after itself: name another column")));
        }
        if table.field(after).is_none() {
            return Err(no_field(table, after));
        }
    }
    let mut order = arranged(std::mem::take(&mut table.fields), &placed.standing);
    let at = order.iter().position(|one| one.name == field).unwrap_or_default();
    let moved = order.remove(at);
    let to = match &placed.to {
        Spot::First => 0,
        Spot::Last => order.len(),
        Spot::After(after) => {
            order.iter().position(|one| &one.name == after).map_or(order.len(), |at| at + 1)
        }
    };
    order.insert(to, moved);
    table.fields = order;
    table.shown.order_chosen = table.fields.iter().map(|one| one.name.clone()).collect();
    Ok(())
}

/// Holds what is chosen of a table's order to its fields as they now
/// are, once a column came or went: whether that changed it. A table
/// nobody put in order is left so.
pub fn kept_up(table: &mut Collection) -> bool {
    if table.shown.order_chosen.is_empty() {
        return false;
    }
    let names: Vec<String> = table.fields.iter().map(|one| one.name.clone()).collect();
    if names == table.shown.order_chosen {
        return false;
    }
    table.shown.order_chosen = names;
    true
}
