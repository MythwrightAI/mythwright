//! Where the runner finds words (`conductor::words`): those that ship
//! with the behaviours (`behaviours::words`), those an installed package
//! brings, and a project's own, files of the factory's place for it.

use conductor::words::Words;

/// What the node hands the runner to find words with.
pub(crate) struct Found {
    pub agents: agents::Agents,
    pub projects: studio::Projects,
}

impl Words for Found {
    fn shipped(&self, name: &str) -> Option<String> {
        match behaviours::words::words(name) {
            Some(text) => Some(text.to_string()),
            None => self.agents.words(name),
        }
    }

    fn own(&self, project: &str, name: &str) -> Option<String> {
        if !projects::own::is_safe_name(name) {
            return None;
        }
        std::fs::read_to_string(self.projects.place_of(project).join(name)).ok()
    }
}
