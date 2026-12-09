//! OpenTelemetry received over HTTP (card 951, O2; `docs/design/otel.md` §1 to §4): an application's spans, metric
//! points and log records, sent to `POST /api/otlp/{project}/v1/{traces|metrics|logs}` with a key that holds
//! `emit:otel.<signal>.<project>`, made into items (`received`) and said as events of the project's journal, in one
//! write, for its pipelines to hear.
//!
//! **The order of checks.** The credential and its scope first, so that a caller with none learns nothing of which
//! projects there are; then the project; then the body, read here and no further than 4 MiB; then its type and
//! encoding; then the rate; then what it says. Every refusal the route answers is a `Status` in the request's own
//! encoding (spec); what the guard turns away is answered before the route, and is not.
//!
//! **The rate**, per project and signal, is three buckets (`received::way::Held`): bytes received, charged before
//! anything is decoded; bytes written, from which a request reserves the most it may write as it is let in and is
//! given back what it did not write once it is written, so that requests in flight at once write no more than what the
//! bucket held and one request; and events said, counted once said, since each is a round of the project's pipelines
//! and a run kept however small it is, which bytes alone do not bound (`docs/design/runs-kept.md` §2). Buckets are
//! kept in memory, at most [`MOST_BUCKETS`], the one filled longest ago let go of first; a daemon started again
//! starts them full.

use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};
use std::time::Instant;

use axum::body::{Body, Bytes};
use axum::extract::{DefaultBodyLimit, Path, State};
use axum::http::header::{CONTENT_ENCODING, CONTENT_TYPE, RETRY_AFTER};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use kernel::{Error, Source};
use received::archived::{Captures, Kept};
use received::redact::Rules;
use received::setting::{KEPT_AS, Setting};
use received::way::{self, Held, Rates, Said, Signal};
use received::{Encoding, Limits, MOST_WRITTEN};
use resources::servicekeys;
use serde_json::{Value, json};

use crate::http::{ApiError, ApiResult};
use crate::routes::outside::{Sayer, may_say, source_of};
use crate::state::{App, Auth};

/// The most a request's body may be, as it is sent and as it inflates.
pub const MOST_BODY: usize = 4 * 1024 * 1024;
/// The most buckets kept at once: past it, the one filled longest ago is let go of, its debt with it.
pub const MOST_BUCKETS: usize = 1_024;
/// Where what each signal's last request was redacted of is kept, by `<project>/<signal>`, in the kv of the journal its
/// events are said on, in the write that says them (O8).
const REDACTED: &str = "otlp.redacted";

