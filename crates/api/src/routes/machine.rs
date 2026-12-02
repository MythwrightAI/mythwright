//! Files of this machine outside every project (`hosting::machine`): the
//! folders whose files are read and who reads each, a part of a file, and
//! its size followed as it is written, for a tab that shows a run's log.

use std::convert::Infallible;
use std::time::Duration;

use axum::extract::{Query, State};
use axum::http::request::Parts;
use axum::response::sse::{Event as SseEvent, KeepAlive, Sse};
use axum::routing::get;
use axum::{Json, Router};
use futures_util::Stream;
use hosting::machine::{self, Asked, Followed, Reader};
use kernel::{Error, Principal};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::http::ApiResult;
use crate::routes::{required, text};
use crate::state::{App, Auth, Bearing};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/machine/folders", get(folders).put(allow).delete(forget))
        .route("/machine/file", get(file))
        .route("/machine/follow", get(follow))
}

/// A file of this machine, and what part of it (`hosting::machine::Asked`):
/// said field by field, since a query's numbers are words to `flatten`.
#[derive(Deserialize)]
struct Of {
    path: String,
    from: Option<u64>,
    upto: Option<u64>,
    tail: Option<u64>,
}

/// Where `path` really is, for `who`, or why they do not read it: asked of
/// the folders as they are now, and of the groups `who` is in now.
async fn found(app: &App, who: &Principal, path: &str) -> Result<std::path::PathBuf, Error> {
    let groups = app.studio.identity.grouped().of(&who.actor()).into_iter().map(|group| group.id).collect();
    let folders = machine::folders(&app.journal).await;
    machine::found(&folders, path, &Reader { who, groups }, &app.place.data)
}

async fn folders(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Value>> {
    who.require(machine::MANAGERS)?;
    Ok(Json(json!({ "folders": machine::folders(&app.journal).await })))
}

/// `{ "folder", "reader" }`: its files read by `reader` (a scope, or
/// `group:<id>`; whoever manages the factory where it is left out).
async fn allow(State(app): State<App>, Auth(who): Auth, Json(body): Json<Value>) -> ApiResult<Json<Value>> {
    let group = |word: &str| app.studio.identity.grouped().found(word).map(|group| group.id);
    let (folder, reader) = (required(&body, "folder")?, text(&body, "reader"));
    let all = machine::allow(&app.journal, folder, reader, group, &app.place.data, &who).await?;
    Ok(Json(json!({ "folders": all })))
}

#[derive(Deserialize)]
struct Gone {
    folder: String,
}

async fn forget(State(app): State<App>, Auth(who): Auth, Query(gone): Query<Gone>) -> ApiResult<Json<Value>> {
    Ok(Json(json!({ "folders": machine::forget(&app.journal, &gone.folder, &who).await? })))
}

/// A part of the file at `path`: its last part (`tail` bytes), or from
/// `from` to `upto`.
async fn file(State(app): State<App>, Auth(who): Auth, Query(of): Query<Of>) -> ApiResult<Json<Value>> {
    let real = found(&app, &who, &of.path).await?;
    let asked = Asked { from: of.from, upto: of.upto, tail: of.tail };
    Ok(Json(json!(machine::window(real, asked).await?)))
}

/// The size of the file at `path`, at once and each time it changes, for
/// as long as whoever asked still reads it: asked again at each change,
/// and as anything that let somebody in is withdrawn. Ends where the file
/// is gone.
async fn follow(
    State(app): State<App>,
    Query(of): Query<Of>,
    parts: Parts,
) -> ApiResult<Sse<impl Stream<Item = Result<SseEvent, Infallible>>>> {
    // Listened for before asking who this is, as the event stream does.
    let withdrawn = app.studio.identity.withdrawn();
    let bearing = Bearing::of(&parts, &app);
    let who = crate::state::who(&parts, &app).await?;
    let followed = Followed::new(app.hosting.watch(), found(&app, &who, &of.path).await?);
    let held = (followed, app, who, bearing, withdrawn, of.path);
    let stream = futures_util::stream::unfold(
        held,
        |(mut followed, app, mut who, bearing, mut withdrawn, path)| async move {
            loop {
                let size = tokio::select! {
                    biased;
                    changed = withdrawn.changed() => {
                        changed.ok()?;
                        who = bearing.as_ref()?.who(&app).await.ok()?;
                        None
                    }
                    size = followed.next() => Some(size?),
                };
                found(&app, &who, &path).await.ok()?;
                let Some(size) = size else { continue };
                let frame = SseEvent::default().json_data(json!({ "size": size })).ok()?;
                return Some((Ok(frame), (followed, app, who, bearing, withdrawn, path)));
            }
        },
    );
    Ok(Sse::new(stream).keep_alive(KeepAlive::new().interval(Duration::from_secs(20)).text("still here")))
}
