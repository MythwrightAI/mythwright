//! A file kept in sync (smart connect, a keyed sync): the key a floor
//! contract guesses a row is known by ([`kept_in_sync`]); whether the
//! file's shape changed since its contract was approved, a sentence each
//! for what did ([`reshaped`]: a column new, gone, or holding another
//! kind); the next version of a contract such a change comes to with no
//! agent ([`next`]); and what an agent's or a person's next version must
//! be ([`for_next`]): the same pipeline, table and key, its fields of the
//! kinds the table has them.
//!
//! Plain values, with their cases in the studio suite (`synced.rs`).

use crate::contract::{Contract, Filled};
use crate::guessed::{Column, Read, field_name};

/// The words a column is likely to be known by, as its name ends.
const KNOWN_BY: [&str; 5] = ["id", "key", "email", "code", "number"];

/// `floor` kept in sync with the file `read`: read again each time somebody
/// asks, each row known by the first column that every row says and no two
/// share (one named as a key is, `id` or `email`, before any other).
pub fn kept_in_sync(mut floor: Contract, read: &Read) -> Contract {
    floor.sync.when = "asked".into();
    let unique = |column: &&Column| {
        read.rows > 0
            && column.filled == read.rows
            && column.distinct == read.rows
            && ["text", "number"].contains(&column.guess.kind.as_str())
    };
    let named = |column: &&Column| {
        let name = column.name.to_ascii_lowercase();
        KNOWN_BY
            .iter()
            .any(|word| name == *word || name.ends_with(&format!("_{word}")) || name.ends_with(word))
    };
    let column = read.columns.iter().filter(unique).find(named).or_else(|| read.columns.iter().find(unique));
    if let Some(column) = column
        && let Some(field) = floor.fields.iter().find(|field| field.from == column.name)
    {
        floor.sync.key = field.to.clone();
    }
    floor
}

/// A kind as a change of shape is told by: a few values said often are words still.
fn family(kind: &str) -> &str {
    match kind {
        "choice" => "text",
        kind => kind,
    }
}

/// Whether a field of `kind` takes what a column guessed `guessed` holds:
/// words, a list or a record take anything (a choice's value it does not
/// offer is left out, a value at a time); a number, a flag or a day only
/// its own.
fn takes(kind: &str, guessed: &str) -> bool {
    match kind {
        "number" | "flag" | "date" => kind == guessed,
        _ => true,
    }
}

/// Whether the column `now` holds another kind than it did (`before`), one
/// the field `field` that reads it does not take: a guess from more values,
/// or other ones, that the field still takes is no change of shape.
fn kind_changed(field: &Filled, before: &Column, now: &Column) -> bool {
    now.filled > 0
        && family(&before.guess.kind) != family(&now.guess.kind)
        && !takes(&field.kind, &now.guess.kind)
}

fn an(kind: &str) -> String {
    match kind {
        "text" => "text".into(),
        kind if kind.starts_with(['a', 'e', 'i', 'o', 'u']) => format!("an {kind}"),
        kind => format!("a {kind}"),
    }
}

/// What changed of a file's shape from `before` (its columns as the
/// contract in force, `contract`, was approved with them) to `now`: a
/// sentence each, in the order its columns come; nothing where it is the
/// same shape. A column is said to hold another kind, or to be written
/// another way, only where a field of the contract reads it and no longer
/// takes it as it is; one that says nothing now holds no kind to tell.
pub fn reshaped(before: &[Column], now: &[Column], contract: &Contract) -> Vec<String> {
    let mut said = Vec::new();
    for column in now {
        let Some(was) = before.iter().find(|one| one.name == column.name) else {
            said.push(format!("The column `{}` is new.", column.name));
            continue;
        };
        let read =
            contract.fields.iter().filter(|field| field.from.split('.').next() == Some(column.name.as_str()));
        for field in read {
            if kind_changed(field, was, column) {
                said.push(format!(
                    "The column `{}` held {} and now holds {}.",
                    column.name,
                    an(&was.guess.kind),
                    an(&column.guess.kind)
                ));
                break;
            }
            let written = !field.change.is_empty() && field.change == was.guess.change;
            if column.filled > 0 && written && was.guess.change != column.guess.change {
                said.push(format!(
                    "The column `{}` is written another way (`{}`, where it was `{}`).",
                    column.name, column.guess.change, was.guess.change
                ));
                break;
            }
        }
    }
    for column in before.iter().filter(|was| !now.iter().any(|one| one.name == was.name)) {
        said.push(format!("The column `{}` is gone.", column.name));
    }
    said
}

