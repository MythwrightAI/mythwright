//! The colour each of a board's columns is drawn in: its `status`'s options' (`typed::hues`),
//! declared by `std/board` and chosen over that through the column menu's door (`Change::Colours`).

use kernel::{Principal, Result};
use serde_json::{Map, Value};

use super::{BOARD, Board, COLUMN};
use crate::added::Change;

impl Board {
    /// The colour each column is drawn in, of those in one, left to right.
    pub async fn colours(&self, project: &str) -> Result<Vec<(String, String)>> {
        Ok(self.of(project).await?.field(COLUMN).map(typed::hues::of_columns).unwrap_or_default())
    }

    /// Draws a board's columns as `wanted` says (a colour, or nothing for as declared), chosen over what
    /// is declared: what changing its cards and a table's columns takes. The colours it is then drawn in.
    pub async fn set_colours(
        &self,
        project: &str,
        wanted: &Map<String, Value>,
        by: &Principal,
    ) -> Result<Vec<(String, String)>> {
        by.require("board:write")?;
        let board = self.of(project).await?;
        let Some(status) = board.field(COLUMN) else { return Ok(Vec::new()) };
        let chosen = typed::hues::columns_chosen(status, wanted)?;
        if !chosen.is_empty() {
            let change = Change::Colours(Value::Object(chosen));
            self.collections.change_column(project, BOARD, COLUMN, change, by).await?;
        }
        self.colours(project).await
    }
}
