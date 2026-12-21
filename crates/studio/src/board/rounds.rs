//! How many rounds a card has not got to be sent back once more: asked where a person sends it back once more from a place that
//! does not say how often that was, a message that lists it (`told::press`), so that their word gives it the round it
//! has not got (card 1696). How often a card may be sent back is a cell of the project's own rows, read as it is asked:
//! those of a table that sits beside the board, is about its columns and says `rounds`, which a fleet's `stages` is.

use kernel::Result;
use serde_json::Value;

use super::{Board, Item};

/// A count a cell says, as a number or as words; nothing for anything that is not one.
fn count(cell: Option<&Value>) -> Option<u64> {
    let cell = cell?;
    cell.as_u64()
        .or_else(|| cell.as_f64().filter(|said| *said >= 0.0).map(|said| said as u64))
        .or_else(|| cell.as_str()?.trim().parse().ok())
}

impl Board {
    /// How many rounds the card lacks, in the column it is in, to be sent back once more, by the row about that column:
    /// none where no row says how often it may be.
    pub async fn rounds_lacked(&self, card: &Item) -> Result<u64> {
        let rounds = count(card.more.get("rounds")).unwrap_or(0);
        for table in self.collections.list(Some(&card.project)).await? {
            let Some(about) = table.shown.about.as_deref() else { continue };
            let beside = table.shown.beside.as_deref() == Some(super::BOARD);
            if !beside || table.field("rounds").is_none() || table.field("fail").is_none() {
                continue;
            }
            for row in self.collections.records(&table).await? {
                let said =
                    |field: &str| row.data.get(field).and_then(Value::as_str).unwrap_or_default().trim();
                // A row that says no column is about the one it is called after.
                let column = if said(about).is_empty() { said("title") } else { said(about) };
                if column == card.status {
                    return Ok(crate::cards::rounds_lacked(
                        count(row.data.get("rounds")),
                        rounds,
                        card.given,
                    ));
                }
            }
        }
        Ok(0)
    }
}
