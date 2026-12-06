//! Who may ask an agent (decision 0012, §3): whoever opens every project it opens.

use kernel::{Error, Result};

use crate::{Agents, Slot};

impl Agents {
    /// Refuses unless `asker` opens every project `slot`'s agent opens (decision 0012, §3): an agent reads what it opens
    /// with its own credential, and what it answers is posted on its asker's leave. A person or an agent is held to it;
    /// the factory, a conductor and whatever asks for nobody in particular are not.
    pub(crate) async fn may_be_asked(&self, slot: &Slot, asker: &str) -> Result<()> {
        if !(asker.starts_with("user:") || asker.starts_with("agent:")) {
            return Ok(());
        }
        // An agent asking opens what it opens as it works: its rows and its own project.
        let asking = match asker.strip_prefix("agent:") {
            Some(name) => self.slot(name).await.ok(),
            None => None,
        };
        let theirs = match asking {
            Some(theirs) => self.principal_of(&theirs).opens,
            None => self.inner.studio.identity.opens_of_actor(asker),
        };
        let its = self.principal_of(slot).opens;
        if theirs.covers(&its) {
            return Ok(());
        }
        Err(Error::denied(format!(
            "`{}` opens {} too, which {asker} does not, and is asked only by whoever opens everything it does: whoever \
             manages the factory can narrow it to its own project (`{} agent narrow {}`)",
            slot.name,
            theirs.beyond(&its).join(", "),
            brand::CLI,
            slot.name
        )))
    }
}
