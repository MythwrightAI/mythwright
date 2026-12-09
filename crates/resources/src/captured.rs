//! A project's captured exports (card 1120, O6; `docs/design/otel.md` §11), beside its Telemetry switch: what its
//! telemetry received, kept as the redacted request it came as (`received::captured`, `received::archived`), offered
//! two ways.
//!
//! - **Downloaded**, a window of one signal at a time, as OTLP's JSON a request a line in the order they came
//!   (`application/x-ndjson`): the file a tool that replays OTLP's JSON reads, or what is posted again a line at a
//!   time to a factory's `/api/otlp/<project>/v1/<signal>`. Read by whoever may read the project's records, and
//!   streamed as it is read, so that a window of days is never held in memory.
//! - **Read again**, by whoever may write them: each request of a window made into items again, by the project's
//!   setting as it is now (its level, and its redaction but its hashing, since a value kept hashed would be hashed
//!   again into another), and said on its signal's topic as it was when it came, its events in one write, for the
//!   project's pipelines to make rows of, a round each, by their contracts as they are now. An item's row is found by
//!   its key, so a row is written again and never twice. In the background, one at a time for a project; when it ends
//!   it says `otlp.captured.read` with what it read. It is not charged to the signal's rates, which bound what an
//!   application sends: a person asks for it, and what it says is bounded by what the window holds.
//!
//! Nothing of a capture is ever said in an event or a channel, and nothing sends one anywhere: a download is the
//! answer to whoever asked.

use std::collections::BTreeSet;
use std::sync::Mutex;

use axum::Json;
use axum::body::{Body, Bytes};
use axum::extract::{Extension, Path, Query, State};
use axum::http::StatusCode;
use axum::http::header::{CONTENT_DISPOSITION, CONTENT_TYPE};
use axum::response::{IntoResponse, Response};
use kernel::{Error, Principal, Result, Source};
use received::archived::Captures;
use received::redact::Rules;
use received::setting::{KEPT_AS, Setting};
use received::way::{self, Signal};
use received::{Encoding, Limits};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::events::CAPTURED_READ;
use crate::{Caller, Handles, Refused};

/// The projects whose captures are being read again now.
static READING: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());

/// A window of a project's captures, in milliseconds: from `from`, until before `to`; everything where neither is said.
#[derive(Deserialize, Default)]
pub(crate) struct Window {
    signal: Option<String>,
    from: Option<i64>,
    to: Option<i64>,
}

impl Window {
    fn span(&self) -> Result<(i64, i64)> {
        let (from, to) = (self.from.unwrap_or(0), self.to.unwrap_or(i64::MAX));
        if from >= to {
            return Err(Error::invalid("a window's `from` is before its `to`, both in milliseconds"));
        }
        Ok((from, to))
    }

    fn signals(&self) -> Result<Vec<Signal>> {
        let Some(asked) = &self.signal else { return Ok(Signal::ALL.to_vec()) };
        let signal = Signal::ALL.into_iter().find(|one| one.word() == asked);
        signal.map(|one| vec![one]).ok_or_else(|| {
            Error::invalid(format!("`{asked}` is no signal: a window is of `spans`, `metrics` or `logs`"))
        })
    }
}

impl Handles {
    /// The factory's captures: none for a factory in memory, which keeps none.
    fn captures(&self) -> Result<Captures> {
        let data = self.journal.data_folder().ok_or_else(|| {
            Error::unavailable("this factory keeps nothing on disk, and so captures nothing it receives")
        })?;
        Ok(Captures::under(&data))
    }

    /// Finds `project` for `by`, who holds `scope` and opens it.
    async fn captures_of(&self, project: &str, by: &Principal, scope: &str) -> Result<()> {
        by.require(scope)?;
        if !by.opens(project) {
            return Err(Error::not_found(format!("there is no project `{project}`")));
        }
        self.studio.projects.get(project).await.map(drop)
    }

    /// The project's setting, as it is kept beside its records.
    async fn telemetry_setting(&self, project: &str) -> Result<Setting> {
        let kept = self.journal.records_of(Some(project)).kv_get(KEPT_AS, project).await?;
        Ok(Setting::read(&kept.unwrap_or(Value::Null)))
    }

