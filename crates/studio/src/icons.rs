//! The icon somebody chose for a table's column, kept with the table.
//! What an icon's name is, and the one a field declares, is
//! `typed::icons`, offered here under the names it had.

use journal::optional;
use kernel::{Error, Principal, Result, Source};
use rusqlite::params;
use serde_json::json;

pub use ::typed::icons::*;

use crate::collections::{COLLECTION, Collection, Collections, missing, read_collection};

impl Collections {
    /// Chooses the icon a field's column is drawn with, for whoever looks
    /// at the table next; or, with none, takes the choice away, and what
    /// the table's declaration says is drawn again.
    pub async fn choose_icon(
        &self,
        project: &str,
        name: &str,
        field: &str,
        icon: Option<&str>,
        by: &Principal,
    ) -> Result<Collection> {
        // How a column is drawn is the table's, as a view of it is: chosen
        // by whoever may save one.
        if !by.can("board:write") {
            by.require("records:write")?;
        }
        // A table that is kept from whoever asks is not there for them,
        // in the words it would not be there in.
        let table = self.get(project, name).await?;
        if table.open_to(by).is_err() {
            return Err(missing(project, name));
        }
        table.may_change(by)?;
        let icon = icon.map(self::name).transpose()?;
        let no_field = || Error::not_found(format!("`{name}` in `{project}` has no field called `{field}`"));
        if table.field(field).is_none() {
            return Err(no_field());
        }
        // Read and written as one piece of work, and only the fields: two
        // icons chosen side by side are both kept, and what else the row
        // says is as whoever wrote it last left it.
        let now = self.factory().now_ms();
        let (of_project, called, of_field, chosen) =
            (project.to_string(), name.to_string(), field.to_string(), icon.clone());
        let written: Option<Collection> = self
            .rows(project)
            .db()
            .call(move |connection| {
                let read = connection.query_row(
                    &format!("SELECT {COLLECTION} FROM collections WHERE project = ?1 AND name = ?2"),
                    [&of_project, &called],
                    read_collection,
                );
                let Some(mut table) = optional(read)? else { return Ok(None) };
                let Some(one) = table.fields.iter_mut().find(|one| one.name == of_field) else {
                    return Ok(None);
                };
                one.icon_chosen = chosen;
                table.updated = now;
                connection.execute(
                    "UPDATE collections SET fields = ?3, updated = ?4 WHERE project = ?1 AND name = ?2",
                    params![
                        of_project,
                        called,
                        serde_json::to_string(&table.fields).unwrap_or_default(),
                        now
                    ],
                )?;
                Ok(Some(table))
            })
            .await?;
        let table = written.ok_or_else(no_field)?;
        let mut data = json!({ "project": project, "name": name, "field": field });
        if let Some(icon) = icon {
            data["icon"] = json!(icon);
        }
        // Of a table kept private it is heard by whoever may read the table.
        let source = Source::actor(by.actor()).taking(table.reads.as_deref());
        let _ = self.factory().emit("collection.icon", source, data).await;
        Ok(table)
    }
}
