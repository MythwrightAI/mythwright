//! The conductors: what looks after what is applied at the top of each
//! project, and of nobody's, as processes of their own (`std/conductor`,
//! decided in `behaviours::conducts`).
//!
//! - [`answer`]: the answer the runner asks who looks after what it
//!   makes, and what is kept for the conductors alone (their key, their
//!   blueprint).
//! - [`actions`]: what a conductor does, which only an installed one may.
//! - [`take_up`]: what a start takes up, last before the door opens.
//! - [`routes`]: what is read of them.
//!
//! A conductor runs as a `Bot` of its own (`kernel::Principal::conductor`),
//! holding only running and reading blueprints and reading projects, so
//! nothing it begins can change anything; being looked after changes no
//! process's own authority.

pub mod actions;
pub mod answer;
pub mod events;
pub mod routes;
pub mod take_up;

use std::sync::Arc;

use answer::Answer;
use conductor::Registry;

/// What the conductors' actions and routes share: the answer, the
/// projects there are, and the channels each project's conductor speaks in.
#[derive(Clone)]
pub struct Conducting {
    pub answer: Arc<Answer>,
    pub(crate) projects: projects::Projects,
    pub(crate) channels: talk::Channels,
}

impl Conducting {
    pub fn new(projects: projects::Projects, channels: talk::Channels) -> Conducting {
        Conducting { answer: Arc::new(Answer::default()), projects, channels }
    }

    /// Tells the factory's bot what each project is called, which each
    /// project's conductor is named after: before anything is taken up,
    /// so that what is said as a start takes work up says it so.
    pub async fn named(&self) -> kernel::Result<()> {
        for project in self.projects.list().await? {
            self.channels.speaker.project_called(&project.id, Some(&project.name));
        }
        Ok(())
    }
}

/// What this crate says, and the actions it adds.
pub fn register(registry: &mut Registry, conducting: &Conducting) {
    registry.emits(events::events());
    actions::register(registry, conducting);
}
