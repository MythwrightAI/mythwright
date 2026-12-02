//! Requests of the factory's own API saved to be sent again, in folders,
//! as Postman keeps a collection; and each answer they were given.
//!
//! A saved request is a row of its project's `requests` table, and each
//! time it is sent, what came back is a row of `responses` naming it:
//! both declared by `std/requests`, which is applied for the project as
//! its first request is saved, as whoever saves it. What a request says
//! is read through the model `request` (`typed::models::REQUEST`).
//!
//! **It is sent by the daemon, to itself** ([`sent`]): handed to its own
//! routes as whoever sends it, already let in, as the factory's bot asks
//! them (`api::commands`), so that the answer is the one they would be
//! given and a refusal is said by the route in its own words. `{{name}}`
//! in it is filled there from the environment it is sent under
//! (`environments::filled`), a secret's value among them, which is in
//! what is sent and nowhere else: not in what is kept, nor in what is
//! answered, nor in any event. So a secret is never in the page.
//!
//! **Who it is sent as** is whoever sends it, or a key of theirs, by the
//! key's id: never a token, which the factory does not keep. A key is
//! sent as only by the person who made it, signed in, or by that key
//! itself; anybody else, an agent among them, sends it as themselves, and
//! what is kept of the answer says who. Sending as somebody holding no
//! more than whoever sends is never more than they may do.

pub mod actions;
pub mod checks;
pub mod collected;
pub mod events;
pub mod outside;
pub mod sent;
pub mod written;

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, Response};
use conductor::{Apply, Engine, RunStatus};
use kernel::{BoxFut, Error, ErrorKind, Principal, PrincipalKind, Result};
use serde_json::{Map, Value, json};
use studio::models::{REQUEST, Request as Saved};
use studio::{Record, Studio};

/// The behaviour that declares the tables.
pub const BEHAVIOUR: &str = "std/requests";
/// The table of saved requests, and of their answers.
pub const REQUESTS: &str = "requests";
pub const RESPONSES: &str = "responses";
/// The field of both tables that came last, by which tables an earlier
/// program made are known, to be declared again.
const CHECKS: &str = "checks";
/// Who a request is sent as where it says nobody else: whoever sends it.
pub const ME: &str = "me";

/// What this crate says, among what the factory describes, and the steps
/// it adds (`actions`), whose keeper is handed to `later` once there is one.
pub fn register(registry: &mut conductor::Registry, later: actions::Later) {
    registry.emits(events::events());
    actions::register(registry, later);
}

/// How a request is handed to this daemon's own routes, as somebody it
/// already let in: what the API gives the keeper, since the routes are its.
pub type Routes = Arc<dyn Fn(Principal, Request<Body>) -> BoxFut<'static, Response<Body>> + Send + Sync>;

/// Put on every request the keeper sends, so that a route can tell one
/// sent for a saved request from any other: a saved request sending
/// itself, or another, is refused there, and goes on no longer.
#[derive(Clone, Copy, Debug)]
pub struct Sent;

/// What a request's body asks to be kept of a saved request, as fields.
pub fn fields(body: Value) -> Map<String, Value> {
    match body {
        Value::Object(fields) => fields,
        _ => Map::new(),
    }
}

/// The keeper of saved requests.
#[derive(Clone)]
pub struct Requests {
    studio: Studio,
    engine: Engine,
    /// Where secrets are kept: none for a factory told to keep none.
    secrets: Option<hosting::secrets::Secrets>,
    routes: Routes,
}

impl Requests {
    pub fn new(
        studio: Studio,
        engine: Engine,
        secrets: Option<hosting::secrets::Secrets>,
        routes: Routes,
    ) -> Requests {
        Requests { studio, engine, secrets, routes }
    }

    /// The project's saved requests, in the order they were made: none
    /// where nothing was saved there yet.
    pub async fn list(&self, project: &str, by: &Principal) -> Result<Vec<Record>> {
        by.require("records:read")?;
        self.studio.projects.get(project).await?;
        if self.studio.collections.find(project, REQUESTS).await?.is_none() {
            return Ok(Vec::new());
        }
        self.studio.records.list(project, REQUESTS, by).await
    }

