//! Sign-ins the factory holds, as they are kept and handed: what one is
//! as it is listed (never with its value), what is in hand of each, what
//! a program is started with for a turn that holds one, and the file a
//! value is kept in.
//!
//! The mechanism that keeps, holds, gives back, sets aside and hands
//! them over is the agents' (`agents::signins`, which says what a
//! sign-in is and offers these under the names they always had); this
//! is what of it asks nothing of an agent.

use std::collections::BTreeMap;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use tokio::sync::Notify;

use crate::handed::Kind;

/// What a slot says to draw any subscription of its package, or any key.
/// No sign-in can be called one of these, or a kind's name.
pub const SUBSCRIPTION: &str = "subscription";
pub const KEY: &str = "key";

/// A turn that holds a sign-in.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Holder {
    pub slot: String,
    pub turn: String,
    /// When it was handed over, in milliseconds since 1970.
    pub since: i64,
}

/// A sign-in as it is listed. It never has the value.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SignIn {
    pub name: String,
    /// The agent package whose program it signs in.
    #[serde(rename = "for")]
    pub package: String,
    /// `key`, `token` or `folder`.
    pub kind: &'static str,
    /// How many turns may hold it at once.
    pub at_once: u32,
    /// For a folder: where it is.
    pub folder: Option<String>,
    /// When it was last handed out.
    pub last_used: Option<i64>,
    pub held_by: Vec<Holder>,
    /// Set aside until then, having reached its limit.
    pub aside_until: Option<i64>,
    pub aside_why: Option<String>,
    pub created: i64,
}

/// A sign-in to add, or to put in place of the one of its name.
#[derive(Clone, Debug, Default)]
pub struct NewSignIn {
    pub name: String,
    pub package: String,
    pub kind: String,
    /// The value of a key or a token.
    pub value: Option<String>,
    /// Where a folder is.
    pub folder: Option<String>,
    pub at_once: Option<u32>,
}

/// A sign-in as the factory keeps it in hand.
pub struct Kept {
    pub kind: Kind,
    pub shown: SignIn,
}

impl Kept {
    pub fn aside(&self, now: i64) -> Option<i64> {
        self.shown.aside_until.filter(|until| *until > now)
    }

    pub fn free(&self, now: i64) -> bool {
        self.aside(now).is_none() && self.shown.held_by.len() < self.shown.at_once as usize
    }
}

/// Every sign-in, and what tells a waiting turn that something changed.
#[derive(Default)]
pub struct Pool {
    pub kept: Mutex<BTreeMap<String, Kept>>,
    pub changed: Notify,
}

/// A sign-in's folder as its row has it, said as a whole path is said
/// now. On Windows a program from before whole paths were said plainly
/// (`kernel::whole`) wrote the system's long form of it (`\\?\C:\…`),
/// which is the same folder and other text: the folder added again
/// under another name was not seen to be a sign-in already, and a
/// program was handed the long form to keep its sign-in in. Read so, a
/// row is the folder that was written down, wherever it is compared or
/// handed on. Only there (`windows`): anywhere else a name may begin as
/// a long form does, and is left as it is, as `whole::said_plainly`
/// leaves it.
pub fn folder_kept(written: String, windows: bool) -> String {
    if windows { kernel::whole::plainly(&written) } else { written }
}

/// What a program is started with for a turn that holds a sign-in.
pub struct Handed {
    /// The variables its environment gains, and those it loses.
    pub gains: BTreeMap<String, String>,
    pub loses: Vec<String>,
    /// The value of a key or a token, and the name it is said by instead.
    pub secret: Option<(String, String)>,
    /// The folders it was handed: the sign-in's own, where it is one, and
    /// the slot's in place of the program's usual. Behind a wall these are
    /// what it is shown to sign in with.
    pub folders: Vec<std::path::PathBuf>,
}

impl Handed {
    /// Whether its program is told a folder to keep its own things in,
    /// in place of where it usually keeps them in its home: what it reads
    /// there is then found there and not under its home.
    pub fn moves_its_folder(&self) -> bool {
        self.gains
            .values()
            .any(|value| self.folders.iter().any(|folder| folder.as_path() == std::path::Path::new(value)))
    }

    /// The same as [`Handed::unsaid`] for something that has the program's
    /// environment and not this: the variables the value is in, and what
    /// it is said as in its place. `None` where it was handed a value that
    /// is in no variable, which only what holds the value can take out.
    pub fn unsay(&self) -> Option<Vec<(String, String)>> {
        let Some((value, name)) = &self.secret else { return Some(Vec::new()) };
        let within: Vec<(String, String)> = self
            .gains
            .iter()
            .filter(|(_, held)| *held == value)
            .map(|(variable, _)| (variable.clone(), format!("[the sign-in `{name}`]")))
            .collect();
        (!within.is_empty()).then_some(within)
    }

    /// What the program said, with the value it was handed taken out. A
    /// program that repeats its key, in an answer or in the words it fails
    /// with, would otherwise have it written down with the turn.
    pub fn unsaid(&self, said: &str) -> String {
        match &self.secret {
            // Too short to be told from ordinary words is too short to
            // be a secret.
            Some((value, name)) if value.len() >= 6 && said.contains(value.as_str()) => {
                said.replace(value.as_str(), &format!("[the sign-in `{name}`]"))
            }
            _ => said.to_string(),
        }
    }
}

/// Makes a file that only its owner can read from the moment it exists.
pub fn write_private(path: &std::path::Path, value: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700))?;
        }
    }
    // Never there with what it had and another's leave to read it.
    let _ = std::fs::remove_file(path);
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(path)?.write_all(value)
}
