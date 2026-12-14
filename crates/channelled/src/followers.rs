//! Whoever follows something, and each person's inbox of news, are told for the
//! life of the node by what `served::told` asks of it: what is handed to
//! that, and what the routes of follows ask of it.

use crate::App;

/// What telling asks of the node.
pub fn told(app: &App) -> served::told::Told {
    served::told::Told {
        journal: app.journal.clone(),
        engine: app.engine.clone(),
        studio: app.studio.clone(),
    }
}
