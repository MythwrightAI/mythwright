//! `record.attach`: a file of a project attached to a record, a card
//! included, as a copy; and `record.attachments`: what is attached to one,
//! read by whoever may read it, so that a blueprint can ask whether a card
//! carries its evidence (card 1003). What is attached and how it is kept
//! is the studio's (`studio::attaching`).

use behaviour::ActionSpec;

use behaviour::ValueType as T;
use runner::Registry;
use serde_json::json;

use crate::actions::{add, text, through};
use studio::Studio;

/// The actions a behaviour asks to attach a file of a project to a record,
/// which reaches the project's files, and to read what is attached to one.
pub(crate) fn register(registry: &mut Registry, studio: &Studio) {
    add(
        registry,
        studio,
        ActionSpec::new(
            "record.attach",
            "Attach a file of the record's project to a record, a card included, as a copy: a picture, a video or a log that shows something. Needs what changing the record needs.",
        )
        .required("id", T::String, "the record")
        .required("path", T::String, "the file, from the top of the record's project")
        .arg("name", T::String, "what it is called where it is attached (default: the file's own name)")
        .capability("projects:read")
        .output("id", "what is attached, by its id: what reads it (`attachment`)")
        .output("name", "what it is called")
        .output("size", "how big it is, in bytes"),
        |studio, cx, args| async move {
            let (id, path) = (text(&args, "id").unwrap_or_default(), text(&args, "path").unwrap_or_default());
            let by = cx.principal();
            by.require("projects:read")?;
            // The record first, and then the file: whoever is not shown the record learns nothing of either. It is
            // asked again once the file is read (`attach`), since the record may have changed meanwhile.
            let (collection, _) = studio.records.may_attach(&id, by).await?;
            let projects = &studio.projects;
            projects.may_read_path(&collection.project, &path, by).await?;
            let bytes = projects.read_bytes(&collection.project, &path).await?;
            let name = text(&args, "name").unwrap_or_else(|| path.rsplit('/').next().unwrap_or(&path).to_string());
            let attached = studio.records.attach(&id, (&name, None), bytes, by, Some(&through(&cx))).await?;
            Ok(json!({ "id": attached.id, "name": attached.name, "size": attached.size }))
        },
    );

    add(
        registry,
        studio,
        ActionSpec::new(
            "record.attachments",
            "Read what is attached to a record, a card included: a picture, a log, anything that shows something.",
        )
        .deciding()
        .required("id", T::String, "the record")
        .capability("records:read")
        .output(
            "attached",
            "what is attached, oldest first: each with its `id`, `name`, `media`, `size` in bytes, who added it (`by`, \
             and `who` by name) and when (`at`)",
        )
        .output("count", "how many things are attached")
        .idempotent(),
        |studio, cx, args| async move {
            // Read as the record is, by whoever asks.
            let attached = studio.records.attachments(&text(&args, "id").unwrap_or_default(), cx.principal()).await?;
            Ok(json!({ "count": attached.len(), "attached": attached }))
        },
    );
}
