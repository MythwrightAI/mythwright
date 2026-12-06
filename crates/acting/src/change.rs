//! `record.change`: what a change to a record was, in words
//! (`typed::came`, offered as `studio::change`), asked by whatever follows
//! a table's rows and could not take a change.

use behaviour::ActionSpec;

use behaviour::ValueType as T;
use kernel::ErrorKind;
use runner::Registry;
use serde_json::{Value, json};

use crate::actions::{add, text};
use ::typed::came::{Came, said};
use studio::Studio;

pub(crate) fn register(registry: &mut Registry, studio: &Studio) {
    add(
        registry,
        studio,
        ActionSpec::new(
            "record.change",
            "Say what a change to a record was, in words: the new row, the change to the row or its taking away, \
             which row, of which table, and which of its cells.",
        )
        .required("topic", T::String, "the event that said the change: `record.created`, `record.removed`, or any other for a change to what the record holds")
        .required("id", T::String, "the record")
        .required("collection", T::String, "the table it is a record of")
        .arg("changed", T::List, "the cells that were changed, where the event says them")
        .capability("records:read")
        .output("came", &format!("{}: which of the three it was", Came::words()))
        .output("says", "the words: `the change to the row `worker` of `agents` (`count`)`")
        .output("title", "what the record is called: its `title`, or its id where it has none, is gone, or is not whoever asks's to read")
        .idempotent(),
        |studio, cx, args| async move {
            let id = text(&args, "id").unwrap_or_default();
            let topic = text(&args, "topic").unwrap_or_default();
            // One that was taken away is not there to be asked what it is
            // called, and one that cannot be read is said by its id: this
            // is for saying what went wrong, and does not go wrong itself.
            let title = match topic.as_str() {
                "record.removed" => None,
                _ => match studio.records.get(&id, cx.principal()).await {
                    Ok(record) => record.data.get("title").and_then(Value::as_str).map(str::to_string),
                    Err(gone) if matches!(gone.kind, ErrorKind::NotFound | ErrorKind::Denied) => None,
                    Err(other) => return Err(other.into()),
                },
            };
            let title = title.filter(|title| !title.is_empty()).unwrap_or(id);
            let changed: Vec<String> = args
                .get("changed")
                .and_then(Value::as_array)
                .map(|cells| cells.iter().map(kernel::text::display).collect())
                .unwrap_or_default();
            let said = said(&topic, &title, &text(&args, "collection").unwrap_or_default(), &changed);
            Ok(json!({ "came": said.came.word(), "says": said.says, "title": title }))
        },
    );
}