    /// The saved request `named` names: its id, or its title whatever its capitals.
    pub async fn find(&self, project: &str, named: &str, by: &Principal) -> Result<Record> {
        by.require("records:read")?;
        let none = || {
            Error::not_found(format!(
                "`{project}` has no saved request `{named}`: `{} api requests {project}` says which there are",
                brand::CLI
            ))
        };
        if named.starts_with(&format!("{project}-{REQUESTS}-")) {
            let found = self.studio.records.get(named, by).await.map_err(|err| match err.kind {
                ErrorKind::NotFound => none(),
                _ => err,
            })?;
            return match found.project == project && found.collection == REQUESTS {
                true => Ok(found),
                false => Err(none()),
            };
        }
        let key = named.trim().to_lowercase();
        let called: Vec<Record> = self
            .list(project, by)
            .await?
            .into_iter()
            .filter(|record| Saved::read(&record.data).title.trim().to_lowercase() == key)
            .collect();
        match called.as_slice() {
            [one] => Ok(one.clone()),
            [] => Err(none()),
            several => Err(Error::conflict(format!(
                "{} saved requests of `{project}` are called `{named}`: say which by its id ({})",
                several.len(),
                several.iter().map(|record| record.id.as_str()).collect::<Vec<_>>().join(", ")
            ))),
        }
    }

    /// Saves a request in `project`, making its tables where it has none.
    pub async fn save(
        &self,
        project: &str,
        mut fields: Map<String, Value>,
        by: &Principal,
    ) -> Result<Record> {
        by.require("records:write")?;
        self.studio.projects.get(project).await?;
        self.checked(&mut fields, None, by).await?;
        self.tables(project, by).await?;
        self.studio.records.add(project, REQUESTS, fields, by, None).await
    }

    /// Changes what the saved request `named` says, and leaves the rest.
    pub async fn change(
        &self,
        project: &str,
        named: &str,
        mut fields: Map<String, Value>,
        by: &Principal,
    ) -> Result<Record> {
        by.require("records:write")?;
        let found = self.find(project, named, by).await?;
        self.checked(&mut fields, Some(&found), by).await?;
        // Checks given to a request kept in tables an earlier program made: declared again first, with them.
        if fields.contains_key(CHECKS) {
            self.tables(project, by).await?;
        }
        self.studio.records.update(&found.id, fields, by, None).await
    }

    /// The answers the saved request `named` was given, the newest
    /// first, as many as are listed on it: one taken away since is not.
    pub async fn answers(&self, project: &str, named: &str, by: &Principal) -> Result<(Record, Vec<Record>)> {
        let found = self.find(project, named, by).await?;
        let mut answers = Vec::new();
        for id in Saved::read(&found.data).answers {
            match self.studio.records.get(&id, by).await {
                Ok(answer) if answer.collection == RESPONSES => answers.push(answer),
                Ok(_) => {}
                Err(err) if err.kind == ErrorKind::NotFound => {}
                Err(err) => return Err(err),
            }
        }
        Ok((found, answers))
    }

    /// The saved request `named` names and its newest answers, as they are handed out.
    pub async fn read(&self, project: &str, named: &str, by: &Principal) -> Result<Value> {
        let (request, answers) = self.answers(project, named, by).await?;
        Ok(json!({ "request": request, "answers": answers }))
    }

