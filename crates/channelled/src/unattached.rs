//! Something taken off a message (card 1067), and which messages attach a
//! file of a project, as the routes ask `talk::unattached`: whoever may
//! change the message takes an attachment off it, a copy going into the
//! Trash as anything deleted does and a file of a project staying where it
//! is; and moving a file to the Trash asks first which messages attach it.

use axum::extract::{Path, Query, State};
use axum::routing::{delete, get};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::{ApiResult, App, Auth};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/messages/{message}/attachments/{id}", delete(remove))
        .route("/projects/{id}/attached", get(attached))
}

/// Takes the attachment off the message: what the message says of it now,
/// and, for a copy, what it is in the Trash and how long it is kept there.
async fn remove(
    State(app): State<App>,
    Auth(who): Auth,
    Path((message, id)): Path<(String, String)>,
) -> ApiResult<Json<Value>> {
    let at_once = crate::trashed::of(&app).kept().await.at_once();
    let folder = if at_once { None } else { app.studio.projects.trash_folder() };
    let into = (app.journal.new_id("trash"), folder);
    let (removed, trash) =
        app.studio.channels.unattach(&message, &id, &who, into, studio::trash::put_in).await?;
    let mut answer = crate::trashed::moved(&app, trash).await;
    answer["removed"] = json!(removed);
    Ok(Json(answer))
}

#[derive(Deserialize)]
struct Asked {
    path: String,
}

/// The messages that attach the file at `path` (or a file in the folder at
/// `path`) of the project, as whoever asks may read them, and how many more
/// are in channels they may not read.
async fn attached(
    State(app): State<App>,
    Auth(who): Auth,
    Path(project): Path<String>,
    Query(asked): Query<Asked>,
) -> ApiResult<Json<Value>> {
    who.require("projects:read")?;
    app.studio.projects.get(&project).await?;
    if app.studio.projects.is_kept_from(&project, &asked.path, &who) {
        return Ok(Json(json!({ "attached": [], "unread": 0 })));
    }
    let (attached, unread) = app.studio.channels.attaching(&project, &asked.path, &who).await?;
    let says = says(&asked.path, &attached, unread);
    Ok(Json(json!({ "attached": attached, "unread": unread, "says": says })))
}

/// What moving the file to the Trash is said to take with it, a line each, for the command line: nothing where no
/// message attaches it.
fn says(path: &str, attached: &[talk::unattached::Attaching], unread: usize) -> Vec<String> {
    let count = attached.len() + unread;
    if count == 0 {
        return Vec::new();
    }
    let messages = if count == 1 { "1 message".to_string() } else { format!("{count} messages") };
    let mut lines = vec![format!(
        "`{path}` is attached to {messages}, which will say it is in the Trash (`{} attachment remove <message> \
         <id>` takes it off one):",
        brand::CLI
    )];
    lines.extend(attached.iter().map(|one| {
        format!("  {}, said by {}: {} {}", one.called, one.author_name, one.message, one.attachment)
    }));
    if unread > 0 {
        lines.push(format!("  and {unread} in channels you may not read"));
    }
    lines
}
