//! Where the factory keeps a project's own files that are no file of the
//! project's folder: the words of its own its rows name (`text.put`'s
//! `own:`, a role's `prompt`), and what a project from before kept there
//! (its forks, its fleet's text), which is left where it is.
//!
//! That place is `<data>/blueprints/projects/<project>/` ([`kept_at`]),
//! and is said as a path of the project's that begins [`PLACE`] wherever a
//! project's file is named: nothing of the project's own folder is ever
//! called that.

/// What a project from before said of where it kept its own, by the
/// project's id: forgotten with the project.
pub const NAMESPACE: &str = "blueprints.folder";

/// The factory's place for a project's own files, as a path of the
/// project's: what a file there is named by, and never a folder of the
/// project's own.
pub const PLACE: &str = "@blueprints";

/// The folder of the factory's data folder that holds each project's own
/// under `projects/`.
pub const KEPT: &str = "blueprints";

/// Where the factory keeps `project`'s own files, in its data folder.
pub fn kept_at(data: &std::path::Path, project: &str) -> std::path::PathBuf {
    data.join(KEPT).join("projects").join(project)
}

/// What a path of a project's names in the factory's place: the rest of
/// it, from the place's top, where it begins [`PLACE`].
pub fn in_place(path: &str) -> Option<&str> {
    path.strip_prefix(PLACE).and_then(|rest| rest.strip_prefix('/').or(rest.is_empty().then_some("")))
}

/// Whether `name` stays inside the folder it is a name in: no part of it
/// climbs out, and it begins at no root.
pub fn is_safe_name(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('/')
        && name.split('/').all(|part| !part.is_empty() && part != "." && part != "..")
        && !name.contains('\\')
}
