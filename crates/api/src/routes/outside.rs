//! An event said from outside.
//!
//! A handler reacts to an event, and until now every event was said by
//! something inside: a step, an action, the program itself. What happens
//! elsewhere (a payment taken, a build finished on someone else's machine,
//! a form sent) had no way in. This is the way in: an event of a
//! behaviour's own topic, said by whoever holds a key for that topic.
//!
//! The authority is the key and nothing else. `emit:<topic>` lets its
//! bearer say that topic; `emit` any topic a behaviour may say. What the
//! system says of itself (`instance.failed`, `board.item.moved`) is its own
//! to say, and is refused whoever asks.
//!
//! Two addresses, one rule. `POST /api/emit/<topic>` is asked as every
//! other route is, with a credential in a header. `POST /in/<key>/<topic>`
//! is for what can only be given an address to call. There the key is in
//! the address, and an address is written down wherever it passes (a
//! service's own records, a proxy's log), so a key is taken there only if
//! saying events is all it can do: one found in a log lets its finder say
//! those topics, and nothing more.
//!
//! A third, for a service that signs what it sends: `POST /in/<caller>`.
//! There is no key in that address at all. The service is a caller the
//! owner described (`crate::callers`), and each call is taken only if it
//! was signed with the secret the factory keeps for it.
//!
//! Whichever way it came, the event says who said it: a person
//! (`user:<id>`), the key it was said with (`key:<id>`), or the caller that
//! signed it (`caller:<name>`). A handler that must know whose word it is
//! acting on reads `event.source.actor`, which nothing a sender writes can
//! set.

use std::time::Instant;

use axum::body::Bytes;
use axum::extract::{FromRequestParts, Path, Query, State};
use axum::http::HeaderMap;
use axum::http::request::Parts;
use axum::routing::{get, post, put};
use axum::{Json, Router};
use behaviour::outside::{self, carried, sized};
use kernel::{Error, Principal, Source};
use serde_json::{Value, json};

use crate::callers::{Caller, KEPT_AS};
use crate::http::{ApiError, ApiResult};
use crate::state::{App, Auth, token_of};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/emit/{topic}", post(emit))
        .route("/callers", get(callers))
        .route("/callers/{name}", put(caller_set).delete(caller_remove))
}

/// The addresses that are called from outside; beside `/api`, since what
/// calls one is told one address and no more.
pub fn ways_in() -> Router<App> {
    Router::new().route("/in/{key}/{topic}", post(emit_by_address)).route("/in/{caller}", post(called))
}

/// Whoever is saying something, and what the event will say said it.
pub(crate) struct Sayer {
    pub(crate) who: Principal,
    pub(crate) actor: String,
}

impl Sayer {
    async fn holding(app: &App, token: &str) -> Result<Sayer, Error> {
        let (who, key) = app.studio.identity.known(token).await?;
        let actor = match key {
            Some(id) => format!("key:{id}"),
            None => who.actor(),
        };
        Ok(Sayer { who, actor })
    }
}

impl FromRequestParts<App> for Sayer {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, app: &App) -> Result<Self, Self::Rejection> {
        // Said inside the daemon, for somebody whose message asked for it:
        // by them, as the message was.
        if let Some(within) = parts.extensions.get::<crate::commands::Within>() {
            return Ok(Sayer { actor: within.0.actor(), who: within.0.clone() });
        }
        // Held to how the token came, as every other request is: a
        // browser's cookie by itself says nothing.
        crate::state::who(parts, app).await?;
        let token =
            token_of(parts, &app.place.cookie).ok_or_else(|| Error::unauthenticated("sign in first"))?;
        Ok(Sayer::holding(app, &token).await?)
    }
}

/// What said it called itself, as `?from=build.sh` says: its own word.
type From = Query<std::collections::BTreeMap<String, String>>;

async fn emit(
    State(app): State<App>,
    sayer: Sayer,
    Path(topic): Path<String>,
    from: From,
    body: Bytes,
) -> ApiResult<Json<Value>> {
    say(&app, &sayer, (&topic, from.get("from")), (&body, begins(&from)?)).await
}

async fn emit_by_address(
    State(app): State<App>,
    Path((key, topic)): Path<(String, String)>,
    from: From,
    body: Bytes,
) -> ApiResult<Json<Value>> {
    let sayer = Sayer::holding(&app, &key).await?;
    let scopes = &sayer.who.scopes;
    let only_says = scopes.iter().all(|scope| scope == "emit" || scope.starts_with("emit:"));
    if !only_says || scopes.is_empty() {
        return Err(Error::denied(
            "the key in this address holds more than saying events, and an address is written down wherever it \
             passes. Make one that holds only `emit:<topic>` for this, and send any other in a header",
        )
        .into());
    }
    say(&app, &sayer, (&topic, from.get("from")), (&body, begins(&from)?)).await
}

