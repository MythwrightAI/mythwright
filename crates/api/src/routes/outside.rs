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
//! was signed with the secret the factory keeps for it. Whose a call is, is
//! the caller's project, which the owner said, and nothing the service
//! writes: a `project` of its own is kept under `sent` ([`Of::placed`]).
//! One given to no project says so to whoever describes it or lists them,
//! as does one whose project is not there ([`shown`]).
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
use kernel::{Error, ErrorKind, Principal, Source};
use serde_json::{Value, json};

use crate::callers::{Caller, KEPT_AS, Of};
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
    // Whose it is was said by whoever described the caller, and is asked now: its project may have gone since.
    let made = made(app, caller.project.as_deref()).await?;
    let data = caller.of(made).placed(carried(body)?);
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
    let mut callers = Vec::new();
    for (name, kept) in app.journal.kv_list(KEPT_AS).await? {
        callers.push(shown(&app, &name, kept).await?);
    }
    Ok(Json(json!({ "callers": callers })))
}

/// When the project there is now under the id `project` was made; nothing where there is none, as where it is in the
/// Trash.
async fn made(app: &App, project: Option<&str>) -> Result<Option<i64>, Error> {
    let Some(project) = project else { return Ok(None) };
    match app.studio.projects.get(project).await {
        Ok(project) => Ok(Some(project.created)),
        Err(err) if err.kind == ErrorKind::NotFound => Ok(None),
        Err(err) => Err(err),
    }
}

/// A caller as it is `kept`, for whoever may read callers: with its name, and where no project's members hear what it
/// sends, a sentence that says so and what gives it one (`unplaced`).
async fn shown(app: &App, name: &str, mut kept: Value) -> Result<Value, Error> {
    let cli = brand::CLI;
    let gives = format!("`{cli} caller set {name} --project <project>`");
    let unplaced = match serde_json::from_value::<Caller>(kept.clone()) {
        Err(_) => Some(format!(
            "`{name}` is kept in a way this program cannot read, so nothing it sends is taken: describe it again \
             whole (`{cli} help caller`)"
        )),
        Ok(caller) => match caller.of(made(app, caller.project.as_deref()).await?) {
            Of::Project(_) => None,
            // One of the factory's own topics is told to everybody who may hear it.
            Of::Unsaid if journal::factorys(&caller.topic) => None,
            Of::Unsaid => Some(format!(
                "`{name}` is of no project: unless what it sends names one, only whoever opens every project hears \
                 it. {gives} gives it one, and changes nothing else"
            )),
            Of::Gone(project) => Some(format!(
                "`{name}` was given to a project `{project}` that is not there now, so only whoever opens every \
                 project hears it. That project has it again if it is given back from the Trash, and one made since \
                 under its id does not. {gives} gives it to one that is there"
            )),
        },
    };
    if let Some(kept) = kept.as_object_mut() {
        kept.remove("project_made");
    } else {
        kept = json!({});
    }
    kept["name"] = json!(name);
    if let Some(unplaced) = unplaced {
        kept["unplaced"] = json!(unplaced);
    }
    Ok(kept)
}

/// What the body of [`caller_set`] says of a project: nothing, where it has no word of one; none (`null`); or one
/// that there is and `who` opens, by its id and when it was made. One they do not open is refused as one that is
/// not there.
async fn project_said(app: &App, who: &Principal, body: &Value) -> Result<Option<Option<Given>>, Error> {
    let project = match body.get("project") {
        None => return Ok(None),
        Some(Value::Null) => return Ok(Some(None)),
        Some(Value::String(project)) if !project.trim().is_empty() => project.trim(),
        Some(_) => {
            return Err(Error::invalid(
                "`project` is the id of the project the caller is given to, or `null` for none",
            ));
        }
    };
    if !who.opens(project) {
        return Err(Error::not_found(format!("there is no project `{project}`")));
    }
    let found = app.studio.projects.get(project).await?;
    Ok(Some(Some((found.id, found.created))))
}

/// A project as a caller is given to it: its id, and when it was made.
type Given = (String, i64);

/// Describes a caller, or describes one again. Who may be let in from
/// outside, and on the strength of which secret, is the owner's to say.
///
/// A body with a `project` and nothing else gives the caller there is to
/// that one (or to none, `null`), and everything else of it stays as it is
/// kept, what it does not take for being too old among it. One described
/// again whole with no word of a project keeps the one it has.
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
    let project = project_said(&app, &who, &body).await?;
    let alone = body.as_object().is_some_and(|said| said.len() == 1);
    let caller = match project {
        Some(project) if alone => kept_whole(&app, &name).await?.given(project),
        project => described(&app, &name, body, project).await?,
    };
    app.journal.kv_set(KEPT_AS, &name, &json!(caller)).await?;
    // Not whose it is: this is told to more than may read callers.
    let said = json!({ "name": name, "topic": caller.topic, "by_name": who.name });
    app.journal.emit("caller.set", Source::actor(who.actor()), said).await?;
    let mut answer = shown(&app, &name, json!(caller)).await?;
    answer["address"] = json!(format!("/in/{name}"));
    Ok(Json(answer))
}

/// The caller `name` as it is kept, for a change of its project alone.
async fn kept_whole(app: &App, name: &str) -> Result<Caller, Error> {
    let kept = app.journal.kv_get(KEPT_AS, name).await?;
    // One that is kept and cannot be read is not one that is not there, and is not written over by half.
    if kept.is_some_and(|kept| !kept.is_null() && serde_json::from_value::<Caller>(kept).is_err()) {
        return Err(Error::conflict(format!(
            "caller `{name}` is kept in a way this program cannot read, so its project cannot be changed alone: \
             describe it again whole (`{} help caller`)",
            brand::CLI
        )));
    }
    caller_of(app, name).await
}

/// The caller `name` as `body` describes it whole, given to `project` where one is said, or none is.
async fn described(
    app: &App,
    name: &str,
    body: Value,
    project: Option<Option<Given>>,
) -> Result<Caller, Error> {
    let caller: Caller = serde_json::from_value(body).map_err(|err| {
        Error::invalid(format!(
            "that does not describe a caller ({err}). One says `topic`, `secret` and `header`, and where they \
             differ from the usual `prefix`, `encoding`, `key`, `signed`, `time_header`, `time_prefix` and \
             `within`; and `project`, whose members hear it, which alone changes that alone"
        ))
    })?;
    if let Some(why) = caller.refused() {
        return Err(Error::invalid(why));
    }
    // It cannot check anything without its secret: said now, to whoever is
    // setting it up, and not to the service on its first call.
    if let Some(other) = sharing(app, name, &caller).await? {
        return Err(Error::conflict(format!(
            "caller `{other}` is checked with the same secret, so what is signed for one of the two would be taken \
             by the other. Give `{name}` a secret of its own: `{cli} secret set <name>`, and that name as its \
             `secret`; or take `{other}` away first (`{cli} caller remove {other}`)",
            cli = brand::CLI
        )));
    }
    let before = app.journal.kv_get(KEPT_AS, name).await?;
    let before: Option<Caller> = before.and_then(|kept| serde_json::from_value(kept).ok());
    // Described with no word of a project, it stays the one's it was.
    let project = project.unwrap_or_else(|| before.as_ref().and_then(Caller::given_to));
    Ok(caller.after(before.as_ref(), app.journal.now_ms()).given(project))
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
