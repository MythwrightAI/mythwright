//! `rows.defaults`: the rows that ship for a table, given to it once.
//! What a table has had of them and what is offered back is the studio's
//! (`studio::defaults`).

use behaviour::ActionSpec;
use behaviour::ValueType as T;
use kernel::text::slug;
use runner::{ActionError, Registry};

use serde_json::{Map, Value, json};

use crate::actions::{add, project_of, text, through};
use studio::Studio;
use studio::defaults::BY;

pub(crate) fn register(registry: &mut Registry, studio: &Studio) {
    add(
        registry,
        studio,
        ActionSpec::new(
            "rows.defaults",
            "Give a table the rows that ship for it, once: where nothing is kept of what it has had of them, each \
             it does not hold is added and all of them are kept as given; where something is, nothing is added, \
             so a row taken away or called something else is never given again, and one a later version ships is \
             offered to whoever uses the table rather than added.",
        )
        .making("the rows that ship for the table", "collection")
        .required("collection", T::String, "the table's name")
        .required("rows", T::List, "the rows that ship, in order: each what a row holds, by cell, with its word in `by`")
        .arg("project", T::String, "which project (default: this instance's)")
        .arg("by", T::String, "the cell each row is known by, which a person does not change (default `shipped`)")
        .capability("records:write")
        .output("added", "the rows added just now, by id, in the order they were added")
        .output("count", "how many those are")
        .idempotent(),
        |studio, cx, args| async move {
            let project = project_of(&cx, &args)?;
            let name = slug(&text(&args, "collection").unwrap_or_default());
            let by = text(&args, "by").unwrap_or_else(|| BY.to_string());
            let rows: Vec<Map<String, Value>> = args
                .get("rows")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .map(|row| row.as_object().cloned())
                .collect::<Option<_>>()
                .ok_or_else(|| ActionError::new("each of `rows` is what a row holds, by cell: a mapping"))?;
            let through = through(&cx);
            let added =
                studio.records.give_defaults((&project, &name), &rows, &by, cx.principal(), Some(&through)).await?;
            Ok(json!({ "added": added, "count": added.len() }))
        },
    );
}