/// Whether what is said begins an operation (`?operation=new`): one whose
/// answer the sender wants named, given an id as it is taken in.
fn begins(asked: &From) -> Result<bool, Error> {
    match asked.get("operation").map(String::as_str) {
        None => Ok(false),
        Some("new") => Ok(true),
        Some(other) => Err(Error::invalid(format!(
            "`operation` is asked as `new`, for an id made as the event is taken in; `{other}` is not that. An \
             answer to an operation names it in its own data, as `replies_to`"
        ))),
    }
}

/// Says `topic` for `sayer`, carrying what `body` is: said on the device
/// whose credential said it, else on this one (the journal's own).
///
/// Asked to begin an operation, the event is said with a new operation's
/// id, made here as it is taken in and given back with its number. It is
/// kept beside the event (`event.source.operation`), as who said it is,
/// and never among what the event carries: a sender writes what it carries,
/// and could name there an operation begun for another call. So whatever
/// the event sets off finds the id even while it is held, whoever answers
/// names it (`replies_to`), and the answer is found however soon it comes.
/// A field of the sender's own called `operation` stays theirs. One given
/// back and lost is read again from the event, by whoever may read what
/// they said.
async fn say(
    app: &App,
    sayer: &Sayer,
    (topic, from): (&str, Option<&String>),
    (body, operation): (&[u8], bool),
) -> ApiResult<Json<Value>> {
    may_say(sayer, topic)?;
    let mut data = carried(body)?;
    crate::routes::otlp::redact_said(app, topic, &mut data).await?;
    let made = operation.then(kernel::id::operation);
    let source = Source { operation: made.clone(), ..source_of(sayer, topic, from) };
    let event = app.journal.emit(topic, source, data).await?;
    let mut said = json!({ "topic": topic, "seq": event.seq });
    if let Some(made) = made {
        said["operation"] = json!(made);
    }
    if let Some(unplaced) = unplaced(app, &event) {
        said["unplaced"] = json!(unplaced);
    }
    Ok(Json(said))
}

/// What whoever said `event` is told where it names nothing it is of and is not one of the factory's own: only
/// whoever opens every project hears it, so a pipeline set by somebody who opens one would stay empty and nothing
/// would say why.
fn unplaced(app: &App, event: &kernel::Event) -> Option<String> {
    (app.journal.whose(event) == journal::Whose::Unknown).then(|| {
        "it names no project, so only whoever opens every project is told of it, and only what they set up hears it: \
         say which one it is of in what it carries, as `project`"
            .to_string()
    })
}

/// Whether `sayer` may say `topic`: a topic, not one only the system says, and one their credential holds
/// `emit:<topic>` for. The first half of saying, which the OTLP routes ask too (`crate::routes::otlp`).
pub(crate) fn may_say(sayer: &Sayer, topic: &str) -> Result<(), Error> {
    outside::sayable(topic)?;
    sayer.who.require(&format!("emit:{topic}"))
}

/// Who an event said from outside says said it: the actor, the device whose credential it was, and what it called
/// itself. One of the family of what is received over OTLP (`otel.*`), however it came, is told only to whoever may
/// read records as well as hear it (card 951, O2): it carries an application's log bodies and attributes.
pub(crate) fn source_of(sayer: &Sayer, topic: &str, from: Option<&String>) -> Source {
    let from =
        from.map(|from| from.trim().chars().take(200).collect::<String>()).filter(|from| !from.is_empty());
    let device = sayer.actor.strip_prefix("device:").map(str::to_string);
    let source = Source { from, device, ..Source::actor(&sayer.actor) };
    match received::way::of_family(topic) {
        true => source.taking(Some("records:read")),
        false => source,
    }
}

async fn caller_of(app: &App, name: &str) -> Result<Caller, Error> {
    let kept = app.journal.kv_get(KEPT_AS, name).await?;
    kept.and_then(|kept| serde_json::from_value(kept).ok()).ok_or_else(|| {
        Error::not_found(format!(
            "there is no caller called `{name}`; whoever owns the factory describes one with `{} caller set {name}`",
            brand::CLI
        ))
    })
}

/// A call from a service that signs what it sends.
async fn called(
    State(app): State<App>,
    Path(name): Path<String>,
    headers: HeaderMap,
    body: Bytes,
) -> ApiResult<Json<Value>> {
    let began = Instant::now();
    let taken = take(&app, &name, &headers, &body).await;
    // Each caller's calls are counted of their own, taken and refused: a
    // service whose calls have begun to be refused is seen there.
    let took = began.elapsed().as_secs_f64() * 1000.0;
    app.journal.measure("caller.call", &[("caller", name.as_str())], took, taken.is_ok());
    Ok(Json(taken?))
}

