//! The rows that ship for a table, as plain values: what a table has had
//! of them, what it is offered, and which of them a word names. The
//! keeping of them is the studio's (`studio::defaults`); these came down
//! from it when it was at its ceiling, as functions of plain values do.

use kernel::text::slug;
use kernel::{Error, Result};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// What a table has had of the rows that ship for it, by their words.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Had {
    /// Every one it has been given or offered.
    #[serde(default)]
    pub seen: Vec<String>,
    /// Those it was given, by whatever gave them.
    #[serde(default)]
    pub given: Vec<String>,
    /// Those it was given and offered back, and that somebody turned down.
    #[serde(default)]
    pub declined: Vec<String>,
}

/// What a table is offered of the rows that ship for it, each as it ships.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Offered {
    /// Rows this version ships that the table was never shown.
    pub new: Vec<Map<String, Value>>,
    /// Rows it was given that are no longer there, nobody having said not
    /// to offer them again.
    pub back: Vec<Map<String, Value>>,
}

/// A row's word, by the cell `by`.
pub fn word_of(row: &Map<String, Value>, by: &str) -> Option<String> {
    row.get(by).and_then(Value::as_str).map(str::trim).filter(|word| !word.is_empty()).map(str::to_string)
}

/// What a row is called, as a word, to be told from another by.
pub fn called(row: &Map<String, Value>) -> String {
    slug(&row.get("title").map(kernel::text::display).unwrap_or_default())
}

/// The rows of `rows` whose words are `words`, matched as words, in the
/// order asked; or why one is none of them.
pub fn shipped_as<'a>(
    rows: &'a [Map<String, Value>],
    words: &[String],
    by: &str,
) -> Result<Vec<&'a Map<String, Value>>> {
    let mut found = Vec::new();
    for asked in words {
        let asked = slug(asked);
        let row = rows.iter().find(|row| {
            word_of(row, by).map(|word| slug(&word)) == Some(asked.clone()) || called(row) == asked
        });
        match row {
            Some(row) => found.push(row),
            None => {
                let there: Vec<String> = rows.iter().filter_map(|row| word_of(row, by)).collect();
                return Err(Error::invalid(format!(
                    "`{asked}` is none of what ships for this table; what does is: {}",
                    if there.is_empty() { "nothing".to_string() } else { there.join(", ") }
                )));
            }
        }
    }
    Ok(found)
}
