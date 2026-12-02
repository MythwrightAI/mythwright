//! What the program says of itself, written out as pages: handed what this
//! program has (`manual::pages`), and put in a folder.
//!
//! Two things write them, and they come to the same pages. The command
//! (`docs export <folder>`) asks no daemon: it starts a factory of its own
//! in a folder nobody else has, with nobody in it and nothing installed,
//! for as long as it takes to read what that factory's actions and events
//! say of themselves ([`alone`]), and puts the pages in the folder it was
//! told ([`put_in`]). The action (`docs.export`) is a daemon's, and writes
//! into a folder of the project it is applied for, as whoever applied it
//! (`served::documented::register`). Either way what is described is what this program
//! brings, never what a package installed here brings, so that two copies
//! of one version write the same.
//!
//! The folder is replaced as a whole and only where an export wrote what
//! is in it, as a library written out as pages is (`studio::site::put`).

use std::collections::BTreeMap;
use std::net::SocketAddr;

use kernel::{Error, Result};
pub use served::documented::{pages, put_in};

use crate::{Config, Node};

/// The pages, with no daemon: a factory is started in a folder of its own
/// under the system's folder for such things, listening only on this
/// machine, read, stopped and taken away.
pub async fn alone() -> Result<BTreeMap<String, String>> {
    let dir = std::env::temp_dir().join(format!("{}-docs-{}", brand::CLI, &kernel::id::secret()[..12]));
    let config = Config {
        listen: SocketAddr::from(([127, 0, 0, 1], 0)),
        device: Some("docs".into()),
        // Nothing is started in it, so nothing is walled.
        walls: Some(crate::Walls::Open),
        disk: journal::Disk::Unwaited,
        ..Config::new(dir.join("data"))
    };
    let made = match Node::start(config).await {
        Ok(node) => {
            let made = pages(node.app.engine.registry());
            let left = node.stop().await;
            match left.first() {
                Some(why) => {
                    Err(Error::internal(format!("the factory the pages were read from did not stop: {why}")))
                }
                None => Ok(made),
            }
        }
        Err(err) => Err(err.context("starting a factory of its own to read what this program has")),
    };
    let _ = std::fs::remove_dir_all(&dir);
    made
}
