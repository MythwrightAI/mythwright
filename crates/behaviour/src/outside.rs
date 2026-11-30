//! An event said from outside the factory (`POST /api/emit/<topic>`,
//! `/in/<key>/<topic>`, `/in/<caller>`): which topics may be said so, and
//! what one may carry. Functions of what was sent alone; they came out of
//! the daemon's routes (`api`'s `routes/outside.rs`) when that crate was
//! at its ceiling.

use kernel::{Error, Result};
use serde_json::{Value, json};

use crate::topics::{RESERVED_TOPICS, is_topic};

/// The most an event said from outside may carry.
pub const MOST: usize = 256 * 1024;

/// Refuses what is no topic, and a topic in a namespace only the system
/// may say under.
pub fn sayable(topic: &str) -> Result<()> {
    if !is_topic(topic) {
        return Err(Error::invalid(format!("`{topic}` is not a topic; use lowercase words joined by dots")));
    }
    if RESERVED_TOPICS.contains(&topic.split('.').next().unwrap_or_default()) {
        return Err(Error::invalid(format!(
            "`{topic}` is in a namespace only the system may publish under; say a topic of your own"
        )));
    }
    Ok(())
}

/// Refuses more than an event said from outside may carry.
pub fn sized(body: &[u8]) -> Result<()> {
    match body.len() > MOST {
        true => Err(Error::invalid(format!(
            "that is {} bytes, and an event said from outside carries at most {MOST}",
            body.len()
        ))),
        false => Ok(()),
    }
}

/// What an event said from outside carries: the mapping `body` is.
pub fn carried(body: &[u8]) -> Result<Value> {
    sized(body)?;
    if body.iter().all(u8::is_ascii_whitespace) {
        return Ok(json!({}));
    }
    match serde_json::from_slice::<Value>(body) {
        Ok(data @ Value::Object(_)) => Ok(data),
        _ => Err(Error::invalid(
            "what an event carries is a mapping, written as JSON: `{ \"order\": \"o-17\" }`",
        )),
    }
}
