//! A package as it is listed for whoever may read agents: what it is,
//! whether its program is here, what it says to someone who does not have
//! it, and what it brings. It came out of the daemon's routes (`api`'s
//! `routes/collab.rs`) when that crate was at its ceiling.

use serde_json::{Value, json};

use crate::Extension;

impl Extension {
    /// This package as it is listed (`/api/extensions`).
    pub fn listed(&self) -> Value {
        let (version, requires) = self.versioned.listed();
        json!({
            "name": self.name,
            "title": self.title,
            "description": self.description,
            // Its own version, and what it needs of the program's and of other packages' (card 298).
            "version": version,
            "requires": requires,
            "program": self.program,
            "available": self.available(),
            "models": self.models_kind(),
            // What the package has to say to someone who does not have its program.
            "install": self.install,
            // What its program may take of the environment of whoever runs the daemon (card 1188).
            "variables": self.variables,
            // What it brings: an agent, actions, behaviours, or several of them.
            // An action is described as every action is (`/api/actions`).
            "agent": self.agent,
            "actions": self.actions.values().map(|action| &action.spec).collect::<Vec<_>>(),
            "blueprints": self.behaviours.keys().collect::<Vec<_>>(),
            // How it runs a page's blocks of code, where it does: a runner for each language, and the limits.
            "runners": self.runs.as_ref().map(crate::runners::Runners::listed),
            // What its manifest still says of blueprints, passed over.
            "retired": self.retired,
        })
    }
}
