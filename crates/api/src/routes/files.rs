//! A project's files: listed, read, written, made new, and taken away
//! into the Trash, as text through `file` and as they are through `raw`,
//! and its folders made, by the client and by the command line (`mw
//! file`) alike.

use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Path, Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use kernel::Error;
use serde::Deserialize;
use serde_json::{Value, json};
use studio::projects::MAX_RAW_BYTES;

use super::required;
use crate::http::ApiResult;
use crate::state::{App, Auth};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/projects/{id}/tree", get(tree))
        .route("/projects/{id}/file", get(file_read).put(file_write).delete(file_remove))
        .route("/projects/{id}/folders", post(folder_make))
        // A file brought in from elsewhere, pasted or dropped, under a name of its own: as large as one written as it is.
        .route("/projects/{id}/files", post(bring).layer(DefaultBodyLimit::max(MAX_RAW_BYTES as usize)))
        // What is written as it is may be a picture, bigger than anything else sent here.
        .route(
            "/projects/{id}/raw",
            get(file_raw).put(file_put).layer(DefaultBodyLimit::max(MAX_RAW_BYTES as usize + 4096)),
        )
}

async fn tree(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    who.require("projects:read")?;
    // Less what a table of the project keeps private from whoever asks.
    let mut entries = app.studio.projects.tree(&id).await?;
    entries.retain(|entry| !app.studio.projects.is_kept_from(&id, &entry.path, &who));
    Ok(Json(json!({ "entries": entries })))
}

#[derive(Deserialize)]
struct FileQuery {
    path: String,
    /// Said (`&head`, with anything or nothing after it): the file's entry and nothing of what is in it, for
    /// a page that asks whether a path written in somebody's words is a file it may open (`ui/src/pathsknown.ts`).
    head: Option<String>,
}

async fn file_read(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Query(query): Query<FileQuery>,
) -> ApiResult<Json<Value>> {
    who.require("projects:read")?;
    app.studio.projects.may_read_path(&id, &query.path, &who).await?;
    if query.head.is_some() {
        return Ok(Json(json!(app.studio.projects.stat(&id, &query.path).await?)));
    }
    let content = app.studio.projects.read(&id, &query.path).await?;
    Ok(Json(json!({ "path": query.path, "content": content })))
}

/// A file's own bytes, for what is not text: a picture is shown from here,
/// a video or a sound played, a PDF opened in the browser's own viewer.
///
/// It is somebody's file and may be anything, so the browser is told not
/// to guess what it is and not to run it: opened by itself, a page or a
/// drawing with a script in it stays inert. A PDF is the one kind given
/// no `sandbox`: the browser's viewer does not open a PDF in a document
/// that is sandboxed, and it is the viewer, not this page's origin, that
/// runs anything a PDF holds. Nothing in it fetches from elsewhere either
/// way (`default-src 'none'`). A part of it is handed over where one is
/// asked for (`Range`), so that a long video can be played from anywhere.
async fn file_raw(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Query(query): Query<FileQuery>,
    headers: axum::http::HeaderMap,
) -> ApiResult<axum::response::Response> {
    use axum::http::StatusCode;
    use axum::http::header::{
        ACCEPT_RANGES, CACHE_CONTROL, CONTENT_RANGE, CONTENT_SECURITY_POLICY, CONTENT_TYPE, RANGE,
        REFERRER_POLICY, X_CONTENT_TYPE_OPTIONS,
    };
    use axum::response::IntoResponse;
    who.require("projects:read")?;
    app.studio.projects.may_read_path(&id, &query.path, &who).await?;
    let bytes = app.studio.projects.read_bytes(&id, &query.path).await?;
    let kind = kernel::brought::media_of(&query.path);
    let policy = match kind {
        "application/pdf" => "default-src 'none'; style-src 'unsafe-inline'; frame-ancestors 'self'",
        _ => "sandbox; default-src 'none'; style-src 'unsafe-inline'",
    };
    let size = bytes.len() as u64;
    let part = headers
        .get(RANGE)
        .and_then(|said| said.to_str().ok())
        .and_then(|said| kernel::brought::range_of(said, size));
    let said = [
        (CONTENT_TYPE, kind.to_string()),
        (X_CONTENT_TYPE_OPTIONS, "nosniff".to_string()),
        (CONTENT_SECURITY_POLICY, policy.to_string()),
        // Its address says which page asked (`by`): nothing it leads to is told where it was led from.
        (REFERRER_POLICY, "no-referrer".to_string()),
        (ACCEPT_RANGES, "bytes".to_string()),
        // Another program may write over it at any moment: a page asking for it again is never answered from what the browser kept.
        (CACHE_CONTROL, "no-cache".to_string()),
    ];
    Ok(match part {
        Some((from, to)) => {
            let piece = bytes[from as usize..=to as usize].to_vec();
            let range = (CONTENT_RANGE, format!("bytes {from}-{to}/{size}"));
            (StatusCode::PARTIAL_CONTENT, said, [range], piece).into_response()
        }
        None => (said, bytes).into_response(),
    })
}