    /// Reads `project`'s captures of `window` again, as `caller`, saying each request's events as it was when it came.
    async fn read_again(&self, project: &str, (from, to): (i64, i64), caller: &Caller) -> Result<Value> {
        let setting = self.telemetry_setting(project).await?;
        let rules = Rules { hashed: Vec::new(), ..setting.redaction };
        let captures = self.captures()?;
        let journal = self.journal.rows_of(project).unwrap_or_else(|| self.journal.clone());
        let source = Source::actor(&caller.actor).taking(Some("records:read"));
        let (mut requests, mut events, mut items, mut unread) = (0u64, 0u64, 0u64, 0u64);
        for signal in Signal::ALL {
            let (sender, mut said) = tokio::sync::mpsc::channel::<Vec<Value>>(4);
            let (owner, secrets, rules) = (project.to_string(), self.secrets.clone(), rules.clone());
            let captures = captures.clone();
            let level =
                settings::Fills::new(&self.studio, &self.engine).logs_floor(project, setting.level).await?;
            let reading = tokio::task::spawn_blocking(move || -> Result<(u64, u64)> {
                let mut redaction = hosting::secrets::redaction(secrets.as_ref(), &owner, &rules)?;
                let limits = Limits::default();
                let mut unread = 0;
                let read = captures.read(&owner, signal, (from, to), |_, line| {
                    let Ok(mut batch) =
                        received::redacted(&line, Encoding::Json, signal, (&limits, level), &mut redaction)
                    else {
                        unread += 1;
                        return true;
                    };
                    let items = std::mem::take(&mut batch.items);
                    let max = typed::contract::MOST_ITEMS;
                    sender.blocking_send(way::split(&owner, items, max, &mut batch.left)).is_ok()
                })?;
                Ok((read.requests, unread))
            });
            let topic = way::topic(signal, project);
            while let Some(parts) = said.recv().await {
                if parts.is_empty() {
                    continue;
                }
                events += parts.len() as u64;
                items +=
                    parts.iter().map(|part| part["items"].as_array().map_or(0, Vec::len) as u64).sum::<u64>();
                let (topic, source) = (topic.clone(), source.clone());
                journal
                    .write(move |writing| {
                        for mut data in parts {
                            data["again"] = json!(true);
                            writing.say(&topic, source.clone(), data)?;
                        }
                        Ok(())
                    })
                    .await?;
            }
            let (read, missed) = reading.await.map_err(|err| Error::internal(err.to_string()))??;
            requests += read;
            unread += missed;
        }
        Ok(json!({ "requests": requests, "events": events, "items": items, "unread": unread }))
    }
}

/// `GET /api/projects/{id}/telemetry/captured?signal=spans&from=&to=`: a window of one signal's captures, as OTLP's
/// JSON a request a line, streamed as it is read.
pub(crate) async fn download(
    State(handles): State<Handles>,
    Extension(caller): Extension<Caller>,
    Path(said): Path<crate::http::Said>,
    Query(window): Query<Window>,
) -> std::result::Result<Response, Refused> {
    let project = crate::http::workspace(&said).to_string();
    handles.captures_of(&project, &caller.who, "records:read").await?;
    if window.signal.is_none() {
        return Err(Error::invalid(
            "say which signal's window to download: `signal=spans`, `metrics` or `logs`",
        )
        .into());
    }
    let (signal, (from, to)) = (window.signals()?[0], window.span()?);
    let captures = handles.captures()?;
    let (sender, lines) = tokio::sync::mpsc::channel::<std::io::Result<Bytes>>(8);
    let owner = project.clone();
    tokio::task::spawn_blocking(move || {
        let read = captures
            .read(&owner, signal, (from, to), |_, line| sender.blocking_send(Ok(line.into())).is_ok());
        if let Err(err) = read {
            let _ = sender.blocking_send(Err(err));
        }
    });
    let stream = futures_util::stream::unfold(lines, |mut lines| async move {
        lines.recv().await.map(|line| (line, lines))
    });
    let name = format!("attachment; filename=\"{project}-{}.jsonl\"", signal.word());
    let headers = [(CONTENT_TYPE, "application/x-ndjson".to_string()), (CONTENT_DISPOSITION, name)];
    Ok((headers, Body::from_stream(stream)).into_response())
}

/// `POST /api/projects/{id}/telemetry/captured/again`: `{ "from"?, "to"? }`, a window of every signal's captures read
/// again in the background, answered at once; `otlp.captured.read` says what it came to.
pub(crate) async fn again(
    State(handles): State<Handles>,
    Extension(caller): Extension<Caller>,
    Path(said): Path<crate::http::Said>,
    Json(asked): Json<Value>,
) -> std::result::Result<(StatusCode, Json<Value>), Refused> {
    let project = crate::http::workspace(&said).to_string();
    handles.captures_of(&project, &caller.who, "records:write").await?;
    let window: Window = serde_json::from_value(asked).map_err(|err| {
        Error::invalid(format!(
            "a window to read again is `{{ \"from\": ms, \"to\": ms }}`, each if wanted: {err}"
        ))
    })?;
    let span = window.span()?;
    handles.captures()?;
    if !READING.lock().unwrap_or_else(std::sync::PoisonError::into_inner).insert(project.clone()) {
        return Err(Error::conflict(format!(
            "{project}'s captures are being read again now: wait for it to say it is done (`{CAPTURED_READ}`)"
        ))
        .into());
    }
    let (owner, by) = (project.clone(), caller.actor.clone());
    tokio::spawn(async move {
        let read = handles.read_again(&owner, span, &caller).await;
        READING.lock().unwrap_or_else(std::sync::PoisonError::into_inner).remove(&owner);
        let mut data = match read {
            Ok(counts) => counts,
            Err(error) => {
                json!({ "requests": 0, "events": 0, "items": 0, "unread": 0, "why": error.message })
            }
        };
        data["project"] = json!(owner);
        data["from"] = json!(span.0);
        data["to"] = json!(span.1);
        data["by"] = json!(by);
        let journal = handles.journal.records_of(Some(&owner));
        let _ = journal.emit(CAPTURED_READ, Source::actor(&by).taking(Some("records:read")), data).await;
    });
    let answer = json!({ "project": project, "reading": true, "from": span.0, "to": span.1 });
    Ok((StatusCode::ACCEPTED, Json(answer)))
}
