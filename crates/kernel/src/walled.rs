//! Folders shared by a fleet row and the slot it brings up.

use std::path::{Component, Path};

use crate::{Error, Result};

/// What a slot is told it may read or change, as it is kept: each written
/// from the top or from `~`, and none that climbs.
pub fn folders(said: &[String], what: &str) -> Result<Vec<String>> {
    let mut kept: Vec<String> = Vec::new();
    for written in said.iter().map(|written| written.trim()).filter(|written| !written.is_empty()) {
        let from_home = written == "~" || written.starts_with("~/");
        let climbs = Path::new(written).components().any(|part| matches!(part, Component::ParentDir));
        if !(from_home || written.starts_with('/')) || climbs {
            return Err(Error::invalid(format!(
                "`{written}` cannot be among what an agent {what} behind its wall: a folder or a file is written from the top (`/opt/tools`) or from the home of whoever runs the daemon (`~/.cargo`), with no `..` in it"
            )));
        }
        if !kept.iter().any(|known| known == written) {
            kept.push(written.to_string());
        }
    }
    Ok(kept)
}
