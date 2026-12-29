//! Whose the records are that an event names, for what a part that ships
//! says by its own word (`runner`'s `declared`, decision 0060): it
//! says what is of its own project, so a card of another's named beside its
//! own project is not its to speak of. The runner knows no record, and asks
//! here.

use std::sync::Arc;

use kernel::{Error, ErrorKind, Fields, Result};
use runner::WhoseNamed;
use serde_json::Value;

use crate::collections::Collections;

/// The fields of an event that name a record, by its id. One a part comes
/// to declare that names a record under another word is added here, which
/// the setup suite's `boardsword.rs` holds what is declared to.
pub const NAMES: &[&str] = &["card", "id"];

/// What the runner asks: the project of each record an event names, by what
/// it says. One that is not there any more is nobody's.
pub(crate) fn answers(collections: Collections) -> WhoseNamed {
    Arc::new(move |said: Fields| {
        let collections = collections.clone();
        Box::pin(async move { projects(&collections, &said).await })
    })
}

async fn projects(collections: &Collections, said: &Fields) -> Result<Vec<String>> {
    let mut projects = Vec::new();
    for field in NAMES {
        let id = match said.get(*field) {
            None | Some(Value::Null) => continue,
            Some(Value::String(id)) if id.is_empty() => continue,
            Some(Value::String(id)) => id,
            Some(other) => {
                return Err(Error::invalid(format!("`{field}` names one record by its id, and is {other}")));
            }
        };
        match collections.record(id).await {
            Ok((_, record)) => projects.push(record.project),
            Err(gone) if gone.kind == ErrorKind::NotFound => {}
            Err(unread) => return Err(unread),
        }
    }
    Ok(projects)
}
