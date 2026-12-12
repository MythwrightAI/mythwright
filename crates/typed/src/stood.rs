//! What a cell took, asked again while the record says it (`stands`).
//!
//! A field that says what giving it a value takes is asked that of
//! whoever gives it the value, once. Where what reads the record acts
//! with more authority than whoever may write it, that is not enough: an
//! agent's row that its owner left with no wall is brought up with no
//! wall whoever then changes what it is told or how many there are of
//! it, and those cells take nothing. So a field may say that what it took
//! stands: while the record says that value, adding the record or
//! changing any cell of it takes it, checked against the record as it is
//! to be written. A write that also sets the cell to a value that takes
//! nothing is whoever's may write the record. A list that says
//! `takes: each` stands by itself, and says nothing more by `stands`.

use std::collections::BTreeMap;

use kernel::{Error, Principal, Result};
use serde_json::{Map, Value};

use crate::Collection;
use crate::fields::Field;
use crate::takes::{Takes, listed};

/// Reads `stands` of the field `name`, said or not: refused of a field
/// that says nothing it takes, which it would guard with nothing.
pub fn read(
    name: &str,
    said: bool,
    takes_each: bool,
    takes: &Takes,
    (takes_of, named): (&BTreeMap<String, Takes>, &Option<crate::named::Named>),
) -> Result<bool> {
    if said && !takes_each && takes.is_empty() && takes_of.is_empty() && named.is_none() {
        return Err(Error::invalid(format!(
            "the field `{name}` says `stands`, which is for a field that says what giving it a value takes, so \
             that what it took is asked of whoever changes the record while it says so: say that too, as in \
             `takes: {{ off: shell }}`, or leave `stands` out"
        )));
    }
    Ok(said && !takes_each)
}

/// Whether a cell says nothing: no value, words with nothing in them, or
/// an empty list.
fn nothing(value: &Value) -> bool {
    crate::fields::nothing(value) || value.as_array().is_some_and(Vec::is_empty)
}

impl Field {
    /// The scopes what this cell says takes while it says it, where it
    /// stands: those of any value where it says anything, and those of
    /// the value it says, and of a list whose words each take a scope, those
    /// its words take. None where it does not stand or says nothing.
    pub fn standing(&self, value: Option<&Value>) -> Vec<String> {
        let Some(value) = value.filter(|value| self.stands && !nothing(value)) else { return Vec::new() };
        let written = kernel::text::display(value);
        let named = self.takes_named.iter().flat_map(|named| named.scopes(value, &self.unsaid));
        let mut scopes: Vec<String> = Vec::new();
        let all =
            self.takes.scopes().iter().chain(self.takes_for(&written).map(Takes::scopes).unwrap_or_default());
        for scope in all.cloned().chain(named) {
            if !scopes.contains(&scope) {
                scopes.push(scope);
            }
        }
        scopes
    }
}

/// Refuses unless `by` holds what each standing cell of `record`, as it
/// is to be written, took.
pub fn held(collection: &Collection, record: &Map<String, Value>, by: &Principal) -> Result<()> {
    for field in collection.fields.iter().filter(|field| field.stands) {
        let value = record.get(&field.name);
        let standing = field.standing(value);
        let lacking: Vec<&str> = standing.iter().map(String::as_str).filter(|scope| !by.can(scope)).collect();
        if lacking.is_empty() {
            continue;
        }
        let written = value.map(kernel::text::display).unwrap_or_default();
        let says = if field.takes_for(&written).is_some() {
            format!("says `{written}`")
        } else {
            "says anything".to_string()
        };
        return Err(Error::denied(format!(
            "a record of `{}` whose `{}` {says} is changed only by whoever holds {}, which {} does not: what \
             that cell takes stands while it says so",
            collection.name,
            field.name,
            listed(lacking),
            by.name
        )));
    }
    Ok(())
}

/// Refuses a field that stood being declared again as `now`, so that it
/// does not, by one who does not hold each scope it took: whoever holds
/// those could change every record anyway, and whoever does not would
/// then have what the cell let act for them.
pub fn still_standing(table: &str, was: &Field, now: Option<&Field>, by: &Principal) -> Result<()> {
    if !was.stands || now.is_some_and(|now| now.stands) {
        return Ok(());
    }
    let every = was.takes_named.as_ref().map(crate::named::Named::every).unwrap_or_default();
    let mut took: Vec<&str> = was.takes.scopes().iter().map(String::as_str).collect();
    for scope in was.takes_of.values().flat_map(Takes::scopes).chain(&every) {
        if !took.contains(&scope.as_str()) {
            took.push(scope);
        }
    }
    let lacking: Vec<&str> = took.iter().copied().filter(|scope| !by.can(scope)).collect();
    if lacking.is_empty() {
        return Ok(());
    }
    Err(Error::denied(format!(
        "what `{}` of `{table}` takes stands while a record says it, and declaring `{table}` again so that it \
         does not takes holding {}, which {} does not hold",
        was.name,
        listed(lacking),
        by.name
    )))
}

/// Refuses a list whose words each took a scope (`takes: { each: run }`) being declared again so that they take
/// less, or another, by one who does not hold every scope they could take: its whole area (`run`, which applying
/// any blueprint holds) and what each word that stands for others took. Whoever holds that could write any of
/// them anyway; whoever does not would have what writing one lets act for them.
pub fn still_named(table: &str, was: &Field, now: Option<&Field>, by: &Principal) -> Result<()> {
    let Some(named) = &was.takes_named else { return Ok(()) };
    if now.is_some_and(|now| now.takes_named.as_ref() == Some(named) && now.unsaid == was.unsaid) {
        return Ok(());
    }
    let every = named.every();
    let lacking: Vec<&str> = every.iter().map(String::as_str).filter(|scope| !by.can(scope)).collect();
    if lacking.is_empty() {
        return Ok(());
    }
    Err(Error::denied(format!(
        "each word written into `{}` of `{table}` takes a scope of its own, and declaring `{table}` again so that \
         it does not, or takes others, takes holding {}, which {} does not hold",
        was.name,
        listed(lacking),
        by.name
    )))
}
