//! A project's Telemetry switch (card 951 O4, `docs/design/otel.md` §6.4 and §6.5): on, its Spans, Metrics and Logs
//! each filled by a pipeline set from its part (`shaped::telemetry`), and its telemetry key made where none is out;
//! off, the three paused with their rows kept, and the key withdrawn.
//!
//! The key holds exactly the scopes that say the project's three signals (`received::way::scopes`) and is shown once:
//! the answer that made it carries its token, and nothing else keeps it. Unlike the measuring key (`crate::measuring`),
//! no file holds it: it is for an application elsewhere, given it by whoever pressed the switch.

use kernel::{Error, Principal, PrincipalKind, Result};
use people::CredentialKind;
use serde_json::{Value, json};
use settings::Fills;
use shaped::insights::for_project;
use shaped::telemetry::{TELEMETRY, path_of};

use crate::Handles;

/// What a project's telemetry key is called, among its maker's keys.
pub fn key_name(project: &str) -> String {
    format!("otel-{project}")
}

/// Refuses `by` the switch where they may not press it, before anything is made: only a signed-in person makes a
/// key, a key holds no more than whoever makes it, and setting a pipeline takes what it takes. What the key would hold,
/// where they may.
fn may_press(project: &str, by: &Principal) -> Result<Vec<String>> {
    if by.kind != PrincipalKind::User {
        return Err(Error::denied(
            "a project's telemetry is switched on by a person: it makes the project's telemetry key, and only a \
             signed-in person can make a key",
        ));
    }
    for scope in ["blueprints:run", "records:write"] {
        if !by.can(scope) {
            return Err(Error::denied(format!(
                "switching telemetry sets the project's pipelines, which takes `{scope}`"
            )));
        }
    }
    let scopes = received::way::scopes(project);
    if let Some(beyond) = scopes.iter().find(|scope| !by.can(scope)) {
        return Err(Error::denied(format!(
            "the project's telemetry key says its signals (`{beyond}`), and a key holds no more than whoever makes \
             it: ask somebody who holds `emit` to switch its telemetry on"
        )));
    }
    Ok(scopes)
}

impl Handles {
    /// The contract of the telemetry table `table`, as the factory has it now, for `project`.
    fn telemetry_contract(&self, table: &str, shipped: &str, project: &str) -> String {
        for_project(&self.shaped.own(&path_of(table)).unwrap_or_else(|| shipped.to_string()), project)
    }

    /// The project's telemetry key out now, where one is: its id and when it was made.
    async fn telemetry_key(&self, project: &str) -> Result<Option<(String, i64)>> {
        let name = key_name(project);
        let keys = self.studio.identity.credentials().await?;
        let out = keys.into_iter().filter(|key| key.kind == CredentialKind::Key && key.name == name);
        Ok(out.filter(|key| key.revoked.is_none()).map(|key| (key.id, key.created)).max_by_key(|key| key.1))
    }

    /// Whether the project's telemetry is on: each table that fills from it (the three it is switched on with, set or
    /// not, then any other, card 1206), its pipeline, whether it fills and what it keeps, and whether its key is out
    /// (never the key).
    pub async fn telemetry(&self, project: &str, by: &Principal) -> Result<Value> {
        self.studio.projects.get(project).await?;
        let fills = Fills::new(&self.studio, &self.engine);
        let set = fills.telemetry_tables(project, by).await?;
        let mut tables = Vec::new();
        let mut all = true;
        let mut shipped_names = Vec::new();
        for (signal, table, shipped) in TELEMETRY {
            let text = self.telemetry_contract(table, shipped, project);
            let name =
                typed::contract::read(&text).map(|contract| contract.name).unwrap_or(table.to_string());
            let found = set.iter().find(|one| one.contract.name == name);
            all &= found.is_some_and(|one| one.on);
            let mut said = json!({ "table": table, "signal": signal.word(), "pipeline": name,
                                   "on": found.is_some_and(|one| one.on), "set": found.is_some(), "shipped": true });
            if let Some(one) = found {
                said["table"] = json!(kernel::text::slug(&one.contract.fills));
                kept(&mut said, &one.contract);
            }
            tables.push(said);
            shipped_names.push(name);
        }
        for one in set.iter().filter(|one| !shipped_names.contains(&one.contract.name)) {
            let mut said = json!({ "table": kernel::text::slug(&one.contract.fills), "signal": one.signal.word(),
                                   "pipeline": one.contract.name, "on": one.on, "set": true, "shipped": false });
            kept(&mut said, &one.contract);
            tables.push(said);
        }
        let key = self.telemetry_key(project).await?;
        let used = match &key {
            Some((id, _)) => self.last_used(project, id).await?,
            None => None,
        };
        let most = settings::fills::telemetried::setting_of(&self.engine, project).await?.tables;
        Ok(json!({
            "project": project, "on": all, "tables": tables, "tables_per_signal": most,
            "key": { "name": key_name(project), "out": key.is_some(), "made": key.map(|key| key.1), "used": used },
            "endpoint": format!("/api/otlp/{project}"),
            "services": self.services_said(project, by).await?,
        }))
    }

