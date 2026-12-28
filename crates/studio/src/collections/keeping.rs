//! The last checks and write of a declaration, in one database turn, and
//! its permissions published to the inbox once that is kept.

use journal::{Prepared, optional};
use kernel::{Error, ErrorKind, Result};
use rusqlite::params;

use super::{COLLECTION, Collection, Collections, View};

impl Collections {
    /// Writes down what a collection is, as it was just declared. What
    /// somebody chose for a field's column, and a column somebody added,
    /// is theirs and not the declaration's, and is the row's own in this
    /// write (`added::carry`).
    pub(super) async fn keep(
        &self,
        collection: &mut Collection,
        declared: Vec<View>,
        anew: bool,
        previous: Option<&str>,
    ) -> Result<()> {
        let mut row = self.known(collection.clone());
        let previous = previous.map(str::to_owned);
        let inbox = self.declared.clone();
        let (kept, _) = self
            .rows(&collection.project)
            .write(move |writing| {
                let connection = writing.transaction();
                crate::added::carry(connection, &mut row)?;
                // The views somebody saved as they are now, read in this write: one saved, or a form's senders
                // changed, since the table was read above is kept, not written over (card 926, F0).
                let now: Option<String> = optional(connection.query_row(
                    "SELECT views FROM collections WHERE project = ?1 AND name = ?2",
                    [&row.project, &row.name],
                    |found| found.get(0),
                ))?;
                if let Some(now) = now {
                    let saved = serde_json::from_str::<Vec<View>>(&now).unwrap_or_default().into_iter();
                    let saved = saved.filter(|view| view.saved && view.check(&row.fields).is_ok()).collect();
                    row.views = typed::whose::kept_over(declared, saved);
                }
                // A declaration may have won since the earlier checks. Compare
                // the owner in the insert itself, including an unowned table.
                let wrote = connection.execute_kept(
                    &format!(
                        "INSERT OR REPLACE INTO collections ({COLLECTION})
                        SELECT ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18
                        WHERE NOT ?19 OR NOT EXISTS (
                            SELECT 1 FROM collections WHERE project = ?1 AND name = ?2
                            AND (owner IS NULL OR (owner IS NOT ?6 AND owner IS NOT ?20))
                        )"
                    ),
                    params![
                        row.project,
                        row.name,
                        serde_json::to_string(&row.fields).unwrap_or_default(),
                        serde_json::to_string(&row.views).unwrap_or_default(),
                        row.store.as_str(),
                        row.owner,
                        row.created,
                        row.updated,
                        serde_json::to_string(&row.history).unwrap_or_default(),
                        row.at,
                        row.model,
                        row.takes,
                        row.reads,
                        row.steers,
                        row.shown.kept(),
                        row.fields_kept.kept(),
                        row.of_type,
                        row.type_version,
                        anew,
                        previous,
                    ],
                )?;
                // Refused, the write is failed and keeps nothing: not what
                // `carry` wrote in the other table's rows either, and the
                // inbox goes on with who may read the table that is there.
                if wrote != 1 {
                    return Err(rusqlite::Error::QueryReturnedNoRows);
                }
                let table = row.clone();
                writing.once_kept(move || inbox.replace(table));
                Ok((row.fields, row.shown, row.views))
            })
            .await
            .map_err(|refused| match refused.kind {
                ErrorKind::NotFound => Error::conflict(format!(
                    "The table `{}` was declared by someone else. Choose another name.",
                    collection.name
                )),
                _ => refused,
            })?;
        (collection.fields, collection.shown, collection.views) = kept;
        Ok(())
    }
}
