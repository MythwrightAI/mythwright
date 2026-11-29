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
//! it, is left as it is, but for one thing: a list of words its
//! declaration now says names records (a card's `after`, once words
//! and now the cards it waits on) is made to name them where every word
//! its rows hold is the id of one, so that what was written goes on
//! meaning what it meant and is followed to what it names. Nothing a
//! row holds is changed for that.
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

/// What a table was given as the daemon started ([`Collections::grow`]).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Grown {
    /// The fields it had none of, by name.
    pub given: Vec<String>,
    /// The lists of words it kept that are now declared to name records,
    /// and were made to, by name.
    pub retyped: Vec<String>,
    /// Each such list left a list, because of what its rows hold or of
    /// what it is to name, by name, with why, for whoever reads the project.
    pub kept: Vec<(String, String)>,
}

impl Collections {
    /// Gives `project`'s table `name` each field of `declared` (the
    /// fields as `collection.ensure` takes them) that it has none of that
    /// name: the names of those it was given, none where it lacked
    /// nothing or there is no such table. `by` is what declares the
    /// table, as it is said. Each field is read and checked as declaring
    /// it would check it; one the table cannot take refuses the whole.
    ///
    /// A field the table keeps as a list, as what declared it said, that
    /// is now declared to name records of a table (`records`: a card's
    /// `after` and `fixes`, the cards it waits on and fixes) is made to
    /// name them where every word its rows hold of it is written as the id
    /// of one of them: what each row holds is as it was, and is now
    /// followed to what it names. Where a row holds anything else, the
    /// field is left a list, and that is said ([`Grown::kept`]).
    pub async fn grow(&self, project: &str, name: &str, declared: &Value, by: &str) -> Result<Grown> {
        let Some(table) = self.find(project, name).await? else { return Ok(Grown::default()) };
        let mut fields = Spec::read(declared, &Value::Null, None)?.fields;
        if let Some(model) = crate::models::of(name, table.model.as_deref())? {
            fields = model.hold(name, fields)?;
        }
        // What the row says, and not what it is read as: a model's field
        // the row does not say is there when it is read, with nothing of
        // what its declaration says of it beside its kind.
        let (at, called) = (project.to_string(), name.to_string());
        let written = self.rows(project).db().call(move |connection| said(connection, &at, &called)).await?;
        let Some((written, _)) = written else { return Ok(Grown::default()) };
        let listed = |field: &Field| {
            field.kind == "records"
                && written.iter().any(|kept| kept.name == field.name && kept.kind == "list" && !kept.added)
        };
        let mut retyped = Vec::new();
        let mut kept = Vec::new();
        for field in fields.iter().filter(|field| listed(field)) {
            let Some(of) = field.points_at() else { continue };
            if let Err(why) = self.pointing(project, name, std::slice::from_ref(field)).await {
                kept.push((field.name.clone(), why.to_string()));
                continue;
            }
            let unnamed = self.unnamed(&table, &field.name, of).await?;
            match unnamed.as_slice() {
                [] => retyped.push(field.clone()),
                [(record, value), ..] => kept.push((
                    field.name.clone(),
                    format!(
                        "{} record(s) hold what is not the id of a record of `{of}`, as `{record}` holds `{value}`",
                        unnamed.len()
                    ),
                )),
            }
        }
        let lacking: Vec<Field> = fields
            .into_iter()
            .filter(|field| !field.added && !written.iter().any(|kept| kept.name == field.name))
            .collect();
        if lacking.is_empty() && retyped.is_empty() {
            return Ok(Grown { kept, ..Grown::default() });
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
                return Ok(Grown::default());
            };
            // As the row is in this write: a column somebody added since
            // it was read above is theirs, and stands, and so does one they
            // made something else meanwhile.
            let given: Vec<Field> = lacking
                .into_iter()
                .filter(|field| !fields.iter().any(|kept| kept.name == field.name))
                .collect();
            let mut retyped_now = Vec::new();
            for declared in retyped {
                let found = fields.iter_mut().find(|kept| kept.name == declared.name);
                if let Some(field) = found.filter(|kept| kept.kind == "list" && !kept.added) {
                    field.kind = declared.kind;
                    field.of = declared.of;
                    retyped_now.push(declared.name);
                }
            }
            if given.is_empty() && retyped_now.is_empty() {
                return Ok(Grown::default());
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
            let said = json!({
                "project": project_at, "name": name_at, "fields": names, "retyped": retyped_now, "by": by,
            });
            // Of a table kept private it is heard by whoever may read the table.
            let source = Source::default().taking(reads.as_deref());
            writing.say("collection.grown", source, said.clone())?;
            writing.keep(OWED, &owed_key(&project_at, &name_at), &said)?;
            Ok(Grown { given: names, retyped: retyped_now, kept: Vec::new() })
        });
        let (mut grown, _) = written.await?;
        if !grown.given.is_empty() || !grown.retyped.is_empty() {
            self.indexes.forget(project, name, None);
            if indexed && let Some(table) = self.find(project, name).await? {
                self.index_declared(&table, &Principal::system()).await?;
            }
        }
        grown.kept = kept;
        Ok(grown)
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
