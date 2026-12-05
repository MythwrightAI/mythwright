//! Whoever follows something, and each person's bell, are told for the
//! life of the node by what `served::told` asks of it: what is handed to
//! that, and what the routes of follows ask of it.

use crate::state::App;

/// What telling asks of the node.
pub(crate) fn told(app: &App) -> served::told::Told {
    served::told::Told {
        journal: app.journal.clone(),
        engine: app.engine.clone(),
        studio: app.studio.clone(),
    }
}
