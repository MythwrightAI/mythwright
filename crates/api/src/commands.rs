//! What the factory's bot does when it is spoken to: `talk::bidden`
//! (which came out of here when this crate was at its ceiling), handed
//! this daemon's own routes to ask as whoever said the message
//! ([`Within`]). So the bot holds nothing: what a key may not do with the
//! command line it may not do by asking the bot to, and it is refused by
//! the same route in the same words.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Method, Request, header};
use kernel::{BoxFut, Principal};
use serde_json::Value;
use talk::bidden::{Routes, Verb};
use tower::ServiceExt;

use crate::state::App;
pub(crate) use studio::commanded::reaches;
pub use studio::commanded::takes;

/// Whoever a request made inside the daemon is made as: somebody already
/// let in, whose message is being done. It is put on a request here and
/// nowhere else, and nothing that arrives over the network can carry it.
#[derive(Clone)]
pub(crate) struct Within(pub Principal);

/// The most that is read of what a route answered.
const MOST: usize = 4 * 1024 * 1024;

/// Has the factory's bot hear what is said to it, from here on.
pub(crate) fn listen(app: &App) {
    // The bot is held by the app: holding the app back would keep both
    // for ever.
    let kept = app.weak();
    app.studio.channels.speaker.hear_with(Arc::new(move |who, message| {
        let app = App::kept(&kept);
        Box::pin(async move {
            if let Some(app) = app {
                let space = workspace_of(&app, &message.channel, &who).await;
                let asked = Asked(app.clone());
                talk::bidden::answer(&app.studio.channels, &asked, &who, &message, space.as_deref()).await;
            }
        })
    }));
}

/// The workspace a channel is in: its own, or its project's, found by `who`'s leave, who has just said something
/// there; nothing where it cannot be told, a failed lookup included, which the bot takes as a workspace whose
/// switches cannot be read: a command that may be switched off is not done there (`talk::bidden::answer`).
async fn workspace_of(app: &App, channel: &str, who: &Principal) -> Option<String> {
    if let Ok(Some(own)) = app.studio.workspaces.of_channel(channel).await {
        return Some(own);
    }
    let reader = app.studio.channels.may_find(channel, who).await.ok()?;
    let project = app.studio.channels.get(&reader, channel).await.ok()?.project?;
    app.studio.workspaces.of_project(&project).await.ok().flatten()
}

/// This daemon's routes, as the bot asks them.
struct Asked(App);

impl Routes for Asked {
    fn ask<'a>(
        &'a self,
        who: &'a Principal,
        verb: Verb,
        path: String,
        body: Option<Value>,
    ) -> BoxFut<'a, Result<Value, String>> {
        let method = match verb {
            Verb::Get => Method::GET,
            Verb::Post => Method::POST,
            Verb::Put => Method::PUT,
            Verb::Patch => Method::PATCH,
            Verb::Delete => Method::DELETE,
        };
        Box::pin(async move { ask(&self.0, who, method, path, body).await.map_err(|refused| refused.said()) })
    }

    fn request<'a>(
        &'a self,
        who: &'a Principal,
        request: catalogue::Request,
    ) -> BoxFut<'a, Result<Value, catalogue::Refused>> {
        let method = match request.verb {
            Verb::Get => Method::GET,
            Verb::Post => Method::POST,
            Verb::Put => Method::PUT,
            Verb::Patch => Method::PATCH,
            Verb::Delete => Method::DELETE,
        };
        Box::pin(ask(&self.0, who, method, request.path, request.body))
    }
}

/// Asks one of this daemon's routes as `who`: what it answered, or how it
/// refused and in what words.
async fn ask(
    app: &App,
    who: &Principal,
    method: Method,
    path: String,
    body: Option<Value>,
) -> Result<Value, catalogue::Refused> {
    let request = Request::builder().method(method).uri(path).header(header::HOST, "localhost");
    let request = match body {
        Some(body) => {
            request.header(header::CONTENT_TYPE, "application/json").body(Body::from(body.to_string()))
        }
        None => request.body(Body::empty()),
    };
    let mut request = request.map_err(|err| catalogue::Refused {
        status: 400,
        why: format!("it could not be asked: {err}"),
        reason: None,
    })?;
    request.extensions_mut().insert(Within(who.clone()));
    let Ok(response) = crate::routes::router(app.clone()).oneshot(request).await;
    let status = response.status();
    let read = axum::body::to_bytes(response.into_body(), MOST).await;
    let answer: Value = read.ok().and_then(|bytes| serde_json::from_slice(&bytes).ok()).unwrap_or_default();
    match status.is_success() {
        true => Ok(answer),
        false => Err(catalogue::Refused {
            status: status.as_u16(),
            why: answer["error"]["message"].as_str().unwrap_or_default().to_string(),
            reason: answer["error"]["reason"].as_str().map(str::to_string),
        }),
    }
}
