//! What boards were before they were collections, read once and moved
//! to where cards now live.

use kernel::{Principal, Result};

use super::{BOARD, Board, DEFAULT_COLUMNS, spec};
use crate::collections::{Record, Store};
use crate::models::Card;

/// What boards were before they were collections: one table for all of
/// them. Kept so that an installation from then is read, once, and its
/// cards moved to where they now live.
pub const LEGACY: &[&str] = &["
    CREATE TABLE board_items (
        id TEXT PRIMARY KEY,
        project TEXT NOT NULL,
        number INTEGER NOT NULL,
        title TEXT NOT NULL,
        body TEXT NOT NULL,
        status TEXT NOT NULL,
        assignee TEXT,
        labels TEXT NOT NULL,
        position REAL NOT NULL,
        created_by TEXT NOT NULL,
        created INTEGER NOT NULL,
        updated INTEGER NOT NULL,
        UNIQUE (project, number)
    );
    CREATE INDEX board_items_project ON board_items (project, status, position);
"];

impl Board {
    /// Moves the cards of an installation from before boards were
    /// collections to where they now live. A board that already had cards
    /// is not taken away for want of a behaviour.
    pub(super) async fn adopt_legacy(&self) -> Result<()> {
        type Row =
            (String, String, i64, String, String, String, Option<String>, String, f64, String, i64, i64);
        let rows: Vec<Row> = self
            .journal
            .db()
            .call(|connection| {
                let mut statement = connection.prepare(
                    "SELECT id, project, number, title, body, status, assignee, labels, position, created_by, created, updated
                     FROM board_items ORDER BY rowid",
                )?;
                let rows = statement.query_map([], |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                        row.get(5)?,
                        row.get(6)?,
                        row.get(7)?,
                        row.get(8)?,
                        row.get(9)?,
                        row.get(10)?,
                        row.get(11)?,
                    ))
                })?;
                rows.collect()
            })
            .await?;
        if rows.is_empty() {
            return Ok(());
        }
        let system = Principal::system();
        let mut projects: Vec<String> = rows.iter().map(|row| row.1.clone()).collect();
        projects.sort();
        projects.dedup();
        for project in projects {
            let kept = self.journal.kv_get("board.columns", &project).await?;
            let mut columns: Vec<String> = kept
                .and_then(|value| serde_json::from_value::<Vec<String>>(value).ok())
                .filter(|columns| !columns.is_empty())
                .unwrap_or_else(|| DEFAULT_COLUMNS.iter().map(|column| column.to_string()).collect());
            let cards: Vec<&Row> = rows.iter().filter(|row| row.1 == project).collect();
            // A card in a column the board no longer has keeps its place.
            for card in &cards {
                if !columns.contains(&card.5) {
                    columns.push(card.5.clone());
                }
            }
            let made =
                self.collections.ensure(&project, BOARD, spec(&columns, Store::Local), None, &system).await;
            // Its project is gone: there is nowhere to move its cards to.
            let Ok(collection) = made else { continue };
            for card in cards {
                let was = Card {
                    title: card.3.clone(),
                    body: card.4.clone(),
                    status: card.5.clone(),
                    assignee: card.6.clone(),
                    labels: serde_json::from_str(&card.7).unwrap_or_default(),
                    ..Card::default()
                };
                let record = Record {
                    id: card.0.clone(),
                    project: project.clone(),
                    collection: BOARD.into(),
                    number: card.2,
                    data: was.data(),
                    position: card.8,
                    created_by: card.9.clone(),
                    created: card.10,
                    updated: card.11,
                    edited: card.11,
                    edited_by: None,
                    written_by: None,
                    withheld: Default::default(),
                };
                self.collections.restore(&collection, record).await?;
            }
            let gone = project.clone();
            self.journal
                .db()
                .call(move |c| c.execute("DELETE FROM board_items WHERE project = ?1", [&gone]))
                .await?;
        }
        Ok(())
    }
}