#[derive(Deserialize)]
struct Bringing {
    /// The folder it goes in, from the top of the project; the project itself where nothing is said.
    #[serde(default)]
    folder: String,
    /// The name it came with, which is made safe and numbered where it is taken.
    #[serde(default)]
    name: String,
}

/// A file brought into a folder of a project from somewhere else, pasted
/// into a document or dropped on a folder: the request's own bytes, under
/// the name it came with made safe and never over anything already there
/// (`Projects::bring`). Answers where it is and how a page shows it. What
/// it is, is what its name says, as where it is read back (`file_raw`);
/// what the request says it is only gives a name with no ending one.
async fn bring(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Query(asked): Query<Bringing>,
    headers: axum::http::HeaderMap,
    bytes: Bytes,
) -> ApiResult<Json<Value>> {
    who.require("projects:write")?;
    if bytes.is_empty() {
        return Err(
            Error::invalid(format!("there is nothing in `{}` to put in the project", asked.name)).into()
        );
    }
    let media = headers.get(axum::http::header::CONTENT_TYPE).and_then(|value| value.to_str().ok());
    let projects = &app.studio.projects;
    let entry = projects.bring(&id, &asked.folder, &asked.name, media, &bytes, &who).await?;
    let name = entry.path.rsplit('/').next().unwrap_or(&entry.path).to_string();
    // A document brought into a library is written as it is, by whom, as one written here.
    if let Ok(text) = std::str::from_utf8(&bytes)
        && app.studio.collections.document_at(&id, &entry.path).await.ok().flatten().is_some()
    {
        app.studio.records.file_written(&id, &entry.path, None, text, &who).await;
    }
    Ok(Json(json!({
        "path": entry.path,
        "name": name,
        "size": entry.size,
        "media": kernel::brought::media_of(&name),
        "shown": kernel::brought::shown(&name, &bytes).word(),
    })))
}

async fn file_write(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let content =
        body.get("content").and_then(Value::as_str).ok_or_else(|| Error::invalid("`content` is needed"))?;
    let path = required(&body, "path")?;
    // A file that is to be new is refused where anything is there under its name, and never written over.
    let new = body.get("new").and_then(Value::as_bool).unwrap_or(false);
    Ok(Json(written(&app, &id, path, content.as_bytes(), new, &who).await?))
}

/// An empty folder of a project, made with the folders it is in, for
/// whoever may write the project's files; refused where anything is there
/// under its name, and where its path leads out of the project.
async fn folder_make(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    who.require("projects:write")?;
    let path = required(&body, "path")?;
    Ok(Json(json!(app.studio.projects.make_folder(&id, path, &who).await?)))
}

/// A file written as it is, whatever is in it, from the request's own
/// bytes: what is not text (a picture) as well as what is, so that it is
/// on the disk byte for byte. What it is called says what it is, as where
/// it is read back (`file_raw`): nothing sent beside it is believed.
async fn file_put(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Query(query): Query<FileQuery>,
    bytes: Bytes,
) -> ApiResult<Json<Value>> {
    Ok(Json(written(&app, &id, &query.path, &bytes, false, &who).await?))
}

