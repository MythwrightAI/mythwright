//! A project's settings as plain TOML files beside its rows.
//!
//! The rows that say how a project's work goes (its fleet's agents,
//! stages and segments, its board's buttons, who is told what, what runs
//! its pipelines, its flags) are each mirrored in a file of the project's
//! own folder, `<product>/<kind>.toml` ([`file`]), so that a person or an
//! agent can read them as one text, change them as text and have a
//! change reviewed as a diff. The rows are what the factory goes by: the
//! file says them.
//!
//! Both ways are kept. A row written anywhere (the client, `record set`,
//! a behaviour's step) has the file written again from the rows, with the
//! next version, said as `settings.written` in the write that records it
//! ([`Settings::look`]). A file applied (`settings apply`, or a file
//! followed as it changes) is read strictly, each row checked as a write
//! of it would be, and every row it changes, adds or takes away is
//! written in one write with `settings.applied` ([`Settings::apply`]):
//! all of it, or, refused, none, with a sentence a line of what is wrong.
//!
//! Which version of the rows a file was written from is kept with the
//! rows (`settings` in the journal that keeps the project's records), so
//! that a file written from an earlier version than the rows are at now
//! is not applied over what changed since unless that is asked for
//! (`over`), and a file changed while the rows changed too is written
//! over by neither: it is said to differ (`settings.differs`).
//!
//! Begun by asking for the files once (`settings export`); a project that
//! never asked has no files written into its folder.
//!
//! A project's pipelines that fill a table are rows of its `fills`, said
//! in its pipelines file beside its triggers, and run as [`fills`] says.

pub mod connected;
pub mod due;
pub mod events;
pub mod expiring;
pub mod file;
pub mod fills;
mod followed;
mod kept;
mod named;
pub mod printed;
pub mod printed_connect;
pub mod ran;
pub mod reminders;
pub mod reports;
pub mod retained;
pub mod run_mode;
pub mod runs_kept;
pub mod versions;

pub use fills::Fills;
pub use followed::{Following, NEVER, allowed, followed_scopes};
pub use kept::{Applied, Kept, Looked, NAMESPACE, Settings, Shown};
pub use reports::Reports;

/// Says what this crate emits, and the actions of the pipelines that fill a table ([`fills`]) and keep one ([`retained`]),
/// and the factory's saying that a row's time of day came ([`due`]).
/// `began` is when the daemon began, by its clock: a retention pipeline's round due before then was due while it was
/// stopped, and says so (`retained`).
pub fn register(registry: &mut runner::Registry, studio: &studio::Studio, began: i64) {
    registry.emits(events::events());
    fills::register(registry, studio);
    retained::register(registry, studio, began);
    due::register(registry);
}
