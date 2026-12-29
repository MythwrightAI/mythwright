//! Who may write a project's files (card 1379, decision 0040): whoever
//! holds `projects:write`, every file of every project, as always; and
//! whoever holds only `files:write`, every file but those that say how the
//! factory works there. Those are the folder named after the product (its
//! settings files, its own blueprints, applied or loaded as whoever follows
//! the project's files), the factory's place for the project's own
//! (`@blueprints/`), and every file of the application project, whose files
//! are the factory's own parts. Its repository's own folder is nobody's to
//! write through the factory (`kernel::given::resolve`).
//!
//! A path is held to that as it is written and as it is on the disk, links
//! followed, so that a link in the project to the folder of its settings is
//! no way into it.

use kernel::{Error, Principal, Result};

use super::Projects;
use crate::closed::parts;
use crate::own::in_place;

/// What writes every file of a project, and changes everything else of it too.
pub const WHOLE: &str = "projects:write";
/// What writes a project's files and nothing else of it.
pub const FILES: &str = "files:write";

impl Projects {
    /// Refuses unless `by` may write, make, move or remove the file or
    /// folder at `path` of `project`: `projects:write` writes any, and
    /// `files:write` any but what says how the factory works there.
    pub fn may_write_file(&self, project: &str, path: &str, by: &Principal) -> Result<()> {
        if self.is_application(project) {
            let protected = |path: &str| {
                let path = parts(path).join("/").to_ascii_lowercase();
                let mirror = format!("{}/keep-moving/{project}.toml", brand::ID);
                ["prompts/keep-moving.md", "blueprints/std/keep-moving.js", &mirror]
                    .iter()
                    .any(|target| !path.is_empty() && crate::closed::holds(&path, target))
            };
            let resolved = || {
                let root = kernel::whole::whole(&self.dir_of(project)?).ok()?;
                kernel::whole::under(&kernel::given::real(&root.join(path)), &root)
            };
            if protected(path) || resolved().is_some_and(|p| protected(&p.to_string_lossy())) {
                kernel::principal::may_direct_watcher(by)?;
            }
        }
        if by.can(WHOLE) {
            return Ok(());
        }
        // Said as `projects:write`, where `files:write` is not held either: what most who are refused would ask.
        if !by.can(FILES) {
            return by.require(WHOLE);
        }
        let Some(why) = self.works_by(project, path) else { return Ok(()) };
        Err(Error::denied(format!(
            "`{path}` of `{project}` {why}: writing it takes `{WHOLE}`, and {} holds `{FILES}`, which writes the \
             project's other files and nothing else of it",
            by.name
        )))
    }

    /// Why the file at `path` of `project` says how the factory works there, as it is written or as it is on the
    /// disk; nothing where it does not.
    fn works_by(&self, project: &str, path: &str) -> Option<&'static str> {
        if self.is_application(project) {
            return Some("is a file of the application project, whose files are the factory's own parts");
        }
        let written = parts(path);
        if written.first().is_some_and(|first| in_place(first).is_some()) {
            return Some("is in the factory's place for the project's own");
        }
        // However it is written: where names are not told apart by their case, the folder is the same one.
        let settings =
            |first: Option<&String>| first.is_some_and(|first| first.eq_ignore_ascii_case(brand::ID));
        let why = "is in the folder of its settings files and its own blueprints";
        if settings(written.first()) {
            return Some(why);
        }
        // As it is on the disk: the deepest part of it that is there, links followed.
        let root = self.dir_of(project).and_then(|root| kernel::whole::whole(&root).ok())?;
        let there = kernel::given::real(&root.join(path));
        let inside = kernel::whole::under(&there, &root)?;
        settings(parts(&inside.to_string_lossy()).first()).then_some(why)
    }

    pub fn is_application(&self, project: &str) -> bool {
        self.parts.lock().expect("projects lock").as_deref() == Some(project)
    }

    /// Says which project is the application project, whose files are the factory's own parts; none where there is
    /// none (`shaped`, as it is read and as it changes).
    pub fn parts_in(&self, project: Option<String>) {
        *self.parts.lock().expect("projects lock") = project;
    }
}
