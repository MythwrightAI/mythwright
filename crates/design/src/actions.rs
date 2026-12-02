//! What a blueprint asks of a project's design library: that it have one
//! (`design.init`), written as the files of [`crate::starter`] where they
//! are not there yet, as whoever applied the blueprint. A file that is
//! there is somebody's and is left as it is, so asking again is safe.

use behaviour::ActionSpec;
use behaviour::ValueType as T;
use conductor::{ActionError, Registry};
use kernel::{BoxFut, Principal};
use projects::Projects;
use serde_json::{Value, json};

/// What it is asked as.
pub const INIT: &str = "design.init";

/// Adds `design.init`, and what a designer's blueprint asks ([`crate::designer`]).
pub fn register(registry: &mut Registry, projects: Projects) {
    crate::designer::register(registry, projects.clone());
    registry.add_fn(
        ActionSpec::new(
            INIT,
            "Give a project a design library: tokens with light and dark, and a button, an input, a card and a nav bar, \
             each a file of its `design` folder, written only where it is not there.",
        )
        .arg("project", T::String, "which project (default: this instance's)")
        .capability("projects:write")
        .output("written", "the files written, each from the top of the project")
        .output("kept", "the files that were there already and were left as they are")
        .idempotent(),
        move |cx, args| -> BoxFut<'static, conductor::ActionResult> {
            let projects = projects.clone();
            Box::pin(async move {
                let project = match args.get("project").and_then(Value::as_str) {
                    Some(project) => project.to_string(),
                    None => cx.project().map(str::to_string).ok_or_else(|| {
                        ActionError::new("which project? give `project`, or apply this blueprint within one")
                    })?,
                };
                let (written, kept) = init(&projects, &project, cx.principal()).await?;
                Ok(json!({ "written": written, "kept": kept }))
            })
        },
    );
}

/// Writes what of the starter library `project` has not got, as `who`:
/// the files written, and those left as they were.
pub async fn init(
    projects: &Projects,
    project: &str,
    who: &Principal,
) -> kernel::Result<(Vec<String>, Vec<String>)> {
    let (mut written, mut kept) = (Vec::new(), Vec::new());
    for (path, text) in crate::starter::FILES {
        if projects.stat(project, path).await.is_ok() {
            kept.push(path.to_string());
            continue;
        }
        match projects.write_new(project, path, text.as_bytes(), who).await {
            Ok(_) => {
                crate::history::keep(
                    projects.journal(),
                    project,
                    path,
                    Some(text),
                    &kernel::Source::actor(who.actor()),
                )
                .await?;
                written.push(path.to_string());
            }
            // Written by somebody else meanwhile: theirs, as one that was there.
            Err(_) if projects.stat(project, path).await.is_ok() => kept.push(path.to_string()),
            Err(err) => return Err(err),
        }
    }
    Ok((written, kept))
}
