//! `record.attach`: a file of a project attached to a record, a card
//! included, as a copy. What is attached and how it is kept is the
//! studio's (`studio::attaching`).

use behaviour::ActionSpec;

use behaviour::ValueType as T;
use runner::Registry;
use serde_json::json;

use crate::actions::{add, text, through};
use studio::Studio;

/// The action a behaviour asks to attach a file of a project to a record,
/// which reaches the project's files.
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
            let (collection, _) = studio.collections.record(&id).await?;
            let projects = &studio.projects;
            projects.may_read_path(&collection.project, &path, by).await?;
            let bytes = projects.read_bytes(&collection.project, &path).await?;
            let name = text(&args, "name").unwrap_or_else(|| path.rsplit('/').next().unwrap_or(&path).to_string());
            let attached = studio.records.attach(&id, (&name, None), bytes, by, Some(&through(&cx))).await?;
            Ok(json!({ "id": attached.id, "name": attached.name, "size": attached.size }))
        },
    );
}
