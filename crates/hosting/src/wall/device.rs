//! A wall that shows the whole device only to read, and a few places of it to
//! change: for a program of the daemon's own that goes by whatever the person has
//! set, wherever that is, and is to write in one place (`crate::written`).
//!
//! It is said here, beside every other wall, and made by the same door
//! ([`Walls::held_as`]): no source outside this folder says a word of a holder's.

use std::ffi::OsString;
use std::path::PathBuf;

use super::Walls;

/// What may be done with a place that is laid over the device.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum May {
    Read,
    Change,
}

/// The whole device, to read; and devices of its own, with a place for what is
/// not kept, since the system's own is not to be written.
const ONLY_READ: [&str; 5] = ["--ro-bind", "/", "/", "--dev", "/dev"];

impl Walls {
    /// What to start in place of a command so that it sees the whole device and
    /// may change only what `places` say, each by its own whole path; begun in
    /// `work`. Nothing put in the place of one of them once it is planned is
    /// shown, made or emptied for it.
    pub fn held_over_the_device(
        &self,
        mut places: Vec<(May, PathBuf)>,
        work: Option<PathBuf>,
    ) -> Result<Vec<OsString>, String> {
        // The outer before what is in it.
        places.sort_by_key(|(_, at)| at.components().count());
        let mut words: Vec<OsString> = ONLY_READ.map(OsString::from).into();
        for (may, at) in places {
            let how = match may {
                May::Read => "--ro-bind",
                May::Change => "--bind",
            };
            words.extend([how.into(), at.clone().into(), at.into()]);
        }
        words.extend(work.into_iter().flat_map(|work| ["--chdir".into(), work.into()]));
        self.held_as(words, Vec::new())
    }
}