/// Each project's signal's buckets, by the project and the signal's word.
pub type Buckets = Mutex<BTreeMap<(String, &'static str), Held>>;

pub fn routes() -> Router<App> {
    Router::new()
        .route("/otlp/{project}/v1/{signal}", post(receive).layer(DefaultBodyLimit::disable()))
        .route("/otlp/{project}", get(setting).put(set))
}

async fn setting_of(app: &App, project: &str) -> Result<Setting, Error> {
    let kept = app.journal.records_of(Some(project)).kv_get(KEPT_AS, project).await?;
    Ok(Setting::read(&kept.unwrap_or(Value::Null)))
}

/// The factory's captured exports (O6): none for a factory in memory, which keeps none.
fn captures(app: &App) -> Option<Captures> {
    app.journal.data_folder().map(|data| Captures::under(&data))
}

/// `{ "written_per_minute", "received_per_minute", "events_per_minute", "level" }`: what a project's signals are held to, to whoever may
/// read the project.
async fn setting(
    State(app): State<App>,
    Auth(who): Auth,
    Path(project): Path<String>,
) -> ApiResult<Json<Value>> {
    who.require("projects:read")?;
    app.studio.projects.get(&project).await?;
    let journal = app.journal.rows_of(&project).unwrap_or_else(|| app.journal.clone());
    let mut redacted = serde_json::Map::new();
    for signal in Signal::ALL {
        let last = journal.kv_get(REDACTED, &format!("{project}/{}", signal.word())).await?;
        redacted.insert(signal.word().into(), last.unwrap_or(Value::Null));
    }
    let setting = setting_of(&app, &project).await?;
    // What its captures hold (O6), said in its Telemetry beside the window and the day's bytes they are held to.
    let held = match captures(&app) {
        Some(captures) => captures.held(&project, app.journal.now_ms()).map_err(Error::from)?,
        None => received::archived::Held::default(),
    };
    let captured = held.said(&setting.capture);
    // The least severe log kept as it comes, as its logs tables ask (card 1206, T5).
    let floor = settings::Fills::new(&app.studio, &app.engine).logs_floor(&project, setting.level).await?;
    Ok(Json(json!({
        "project": project, "setting": setting.said(), "redacted": redacted, "captured": captured,
        "floor": received::severity_name(floor),
    })))
}

/// Says what a project's signals are held to, each where it is said, by whoever may change the project; said as
/// `otlp.set` in the write that keeps it.
async fn set(
    State(app): State<App>,
    Auth(who): Auth,
    Path(project): Path<String>,
    Json(asked): Json<Value>,
) -> ApiResult<Json<Value>> {
    who.require("projects:write")?;
    app.studio.projects.get(&project).await?;
    let was = setting_of(&app, &project).await?;
    let now = was.changed(&asked).map_err(Error::invalid)?;
    let data = json!({ "project": project, "setting": now.said(), "was": was.said(), "by": who.actor() });
    let (kept, journal) = (now.said(), app.journal.records_of(Some(&project)));
    let (project_key, actor) = (project.clone(), who.actor());
    journal
        .write(move |writing| {
            writing.keep(KEPT_AS, &project_key, &kept)?;
            writing.say("otlp.set", Source::actor(actor), data)?;
            Ok(())
        })
        .await?;
    // A bucket kept at an old rate fills at the new one from now.
    Ok(Json(json!({ "project": project, "setting": now.said() })))
}

/// A refusal the route answers: its status, and its `Status` in the request's own encoding.
fn refused(code: StatusCode, said: Said, message: &str) -> Response {
    (code, [(CONTENT_TYPE, said.content_type())], way::status(said, message)).into_response()
}

/// How a request is encoded, by its `Content-Type`; JSON where it says neither, for the refusal's sake.
fn encoding_of(headers: &HeaderMap) -> (Said, Option<Encoding>) {
    let said = headers.get(CONTENT_TYPE).and_then(|value| value.to_str().ok()).unwrap_or_default();
    match said.split(';').next().unwrap_or_default().trim() {
        "application/x-protobuf" => (Said::Protobuf, Some(Encoding::Protobuf)),
        "application/json" => (Said::Json, Some(Encoding::Json)),
        _ => (Said::Json, None),
    }
}

async fn receive(
    State(app): State<App>,
    sayer: Result<Sayer, ApiError>,
    Path((project, signal)): Path<(String, String)>,
    headers: HeaderMap,
    body: Body,
) -> Response {
    let began = Instant::now();
    let (said, encoding) = encoding_of(&headers);
    let Some(signal) = Signal::of_path(&signal) else {
        return refused(
            StatusCode::NOT_FOUND,
            said,
            "an OTLP path ends in /v1/traces, /v1/metrics or /v1/logs",
        );
    };
    let answered = taken(&app, sayer, (&project, signal), (&headers, said, encoding), body).await;
    let ok = answered.status().is_success();
    let took = began.elapsed().as_secs_f64() * 1000.0;
    app.journal.measure("otlp.received", &[("signal", signal.word()), ("project", &project)], took, ok);
    answered
}

async fn taken(
    app: &App,
    sayer: Result<Sayer, ApiError>,
    (project, signal): (&str, Signal),
    (headers, said, encoding): (&HeaderMap, Said, Option<Encoding>),
    body: Body,
) -> Response {
    let topic = way::topic(signal, project);
    // The credential and what it holds, before anything of the project is said.
    let sayer = match sayer {
        Ok(sayer) => sayer,
        Err(ApiError(error)) => return refused(StatusCode::UNAUTHORIZED, said, &error.message),
    };
    // A service's key (card 1121) says none of the project's signals whole: its items are asked once read.
    if let Err(error) = may_say(&sayer, &topic)
        && !servicekeys::sends_as(&sayer.who, &topic).is_some_and(|services| !services.is_empty())
    {
        return refused(StatusCode::FORBIDDEN, said, &error.message);
    }
    if app.studio.projects.get(project).await.is_err() {
        return refused(StatusCode::NOT_FOUND, said, &format!("there is no project `{project}`"));
    }
    let body = match axum::body::to_bytes(body, MOST_BODY).await {
        Ok(body) => body,
        Err(_) => {
            let most = MOST_BODY / (1024 * 1024);
            return refused(StatusCode::PAYLOAD_TOO_LARGE, said, &format!("a request is at most {most} MiB"));
        }
    };
    let Some(encoding) = encoding else {
        return refused(
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            said,
            "send application/x-protobuf or application/json",
        );
    };
    let gzip = match headers.get(CONTENT_ENCODING).and_then(|value| value.to_str().ok()).map(str::trim) {
        None | Some("" | "identity") => false,
        Some("gzip") => true,
        Some(other) => {
            return refused(
                StatusCode::UNSUPPORTED_MEDIA_TYPE,
                said,
                &format!("a body is sent as it is or with gzip, and `{other}` is neither"),
            );
        }
    };
    let setting = match setting_of(app, project).await {
        Ok(setting) => setting,
        Err(error) => return refused(StatusCode::SERVICE_UNAVAILABLE, said, &error.message),
    };
    let now = app.journal.now_ms();
    let mut reserved = match Reserved::admit(app, (project, signal), &setting.rates, body.len() as u64, now) {
        Ok(reserved) => reserved,
        Err(refused) => return too_many(said, (project, signal), &setting, refused),
    };
    let (answer, wrote) =
        written(app, &sayer, (project, signal, &topic), (said, encoding, gzip), body, setting).await;
    reserved.wrote = wrote;
    answer
}

/// The 429, with the seconds until a request would be let in, and what the rate that holds it back means: its events
/// where those are spent, else its bytes.
fn too_many(
    said: Said,
    (project, signal): (&str, Signal),
    setting: &Setting,
    (wait, events): (way::Wait, bool),
) -> Response {
    let seconds = ((wait.0 + 999) / 1000).max(1);
    let why = if events {
        format!(
            "may say {} events a minute, one for each 1,000 items or 64 KiB a request sends, and has said them",
            setting.rates.events.0
        )
    } else {
        format!(
            "may write {} KiB a minute; one request that writes its whole 4 MiB holds them back for some {} minutes",
            setting.rates.written.0 / 1024,
            (MOST_WRITTEN as u64).div_ceil(setting.rates.written.0.max(1)),
        )
    };
    let message = format!(
        "{project}'s {} {why}. Try again in {seconds} seconds, or raise the rate (`{} help otlp`)",
        signal.word(),
        brand::CLI
    );
    let mut answer = refused(StatusCode::TOO_MANY_REQUESTS, said, &message);
    if let Ok(value) = seconds.to_string().parse() {
        answer.headers_mut().insert(RETRY_AFTER, value);
    }
    answer
}

/// A request let in, holding the most it may write from its signal's written bucket until it is dropped, when what
/// it did not write is given back: however it ends, an answer, a refusal, or a sender gone before it was answered.
struct Reserved {
    app: App,
    key: (String, &'static str),
    /// What it wrote, in bytes and in events, set once it is written; nothing until then.
    wrote: (u64, u64),
}

impl Reserved {
    /// Lets a request in, both buckets taken from at once under the one lock; past [`MOST_BUCKETS`], the one filled
    /// longest ago is let go of first, its debt with it.
    fn admit(
        app: &App,
        (project, signal): (&str, Signal),
        rates: &Rates,
        body: u64,
        now: i64,
    ) -> Result<Reserved, (way::Wait, bool)> {
        let key = (project.to_string(), signal.word());
        let mut buckets = app.otlp.lock().unwrap_or_else(PoisonError::into_inner);
        if !buckets.contains_key(&key) && buckets.len() >= MOST_BUCKETS {
            let oldest = buckets.iter().min_by_key(|(_, held)| held.received.at).map(|(key, _)| key.clone());
            if let Some(oldest) = oldest {
                buckets.remove(&oldest);
            }
        }
        let held = buckets.entry(key.clone()).or_insert_with(|| Held::full(rates, now));
        held.admit(rates, body, MOST_WRITTEN as u64, now).map_err(|wait| (wait, held.events_spent()))?;
        Ok(Reserved { app: app.clone(), key, wrote: (0, 0) })
    }
}

impl Drop for Reserved {
    fn drop(&mut self) {
        let mut buckets = self.app.otlp.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(held) = buckets.get_mut(&self.key) {
            held.settle(MOST_WRITTEN as u64, self.wrote);
        }
    }
}

/// What a request let in comes to: its answer, and the bytes and events it wrote.
async fn written(
    app: &App,
    sayer: &Sayer,
    (project, signal, topic): (&str, Signal, &str),
    (said, encoding, gzip): (Said, Encoding, bool),
    body: Bytes,
    setting: Setting,
) -> (Response, (u64, u64)) {
    let body = match gzip {
        false => body.to_vec(),
        true => match way::inflate(&body, MOST_BODY) {
            Ok(inflated) => inflated,
            Err(way::Inflated::TooLarge) => {
                let message =
                    "it inflates past 4 MiB, which is more than a request may be: send less at a time";
                return (refused(StatusCode::PAYLOAD_TOO_LARGE, said, message), (0, 0));
            }
            Err(way::Inflated::Malformed(why)) => {
                return (
                    refused(
                        StatusCode::BAD_REQUEST,
                        said,
                        &format!("the body is not gzip as it says: {why}"),
                    ),
                    (0, 0),
                );
            }
        },
    };
    // Decoding is work for a processor, not for the runtime's threads; and so is reading the project's secrets, which
    // everything decoded is redacted of before an item is made of it (O8): nothing unredacted is said or kept.
    // A log is kept from the least severe any of the project's logs tables asks (card 1206, T5).
    let level = match signal {
        Signal::Logs => match settings::Fills::new(&app.studio, &app.engine)
            .logs_floor(project, setting.level)
            .await
        {
            Ok(level) => level,
            Err(error) => return (refused(StatusCode::SERVICE_UNAVAILABLE, said, &error.message), (0, 0)),
        },
        _ => received::WARN,
    };
    let (limits, rules) = (Limits::default(), setting.redaction);
    let (secrets, owner) = (app.hosting.secrets().ok(), project.to_string());
    // What it came as is captured where the project says (O6): what was decoded and redacted, never what came.
    let capture = captures(app).filter(|_| setting.capture.on);
    let capturing = capture.is_some();
    let decoded = tokio::task::spawn_blocking(move || {
        let mut redaction = hosting::secrets::redaction(secrets.as_ref(), &owner, &rules).map_err(Err)?;
        let limits = (&limits, level);
        let (batch, line) = match capturing {
            true => {
                received::redacted_captured(&body, encoding, signal, limits, &mut redaction).map_err(Ok)?
            }
            false => (received::redacted(&body, encoding, signal, limits, &mut redaction).map_err(Ok)?, None),
        };
        Ok::<_, Result<received::Refused, Error>>((batch, redaction.counts.said(), line))
    })
    .await;
    let (mut batch, counts, line) = match decoded {
        Ok(Ok(made)) => made,
        Ok(Err(Ok(refusal))) => return (refused(StatusCode::BAD_REQUEST, said, &refusal.0), (0, 0)),
        Ok(Err(Err(error))) => {
            return (refused(StatusCode::SERVICE_UNAVAILABLE, said, &error.message), (0, 0));
        }
        Err(_) => {
            return (refused(StatusCode::SERVICE_UNAVAILABLE, said, "the request could not be read"), (0, 0));
        }
    };
    // Redaction leaves each item's service alone, so what a service key may send is read from the redacted items.
    if let Some(refusal) = servicekeys::refused_as(&sayer.who, (project, signal, topic), &batch.items) {
        return (refused(StatusCode::FORBIDDEN, said, &refusal), (0, 0));
    }
    // Which attributes came, by their keys alone, for a table's Telemetry to offer as columns (card 1206).
    let keys = received::keys_of(&batch.items);
    let mut events =
        way::split(project, std::mem::take(&mut batch.items), typed::contract::MOST_ITEMS, &mut batch.left);
    // The first part says what was redacted, by rule, as it says what was left out.
    if let Some(first) = events.first_mut() {
        first["redacted"] = counts.clone();
    }
    let wrote: u64 =
        events.iter().map(|data| serde_json::to_string(data).map_or(0, |text| text.len() as u64)).sum();
    let wrote = (wrote, events.len() as u64);
    if !events.is_empty() {
        let source = source_of(sayer, topic, None);
        let journal = app.journal.rows_of(project).unwrap_or_else(|| app.journal.clone());
        let topic = topic.to_string();
        // When the key last sent something kept, for the project's Telemetry to say, in the same write.
        let (used, now) = (sayer.who.key.clone(), journal.now_ms());
        let (last, of) =
            (json!({ "at": now, "counts": counts, "keys": keys }), format!("{project}/{}", signal.word()));
        let kept = journal
            .write(move |writing| {
                for data in events {
                    writing.say(&topic, source.clone(), data)?;
                }
                if let Some(key) = &used {
                    writing.keep(servicekeys::USED, key, &json!(now))?;
                }
                writing.keep(REDACTED, &of, &last)?;
                Ok(())
            })
            .await;
        if let Err(error) = kept {
            return (refused(StatusCode::SERVICE_UNAVAILABLE, said, &error.message), (0, 0));
        }
    }
    if let (Some(captures), Some(line)) = (capture, line) {
        captured(app, captures, (project, signal), line, setting.capture.per_day).await;
    }
    let answer =
        (StatusCode::OK, [(CONTENT_TYPE, said.content_type())], way::answer(signal, said, &batch.left));
    (answer.into_response(), wrote)
}

/// Captures a request taken, once its events are kept, in its day's file, where the day's bytes allow; measured as
/// `otlp.captured`. A capture that cannot be written leaves the request taken as it was: it is a copy beside the rows.
async fn captured(
    app: &App,
    captures: Captures,
    (project, signal): (&str, Signal),
    line: Vec<u8>,
    per_day: u64,
) {
    let (began, at, owner) = (Instant::now(), app.journal.now_ms(), project.to_string());
    let kept = tokio::task::spawn_blocking(move || captures.keep(&owner, signal, at, &line, per_day)).await;
    let (ok, how) = match kept {
        Ok(Ok(Kept::Written(_))) => (true, "kept"),
        Ok(Ok(Kept::Full)) => (true, "full"),
        _ => (false, "failed"),
    };
    let took = began.elapsed().as_secs_f64() * 1000.0;
    let labels = [("signal", signal.word()), ("project", project), ("how", how)];
    app.journal.measure("otlp.captured", &labels, took, ok);
}

/// What is said on a telemetry topic another way than by these routes (`/api/emit`), redacted as what they receive is
/// (O8): its texts masked by the project's secrets and patterns. It has no attributes to keep or hash.
pub(crate) async fn redact_said(app: &App, topic: &str, data: &mut Value) -> Result<(), Error> {
    let Some(project) = topic.splitn(3, '.').nth(2).filter(|_| way::of_family(topic)) else { return Ok(()) };
    let rules = Rules { allowed: None, hashed: Vec::new(), ..setting_of(app, project).await?.redaction };
    hosting::secrets::redaction(app.hosting.secrets().ok().as_ref(), project, &rules)?.json(data);
    Ok(())
}
