//! Whether people write a table's rows, said of it by whoever may change
//! its columns (`by_hand_chosen`, [`crate::shown`]): a table made from
//! the side panel is written by hand until somebody says its rows are
//! written by what keeps it, and back again. As `by_hand: false` declared
//! does, it has the client offer nothing that writes a row, and the
//! daemon refuse a row written by anybody but what keeps the table
//! (`crate::kept`).
//!
//! What a behaviour declares stands over a person's choice. A table it
//! declares `by_hand: false` is refused being said to be written by hand,
//! in a sentence naming the behaviour, rather than taken and set back at
//! its next declaration: the switch would seem to hold and then quietly
//! not, and the behaviour writes those rows for a reason only its
//! declaration can take back. Saying it of such a table, which is so
//! already, changes nothing. A choice of a table declared saying nothing
//! is kept when it is declared again (`added::carry`).
//!
//! The row and what is said of it (`collection.by_hand`) are one write
//! of the journal that keeps the table, and only how it is shown is
//! written there.

use journal::optional;
use kernel::{Error, Principal, Result, Source};
use rusqlite::params;
use serde_json::json;

use crate::board::BOARD;
use crate::collections::{Collection, Collections, Store, missing};
use crate::shown::Shown;

impl Collections {
    /// Says whether people write the rows of the table `name` of
    /// `project` (`by_hand`), or that they do not and what keeps it does,
    /// as whoever may change its columns. One that comes to what is so
    /// already is no write and says nothing.
    pub async fn written_by(
        &self,
        project: &str,
        name: &str,
        by_hand: bool,
        by: &Principal,
    ) -> Result<Collection> {
        let table = self.looked_at(project, name, by).await?;
        if name == BOARD || matches!(table.store, Store::Documents | Store::Mockups) {
            return Err(Error::invalid(format!(
                "`{name}` is a board, a library or mockups, each with a page of its own kind: only a table of plain \
                 records is said to be written by what keeps it"
            )));
        }
        Self::shapes(&table, by)?;
        if !by_hand {
            crate::typedrule::always_by_hand(&table)?;
        }
        if by_hand && table.shown.by_hand == Some(false) {
            let declares = match &table.owner {
                Some(owner) => self.said_by.behaviour(owner, &self.factory().every()).await,
                None => None,
            };
            let declares = declares
                .map_or("the blueprint that declares it".to_string(), |one| format!("the blueprint `{one}`"));
            return Err(Error::conflict(format!(
                "`{name}` of `{project}` is declared by {declares} with `by_hand: false`: its rows are written by \
                 what keeps it for as long as that declares it so. Have it declare `{name}` without `by_hand: false` \
                 to have people write its rows too"
            )));
        }
        let now = self.factory().now_ms();
        let (of_project, called, actor) = (project.to_string(), name.to_string(), by.actor());
        let reads = table.reads.clone();
        let (written, _) = self
            .rows(project)
            .write(move |writing| {
                let transaction = writing.transaction();
                let kept: Option<Option<String>> = optional(transaction.query_row(
                    "SELECT beside FROM collections WHERE project = ?1 AND name = ?2",
                    [&of_project, &called],
                    |row| row.get(0),
                ))?;
                let Some(kept) = kept else { return Ok(Err(missing(&of_project, &called))) };
                let mut shown = Shown::read(kept);
                if shown.written_by_hand() == by_hand {
                    return Ok(Ok(false));
                }
                // Declared `by_hand: false` and asked to be so, it is: nothing is chosen of it.
                shown.by_hand_chosen = (!by_hand).then_some(false);
                transaction.execute(
                    "UPDATE collections SET beside = ?3, updated = ?4 WHERE project = ?1 AND name = ?2",
                    params![of_project, called, shown.kept(), now],
                )?;
                let said = json!({ "project": of_project, "name": called, "by_hand": by_hand, "by": actor });
                // Of a table kept private it is heard by whoever may read the table.
                writing.say(
                    "collection.by_hand",
                    Source::actor(actor.clone()).taking(reads.as_deref()),
                    said,
                )?;
                Ok(Ok(true))
            })
            .await?;
        written?;
        self.get(project, name).await
    }
}
