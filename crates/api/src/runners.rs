//! What runs a page's blocks of code: the first installed package that says runners and that the page's
//! project may use. Where every such package is turned off for it, the last refusal is said, so that a
//! block names why it does not run rather than that nothing could.

use agents::Agents;
use kernel::Error;
use std::sync::Arc;

pub(crate) fn finder(installed: Agents) -> ran::Finder {
    Arc::new(move |project| {
        let mut off = None;
        for ext in installed.extensions() {
            let Some(runners) = &ext.runs else { continue };
            match installed.check_extension(&ext.name, "runners", project) {
                Ok(()) => return Ok(Some(ran::Runs { package: ext.name.clone(), runners: runners.clone() })),
                Err(err) => off = Some(Error::not_found(err.message)),
            }
        }
        off.map_or(Ok(None), Err)
    })
}
