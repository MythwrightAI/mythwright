//! What is said of a record carries the fields its table says to carry
//! (`typed::fieldsaid`, which says what and how much): put into every
//! event about a record where it is said, here.

pub use ::typed::fieldsaid::{KEY, MOST, of, onto};
use serde_json::{Map, Value};

use crate::collections::{Collection, Say};

impl Say {
    /// The same, said with the fields `collection` carries as `holds`
    /// has them ([`onto`]).
    pub fn carrying(self, collection: &Collection, holds: &Map<String, Value>) -> Say {
        let Say { topic, source, data } = self;
        let (source, data) = onto(collection, holds, (source, data));
        Say { topic, source, data }
    }
}
