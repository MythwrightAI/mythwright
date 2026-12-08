//! Keys of a project's own for its services (card 1121, O7; `docs/design/otel.md` §6.7): beside the project's one
//! telemetry key (`crate::telemetry`), which sends as any service, a key that sends the project's telemetry as one
//! `service.name` and nothing else, made by a person, shown once, listed in the project's Telemetry with who made it,
//! when, and when it last sent something kept, and withdrawn alone. One a service is out at a time; switching telemetry
//! off withdraws them all, and withdrawing the project's key leaves them.
//!
//! **What it holds says what it is.** A service key holds the project's three `emit` scopes, each narrowed to the
//! service (`emit:otel.spans.shop/checkout`): a topic has no `/` (`behaviour::outside::sayable`), so none of them lets it
//! say anything through `/api/emit`, and `/api/otlp` takes it only for what its items say is that service's. Nothing
//! is kept beside the key to say so, so a key cannot be made in one write and found unnarrowed after a failed second
//! one, and one made by hand with `mw key --scope` holding the same three is the same key.
//!
//! **A request is refused whole** where any item it keeps says another service, or none: what a key may do is not
//! partly so. Its sender is told in a 403 it does not retry, nothing of another service's is written, and a batch of
//! several services is a collector's, which sends with the project's key.

use kernel::{Error, Principal, PrincipalKind, Result};
use people::{Credential, CredentialKind};
use received::way::{self, Signal};
use serde_json::{Value, json};

use crate::Handles;
use crate::telemetry::key_name;

/// Where when each key last sent something kept is noted, by the key's id, in the kv of the journal its project's
/// telemetry is said in: written by the OTLP route in the write that says its events.
pub const USED: &str = "otlp.used";
/// The most bytes a service's name is, for a key of its own.
pub const MOST_NAME: usize = 100;

/// Refuses a service a key of its own cannot be made for, in a sentence: its name is put in the key's scopes, which
/// say letters, digits, `-`, `_` and `.` (`kernel::principal::named`).
pub fn service_named(service: &str) -> Result<()> {
    let fits = !service.is_empty()
        && service.len() <= MOST_NAME
        && service.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'));
    match fits {
        true => Ok(()),
        false => Err(Error::invalid(format!(
            "a service's key is made for its `service.name` as the application says it, 1 to {MOST_NAME} letters, \
             digits, `-`, `_` or `.`, and `{}` is not one: an application named otherwise sends with the project's \
             key",
            service.chars().take(MOST_NAME + 1).collect::<String>()
        ))),
    }
}

/// What a key for `project`'s `service` holds: each of the project's signals, as that service alone.
pub fn service_scopes(project: &str, service: &str) -> Vec<String> {
    way::scopes(project).into_iter().map(|scope| format!("{scope}/{service}")).collect()
}

/// What a key for `project`'s `service` is called, among its maker's keys: beside the project's own, and never another
/// project's, since a project's id has no `/`.
pub fn service_key_name(project: &str, service: &str) -> String {
    format!("{}/{service}", key_name(project))
}

/// The service a key holding `scopes` is `project`'s key for, where it holds exactly what one holds.
pub fn service_of(project: &str, scopes: &[String]) -> Option<String> {
    let (_, service) = scopes.first()?.split_once('/')?;
    let mut held = scopes.to_vec();
    held.sort();
    let mut key = service_scopes(project, service);
    key.sort();
    (held == key).then(|| service.to_string())
}

/// The services `who` may send `topic` as, where it may not send it as any: nothing where it holds the topic whole, and
/// none where it holds neither.
pub fn sends_as(who: &Principal, topic: &str) -> Option<Vec<String>> {
    if who.can(&format!("emit:{topic}")) {
        return None;
    }
    let narrowed = format!("emit:{topic}/");
    let services = who.scopes.iter().filter_map(|scope| scope.strip_prefix(&narrowed));
    Some(services.filter(|service| !service.is_empty()).map(str::to_string).collect())
}

/// Why `who` may not send `items` as `project`'s `signal` (`topic`), in the shape the per-minute limit's refusal is
/// said in; nothing where every item is of a service it sends as, or it sends as any.
pub fn refused_as(
    who: &Principal,
    (project, signal, topic): (&str, Signal, &str),
    items: &[Value],
) -> Option<String> {
    let services = sends_as(who, topic)?;
    let other = items
        .iter()
        .map(|item| item["service"].as_str().unwrap_or_default())
        .find(|service| !services.iter().any(|one| one == service))?;
    let may: Vec<String> = services.iter().map(|one| format!("`{one}`")).collect();
    let sends = match other {
        "" => "from a resource that names no service (no `service.name`)".to_string(),
        other => format!("as `{other}`"),
    };
    Some(format!(
        "{project}'s {} may be sent as {} with this key, and this request sends {sends}. Send each service's with its \
         own key, or a collector's with the project's (`{} help otlp`)",
        signal.word(),
        may.join(" or "),
        brand::CLI
    ))
}

