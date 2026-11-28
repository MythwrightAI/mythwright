//! Where the runner finds words (`conductor::words`): those that ship
//! with the behaviours (`behaviours::words`), and a project's own, files of
//! the factory's place for it. A package brings no words: what it said of
//! them before is passed over (`extensions::brought`).

use conductor::words::Words;

/// What the node hands the runner to find words with.
pub(crate) struct Found {
    pub projects: studio::Projects,
}

impl Words for Found {
    fn shipped(&self, name: &str) -> Option<String> {
        behaviours::words::words(name).map(str::to_string)
    }

    fn own(&self, project: &str, name: &str) -> Option<String> {
        if !projects::own::is_safe_name(name) {
            return None;
        }
        std::fs::read_to_string(self.projects.place_of(project).join(name)).ok()
    }
}
