//! The Trash as the routes ask it: of the factory the node is, with what goes with a project deleted for good, and
//! what a route that deleted something answers. `api`'s own routes of the Trash ask it here too (`api::trash`).

use serde_json::{Value, json};

use crate::App;

/// The Trash of the factory the app is.
pub fn of(app: &App) -> trash::Trash {
    // What runs for a project deleted for good, and its agents, go with it
    // (`agents::forgotten`), as the system: whoever deleted it was held to
    // what stopping each and taking each away takes, before anything was
    // deleted (`asks`), and the Trash empties itself as the system.
    let (agents, engine) = (app.agents.clone(), app.engine.clone());
    let also: trash::Also = std::sync::Arc::new(move |project: String| {
        let (agents, engine) = (agents.clone(), engine.clone());
        Box::pin(async move {
            agents.forget_project(&project, &engine, &kernel::Principal::system()).await.map(drop)
        })
    });
    let (agents, engine) = (app.agents.clone(), app.engine.clone());
    let asks: trash::Asks = std::sync::Arc::new(move |project: String, by: kernel::Principal| {
        let (agents, engine) = (agents.clone(), engine.clone());
        Box::pin(async move { agents.may_forget_project(&project, &engine, &by).await })
    });
    trash::Trash::of(&app.studio, &app.journal)
        .with_secrets(app.hosting.secrets().ok())
        .with_engine(app.engine.clone())
        .with_also(also, asks)
}

/// What a route that deleted something answers: what it is in the
/// Trash, and how long it is kept there; nothing of either where it went
/// at once.
pub async fn moved(app: &App, trash: Option<String>) -> Value {
    let days = of(app).kept().await.days;
    json!({ "ok": true, "trash": trash, "kept": trash.as_ref().map(|_| days) })
}