impl Handles {
    /// The journal a project's telemetry is said in, where each key's last use is noted.
    fn said_in(&self, project: &str) -> journal::Journal {
        self.journal.rows_of(project).unwrap_or_else(|| self.journal.clone())
    }

    /// When the key `id` last sent `project`'s telemetry that was kept; nothing where it never has.
    pub(crate) async fn last_used(&self, project: &str, id: &str) -> Result<Option<i64>> {
        Ok(self.said_in(project).kv_get(USED, id).await?.and_then(|used| used.as_i64()))
    }

    /// The project's service keys out now, each with its service.
    async fn service_keys(&self, project: &str) -> Result<Vec<(String, Credential)>> {
        let keys = self.studio.identity.credentials().await?;
        let out = keys.into_iter().filter(|key| key.kind == CredentialKind::Key && key.revoked.is_none());
        Ok(out.filter_map(|key| service_of(project, &key.scopes).map(|service| (service, key))).collect())
    }

    /// The project's service keys as its Telemetry lists them, to whoever may read the project: each one's service,
    /// name, id, when it was made and by whom, and when it last sent something kept. Never a key.
    pub(crate) async fn services_said(&self, project: &str, by: &Principal) -> Result<Vec<Value>> {
        if !by.can("projects:read") {
            return Ok(Vec::new());
        }
        let mut said = Vec::new();
        for (service, key) in self.service_keys(project).await? {
            let maker = self.studio.identity.account(&key.subject).await.map(|account| account.name);
            said.push(json!({
                "service": service, "name": key.name, "id": key.id, "made": key.created,
                "by": maker.unwrap_or(key.subject), "used": self.last_used(project, &key.id).await?,
            }));
        }
        said.sort_by(|one, other| one["service"].as_str().cmp(&other["service"].as_str()));
        Ok(said)
    }

    /// Makes a key for `project`'s `service` as `by`, its token in the answer once (`token`): only a signed-in person,
    /// who holds the project's signals or that service's, makes one, while the project's telemetry is on and the service
    /// has none out.
    pub async fn service_key_made(&self, project: &str, service: &str, by: &Principal) -> Result<Value> {
        self.studio.projects.get(project).await?;
        if by.kind != PrincipalKind::User {
            return Err(Error::denied(
                "a service's telemetry key is made by a person: only a signed-in person can make a key",
            ));
        }
        service_named(service)?;
        let scopes = service_scopes(project, service);
        for (whole, narrowed) in way::scopes(project).iter().zip(&scopes) {
            if !by.can(whole) && !by.can(narrowed) {
                return Err(Error::denied(format!(
                    "a service's telemetry key says the project's signals as that service (`{whole}`), and a key \
                     holds no more than whoever makes it: ask somebody who holds `emit` to make it"
                )));
            }
        }
        // Whether it is on is the project's, not what `by` may read of its pipelines.
        if self.telemetry(project, &Principal::system()).await?["on"] != true {
            return Err(Error::conflict(format!(
                "{project}'s telemetry is off, and switching it off withdrew its keys: switch it on first (`{} help \
                 otlp`)",
                brand::CLI
            )));
        }
        if let Some((_, key)) = self.service_keys(project).await?.into_iter().find(|(one, _)| one == service)
        {
            return Err(Error::conflict(format!(
                "`{service}` has a key out already (`{}`): withdraw it first, or give it a new secret with `{} key \
                 roll {}`",
                key.name,
                brand::CLI,
                key.id
            )));
        }
        let identity = &self.studio.identity;
        let name = service_key_name(project, service);
        let token = identity
            .issue_with(CredentialKind::Key, &by.id, &name, Some(scopes.clone()), by.key.clone())
            .await?;
        let (_, id) = identity.known(&token).await?;
        Ok(json!({
            "project": project, "service": service, "name": name, "id": id, "scopes": scopes, "token": token,
            "endpoint": format!("/api/otlp/{project}"),
            "shown": "once: nothing keeps it, so give it to the service now, or roll the key later",
        }))
    }

    /// Withdraws the key of `project`'s `service` as `by`, as any key is withdrawn: by its maker, or whoever manages
    /// the installation. The project's key and every other service's go on.
    pub async fn service_key_withdrawn(&self, project: &str, service: &str, by: &Principal) -> Result<Value> {
        self.studio.projects.get(project).await?;
        let keys: Vec<Credential> = self
            .service_keys(project)
            .await?
            .into_iter()
            .filter(|(one, _)| one == service)
            .map(|(_, key)| key)
            .collect();
        if keys.is_empty() {
            return Err(Error::not_found(format!(
                "{project} has no key for the service `{service}` out: `{} api GET /api/projects/{project}/telemetry` \
                 lists those there are",
                brand::CLI
            )));
        }
        let mut withdrawn = Vec::new();
        for key in keys {
            self.studio.identity.withdraw_key(&key.id, by, true).await?;
            withdrawn.push(key.id);
        }
        Ok(json!({ "project": project, "service": service, "withdrawn": withdrawn }))
    }
}