/// What either way of writing a file does, and answers.
async fn written(
    app: &App,
    id: &str,
    path: &str,
    content: &[u8],
    new: bool,
    who: &kernel::Principal,
) -> kernel::Result<Value> {
    who.require("projects:write")?;
    app.studio.projects.may_read_path(id, path, who).await?;
    // A file of the design library is held to its form as it is written: a component or a screen to the tokens
    // it names and to what its interactions name, a component to the others it may not come back to itself through, the tokens to the
    // components that name them, the canvas to the screens and components there are.
    if let Some(file) = design::file_of(path) {
        let text = std::str::from_utf8(content)
            .map_err(|_| Error::invalid(format!("`{path}` is a design file, and is text")))?;
        let tokens = app.studio.projects.read(id, design::TOKENS).await.ok();
        match file {
            design::File::Tokens => {
                design::tokens_leave(text, tokens.as_deref(), &design_components(app, id).await)
            }
            design::File::Canvas => {
                let screens = design_screens(app, id).await;
                let components = design_components(app, id).await;
                let known =
                    design::Known { tokens: None, screens: Some(&screens), components: Some(&components) };
                design::checked(path, text, known)
            }
            // A component or a screen also to the screens and components its interactions name.
            design::File::Component(_) | design::File::Screen(_) => {
                let mut screens = design_screens(app, id).await;
                // A screen written for the first time may go to itself.
                if let Some(design::File::Screen(name)) = design::file_of(path)
                    && !screens.contains(&name)
                {
                    screens.push(name);
                }
                let components = design_components(app, id).await;
                let known = design::Known {
                    tokens: tokens.as_deref(),
                    screens: Some(&screens),
                    components: Some(&components),
                };
                design::checked(path, text, known)
            }
        }
        .map_err(Error::invalid)?;
    }
    // A file that is a library's document: what it held is read first, so
    // that what of the document changed can be said of it, by whom. One
    // that is not text is no document's words, and is written and no more.
    let text = std::str::from_utf8(content).ok();
    let library =
        text.is_some() && app.studio.collections.document_at(id, path).await.ok().flatten().is_some();
    let was = if library { app.studio.projects.read(id, path).await.ok() } else { None };
    let written = match new {
        true => app.studio.projects.write_new(id, path, content, who).await?,
        false => app.studio.projects.write(id, path, content, who).await?,
    };
    if let (true, Some(text)) = (library, text) {
        app.studio.records.file_written(id, &written.path, was.as_deref(), text, who).await;
    }
    Ok(json!(written))
}

/// Each component of a project's design library, its name and what its file holds.
async fn design_components(app: &App, id: &str) -> Vec<(String, String)> {
    let mut found = Vec::new();
    for entry in app.studio.projects.tree(id).await.unwrap_or_default() {
        if let Some(design::File::Component(name)) = design::file_of(&entry.path).filter(|_| !entry.dir)
            && let Ok(text) = app.studio.projects.read(id, &entry.path).await
        {
            found.push((name, text));
        }
    }
    found
}

/// The names of a project's screens.
async fn design_screens(app: &App, id: &str) -> Vec<String> {
    let entries = app.studio.projects.tree(id).await.unwrap_or_default();
    entries
        .iter()
        .filter(|entry| !entry.dir)
        .filter_map(|entry| match design::file_of(&entry.path) {
            Some(design::File::Screen(name)) => Some(name),
            _ => None,
        })
        .collect()
}

async fn file_remove(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Query(query): Query<FileQuery>,
) -> ApiResult<Json<Value>> {
    // Before anything is said of the file: taking one away needs what writing one does.
    who.require("projects:write")?;
    app.studio.projects.may_read_path(&id, &query.path, &who).await?;
    let file = app.studio.projects.stat(&id, &query.path).await.ok().filter(|entry| !entry.dir);
    // Into the Trash, where the factory keeps what is deleted.
    let trash = app.studio.projects.delete(&id, &query.path, &who).await?;
    // Deleted at once, a document or a mockup takes what is attached to it with it, as from the Trash.
    if trash.is_none() {
        app.studio.collections.forget_attached_at(&id, &query.path).await?;
    }
    if let Some(file) = file {
        app.studio.records.file_removed(&id, &file.path, &who).await;
    }
    Ok(Json(crate::trash::moved(&app, trash).await))
}
