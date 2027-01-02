//! The words the agents tell an agent themselves, each a file of
//! `behaviours/std/prompts/` with its blanks (`blocks::told`): read as
//! each turn begins, a project's own first, then the factory's, so that
//! words a person changed while the daemon runs are told from the next
//! turn. What fills a blank is worked out here and is a fact (where it
//! works, what its wall shows it, what it holds); the words around it are
//! the file's.

use blocks::told::Prompt;
pub use extensions::prompts::*;

use crate::Agents;

/// Every one of them: the agents' own ([`extensions::prompts::PROMPTS`]), then those told on a page (`topical`),
/// kept with the page's other words.
pub fn every() -> impl Iterator<Item = &'static Prompt> {
    PROMPTS.iter().chain(ON_PAGES).chain([&WORKING])
}

const WORKING: Prompt = blocks::prompt!("working.md", takes: ["cli", "after", "turn"], needs: []);

impl Agents {
    pub fn seat_prompt(&self, turn: &crate::TurnInfo, after: &str) -> String {
        let words = self.told(
            &WORKING,
            turn.project.as_deref(),
            &[("cli", brand::CLI), ("after", after), ("turn", &turn.id)],
        );
        if words.trim().is_empty() {
            turn.prompt.clone()
        } else {
            format!("{}\n\n{}", turn.prompt, words.trim())
        }
    }
}

const ON_PAGES: &[Prompt] = &[
    topics::asked::VISUALISE,
    topics::asked::VISUALISE_FACTORY,
    topics::asked::ON_SECTION,
    topics::asked::ON_PAGE,
];

impl Agents {
    /// The words of `prompt` with its blanks filled from `with`, as they
    /// are now: `project`'s own where it has them, else the factory's,
    /// else as they ship (`blocks::told::Prompt::told`).
    pub(crate) fn told(&self, prompt: &Prompt, project: Option<&str>, with: &[(&str, &str)]) -> String {
        let engine = self.inner.engine.get().and_then(runner::Downgraded::upgrade);
        prompt.told(engine.as_ref(), project, with)
    }
}

/// What an agent behind a wall is told it may do with its project's
/// repository, by its slot's word as the turn holds it.
pub fn git(git: crate::repository::Git) -> &'static Prompt {
    use crate::repository::Git;
    match git {
        Git::Off => &GIT_OFF,
        Git::Read => &GIT_READ,
        Git::Commit => &GIT_COMMIT,
        Git::Write => &GIT_WRITE,
    }
}
