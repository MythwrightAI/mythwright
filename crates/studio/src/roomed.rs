//! Room made for a field a model comes to have, where somebody added a
//! column of that name before it did (card 905, B3: the topics table's
//! `home`, which a column labelled "Home" is also called).
//!
//! A model's field is given to a table that has none of its name as the
//! table is read (`Model::complete`), so a column added under that name
//! before would be taken for the model's: what people wrote in it would be
//! refused to them and read as the model's. So, before the model's keeper
//! first reads the field, such a column is called the next free name, in
//! one write: its place among the fields, every view that names it, every
//! row's cell, and where it goes when a row is given back from the Trash
//! (`RENAMED`, read by `Collections::restore_record`). Its label stays as
//! people wrote it, so they see the column they made.

use journal::optional;
use kernel::added as plain;
use kernel::{Principal, Result, Source};
use rusqlite::params;
use serde_json::{Value, json};

use crate::collections::{COLLECTION, Collection, Collections, Store, missing, read_collection};

/// Where each column called something else to make room for a model's field is kept: by
/// `<project>/<table>/<the model's field>`, the name it was given.
pub const RENAMED: &str = "records.renamed";

/// The key of a model's field of `collection` in [`RENAMED`].
pub fn renamed_key(collection: &Collection, field: &str) -> String {
    format!("{}/{}/{field}", collection.project, collection.name)
}

impl Collections {
    /// Calls each column somebody added to `table` under the name of a field its model now has (`fields`) the next
    /// free name, as the module says; nothing where there is none. The new name of each, by the model's field.
    pub async fn room_for(&self, table: &Collection, fields: &[&str]) -> Result<Vec<(String, String)>> {
        let clashing: Vec<String> = table
            .fields
            .iter()
            .filter(|field| field.added && fields.contains(&field.name.as_str()))
            .map(|field| field.name.clone())
            .collect();
        if clashing.is_empty() || table.store != Store::Local {
            return Ok(Vec::new());
        }
        let now = self.factory().now_ms();
        let (project, name) = (table.project.clone(), table.name.clone());
        let keys: Vec<String> = clashing.iter().map(|field| renamed_key(table, field)).collect();
        let counting = self.counted.writing(&table.project, &table.name);
        let written = self.rows(&table.project).write(move |writing| {
            let transaction = writing.transaction();
            let read = transaction.query_row(
                &format!("SELECT {COLLECTION} FROM collections WHERE project = ?1 AND name = ?2"),
                [&project, &name],
                read_collection,
            );
            let Some(mut table) = optional(read)? else { return Ok(Err(missing(&project, &name))) };
            let mut done = Vec::new();
            for (from, key) in clashing.iter().zip(&keys) {
                // Read again inside the write: one already called something else is passed over.
                if !table.fields.iter().any(|field| field.added && &field.name == from) {
                    continue;
                }
                let names: Vec<&str> = table.fields.iter().map(|field| field.name.as_str()).collect();
                let mut taken = names.clone();
                taken.push(from);
                let to = plain::free(from, &taken);
                for field in table.fields.iter_mut().filter(|field| field.added && &field.name == from) {
                    if field.label_chosen.is_none() {
                        field.label_chosen = Some(plain::reads(from));
                    }
                    field.name = to.clone();
                }
                let mut views = serde_json::to_value(&table.views).unwrap_or(Value::Null);
                ::typed::views::renamed_in(&mut views, from, &to);
                table.views = serde_json::from_value(views).unwrap_or_else(|_| table.views.clone());
                let (old, new) = (format!("$.\"{from}\""), format!("$.\"{to}\""));
                transaction.execute(
                    "UPDATE records SET data = json_remove(json_set(data, ?4, json_extract(data, ?3)), ?3)
                     WHERE project = ?1 AND collection = ?2 AND json_type(data, ?3) IS NOT NULL",
                    params![project, name, old, new],
                )?;
                transaction.execute_batch(&windowed::window::statements::dropped(&project, &name, from))?;
                writing.keep(crate::roomed::RENAMED, key, &json!(to))?;
                done.push((from.clone(), to));
            }
            table.updated = now;
            let transaction = writing.transaction();
            transaction.execute(
                "UPDATE collections SET fields = ?3, views = ?4, updated = ?5 WHERE project = ?1 AND name = ?2",
                params![
                    project,
                    name,
                    serde_json::to_string(&table.fields).unwrap_or_default(),
                    serde_json::to_string(&table.views).unwrap_or_default(),
                    now
                ],
            )?;
            let source = Source::actor(Principal::system().actor()).taking(table.reads.as_deref());
            for (from, to) in &done {
                let said = json!({ "project": project, "name": name, "field": to, "did": "renamed", "was": from });
                writing.say("collection.fields", source.clone(), said)?;
            }
            Ok(Ok(done))
        });
        let written = written.await;
        counting.moved(Some(0));
        let done = written?.0?;
        for (from, _) in &done {
            self.indexes.forget(&table.project, &table.name, Some(from));
        }
        Ok(done)
    }
}