    /// Switches the project's telemetry on: each pipeline set from its part, or switched on again as it was where it
    /// is paused, and its key made where none is out, its token in the answer once (`token`).
    pub async fn telemetry_on(&self, project: &str, by: &Principal) -> Result<Value> {
        self.studio.projects.get(project).await?;
        let scopes = may_press(project, by)?;
        let fills = Fills::new(&self.studio, &self.engine);
        for (_, table, shipped) in TELEMETRY {
            let text = self.telemetry_contract(table, shipped, project);
            let name = typed::contract::read(&text)
                .map_err(|wrong| {
                    Error::invalid(format!(
                        "the factory's `{}` cannot be read: {}",
                        path_of(table),
                        wrong.join("; ")
                    ))
                })?
                .name;
            match fills.is_on(project, &name, by).await? {
                None => {
                    fills.set(project, &text, by).await?;
                }
                Some(false) => {
                    fills.switch(project, &name, true, by).await?;
                }
                Some(true) => {}
            }
        }
        let made = match self.telemetry_key(project).await? {
            Some(_) => None,
            None => {
                let identity = &self.studio.identity;
                let name = key_name(project);
                Some(
                    identity
                        .issue_with(CredentialKind::Key, &by.id, &name, Some(scopes), by.key.clone())
                        .await?,
                )
            }
        };
        let mut said = self.telemetry(project, by).await?;
        if let Some(token) = made {
            said["token"] = json!(token);
            said["shown"] =
                json!("once: nothing keeps it, so give it to the application now, or roll the key later");
        }
        Ok(said)
    }

    /// Switches the project's telemetry off: each pipeline paused, its table and rows kept, and every telemetry key of
    /// the project withdrawn, its services' with it (card 1121).
    pub async fn telemetry_off(&self, project: &str, by: &Principal) -> Result<Value> {
        self.studio.projects.get(project).await?;
        if by.kind != PrincipalKind::User {
            return Err(Error::denied(
                "a project's telemetry is switched off by a person, as it is switched on",
            ));
        }
        by.require("blueprints:run")?;
        // The key first: one `by` may not withdraw refuses the switch before anything is paused.
        let identity = &self.studio.identity;
        let name = key_name(project);
        for key in identity.credentials().await? {
            let its = key.name == name || crate::servicekeys::service_of(project, &key.scopes).is_some();
            if key.kind == CredentialKind::Key && its && key.revoked.is_none() {
                identity.withdraw_key(&key.id, by, true).await?;
            }
        }
        let fills = Fills::new(&self.studio, &self.engine);
        for (_, table, shipped) in TELEMETRY {
            let text = self.telemetry_contract(table, shipped, project);
            let Ok(contract) = typed::contract::read(&text) else { continue };
            if fills.is_on(project, &contract.name, by).await? == Some(true) {
                fills.switch(project, &contract.name, false, by).await?;
            }
        }
        self.telemetry(project, by).await
    }
}

/// What a table that fills from telemetry keeps, as its line in the project's Telemetry says it: which items (each
/// part of its `where` in words, a group whole), and for how many days.
fn kept(said: &mut Value, contract: &typed::contract::Contract) {
    let keeps: Vec<String> = contract.source.r#where.iter().map(typed::contract::picked::said).collect();
    said["keeps"] = json!(keeps);
    said["days"] = json!(contract.keep.map(|keep| keep.days));
}
