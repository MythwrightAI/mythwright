//! Plain words and figures of a board's cards that need nothing of where
//! the board is kept: what is said of a card's own fields, whether a
//! column is one of the board's, and where a card that goes to the
//! bottom of a column stands. The studio's board asks them
//! (`studio::board`).

use kernel::{Error, Result};

/// What is said to whoever gave one of a card's own fields among the
/// ones its board declared beyond them.
pub fn own_among(name: &str, done: &str, how: &str) -> String {
    format!("`{name}` is one of a card's own fields and is not {done} among the others; {how}")
}

/// Whether `status` is one of a board's `columns`, or why not.
pub fn check_status(columns: &[String], status: &str) -> Result<()> {
    if columns.iter().any(|column| column == status) {
        Ok(())
    } else {
        Err(Error::invalid(format!(
            "`{status}` is not a column of this board; its columns are: {}",
            columns.join(", ")
        )))
    }
}

/// The position below the lowest card of a column, that card's being
/// `highest`: where a card goes that goes to the bottom. Where every
/// card of the column stands above nought, it goes at one.
pub fn lowest(highest: Option<f64>) -> f64 {
    highest.map_or(0.0, |highest| highest.max(0.0)) + 1.0
}
