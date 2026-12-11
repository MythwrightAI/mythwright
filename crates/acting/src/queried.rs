//! A view's filter written as a line, in the syntax people know from issue trackers' search (card 36):
//! read against a table as whoever asks (`typed::queried`), what its words name found as they may read it (a kind by
//! its title, a release by its name, a card by its id or title, a person by their handle or email), and held at once
//! with the view a window is read of: its conditions after the view's own, as the reader's unsaved changes to the view
//! are (`Asked::drafted`), and its words with what is searched for (`typed::queried::held_with`). What every door reads
//! a line through: `GET …/rows?q=`, which `mw board <project> --query` and a view's search in the client ask. It is
//! here and not in `studio` for that crate's ceiling: it only asks the studio what a reader may read.

use std::collections::BTreeMap;

use kernel::{Principal, Result};
use serde_json::Value;
use studio::Studio;
use studio::window::Asked;
use typed::fields::Field;
use typed::queried::{Table, held_with, read, said};

/// `line` read against `table` of `project` as `by` reads it, and held at once with what `asked` asks of it: what was
/// read, as it is answered beside the rows.
pub async fn queried(
    studio: &Studio,
    (project, table): (&str, &str),
    line: &str,
    asked: &mut Asked,
    by: &Principal,
) -> Result<Value> {
    let table = studio.records.readable_table(project, table, by).await?;
    let done = (table.name == studio::board::BOARD)
        .then(|| typed::boarded::columns_of(&table).last().cloned())
        .flatten();
    let me = by.actor();
    // Read once to learn which words name something, then again with what each names.
    let asked_of = {
        let asks = std::cell::RefCell::new(Vec::new());
        let asking = |field: &Field, word: &str| {
            asks.borrow_mut().push((field.clone(), word.to_string()));
            None
        };
        read(line, &Table { fields: &table.fields, done: done.as_deref(), named: &asking });
        asks.into_inner()
    };
    let mut known = BTreeMap::new();
    for (field, word) in asked_of {
        if let Some(found) = named(studio, project, &field, &word, by).await? {
            known.insert((field.name.clone(), word), found);
        }
    }
    let named = |field: &Field, word: &str| known.get(&(field.name.clone(), word.to_string())).cloned();
    let was = read(line, &Table { fields: &table.fields, done: done.as_deref(), named: &named });
    held_with(&table, &was, asked, &me);
    Ok(said(&was))
}

/// What `word` names of `field`: a person by their handle or email (else an agent by its name), or a row of the table
/// the field names, by its id or what it is called, where `by` may read that table.
async fn named(
    studio: &Studio,
    project: &str,
    field: &Field,
    word: &str,
    by: &Principal,
) -> Result<Option<String>> {
    if field.kind == "actor" {
        let accounts = studio.identity.accounts().await?;
        return Ok(Some(
            people::handle::assignee(word, &[], &accounts).unwrap_or_else(|_| format!("agent:{word}")),
        ));
    }
    let Some(of) = field.of.first() else { return Ok(None) };
    let Ok(Some(rows)) = studio.collections.find(project, of).await else { return Ok(None) };
    if rows.open_to(by).is_err() || rows.may_read(by).is_err() {
        return Ok(None);
    }
    let lower = word.to_lowercase();
    let called = |row: &studio::collections::Record| {
        row.id == word
            || row
                .data
                .get("title")
                .and_then(Value::as_str)
                .is_some_and(|title| title.trim().to_lowercase() == lower)
    };
    Ok(studio.collections.records(&rows).await?.into_iter().find(called).map(|row| row.id))
}
