//! What an update leaves the owner to look at of the services outside that
//! sign what they send (`people::callers`, card 1851). What names no project
//! is told only to whoever opens every project, so a pipeline of somebody
//! who opens one goes quiet, and the service is the only one answered. Which
//! project a caller is of is for whoever describes it to say, and guessed by
//! nobody: the owner is told once that there are such callers, and the
//! command that lists them, each with what gives it a project.

/// The word this list is kept under, once it was told of (`crate::owners`).
pub const LIST: &str = "callers";

/// The line in the owner's inbox. It names no caller, no project and not how
/// many there are: it may be told somebody in their place.
pub fn says() -> String {
    format!(
        "Something outside that reports to your factory, such as a payment or a build, may no longer be heard by \
         everybody who heard it before. Nothing is lost. `{} caller list` shows which, and what to type so that a \
         project's members hear it.",
        brand::CLI
    )
}

/// What the daemon's own output says where a start could not look for them, or tell of them.
pub fn not_looked() -> String {
    format!(
        "Whether anything outside that signs its calls is of no project could not be looked for, so nobody was told \
         of it. The next start looks again. Until then `{} caller list` shows it.",
        brand::CLI
    )
}
