//! What a project and an agent are set up with as somebody asks, by the
//! behaviours that ship: what a new project starts with ([`usual`], by
//! `std/project`, whose one action is [`given`], and the setups a factory
//! keeps of its own, [`setups`]), and an agent added by hand ([`byhand`]).
//! Each is applied as whoever asked, exactly
//! as they could apply or write it by hand, so nothing is made here that
//! there is not one other way to come by.
//!
//! It came out of `api` when that crate was at its ceiling, and serves
//! nothing: the routes there ask it, handed what they need of the daemon
//! (the runner, the studio, the agents, where projects keep their own
//! behaviours), and `api` offers it under the names it always had
//! (`api::usual`, `api::byhand`).

pub mod begun;
pub mod borrowed;
pub mod byhand;
pub mod events;
pub mod examples;
pub mod featured;
pub mod fenced;
pub mod followed;
pub mod given;
pub mod grown;
pub mod kinds;
pub mod loaded;
pub mod owed;
pub mod rearranged;
pub mod released;
pub mod retired;
pub mod setups;
pub mod started;
pub mod usual;

pub use given::register;
