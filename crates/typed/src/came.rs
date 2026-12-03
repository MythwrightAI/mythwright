//! What a change to a record was, in words.
//!
//! Something that follows a table's rows and could not take a change says
//! so to people, and has to say which change: the new row, the change to
//! the row or its being taken away, which row, of which table, and which
//! of its cells. That is one sentence's worth of deciding, and is
//! [`said`]: a function of the event that said the change and what the
//! row is called, which a behaviour asks as `record.change`
//! (`studio::change`). Why the change was not taken, and what follows, is
//! the behaviour's to say around it.

kernel::came! {
    /// Which change to a record an event said.
    pub enum Came {
        /// A record was added.
        Added => "added",
        /// A record was taken away.
        Removed => "removed",
        /// Something a record holds was changed.
        Changed => "changed",
    }
}

/// A change to a record, in words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Said {
    pub came: Came,
    /// `the change to the row `worker` of `agents` (`count`)`.
    pub says: String,
}

/// What the event `topic` said of the record called `title` in the table
/// `collection`, `changed` being the cells it changed where it says any.
/// A topic that is neither a record's adding nor its taking away is a
/// change to it.
pub fn said(topic: &str, title: &str, collection: &str, changed: &[String]) -> Said {
    let (came, which) = match topic {
        "record.created" => (Came::Added, "the new row"),
        "record.removed" => (Came::Removed, "the taking away of the row"),
        _ => (Came::Changed, "the change to the row"),
    };
    let cells = match changed.is_empty() {
        true => String::new(),
        false => format!(" (`{}`)", changed.join("`, `")),
    };
    Said { came, says: format!("{which} `{title}` of `{collection}`{cells}") }
}