async fn take(app: &App, name: &str, headers: &HeaderMap, body: &[u8]) -> Result<Value, Error> {
    let caller = caller_of(app, name).await?;
    // Before the signature is worked out over it: how much there is. What
    // it says is read only once it is known whose it is.
    sized(body)?;
    let secret = app.hosting.secrets()?.get(&caller.secret)?;
    let now = app.journal.now_ms();
    let proved = caller
        .proves(&secret, |name| headers.get(name).and_then(|value| value.to_str().ok()), body, now)
        .map_err(|why| Error::unauthenticated(format!("caller `{name}`: {why}")))?;
    let data = carried(body)?;
    let source = Source::actor(format!("caller:{name}"));
    // Where it says when it was signed, it is said once while it is good:
    // that it was taken is kept in the write that says it.
    let Some(once) = caller.once(name, &proved) else {
        let event = app.journal.emit(&caller.topic, source, data).await?;
        return Ok(json!({ "topic": caller.topic, "seq": event.seq }));
    };
    let taken = app.journal.emit_once(&caller.topic, source, data, once).await?;
    let mut answer = json!({ "topic": caller.topic, "seq": taken.seq });
    if taken.again {
        answer["again"] = json!(true);
    }
    Ok(answer)
}

/// The caller, other than `name`, that is checked with the same secret as
/// `caller`: named by the same name, or the same under another. A
/// signature covers what was sent and not whom it was sent to, so what
/// was signed for one of the two would be taken by the other, as another
/// topic.
async fn sharing(app: &App, name: &str, caller: &Caller) -> Result<Option<String>, Error> {
    let secrets = app.hosting.secrets()?;
    let secret = secrets.get(&caller.secret)?;
    for (other, kept) in app.journal.kv_list(KEPT_AS).await? {
        let Ok(kept) = serde_json::from_value::<Caller>(kept) else { continue };
        let same = kept.secret == caller.secret || secrets.get(&kept.secret).is_ok_and(|one| one == secret);
        if other != name && same {
            return Ok(Some(other));
        }
    }
    Ok(None)
}

async fn callers(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Value>> {
    who.require("admin")?;
    let callers: Vec<Value> = app
        .journal
        .kv_list(KEPT_AS)
        .await?
        .into_iter()
        .map(|(name, mut caller)| {
            caller["name"] = json!(name);
            caller
        })
        .collect();
    Ok(Json(json!({ "callers": callers })))
}

/// Describes a caller, or describes one again. Who may be let in from
/// outside, and on the strength of which secret, is the owner's to say.
async fn caller_set(
    State(app): State<App>,
    Auth(who): Auth,
    Path(name): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    who.require("admin")?;
    if let Some(why) = crate::callers::misnamed(&name) {
        return Err(Error::invalid(why).into());
    }
    let caller: Caller = serde_json::from_value(body).map_err(|err| {
        Error::invalid(format!(
            "that does not describe a caller ({err}). One says `topic`, `secret` and `header`, and where they \
             differ from the usual `prefix`, `encoding`, `key`, `signed`, `time_header`, `time_prefix` and `within`"
        ))
    })?;
    if let Some(why) = caller.refused() {
        return Err(Error::invalid(why).into());
    }
    // It cannot check anything without its secret: said now, to whoever is
    // setting it up, and not to the service on its first call.
    if let Some(other) = sharing(&app, &name, &caller).await? {
        return Err(Error::conflict(format!(
            "caller `{other}` is checked with the same secret, so what is signed for one of the two would be taken \
             by the other. Give `{name}` a secret of its own: `{cli} secret set <name>`, and that name as its \
             `secret`; or take `{other}` away first (`{cli} caller remove {other}`)",
            cli = brand::CLI
        ))
        .into());
    }
    let before = app.journal.kv_get(KEPT_AS, &name).await?.and_then(|kept| serde_json::from_value(kept).ok());
    let caller = caller.after(before.as_ref(), app.journal.now_ms());
    app.journal.kv_set(KEPT_AS, &name, &json!(caller)).await?;
    let said = json!({ "name": name, "topic": caller.topic, "by_name": who.name });
    app.journal.emit("caller.set", Source::actor(who.actor()), said).await?;
    let mut answer = json!(caller);
    answer["name"] = json!(name);
    answer["address"] = json!(format!("/in/{name}"));
    Ok(Json(answer))
}

async fn caller_remove(
    State(app): State<App>,
    Auth(who): Auth,
    Path(name): Path<String>,
) -> ApiResult<Json<Value>> {
    who.require("admin")?;
    let caller = caller_of(&app, &name).await?;
    app.journal.kv_set(KEPT_AS, &name, &Value::Null).await?;
    let said = json!({ "name": name, "topic": caller.topic, "by_name": who.name });
    app.journal.emit("caller.removed", Source::actor(who.actor()), said).await?;
    Ok(Json(json!({ "ok": true })))
}
