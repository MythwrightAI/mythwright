//! Where people and agents talk.
//!
//! Channels, who is in each, what was said there and what is attached to
//! it ([`channels`], [`attachments`]); the one bot that says what the
//! factory's behaviours say ([`speaker`]); what a bot with a command
//! answers ([`answered`]); what the factory's bot does when it is spoken
//! to, by asking the daemon's routes as whoever spoke ([`bidden`]); and
//! what a behaviour can do in a channel. A
//! conversation is the factory's and no project's thing, and nothing
//! here knows a table, a board or a project's files.
//!
//! It came out of what people and agents work in (`studio`) when that
//! reached the most lines a crate may have: it was a part that asked
//! nothing of the rest. `studio` still opens it, and offers each thing
//! under the name it always gave (`studio::Channels`, `studio::channels`,
//! `studio::speaker`, `Studio::channels`). Its actions are added to a
//! registry by the studio, among its own and where they always were
//! ([`register`], [`answered::register`]), and its tables are still
//! listed with the studio's (`folders::studio_copy`, `studio::apart`), which is
//! where a copy of a factory and the move of a project read them.

mod actions;
pub mod answered;
mod approving;
pub mod archived;
pub mod arranging;
mod asking;
pub mod attachments;
mod begunsteps;
pub mod bidden;
pub mod bots;
mod box_access;
mod catalogued;
pub mod channels;
pub mod commanded;
pub mod commented;
pub mod conversed;
pub mod councilled;
pub mod decided;
pub mod discussed;
pub mod docs;
pub mod door;
pub mod events;
pub mod followed;
pub mod followers;
pub mod following;
mod forgotten;
mod heard;
pub mod inbox;
pub mod inboxed;
pub mod invited;
mod joined;
pub mod kept;
pub mod limited;
pub mod managed;
mod nearly;
pub mod notices;
pub mod noticing;
pub mod pins;
pub mod posted;
mod raised;
pub mod reacted;
mod reading;
pub mod registering;
pub mod renamed;
pub mod said;
pub mod saved;
pub mod savedlines;
mod schema;
pub mod speaker;
pub mod tabs;
pub mod taken;
pub mod telling;
mod threads;
pub mod trashed;
mod typing;
pub mod unattached;

use runner::Registry;

pub use archived::Archived;
pub use attachments::{Attachment, Attachments, Posted};
pub use channels::{Channel, Channels, Member, Message, Place, Placing};
pub use conversed::Conversing;
pub use door::Asked;
pub use inbox::Inbox;
pub use kept::Reader;
pub use speaker::{SaidBy, Speaker};

/// The names the tables kept here are migrated under, each with how
/// many steps this build knows of it: four lines of `folders::studio_copy::KNOWS`,
/// which is what a copy of a factory is held to.
pub const KNOWS: [(&str, usize); 4] = [
    ("attachments", attachments::SCHEMA.len()),
    ("channels", channels::SCHEMA.len()),
    ("inbox", inbox::SCHEMA.len()),
    ("follows", following::SCHEMA.len()),
];

/// Adds what a behaviour can do in a channel (`channel.ensure`,
/// `channel.post`, `channel.join`, `channel.leave`) and what it tells
/// somebody (`inbox.tell`) to `registry`: asked
/// by the studio where its own actions are added, so that they are
/// listed where they always were.
pub fn register(registry: &mut Registry, channels: &Channels) {
    actions::register(registry, channels);
}
