//! Grants as the daemon reads them (decision 0029): whether one has ended,
//! worked out where it is read and latched (`people::granted`).
//!
//! What a grant says of itself (its date, its uses) is `people`'s to read;
//! what it rests on beside (its giver's account, its agent's slot, its
//! channel) is read here, where all of them are known.
//!
//! **The layer** ([`layer`]) is in front of every route, beside the one
//! that elevates a request, and outside the doors, so that every route
//! passes it, those made by `route_service` and `nest_service` among them
//! and what is not the API at all. It reads a request's `x-grant` and its
//! bearer itself, and lets it on only where it is the message route
//! (`POST /api/channels/{id}/messages`, matched on the path as it came, no
//! route being matched yet), sent by the agent the grant was given to with
//! its own credential, never one the daemon asks of itself (`Within`: the
//! bot, a saved request) and never elevated, under a grant still live, and
//! no other request under it is under way. It puts the grant's voucher on
//! the request beside who is asking (`people::Voucher`), never on them: the
//! doors let the agent in as they would without it, and only the message
//! route reads it.

use axum::extract::{Request, State};
use axum::http::Method;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use kernel::{Error, Principal, PrincipalKind};
use people::Grant;
use people::granted::{Busy, HEADER, Voucher};
use serde_json::{Value, json};

use crate::http::ApiError;
use crate::state::App;

/// Whether `method` and `path` are the message route's: the one a grant is used on.
fn is_message_post(method: &Method, path: &str) -> bool {
    let parts: Vec<&str> = path.split('/').collect();
    *method == Method::POST
        && matches!(parts.as_slice(), ["", "api", "channels", id, "messages"] if !id.is_empty())
}

/// Lets a request naming a grant on with its voucher, or refuses it before any route; any other on as it is.
pub(crate) async fn layer(State(app): State<App>, request: Request, next: Next) -> Response {
    let Some(said) = request.headers().get(HEADER) else { return next.run(request).await };
    let said = said.to_str().unwrap_or_default().trim().to_string();
    let (mut parts, body) = request.into_parts();
    match vouched(&app, &parts, &said).await {
        Ok((voucher, busy)) => {
            parts.extensions.insert(voucher);
            let answer = next.run(Request::from_parts(parts, body)).await;
            drop(busy);
            answer
        }
        Err(refused) => ApiError(refused).into_response(),
    }
}

/// The voucher of the grant `said` names, held for this request alone, where everything it takes holds.
async fn vouched(
    app: &App,
    parts: &axum::http::request::Parts,
    said: &str,
) -> Result<(Voucher, Busy), Error> {
    if !is_message_post(&parts.method, parts.uri.path()) {
        return Err(Error::invalid(format!(
            "`{HEADER}` is taken by one route alone, `POST /api/channels/{{id}}/messages`: a grant lets its agent say \
             something for somebody, and nothing else"
        )));
    }
    if parts.extensions.get::<crate::commands::Within>().is_some() {
        return Err(Error::denied(format!(
            "what the daemon asks of itself (the bot, a saved request) carries no grant: `{HEADER}` is sent by an \
             agent itself"
        )));
    }
    if parts.headers.contains_key(crate::routes::elevated::ONCE) {
        return Err(Error::invalid(format!(
            "a request under a grant is never elevated: send `{HEADER}` alone"
        )));
    }
    let bearing =
        crate::state::Bearing::of(parts, app).ok_or_else(|| Error::unauthenticated("sign in first"))?;
    let who = bearing.who(app).await?;
    if who.kind != PrincipalKind::Agent || who.key.is_some() {
        return Err(Error::denied(
            "a grant is used by the agent it was given to, with its own credential: never from a session, a key or \
             a device",
        ));
    }
    let grants = &app.studio.grants;
    let not_theirs = || Error::not_found(format!("there is no grant `{said}` given to {}", who.name));
    let grant = grants.find(said).await.map_err(|_| not_theirs())?;
    if grant.agent != who.id {
        return Err(not_theirs());
    }
    let grant = settled(app, grant).await;
    if !grant.live() {
        let why = match (&grant.withdrawn_by, &grant.ended_why) {
            (Some(_), _) => "it was withdrawn".to_string(),
            (None, Some(why)) => format!("it ended by {why}"),
            (None, None) => "it ended".to_string(),
        };
        let refused = format!("the grant `{said}` is used no more: {why}");
        let _ = grants.refused(&grant.id, &refused).await;
        return Err(Error::denied(refused));
    }
    let Some(busy) = grants.hold(&grant.id) else {
        let refused = "a message under this grant is being posted: one at a time, so ask again once it is";
        let _ = grants.refused(&grant.id, refused).await;
        return Err(Error::conflict(refused));
    };
    Ok((Voucher::of(&grant), busy))
}