/// The next version of `was` for the file as it is `read` now, its
/// columns having been `before`, with no agent: a field of a column gone
/// is left out (the table keeps it, and what its rows say); one of a
/// column that holds another kind now is written to a new field of that
/// kind; a new column is a new field. `taken` is what the table's fields
/// are called already, which no new field is.
pub fn next(was: &Contract, before: &[Column], read: &Read, taken: &[String]) -> Contract {
    let mut taken: Vec<String> = taken.to_vec();
    taken.extend(was.fields.iter().map(|field| field.to.clone()));
    let mut fields = Vec::new();
    for field in &was.fields {
        let top = field.from.split('.').next().unwrap_or_default();
        let Some(column) = read.columns.iter().find(|one| one.name == field.from || one.name == top) else {
            continue;
        };
        let old = before.iter().find(|one| one.name == column.name);
        if !old.is_some_and(|old| kind_changed(field, old, column)) || field.to == was.sync.key {
            let mut kept = field.clone();
            // Its days written another way, where it read them as the guess did.
            if old.is_some_and(|old| {
                old.guess.change == field.change && old.guess.change != column.guess.change
            }) {
                kept.change = column.guess.change.clone();
            }
            fields.push(kept);
            continue;
        }
        let at = read.columns.iter().position(|one| one.name == column.name).unwrap_or(0);
        let to = field_name(&format!("{}_{}", column.name, column.guess.kind), at, &taken);
        taken.push(to.clone());
        fields.push(filled(column, to));
    }
    for (at, column) in read.columns.iter().enumerate() {
        if before.iter().any(|one| one.name == column.name)
            || was.fields.iter().any(|field| field.from.split('.').next() == Some(column.name.as_str()))
        {
            continue;
        }
        let to = field_name(&column.name, at, &taken);
        taken.push(to.clone());
        fields.push(filled(column, to));
    }
    Contract { fields, ..was.clone() }
}

fn filled(column: &Column, to: String) -> Filled {
    Filled {
        from: column.name.clone(),
        to,
        kind: column.guess.kind.clone(),
        of: column.guess.of.clone(),
        change: column.guess.change.clone(),
        colours: Default::default(),
    }
}

/// Why `contract` cannot be the next version of `was` for the file as it
/// is `read` now, the table it fills having `fields`: another pipeline,
/// table, key or time to sync, a source not the file's as read, a column
/// the file has not got, or a field the table has of another kind. A
/// sentence each; nothing where it can.
pub fn for_next(contract: &Contract, was: &Contract, read: &Read, fields: &[crate::Field]) -> Vec<String> {
    let mut wrong = Vec::new();
    if contract.name != was.name {
        wrong.push(format!(
            "it is the next version of {}, and is called so still: `name = \"{}\"`",
            was.name, was.name
        ));
    }
    if kernel::text::slug(&contract.fills) != kernel::text::slug(&was.fills) {
        wrong.push(format!("it fills `{}` still: `fills = \"{}\"`", was.fills, was.fills));
    }
    if contract.sync.key != was.sync.key {
        wrong.push(format!(
            "a row is known by `{}` still, which every row of the table is found by: `[sync] key = \"{}\"`",
            was.sync.key, was.sync.key
        ));
    }
    if contract.sync.when != was.sync.when {
        wrong.push(format!("it is synced as it was: `[sync] when = \"{}\"`", was.sync.when));
    }
    if contract.source != read.source() {
        wrong.push(format!(
            "its `[source]` is the file as it was read, and stays so: kind \"file\", path \"{}\", format \"{}\"",
            read.path, read.format
        ));
    }
    let columns: Vec<&str> = read.columns.iter().map(|column| column.name.as_str()).collect();
    for field in &contract.fields {
        let top = field.from.split('.').next().unwrap_or_default();
        if !columns.contains(&field.from.as_str()) && !columns.contains(&top) {
            wrong.push(format!(
                "the field `{}` is read from `{}`, which is no column of the file",
                field.to, field.from
            ));
        }
        if let Some(one) = fields.iter().find(|one| one.name == field.to)
            && one.kind != field.kind
        {
            wrong.push(format!(
                "`{}` of `{}` is {}, and the contract says {}: write it to a new field",
                field.to,
                was.fills,
                an(&one.kind),
                an(&field.kind)
            ));
        }
    }
    wrong
}
