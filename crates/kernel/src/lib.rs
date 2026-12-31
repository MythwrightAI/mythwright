//! Types every layer shares.
//!
//! Nothing here does I/O beyond reading the clock and the system's random
//! source, and asking the system where a path leads (`whole`). Keeping this
//! crate small and stable matters: everything depends on it, so a change
//! here rebuilds the world.

// Split out to keep this crate under its size, offered under the names they always had.
pub use work::{
    cards, discussed, gathered, guarded, named, nested, parted, pool, pressed, putback, queues, remembered,
    tickets,
};
pub mod added;
pub mod addressed;
pub mod anchor;
pub mod answered;
pub mod approvals;
pub mod article;
pub mod asking;
pub mod became;
pub mod body;
pub mod bookmarks;
pub mod booting;
pub mod brought;
pub mod came;
pub mod cancel;
pub mod chain;
pub mod clock;
pub mod columns;
pub mod contents;
pub mod cookie;
pub mod deepest;
pub mod desktop;
pub mod duration;
pub mod emoji;
pub mod error;
pub mod event;
pub mod experiments;
pub mod fenced;
pub mod first;
pub mod flags;
pub mod following;
pub mod git;
pub mod given;
pub mod gltf;
pub mod go;
pub mod graph;
pub mod html;
pub mod id;
pub mod importmap;
pub mod inked;
pub mod inside;
pub mod installed;
pub mod joined;
pub mod looked;
pub mod members;
pub mod memory;
pub mod merged;
pub mod near;
pub mod onarticle;
pub mod opens;
pub mod outline;
pub mod parts;
pub mod paths;
pub mod pinned;
pub mod place;
pub mod principal;
pub mod ranked;
pub mod rows;
pub mod shared;
pub mod sites;
pub mod sought;
pub mod spent;
pub mod spoken;
pub mod stamped;
pub mod storage;
pub mod talked;
pub mod text;
pub mod topics;
pub mod trash;
pub mod versions;
pub mod walked;
pub mod walled;
pub mod whole;
pub mod why;
pub mod worded;

use std::future::Future;
use std::pin::Pin;

pub use cancel::Cancel;
pub use chain::Chain;
pub use clock::{Clock, ManualClock, SystemClock};
pub use error::{Error, ErrorKind, Result};
pub use event::{Event, Source};
pub use opens::Opens;
pub use principal::{Principal, PrincipalKind};

/// A boxed future. Traits that cross crate boundaries return this instead of
/// being generic or using a proc macro: one concrete type at the seam keeps
/// monomorphised code out of every caller.
/// What the owner a factory makes as it first starts is called until they
/// say what they are called (`people::opened`): a placeholder, and nothing
/// of the machine or of whoever runs it. The workspace made with them is
/// called `Unnamed workspace` meanwhile (`workspaces::called_after`).
pub const UNNAMED: &str = "Unnamed";

pub type BoxFut<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// JSON object, the shape of most payloads.
pub type Fields = serde_json::Map<String, serde_json::Value>;

/// Builds a [`Fields`] from a `json!` object literal.
pub fn fields(value: serde_json::Value) -> Fields {
    match value {
        serde_json::Value::Object(map) => map,
        _ => Fields::new(),
    }
}