    /// The project's tables of saved requests, declared where it has
    /// none yet by applying `std/requests` as `by`, which takes what
    /// changing the project takes.
    async fn tables(&self, project: &str, by: &Principal) -> Result<()> {
        // Made, and with what this program keeps in them: tables made by
        // an earlier `std/requests` are declared again, with what it lacked.
        let made = |table: Option<&studio::Collection>| {
            table.is_some_and(|table| {
                table.model.is_some() && table.fields.iter().any(|field| field.name == CHECKS)
            })
        };
        let requests = self.studio.collections.find(project, REQUESTS).await?;
        let responses = self.studio.collections.find(project, RESPONSES).await?;
        if made(requests.as_ref()) && made(responses.as_ref()) {
            return Ok(());
        }
        for table in [&requests, &responses].into_iter().flatten() {
            if table.model.as_deref() != Some(if table.name == REQUESTS { "request" } else { "response" }) {
                return Err(Error::conflict(format!(
                    "`{project}` has a table called `{}` that something else made, and saved requests are kept in \
                     tables of that name: call that one something else first",
                    table.name
                )));
            }
        }
        if !by.can("projects:write") {
            return Err(Error::denied(format!(
                "`{project}` has no saved requests yet, and the first one saved makes their tables, which takes \
                 `projects:write`"
            )));
        }
        let mut asked = Apply::new(BEHAVIOUR, by.clone());
        asked.project = Some(project.to_string());
        asked.key = Some(REQUESTS.to_string());
        // The project's tables, whatever it deploys to.
        asked.environment = Some(String::new());
        let applied = self.engine.apply(asked).await?;
        if let Some(run) = &applied.run {
            let finished = self.engine.wait_run(run).await?;
            if finished.status != RunStatus::Ok {
                return Err(Error::internal(
                    finished.error.unwrap_or_else(|| format!("applying `{BEHAVIOUR}` did not finish well")),
                ));
            }
        }
        Ok(())
    }

    /// Holds what is to be kept of a request to what one says, of `was`
    /// where it is changed: only what a request says, its method as the
    /// API writes it, a path of the API, a query and headers it can send,
    /// a body that is JSON once filled, and who it is sent as one of the
    /// sender's own. A new one with no title is called by its method and path.
    async fn checked(
        &self,
        fields: &mut Map<String, Value>,
        was: Option<&Record>,
        by: &Principal,
    ) -> Result<()> {
        let says: Vec<&str> = REQUEST.fields.iter().filter(|has| !has.own).map(|has| has.name).collect();
        if let Some(other) = fields.keys().find(|name| !says.contains(&name.as_str())) {
            return Err(Error::invalid(format!(
                "`{other}` is not something a saved request says: it says {}",
                says.iter().map(|name| format!("`{name}`")).collect::<Vec<_>>().join(", ")
            )));
        }
        if let Some(method) = fields.get("method").and_then(Value::as_str) {
            let method = written::method(method)?;
            fields.insert("method".into(), json!(method));
        }
        let mut whole = was.map(|record| record.data.clone()).unwrap_or_default();
        whole.extend(fields.iter().map(|(name, value)| (name.clone(), value.clone())));
        let saved = Saved::read(&whole);
        written::method(&saved.method)?;
        let goes = written::path(&saved.path)?;
        written::query(&saved.query)?;
        written::headers(&saved.headers, goes)?;
        written::body(&saved.body)?;
        checks::read(&saved.checks)?;
        if fields.contains_key("as") {
            self.as_said(&saved.sent_as, by).await?;
        }
        if was.is_none() && saved.title.trim().is_empty() {
            fields.insert("title".into(), json!(format!("{} {}", saved.method, saved.path)));
        }
        Ok(())
    }

    /// Refuses a request kept as sent as anybody but whoever keeps it or
    /// a key of theirs that is in use.
    async fn as_said(&self, said: &str, by: &Principal) -> Result<()> {
        let said = said.trim();
        if said.is_empty() || said == ME || by.key.as_deref() == Some(said) {
            return Ok(());
        }
        let theirs = || {
            Error::invalid(format!(
                "there is no key `{said}` of yours that is in use: a saved request is sent as `{ME}`, whoever \
                 sends it, or as one of your keys by its id"
            ))
        };
        if by.kind != PrincipalKind::User || by.key.is_some() {
            return Err(theirs());
        }
        match self.studio.identity.holder(&format!("key:{said}")).await? {
            Some(key) if key.id == by.id => Ok(()),
            _ => Err(theirs()),
        }
    }
}
