//! A saved request sent: filled from the environment it is sent under,
//! handed to this daemon's own routes as whoever it is sent as, and what
//! came back kept as a row of `responses` naming it and listed on it.
//!
//! What is filled of a secret is in the request handed to the route and
//! nowhere else. What came back is read with each secret's value written
//! as its name (`environments::filled::hidden`) before anything of it is
//! kept, answered or said, so that a route that says what it was sent
//! does not show it either.
//!
//! What an agent sends is filled with what its environment marks for
//! agents and nothing else, as what an agent applies is
//! (`environments::held::Held::sought`); anybody else is filled with the
//! environment's variables, and its secrets where they may use secrets.

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use axum::body::Body;
use axum::http::{Method, Request, header};
use environments::filled::{Filled, Filling, fill, hidden, names, plain, unfilled};
use futures_util::StreamExt;
use kernel::{Error, Principal, PrincipalKind, Result, Source};
use serde_json::{Map, Value, json};
use studio::Record;
use studio::collections::Say;
use studio::models::Request as Saved;

use crate::written::{self, Goes, called, cut, in_address, in_path, in_query, sends_body};
use crate::{ME, REQUESTS, RESPONSES, Requests, Sent, checks, outside};

/// What each sending of a saved request is measured as: how long it took, and whether it held.
pub const SENT: &str = "request.sent";

/// The most of an answer that is read: what is beyond is not, and the answer says so.
const MOST: usize = 4 * 1024 * 1024;
/// The most of an answer's body a row of `responses` keeps.
pub const KEPT: usize = 64 * 1024;
/// How many of its answers a request lists, the newest first: every one
/// stays a row of `responses` naming it.
pub const LISTED: usize = 50;
/// How long a route is waited for before the send is given up.
const WAITED: Duration = Duration::from_secs(60);

/// What sending is asked beside the request: the environment it is sent
/// under and who it is sent as, where either is other than it says.
#[derive(Clone, Debug, Default)]
pub struct Asked {
    pub environment: Option<String>,
    pub sent_as: Option<String>,
}

impl Asked {
    /// What a request to send a saved request asks (`environment`, `as`);
    /// refused where it was itself sent for a saved request (`sent`), so
    /// that none sends itself, or another, for ever.
    pub fn read(sent: bool, body: &Value) -> Result<Asked> {
        if sent {
            return Err(Error::invalid("a saved request does not send a saved request"));
        }
        let said = |key: &str| body.get(key).and_then(Value::as_str).map(str::to_string);
        Ok(Asked { environment: said("environment"), sent_as: said("as") })
    }
}

/// What came back, as it is answered and kept.
pub(crate) struct Came {
    pub status: u16,
    pub ms: u64,
    pub size: usize,
    pub kind: String,
    pub headers: Vec<(String, String)>,
    pub text: String,
    /// Whether more came than is read.
    pub cut: bool,
}

