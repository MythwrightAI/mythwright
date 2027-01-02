//! What the program says of itself: the help of its command line, the
//! guides it carries, and all of it written out as pages.
//!
//! It came out of the command line so that the two things that write the
//! pages, the command (`docs export`, which asks no daemon) and the action
//! a daemon runs (`docs.export`), are one function of plain values
//! ([`pages::pages`]). It stands on the language and on nothing that runs:
//! what a device has of actions and events, and the behaviours that ship,
//! are handed to it.

mod help;
mod help_asked;
mod help_board;
mod help_channels;
mod help_code;
mod help_conducted;
mod help_copies;
mod help_desktop;
mod help_elevated;
mod help_envs;
mod help_factory;
mod help_first;
mod help_folders;
mod help_granted;
mod help_history;
mod help_issued;
mod help_limits;
mod help_measured;
mod help_members;
mod help_more;
mod help_notices;
mod help_packages;
mod help_pages;
mod help_pins;
mod help_pipeline;
mod help_queue;
mod help_resource;
mod help_steps;
mod help_stopping;
mod help_storage;
mod help_table;
mod help_templates;
mod help_trash;
mod help_wall;
mod help_who;
mod lined;

pub mod args;
pub mod commands;
pub mod guides;
pub mod held;
pub mod offered;
pub mod pages;
pub mod printed;
pub mod read;
pub mod routes;

pub use commands::EVERYWHERE;
pub use help::{overview, topic};

/// This program's version, which every page written out says.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The notes of each release, as they were when this program was built
/// (`docs/releases.md`): an installed copy has them with no checkout.
pub const RELEASES: &str = include_str!("../../../docs/releases.md");
