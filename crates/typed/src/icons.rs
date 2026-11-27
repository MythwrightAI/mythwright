//! The icon a table's column is drawn with: a name, and whose it is to say.
//!
//! A field may say its icon where its table is declared (`icon`), and
//! somebody who looks at the table may choose another. Either is the
//! field's, kept with the table for everybody who opens it: never one
//! person's, and never one view's. What somebody chose stands over what
//! the declaration says, and is theirs as a view they saved is: it is
//! kept when the table is declared again, by the field's name
//! (`studio::added::carry`, with whatever else somebody chose of a
//! column), and goes with a field that is gone. Taken away, what is declared is drawn
//! again, or the mark of what kind of thing the field holds.
//!
//! An icon is a name and nothing more here. Which drawing a name is, is
//! whoever draws it to know: this program keeps no set of them, so a set
//! that changes is no change here, and a name nothing draws fails
//! nothing.

use kernel::{Error, Result};
use serde_json::Value;

/// The most letters an icon's name has.
pub const LONGEST: usize = 48;

/// An icon's name as it is kept, or why what was written is not one:
/// lowercase letters, digits and dashes, so that it is said one way and
/// can be written into an address or a text as it is.
pub fn name(written: &str) -> Result<String> {
    let name = written.trim();
    let letter = |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-';
    if !name.is_empty() && name.len() <= LONGEST && name.bytes().all(letter) {
        return Ok(name.to_string());
    }
    // What is said back is no longer than a name may be, whatever was sent.
    let shown: String = written.chars().take(LONGEST).collect();
    Err(Error::invalid(format!(
        "an icon is said by its name, which is lowercase letters, digits and dashes, {LONGEST} at most, as in \
         `calendar-days`; `{shown}` is not such a name"
    )))
}

/// The icon a field says as its table is declared (`icon`), where it says one.
pub fn declared(field: &str, said: Option<&Value>) -> Result<Option<String>> {
    match said {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(written)) => name(written)
            .map(Some)
            .map_err(|err| Error::invalid(format!("the field `{field}` says `icon`, and {}", err.message))),
        Some(other) => Err(Error::invalid(format!(
            "the field `{field}` says `icon`, which is the name of the icon its column is drawn with, as in \
             `icon: calendar-days`; it says {other}"
        ))),
    }
}
