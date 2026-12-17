//! What the program says of itself, written out as pages: handed what this
//! program has (`manual::pages`), put in a folder ([`put_in`]), and the
//! action that writes them into a folder of a project (`docs.export`,
//! [`register`]). The command (`docs export <folder>`) reads them from a
//! factory of its own, which is `api`'s (`api::documented::alone`).
//!
//! The folder is replaced as a whole and only where an export wrote what
//! is in it, as a library written out as pages is (`studio::site::put`).

use std::collections::BTreeMap;
use std::path::Path;

use behaviour::ActionSpec;

use behaviour::ValueType as T;
use kernel::{BoxFut, Error, Result};
use runner::{ActionResult, Registry};
use serde_json::{Value, json};
use studio::Studio;

/// Every page, by where it is, made from what `registry` says of its
/// actions and events.
pub fn pages(registry: &Registry) -> BTreeMap<String, String> {
    let mut actions = behaviour::intrinsics();
    actions.extend(registry.specs().specs().iter().cloned());
    let events = registry.events();
    let device = manual::pages::Device { actions: &actions, events: events.specs() };
    manual::pages::pages(&device)
}

/// Puts `pages` in the folder `to`, replacing it only where an export
/// wrote what is in it. Says whether anything was written.
pub fn put_in(to: &Path, pages: &BTreeMap<String, String>) -> Result<bool> {
    let files: BTreeMap<String, Vec<u8>> =
        pages.iter().map(|(path, text)| (path.clone(), text.clone().into_bytes())).collect();
    let name = to.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
    if name.is_empty() || name == ".." {
        return Err(Error::invalid(format!(
            "`{}` is not a folder the pages can be written to: say one by its name, such as `site/reference`",
            to.display()
        )));
    }
    let parent = match to.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.to_path_buf(),
        _ => std::path::PathBuf::from("."),
    };
    std::fs::create_dir_all(&parent).map_err(|err| Error::from(err).context(parent.display()))?;
    studio::site::put(&parent, &name, &files)
}

/// Writes the pages into the folder `to` of `project`, as `by`, who may
/// write the project's files: a folder of the project as a library's is,
/// never the factory's place for its own behaviours.
async fn export(
    studio: &Studio,
    registry: &Registry,
    project: &str,
    to: &str,
    by: &kernel::Principal,
) -> Result<Value> {
    by.require("projects:write")?;
    let wanted = kernel::addressed::parts(to.trim())
        .filter(|parts| !parts.is_empty() && !parts[0].starts_with('@'))
        .ok_or_else(|| {
            Error::invalid(format!(
                "`{to}` is not a folder of the project the pages can be written to: say one from the top of the \
                 project, such as `docs/reference`"
            ))
        })?;
    let to = wanted.join("/");
    // What a table keeps private is not written over by whoever may not read it.
    studio.projects.may_read_path(project, &to, by).await?;
    let dir = studio
        .projects
        .dir_of(project)
        .ok_or_else(|| Error::not_found(format!("there is no project `{project}`")))?;
    let made = pages(registry);
    let files: BTreeMap<String, Vec<u8>> =
        made.iter().map(|(path, text)| (path.clone(), text.clone().into_bytes())).collect();
    let into = to.clone();
    let changed = tokio::task::spawn_blocking(move || studio::site::put(&dir, &into, &files))
        .await
        .map_err(|err| Error::internal(format!("writing the pages out crashed: {err}")))??;
    if changed {
        // What was written is files of the project like any other, and is
        // said to have changed the way any are.
        let _ = studio.projects.scan(project).await;
    }
    Ok(json!({ "to": to, "pages": made.len(), "version": manual::VERSION, "changed": changed }))
}

/// Adds `docs.export` to what a behaviour can do here.
pub fn register(registry: &mut Registry, studio: Studio) {
    let spec = ActionSpec::new(
        "docs.export",
        "Write everything this program says of itself into a folder of the project, as pages a library reads: its commands, its actions and events and its guides.",
    )
    .finishing()
    .making("the pages of what the program says of itself, in the folder", "to")
    .required(
        "to",
        T::String,
        "the folder of the project it is written to, from the top of the project, replaced as a whole and only where an export wrote what is in it",
    )
    .arg("project", T::String, "which project (default: this instance's)")
    .capability("projects:write")
    .output("to", "the folder it was written to, from the top of the project")
    .output("pages", "how many pages")
    .output("version", "the version of the program that wrote them, which every page says")
    .output("changed", "whether anything was written; what is already as it would be written is left alone")
    .idempotent();
    registry.add_fn(spec, move |cx, args| -> BoxFut<'static, ActionResult> {
        let studio = studio.clone();
        Box::pin(async move {
            let said = |name: &str| args.get(name).and_then(Value::as_str).map(str::to_string);
            let project = said("project")
                .filter(|project| !project.is_empty())
                .or_else(|| cx.project().map(str::to_string))
                .ok_or_else(|| {
                    Error::invalid("which project? give `project`, or apply this blueprint within one")
                })?;
            let to = said("to").unwrap_or_default();
            Ok(export(&studio, cx.engine().registry(), &project, &to, cx.principal()).await?)
        })
    });
}

/// The guide that says what the program is for: a page of its own, and no
/// guide among the others. It came here out of the daemon's routes (`api`)
/// when that crate was at its ceiling.
pub const ABOUT: &str = "about";

/// A guide as a page, made as any document's page is, without the block
/// of settings at its head. No picture is drawn (one beside a guide in the
/// repository is no part of the program, and one on the web would be
/// fetched as the page is read), and a link to a file no copy of the
/// program carries (`../README.md`, a design record) leads nowhere: each
/// keeps its words. A link to another guide, to a place in the page or to
/// the web is kept, and the client follows it only when it is pressed.
pub fn guide_page(name: &str, text: &str) -> String {
    let markdown = manual::guides::body(text);
    let inside = studio::pages::body_with(markdown, &mut |picture, to| {
        let guide = |stem: &str| {
            manual::guides::GUIDES
                .iter()
                .any(|(guide, _)| *guide == stem.trim_start_matches("./") && *guide != ABOUT)
        };
        let carried = !picture
            && (to.contains(':')
                || to.split('#').next().and_then(|file| file.strip_suffix(".md")).is_none_or(guide));
        match carried {
            true => studio::pages::Leads::To(to.to_string()),
            false => studio::pages::Leads::Nowhere,
        }
    });
    studio::pages::shell(&studio::pages::title(markdown).unwrap_or_else(|| name.to_string()), &inside)
}

/// What a guide calls itself: its first heading, or its name.
pub fn guide_title(name: &str, text: &str) -> String {
    studio::pages::title(manual::guides::body(text)).unwrap_or_else(|| name.to_string())
}
