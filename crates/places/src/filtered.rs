//! A file that a filter of the person's was to change and could not is not
//! kept as it is (`kernel::git::filtered`): git, asked to take files in, is
//! told to stop there, and what is to be done is said after its own words. It
//! is the person's to do, so a step that meets it fails, and does not answer
//! with what was in the way for whoever did the work to put right.

use std::path::Path;
use std::process::Command;

use kernel::git::filtered;
use runner::ActionError;

use super::{Place, Said};

impl Place {
    /// Tells `git`, which is to take in files of `dir`, that each filter there
    /// has to do its work, but for one of which the settings say whether it has.
    pub(super) async fn all_filtered(&self, dir: &Path, git: &mut Command) -> Result<(), ActionError> {
        let said = self.read(dir, filtered::FILTERS).await?;
        let filters = filtered::to_require(said.code, &said.out, &said.err).map_err(ActionError::new)?;
        filtered::require(git, &filters);
        Ok(())
    }
}

/// What git `said`, asked to take files in, with what to do where it stopped at
/// one that a filter did not change.
pub(super) fn with_what_to_do(mut said: Said) -> Said {
    if let Some(unfiltered) = unfiltered(&said) {
        said.err = format!("{}. {}", said.err.trim_end().trim_end_matches('.'), unfiltered.says());
    }
    said
}

/// The file it stopped at so, where that is why it did not do what was asked.
pub(super) fn unfiltered(said: &Said) -> Option<filtered::Unfiltered> {
    if said.ok() { None } else { filtered::unfiltered(&said.err) }
}
