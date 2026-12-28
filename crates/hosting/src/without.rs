//! A project with no repository, as a command of it meets that.
//!
//! Whoever writes a repository's settings can have git run something, and
//! the daemon asks git with no wall. So a command of a project can make no
//! repository where the project has none: its wall shows a `.git` with
//! nothing in it, which it cannot write to (`crate::fenced`). Git says of
//! that no more than `Read-only file system`, so whoever meets it is told
//! what it is and what to do: in the log of the step that failed for it
//! ([`Without::met`]), and as a service or a terminal is started, whose end
//! nobody waits for.

use std::path::{Path, PathBuf};

/// The folder of a project that has no repository.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Without(pub PathBuf);

impl Without {
    /// What it is and what to do, for whoever meets it.
    pub fn says(&self) -> String {
        format!(
            "The project has no repository, and a command of it cannot make one: a person makes it once, with `git \
             init` in {}, in a terminal of the machine the factory runs on",
            self.0.display()
        )
    }

    /// Whether `line`, which a command that failed had printed, is of the
    /// project's repository: it names the `.git` there, by its path or alone,
    /// as git does where it can make none; it is what git says where it finds
    /// none; or what it says as it is to clone into the project's own folder,
    /// which is not empty for that `.git`. One in a folder of the project is
    /// another's.
    pub fn met(&self, line: &str) -> bool {
        let project = self.0.to_string_lossy();
        let named = line.match_indices(".git").any(|(at, name)| {
            let (before, after) = (&line[..at], &line[at + name.len()..]);
            let ends = !after.starts_with(|c: char| c.is_alphanumeric() || matches!(c, '-' | '_'));
            let alone = !before.ends_with(|c: char| c.is_alphanumeric() || "/\\-_.".contains(c));
            let its = before.strip_suffix('/').is_some_and(|before| before.ends_with(&*project));
            ends && (alone || its)
        });
        let into = |folder: &str| line.contains(&format!("'{folder}'"));
        named
            || line.contains("not a git repository")
            || line.contains("not an empty directory") && (into(".") || into(&project))
    }
}

/// Kept with a command that a daemon started again may find still running.
pub(crate) const KEPT: &str = "without";

impl Without {
    /// What a step had kept of it.
    pub fn kept(saved: &serde_json::Value) -> Option<Without> {
        saved[KEPT].as_str().map(|project| Without(Path::new(project).to_path_buf()))
    }
}
