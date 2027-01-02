//! What a file of a project posted as that file (`talk::attachments::Posted`) is now, as somebody may read it: the one
//! place it is asked, for whoever is shown the message (`served::attachments`) and for the agents told of it
//! (`agents::heard`).
//!
//! **Who.** A message that names a file hands over a place and not the file, and who may go there is the project's to
//! say (decision 0012). So whether they open the project is asked before anything else, and somebody who does not is
//! told that it is kept from them and nothing more, not even whether it is still there. A copy is the way of handing a
//! file to everybody who reads the channel, and is nothing asked about here.

use kernel::Principal;

use crate::{Posted, Studio};

/// The state of `file` as `who` may read it (`there`, `gone` or `kept` from them) and, where it is there, its size.
/// Nothing is read of one they may not read.
pub async fn standing(studio: &Studio, who: &Principal, file: &Posted) -> (&'static str, u64) {
    let projects = &studio.projects;
    if !who.opens(&file.project) || who.require("projects:read").is_err() {
        return ("kept", 0);
    }
    if projects.dir_of(&file.project).is_none() {
        return ("gone", 0);
    }
    if projects.may_read_path(&file.project, &file.path, who).await.is_err() {
        return ("kept", 0);
    }
    match projects.stat(&file.project, &file.path).await {
        Ok(entry) if !entry.dir => ("there", entry.size),
        _ => ("gone", 0),
    }
}
