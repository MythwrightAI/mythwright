//! A table given the fields what declares it now says and it lacks.
//!
//! A table keeps the fields it was declared with. A project made by an
//! earlier version keeps its fleet's tables as that version declared
//! them, and a field the behaviour has declared since is not there: a
//! row naming it is refused, though the behaviour that reads the row
//! now goes by it. Declaring the table again (`collection.ensure`) would
//! add it, and would also say again everything else the table is, over
//! what a person may have made of it. Growing it does only the first
//! part: each field it lacks by name is added, with what the declaration
//! says of it (its kind, what it offers, what writing it takes), and
//! nothing that is there is changed or taken away: not a row, not a
//! value, not a view, not a field a person added or retyped or called
//! something else. A field of a name the table has already, whoever made
//! it, is left as it is.
//!
//! The fields, what is said of them (`collection.grown`) and a note that
//! is owed to whoever reads the project ([`OWED`]) are one write of the
//! journal that keeps the table: stopped anywhere, all three are kept or
//! none is, and a table that lacks nothing is no write and says nothing.

use journal::optional;
use kernel::{Principal, Result, Source};
use rusqlite::params;
use serde_json::{Value, json};

use crate::collections::{Collections, Field, Spec};

/// What is owed to be said of a table that was grown, by project and
/// table (`<project>/<table>`), kept in the journal that keeps the
/// table with the write that grew it: whoever says it where the project
/// reports takes it away once said.
pub const OWED: &str = "collection.grown.owed";

/// The key [`OWED`] keeps a table under.
pub fn owed_key(project: &str, name: &str) -> String {
    format!("{project}/{name}")
}

impl Collections {
    /// Gives `project`'s table `name` each field of `declared` (the
    /// fields as `collection.ensure` takes them) that it has none of that
    /// name: the names of those it was given, none where it lacked
    /// nothing or there is no such table. `by` is what declares the
    /// table, as it is said. Each field is read and checked as declaring
    /// it would check it; one the table cannot take refuses the whole.
    pub async fn grow(&self, project: &str, name: &str, declared: &Value, by: &str) -> Result<Vec<String>> {
        let Some(table) = self.find(project, name).await? else { return Ok(Vec::new()) };
        let mut fields = Spec::read(declared, &Value::Null, None)?.fields;
        if let Some(model) = crate::models::of(name, table.model.as_deref())? {
            fields = model.hold(name, fields)?;
        }
        // What the row says, and not what it is read as: a model's field
        // the row does not say is there when it is read, with nothing of
        // what its declaration says of it beside its kind.
        let (at, called) = (project.to_string(), name.to_string());
        let written = self.rows(project).db().call(move |connection| said(connection, &at, &called)).await?;
        let Some((written, _)) = written else { return Ok(Vec::new()) };
        let lacking: Vec<Field> = fields
            .into_iter()
            .filter(|field| !field.added && !written.iter().any(|kept| kept.name == field.name))
            .collect();
        if lacking.is_empty() {
            return Ok(Vec::new());
        }
        self.pointing(project, name, &lacking).await?;
        // What a row may hold under a new field's name is of a field that
        // went, and is asked of nobody; a field newly needed is refused
        // over rows that have none, as declaring it would be.
        self.refit(&table, &lacking).await?;
        let indexed = lacking.iter().any(|field| field.indexed);
        let now = self.factory().now_ms();
        let (project_at, name_at, by) = (project.to_string(), name.to_string(), by.to_string());
        let written = self.rows(project).write(move |writing| {
            let transaction = writing.transaction();
            let Some((mut fields, reads)) = said(transaction, &project_at, &name_at)? else {
                return Ok(Vec::new());
            };
            // As the row is in this write: a column somebody added since
            // it was read above is theirs, and stands.
            let given: Vec<Field> = lacking
                .into_iter()
                .filter(|field| !fields.iter().any(|kept| kept.name == field.name))
                .collect();
            if given.is_empty() {
                return Ok(Vec::new());
            }
            let names: Vec<String> = given.iter().map(|field| field.name.clone()).collect();
            // After what is declared and before what people added, where
            // declaring it again would put them.
            let at = fields.iter().position(|field| field.added).unwrap_or(fields.len());
            fields.splice(at..at, given);
            transaction.execute(
                "UPDATE collections SET fields = ?3, updated = ?4 WHERE project = ?1 AND name = ?2",
                params![project_at, name_at, serde_json::to_string(&fields).unwrap_or_default(), now],
            )?;
            let said = json!({ "project": project_at, "name": name_at, "fields": names, "by": by });
            // Of a table kept private it is heard by whoever may read the table.
            let source = Source::default().taking(reads.as_deref());
            writing.say("collection.grown", source, said.clone())?;
            writing.keep(OWED, &owed_key(&project_at, &name_at), &said)?;
            Ok(names)
        });
        let (names, _) = written.await?;
        if !names.is_empty() {
            self.indexes.forget(project, name, None);
            if indexed && let Some(table) = self.find(project, name).await? {
                self.index_declared(&table, &Principal::system()).await?;
            }
        }
        Ok(names)
    }
}

/// The fields a table's row says, as they were written, and what reading
/// it takes; nothing where there is no such table.
fn said(
    connection: &rusqlite::Connection,
    project: &str,
    name: &str,
) -> rusqlite::Result<Option<(Vec<Field>, Option<String>)>> {
    let read = connection.query_row(
        "SELECT fields, reads FROM collections WHERE project = ?1 AND name = ?2",
        [project, name],
        |row| Ok((row.get::<_, String>(0)?, row.get::<_, Option<String>>(1)?)),
    );
    Ok(optional(read)?.map(|(fields, reads)| (serde_json::from_str(&fields).unwrap_or_default(), reads)))
}
