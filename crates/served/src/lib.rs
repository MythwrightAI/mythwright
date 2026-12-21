//! What the daemon serves over HTTP beside the routes of its API, and what
//! every request is held to before a route is looked at.
//!
//! Something attached to a message or a record, as it is handed to
//! whoever may read it ([`attachments`]); what a request carries of who it
//! is ([`carried`]); the client's files and the
//! notice that they were replaced ([`client`]);
//! whether a request was addressed to this daemon and comes from where it
//! may ([`guard`], with the names it answers to); what is sent past what a
//! route takes, read through before a refusal goes back ([`sent`]);
//! whether a request came from this machine or was brought by a proxy on
//! it ([`came`]); a
//! library's documents followed where they are and served as pages
//! ([`library`]); what a way in is ([`ways`]), and mockups and a
//! project's pages served under one ([`mockups`], [`pages`]); a project's
//! site published and served live ([`sites`]); what a search finds by
//! what it is called, as its asker may read it ([`named`]); where a
//! node listens, and waiting for its address to be let go of
//! ([`listening`]); what a start answers while a copy of another factory
//! is put in place for it ([`arriving`]), and being asked to stop
//! ([`asked`]); what may change anything held while the daemon takes
//! up what it was doing ([`resuming`]), and where a start's time went,
//! phase by phase ([`started`]), a board's rules as the column
//! menu shows them ([`rules`]), and a daemon asked to stop once what it
//! has in hand is done ([`drain`]); and the
//! store program, a store service that keeps records in one database file
//! and is run as a program of its own ([`store`]); what telling
//! followers and each person's inbox asks of the node ([`told`]), and
//! whether the program is a version other than the one last run
//! ([`ran`]); and
//! messages somebody saved, or a channel pins, as they are handed out
//! ([`marked`]); and every answer gzipped where it is worth it and
//! whoever asked takes it ([`squeezed`]); and what may change anything
//! done whole whether or not its caller stays for the answer ([`finished`]).
//!
//! It came out of the daemon (`api`) when that crate was at its ceiling:
//! none of it asked anything of the routes, and what it needs of the node
//! it is handed (the client, the names, the studio, the journal, what
//! follows files, the ways in). `api` offers each under the name it
//! always had (`api::ui`, `api::client_file`, `api::store`, `api::sent`),
//! keeps the routes of a library's pages and of mockups, each a call of
//! what is here, and adds what is registered here where it always was
//! ([`register`]).

pub mod arriving;
pub mod asked;
pub mod attachments;
pub mod came;
pub mod carried;
mod cleared;
pub mod client;
pub mod config;
pub mod documented;
pub mod drain;
pub mod events;
pub mod exported;
pub mod filed;
pub mod finished;
pub mod guard;
mod holding;
pub mod indexed;
pub mod library;
pub mod listening;
pub mod marked;
pub mod measured;
pub mod mockups;
pub mod modelled;
pub mod named;
pub mod pages;
pub mod plain;
pub mod ran;
pub mod removed;
pub mod resuming;
pub mod rules;
pub mod sent;
pub mod sites;
pub mod sitetopics;
pub mod spent;
pub mod squeezed;
pub mod started;
pub mod store;
pub mod three;
pub mod told;
pub mod ways;

use std::sync::Arc;

use runner::Registry;

pub use events::events;
pub use guard::Names;

/// Adds the action by which a behaviour tells the daemon a name it is
/// asked under (`system.answer_as`), with the events said here.
pub fn register(registry: &mut Registry, names: Arc<Names>) {
    guard::register(registry, names);
    registry.emits(events());
}
