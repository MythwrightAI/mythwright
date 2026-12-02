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

/// Which kind of table `name` of `project` is: its board, a library, or a table.
pub(crate) async fn table_kind(app: &App, project: &str, name: &str) -> Option<&'static str> {
    told(app).table_kind(project, name).await
}

/// What the thing `kind` and `thing` name is called, as a line says it.
pub(crate) async fn title_of(app: &App, kind: &str, thing: &str) -> String {
    told(app).title_of(kind, thing).await
}

/// What a row or a page is called where it says; nothing where it is gone.
pub(crate) async fn label_of(app: &App, record: &str) -> String {
    told(app).label_of(record).await
}
