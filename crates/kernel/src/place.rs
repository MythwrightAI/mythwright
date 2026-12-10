//! Where a table is kept: a project's, or the factory's own.
//!
//! A table is always somebody's place. Most are a project's, known by the
//! project's id; a few are the factory's, for whatever is no one
//! project's thing (a forum's topics, which are a workspace's or a
//! project's and are moved between the two as a channel is). Those are
//! kept at a place of the factory's own, [`FACTORY`], which no project's
//! id can be: a project's id is a slug, of letters, digits and dashes.
//!
//! Its records are kept in the factory's own journal, as a project's are
//! where the project has no journal of its own, and what is said of them
//! carries `project: "@"`, which keeps it there too. Whose such an event
//! is, to whatever hears events by project, is nobody's: a handler of
//! any project hears it, as it hears a workspace's channel's messages,
//! and narrows by what the event names.

/// The factory's own place for tables: no project's id is this.
pub const FACTORY: &str = "@";

/// The factory's table of every ask of an agent (card 1245): each row held to whoever opens both where the agent was
/// asked (its `project` or `workspace`, as a page's are) and the agent's own project (`agent_project`, nothing for an
/// agent of none), as [`crate::Opens::row_opened`] reads it.
pub const AGENT_REQUESTS: &str = "agent-requests";

/// The cell of a row of [`AGENT_REQUESTS`] that says the project of the agent asked.
pub const AGENT_PROJECT: &str = "agent_project";

/// Whether `place` is the factory's own and no project's.
pub fn is_factory(place: &str) -> bool {
    place == FACTORY
}