impl Requests {
    /// Sends the saved request `named` of `project` as `asked` says, as
    /// `by`, and keeps what came back: the row it is kept as, and the
    /// answer whole (to what is read), each secret written as its name.
    pub async fn send(&self, project: &str, named: &str, asked: Asked, by: &Principal) -> Result<Value> {
        by.require("records:write")?;
        let found = self.find(project, named, by).await?;
        let responses = self.studio.collections.get(project, RESPONSES).await?;
        responses.may_change(by)?;
        let saved = Saved::read(&found.data);
        let chosen = asked.environment.unwrap_or(saved.environment.clone());
        let chosen = Some(chosen.trim().to_string()).filter(|name| !name.is_empty());
        let fillings = self.fillings(project, chosen.as_deref(), &saved, by).await?;
        let of = |name: &str| fillings.get(name).cloned();
        let filled = |text: &str, written: &dyn Fn(&str) -> String| {
            fill(text, &of, written).map_err(|missing| Error::invalid(unfilled(&missing, chosen.as_deref())))
        };
        let address = outside::is_address(&saved.path);
        let path = filled(&saved.path, if address { &in_address } else { &in_path })?;
        let goes = written::filled(&path.sent)?;
        if goes == Goes::Outside {
            outside::may_send(&path.shown, by)?;
        }
        let mut query = Filled::default();
        for (at, (name, value)) in written::query(&saved.query)?.into_iter().enumerate() {
            let (name, value) = (filled(&name, &in_query)?, filled(&value, &in_query)?);
            let and = if at == 0 && !path.sent.contains('?') { "?" } else { "&" };
            query.sent.push_str(&format!("{and}{}={}", name.sent, value.sent));
            query.shown.push_str(&format!("{and}{}={}", name.shown, value.shown));
        }
        let mut headers = Vec::new();
        for (name, value) in written::headers(&saved.headers, goes)? {
            headers.push((name, filled(&value, &|value| value.to_string())?.sent));
        }
        let body = match sends_body(&saved.method) && !saved.body.trim().is_empty() {
            true => Some(filled(&saved.body, &|value| value.to_string())?.sent),
            false => None,
        };
        if let Some(body) = &body {
            serde_json::from_str::<Value>(body).map_err(|err| {
                Error::invalid(format!("the body is not JSON once it is filled ({err}): see what it says"))
            })?;
        }
        let checks = checks::read(&saved.checks)?;
        let secrets: Vec<(String, String)> = fillings
            .iter()
            .filter_map(|(name, filling)| match filling {
                Filling::Secret(value) => Some((name.clone(), value.clone())),
                Filling::Plain(_) => None,
            })
            .collect();
        let (sender, came) = match goes {
            Goes::Outside => {
                let url = outside::address(&format!("{}{}", path.sent, query.sent))?;
                (by.clone(), outside::send(&saved.method, url, &headers, body, MOST).await?)
            }
            Goes::Own => {
                let sender = self.sender(saved.sent_as.trim(), asked.sent_as.as_deref(), by).await?;
                let request =
                    own_request(&saved.method, &format!("{}{}", path.sent, query.sent), &headers, body)?;
                (sender.clone(), self.handed(sender, request).await?)
            }
        };
        let shown = |text: &str| hidden(text, &secrets);
        let text = shown(&came.text);
        let (kept, was_cut) = cut(&text, KEPT);
        let sent = format!("{} {}{}", saved.method, path.shown, query.shown);
        let mut row = Map::new();
        row.insert("title".into(), json!(called(came.status)));
        row.insert("request".into(), json!(found.id));
        row.insert("status".into(), json!(came.status));
        row.insert("ms".into(), json!(came.ms));
        row.insert("size".into(), json!(came.size));
        row.insert("body".into(), json!(kept));
        row.insert("cut".into(), json!(was_cut || came.cut));
        row.insert("kind".into(), json!(came.kind));
        row.insert("sent".into(), json!(shown(&sent)));
        row.insert("as".into(), json!(as_actor(&sender)));
        row.insert("environment".into(), json!(chosen.clone().unwrap_or_default()));
        let answered = checks::Answer { status: came.status, ms: came.ms, body: &came.text };
        let ran: Vec<checks::Came> =
            checks.iter().map(|(written, check)| checks::held(written, check, answered)).collect();
        let passed = checks::passed(&ran);
        let lines: Vec<String> = ran.iter().map(|came| shown(&came.line())).collect();
        if let Some(passed) = passed {
            row.insert("checks".into(), json!(lines));
            row.insert("passed".into(), json!(passed));
        }
        let answer = self.studio.records.add(project, RESPONSES, row, by, None).await?;
        // How long it took, and whether it held: what was checked where it was, else whether it was answered well.
        let held = passed.unwrap_or(came.status < 400);
        self.engine.journal().measure(SENT, &[("project", project)], came.ms as f64, held);
        self.listed(&found.id, &answer, passed, by).await?;
        let headers: Vec<Value> =
            came.headers.iter().map(|(name, value)| json!([name, shown(value)])).collect();
        Ok(json!({
            "request": found.id,
            "response": answer,
            "answer": {
                "status": came.status, "ms": came.ms, "size": came.size, "headers": headers, "text": text,
                "cut": came.cut, "as": sender.name, "sent": shown(&sent), "checks": lines, "passed": passed,
            },
        }))
    }

    /// What each name the request says is filled with, of the environment
    /// it is sent under, as `by` may be handed it; a name of nothing is
    /// left out, to be refused by name as it is filled.
    async fn fillings(
        &self,
        project: &str,
        chosen: Option<&str>,
        saved: &Saved,
        by: &Principal,
    ) -> Result<BTreeMap<String, Filling>> {
        let mut said = Vec::new();
        for text in [&saved.path, &saved.query, &saved.headers, &saved.body] {
            said.extend(names(text));
        }
        let mut fillings = BTreeMap::new();
        let Some(chosen) = chosen else { return Ok(fillings) };
        by.require("projects:read")?;
        let Some(environment) = self.engine.environment_of(project, chosen).await? else {
            return Err(environments::kept::missing(project, chosen));
        };
        // One kept from whoever sends is filled for them as one that is not there.
        let page = self.engine.environments_page(project).await?;
        if !environments::members::Looking::of(by, project).sees(&page, &environment) {
            return Err(environments::kept::missing(project, chosen));
        }
        let agent = by.kind == PrincipalKind::Agent;
        let values = environment.values(agent);
        for name in said {
            if let Some(value) = values.get(&name) {
                fillings.insert(name, Filling::Plain(plain(value)));
                continue;
            }
            let Some(secret) = environment.secrets.get(&name) else { continue };
            if agent && secret.agents.is_none() {
                return Err(Error::denied(format!(
                    "the environment `{chosen}` of `{project}` does not hand its secret `{name}` to an agent: \
                     whoever may mark it says so with `{cli} secret agents {name} VAR --project {project} \
                     --environment {chosen}`",
                    cli = brand::CLI
                )));
            }
            if !agent && !by.can("secrets:use") {
                return Err(Error::denied(format!(
                    "this request says `{{{{{name}}}}}`, a secret of the environment `{chosen}`, and filling one \
                     in takes `secrets:use`"
                )));
            }
            let kept = self
                .secrets
                .as_ref()
                .ok_or_else(|| Error::unavailable("this factory keeps no secrets, so none is filled in"))?;
            fillings.insert(name.clone(), Filling::Secret(kept.get_of(project, chosen, &name)?));
        }
        Ok(fillings)
    }