/// `grant` as it stands now: ended, and said so, where it is live and
/// something says it has ended; as it was otherwise.
pub(crate) async fn settled(app: &App, grant: Grant) -> Grant {
    if !grant.live() {
        return grant;
    }
    let why = match grant.due(app.journal.now_ms()) {
        Some(why) => Some(why.to_string()),
        None => gone(app, &grant).await,
    };
    match why {
        Some(why) => app.studio.grants.end(&grant.id, &why).await.unwrap_or(grant),
        None => grant,
    }
}

/// What a grant rested on that is gone: its giver, its agent, its channel.
async fn gone(app: &App, grant: &Grant) -> Option<String> {
    let giver = grant.giver.strip_prefix("user:").unwrap_or(&grant.giver);
    if app.studio.identity.account(giver).await.is_err() {
        return Some("its giver went".into());
    }
    if app.agents.slot(&grant.agent).await.is_err() {
        return Some("its agent went".into());
    }
    let reader = studio::Channels::daemon("whether the channel a grant is for is there");
    if app.studio.channels.get(&reader, &grant.channel).await.is_err() {
        return Some("its channel went".into());
    }
    if let Some(when) = &grant.ends_when
        && reached(app, when).await
    {
        // Said so to the agent, never what the condition was: the record may be one it cannot read.
        return Some("its condition".into());
    }
    None
}

/// Whether the card or record a grant's `ends_when` names holds the value it says in its field now.
async fn reached(app: &App, when: &Value) -> bool {
    let (Some(record), Some(field)) = (when["record"].as_str(), when["field"].as_str()) else { return false };
    match app.studio.collections.record(record).await {
        Ok((_, found)) => found.data.get(field) == Some(&when["value"]),
        Err(_) => false,
    }
}

/// What a grant is said to end at, as its giver gives it: `{ "record", "field", "value" }`, a card or a record they
/// may read, one of its fields, and the value that ends it once reached. Nothing, where nothing is said.
pub(crate) async fn ends_when(app: &App, body: &Value, by: &Principal) -> Result<Option<Value>, Error> {
    let Some(said) = body.get("ends_when").filter(|said| !said.is_null()) else { return Ok(None) };
    let wrong = || {
        Error::invalid(
            "`ends_when` is a card or a record, a field of it and a value: `{ \"record\": \"shop-1\", \"field\": \"status\", \"value\": \"done\" }`",
        )
    };
    let (Some(record), Some(field), Some(value)) =
        (said["record"].as_str(), said["field"].as_str(), said.get("value"))
    else {
        return Err(wrong());
    };
    let (table, found) = app.studio.collections.record(record).await?;
    table.may_read_row(record, &found.data, by)?;
    if !table.fields.iter().any(|one| one.name == field) && !found.data.contains_key(field) {
        return Err(Error::invalid(format!("`{record}` has no field `{field}` to end a grant at")));
    }
    Ok(Some(json!({ "record": found.id, "field": field, "value": value })))
}

/// Ends each live grant whose `ends_when` a card or a record just reached, as it is changed: so a grant ended by its
/// condition stays ended, latched, even where the record goes back before anybody reads the grant (G5). Which records
/// a live grant names is kept in memory, read once as the daemon starts and added to as grants are given, so that a
/// change of any other record asks nothing of the database (what a card costs is held to its budget).
pub(crate) async fn watch(app: App) {
    let topics = "record.updated,board.item.updated,board.item.moved,grant.given";
    let mut heard = app.journal.follow_every(app.journal.now(), topics);
    let mut named: std::collections::HashSet<String> =
        app.studio.grants.ending_at_any().await.unwrap_or_default().into_iter().collect();
    while let Ok(event) = heard.next().await {
        if event.topic == "grant.given" {
            if let Some(record) = event.data["ends_when"]["record"].as_str() {
                named.insert(record.to_string());
            }
            continue;
        }
        let Some(id) = event.data["id"].as_str().filter(|id| named.contains(*id)) else { continue };
        let Ok(live) = app.studio.grants.ending_at(id).await else { continue };
        if live.is_empty() {
            named.remove(id);
        }
        for grant in live {
            settled(&app, grant).await;
        }
    }
}
