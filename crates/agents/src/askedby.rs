//! Who may ask an agent (decision 0012, §3): whoever opens every project it opens.

use kernel::{Error, Opens, Result};

use crate::{Agents, Slot};

impl Agents {
    /// What `actor` opens now, as it asks an agent or names one in words: an agent, what it opens as it works (its rows
    /// and its own project); a key, what its maker opens; anybody else, what is said of them (`opens_of_actor`).
    pub(crate) async fn opens_of(&self, actor: &str) -> Opens {
        let identity = &self.inner.studio.identity;
        if let Some(name) = actor.strip_prefix("agent:")
            && let Ok(agent) = self.slot(name).await
        {
            return self.principal_of(&agent).opens;
        }
        if actor.starts_with("key:") {
            let key = identity.holder(actor).await.ok().flatten();
            return key.map_or_else(Opens::nothing, |key| key.opens);
        }
        identity.opens_of_actor(actor)
    }

    /// Refuses unless `asker` opens every project `slot`'s agent opens (decision 0012, §3): an agent reads what it opens
    /// with its own credential, and what it answers is posted on its asker's leave. A person, a key (which opens what its
    /// maker does) or an agent is held to it; the factory, a conductor and whatever asks for nobody in particular are
    /// not. The refusal names no project, and is the same of an agent that opens everything as of any other: what the
    /// agent opens beyond its asker, and how much that is, is just what they are not to be told of.
    pub(crate) async fn may_be_asked(&self, slot: &Slot, asker: &str) -> Result<()> {
        if !(asker.starts_with("user:") || asker.starts_with("agent:") || asker.starts_with("key:")) {
            return Ok(());
        }
        let (theirs, its) = (self.opens_of(asker).await, self.principal_of(slot).opens);
        if theirs.covers(&its) {
            return Ok(());
        }
        Err(Error::denied(format!(
            "`{0}` opens projects you do not open, and is asked only by whoever opens everything it does: whoever \
             manages the factory can narrow it to its own project (`{1} agent narrow {0}`)",
            slot.name,
            brand::CLI
        )))
    }
}