    /// Who a request is sent as: a key of the sender's, where it says
    /// one (or is asked to be) and the sender is the person who made it,
    /// signed in, or the key itself; anybody else, as themselves.
    async fn sender(&self, said: &str, asked: Option<&str>, by: &Principal) -> Result<Principal> {
        let wanted = asked.map(str::trim).unwrap_or(said);
        if wanted.is_empty() || wanted == ME || by.key.as_deref() == Some(wanted) {
            return Ok(by.clone());
        }
        if by.kind != PrincipalKind::User || by.key.is_some() {
            return Ok(by.clone());
        }
        match self.studio.identity.holder(&format!("key:{wanted}")).await? {
            Some(key) if key.id == by.id => Ok(key),
            Some(_) => Ok(by.clone()),
            None => Err(Error::invalid(format!(
                "this request is sent as the key `{wanted}`, which is not in use any more: send it as `{ME}`, or \
                 as another key of yours"
            ))),
        }
    }

    /// Hands `request` to the routes as `who`, and reads what came back:
    /// a stream (the events) to its first frame, and anything else to
    /// what is read at most.
    async fn handed(&self, who: Principal, request: Request<Body>) -> Result<Came> {
        let began = Instant::now();
        let answered = tokio::time::timeout(WAITED, (self.routes)(who, request))
            .await
            .map_err(|_| Error::unavailable("the route did not answer within a minute, and was given up"))?;
        let status = answered.status().as_u16();
        let headers: Vec<(String, String)> = answered
            .headers()
            .iter()
            .map(|(name, value)| (name.to_string(), String::from_utf8_lossy(value.as_bytes()).into_owned()))
            .collect();
        let kind = answered.headers().get(header::CONTENT_TYPE).and_then(|kind| kind.to_str().ok());
        let kind = kind.unwrap_or_default().to_string();
        let stream = kind.contains("event-stream");
        let mut body = answered.into_body().into_data_stream();
        let (mut bytes, mut over) = (Vec::new(), false);
        let reading = async {
            while let Some(piece) = body.next().await {
                let Ok(piece) = piece else { break };
                bytes.extend_from_slice(&piece);
                if bytes.len() > MOST {
                    bytes.truncate(MOST);
                    over = true;
                    break;
                }
                if stream && bytes.windows(2).any(|two| two == b"\n\n") {
                    break;
                }
            }
        };
        tokio::time::timeout(WAITED, reading)
            .await
            .map_err(|_| Error::unavailable("what the route answered did not end within a minute"))?;
        let ms = began.elapsed().as_millis() as u64;
        let size = bytes.len();
        let text = String::from_utf8_lossy(&bytes).into_owned();
        Ok(Came { status, ms, size, kind, headers, text, cut: over })
    }

    /// Lists `answer` first on the request it answers, under the
    /// request's turn, keeping the newest [`LISTED`].
    async fn listed(
        &self,
        request: &str,
        answer: &Record,
        passed: Option<bool>,
        by: &Principal,
    ) -> Result<()> {
        let _turn = self.studio.collections.changing(request).await;
        let (table, mut record) = self.studio.collections.record(request).await?;
        let mut answers = Saved::read(&record.data).answers;
        answers.retain(|one| *one != answer.id);
        answers.insert(0, answer.id.clone());
        answers.truncate(LISTED);
        record.data.insert("answers".into(), json!(answers));
        let status = answer.data.get("status").cloned().unwrap_or(Value::Null);
        let said = |record: &Record| {
            let about = json!({
                "record": record.id, "project": record.project, "collection": REQUESTS,
                "response": answer.id, "status": status, "by": by.actor(), "passed": passed,
            });
            vec![Say::new(
                "request.answered",
                (Source::actor(by.actor()).taking(table.reads.as_deref()), about),
            )]
        };
        self.studio.collections.put_saying(&table, record, said).await?;
        Ok(())
    }
}

/// A request of this factory's own API, to be handed to its routes.
fn own_request(
    method: &str,
    uri: &str,
    headers: &[(String, String)],
    body: Option<String>,
) -> Result<Request<Body>> {
    let mut request = Request::builder()
        .method(Method::from_bytes(method.as_bytes()).map_err(|err| Error::invalid(err.to_string()))?)
        .uri(uri)
        .header(header::HOST, "localhost");
    for (name, value) in headers {
        request = request.header(name.as_str(), value.as_str());
    }
    let request = match body {
        Some(body) => request.header(header::CONTENT_TYPE, "application/json").body(Body::from(body)),
        None => request.body(Body::empty()),
    };
    let mut request = request.map_err(|err| Error::invalid(format!("that cannot be sent: {err}")))?;
    request.extensions_mut().insert(Sent);
    Ok(request)
}

/// Who something was sent as, as an actor: a key by its id.
fn as_actor(who: &Principal) -> String {
    who.key.as_ref().map(|key| format!("key:{key}")).unwrap_or_else(|| who.actor())
}
