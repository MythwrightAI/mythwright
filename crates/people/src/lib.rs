//! Who is who.
//!
//! People's accounts and sessions, invitations to register, and the
//! credentials given to keys, agents and devices ([`identity`],
//! [`invited`]), what an invitation to register brings and those that
//! wait bringing something ([`arriving`], [`bringing`]), invitations to enrol, for an agent the factory does
//! not start ([`enrolled`]), what a person is given beyond their role
//! ([`given`]), somebody a service outside vouches
//! for ([`outside`]), the issuers its owner named by key to say so and the
//! statements they sign ([`issuers`], [`stated`]), a service outside that proves each call by
//! signing it ([`callers`]), what somebody is named by after an `@`
//! ([`handle`]), the owner a factory makes as it first starts and the
//! links that sign somebody in once ([`opened`]), the themes somebody makes for the client, which
//! are kept with their account ([`themes`]), and how they arranged the
//! client's side panel, how a time is written for them and how what they
//! read looks, and what they changed of a view and keep to themselves
//! until saved, each kept the same way ([`arranged`], [`clocked`],
//! [`appearance`], [`drafted`]), and the keys they bound to the
//! client's commands themselves ([`keymap`]), and the private notes
//! they keep on members, seen by nobody else ([`noted`]): which it keeps
//! as text and acts on none of; and who opens which project and workspace
//! ([`membered`], decision 0012), which it knows by their ids alone; and the grants a person gives an agent to say
//! things for them, and their uses ([`granted`], decision 0029). It
//! stands on the journal and on nothing above it, and knows no project's
//! row, table or channel.
//!
//! It came out of what people and agents work in (`studio`) when that
//! reached the most lines a crate may have: it was the part that asked
//! nothing of the rest. `studio` still opens it, and offers each thing
//! under the name it always gave (`studio::Identity`, `studio::identity`,
//! `Studio::identity`). Its tables are still listed with the studio's
//! (`folders::studio_copy`, `studio::apart`), which is where a copy of a factory
//! and the move of a project read them.

pub mod appearance;
pub mod arranged;
pub mod arriving;
pub mod bringing;
pub mod callers;
pub mod clocked;
pub mod drafted;
pub mod elevated;
pub mod enrolled;
pub mod events;
pub mod given;
pub mod granted;
pub mod groups;
pub mod handle;
pub mod hashing;
pub mod heldto;
pub mod holders;
pub mod identity;
pub mod invited;
pub mod issued;
pub mod issuers;
pub mod joined;
pub mod keymap;
pub mod keys;
pub mod membered;
pub mod noted;
pub mod opened;
pub mod outside;
pub mod stated;
pub mod terminal;
pub mod themes;

pub use appearance::Appearance;
pub use arranged::Arranged;
pub use arriving::Arriving;
pub use bringing::{Bringing, Rebrought};
pub use clocked::Clocked;
pub use drafted::Drafted;
pub use granted::{Grant, Grants, Voucher};
pub use groups::{Group, Groups};
pub use handle::{handle, held, named};
pub use hashing::Hashing;
pub use identity::{Account, Came, Credential, CredentialKind, Identity, SignedIn};
pub use issuers::{Ended, Issuer, Named};
pub use keymap::Keymaps;
pub use keys::Withdrawing;
pub use membered::{Kept, Membered, Reach};
pub use noted::Noted;
pub use themes::Themes;

/// The names the tables kept here are migrated under, each with how many
/// steps this build knows of it: twelve lines of `folders::studio_copy::KNOWS`,
/// which is what a copy of a factory is held to.
pub const KNOWS: [(&str, usize); 12] = [
    ("identity", identity::SCHEMA.len()),
    ("themes", themes::SCHEMA.len()),
    ("arranged", arranged::SCHEMA.len()),
    ("clocked", clocked::SCHEMA.len()),
    ("groups", groups::SCHEMA.len()),
    ("appearance", appearance::SCHEMA.len()),
    ("drafted", drafted::SCHEMA.len()),
    ("keymaps", keymap::SCHEMA.len()),
    ("membered", membered::SCHEMA.len()),
    (membered::UPGRADE, membered::SEED.len()),
    ("grants", granted::SCHEMA.len()),
    ("notes", noted::SCHEMA.len()),
];
