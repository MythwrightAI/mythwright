//! `collection.history`: a table told to keep the history of some events
//! it keeps none of. What is given and said of it is the studio's
//! (`studio::historied`).

use behaviour::ActionSpec;
use behaviour::ValueType as T;
use runner::Registry;
use serde_json::{Value, json};

use crate::actions::{add, project_of, text};
use studio::Studio;

pub(crate) fn register(registry: &mut Registry, studio: &Studio) {
    add(
        registry,
        studio,
        ActionSpec::new(
            "collection.history",
            "Have a table keep the history of events it keeps none of, each in the words said here, leaving every word of its history it has as it is.",
        )
        .required("collection", T::String, "the table, by its name")
        .required("history", T::Object, "the events, as `collection.ensure` takes `history`: each topic with the sentence it is said in, or nothing for the usual words (`{ \"record.updated\": \"\" }`)")
        .arg("project", T::String, "which project (default: this instance's)")
        .capability("projects:write")
        .output("worded", "the events it was given the words of, none where it had words of each")
        .idempotent(),
        |studio, cx, args| async move {
            let project = project_of(&cx, &args)?;
            let name = kernel::text::slug(&text(&args, "collection").unwrap_or_default());
            let written = args.get("history").unwrap_or(&Value::Null);
            let asked_by = kernel::worded::bare(cx.behaviour()).to_string();
            let worded =
                studio.collections.keep_history_of((&project, &name), written, cx.principal(), &asked_by).await?;
            Ok(json!({ "worded": worded }))
        },
    );
}
