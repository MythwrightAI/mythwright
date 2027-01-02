//! Packages: what a package says, and how a turn of its
//! program is run.
//!
//! A package is what the application is not, read from its manifest
//! ([`extension::MANIFEST`]): the program it runs and how one turn is put
//! to it and read ([`extension`], [`adapter`], [`running`]), the actions it
//! declares and how one is done ([`declared`], [`program`],
//! [`performed`]), the behaviours it brings and what a manifest from
//! before says that is no longer read ([`brought`]), what it shows of a
//! repository ([`shown`]), how its program is handed a sign-in
//! ([`handed`]), what that program needs behind a wall ([`walled`]), what the program of a held agent is handed of what any other reads by itself ([`goesby`]), the helpers a turn's program started ([`helped`]), what the program its actions run may take of the person's environment ([`variables`]), its version and what it needs ([`versioned`]), where an installed one came from ([`origin`]), several put in place as one step on disk ([`staged`]) and a package read out of an archive ([`archived`]), and when a turn of it that failed is tried once more ([`retried`]); the built-in assistant, the program of no package ([`builtin`], [`real`]); and what a turn is handed and shown that asks nothing of an agent ([`signins`], [`keys`], [`walled::seen`]). None of it asks anything of the agents.
//!
//! It came out of `agents` whole when that crate was at its ceiling: what
//! of it needs the agents (which packages are installed, an agent's wall
//! and home, and the actions a package brings while it is installed) stayed there, and `agents` offers everything here under the
//! names it always had (`agents::extension`, `agents::adapter`,
//! `agents::Turn`, `agents::walled::Behind`, ...). Nothing here says an
//! event.

pub mod adapter;
pub mod archived;
pub mod brought;
pub mod builtin;
mod checked;
pub mod commands;
pub mod declared;
pub mod extension;
pub mod goesby;
pub mod handed;
pub mod helped;
pub mod keys;
mod listed;
pub mod modes;
pub mod origin;
pub mod performed;
pub mod planned;
pub mod program;
pub mod prompts;
pub mod reading;
pub mod real;
pub mod retried;
pub mod runners;
pub mod running;
pub mod shown;
pub mod signins;
pub mod staged;
mod started;
pub mod unasked;
pub mod variables;
pub mod versioned;
pub mod walled;

pub use adapter::{Adapter, Failure, Reply, Turn};
pub use extension::{Extension, MANIFEST, Model};

/// How much an agent may do on its own. A package says what each means to
/// its program.
pub const PERMISSIONS: &[(&str, &str)] = &[
    ("read", "look, and change nothing"),
    ("edit", "change files where it works"),
    ("full", "anything, unasked"),
];

/// What the slot of an agent this factory does not start says runs it: a
/// word no package may be called (`agents::external`).
pub const EXTERNAL: &str = "external";
