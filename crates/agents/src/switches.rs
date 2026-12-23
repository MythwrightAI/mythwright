//! Per-extension switches. Installation, removal and edits share one turn.
//! A project can narrow what is on for the factory. Switching it back on
//! releases that restriction, even if the factory is still off.

use crate::{Agents, Extension};
use kernel::{Error, Principal, Result, Source};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) const SWITCHES: &str = "extension.switches";
pub(crate) type Switches = BTreeMap<String, BTreeSet<String>>;

fn settings(extension: &Extension) -> impl Iterator<Item = &'static str> {
    [
        ("enabled", true),
        ("agent", extension.agent),
        ("actions", !extension.actions.is_empty()),
        ("views", extension.shows.is_some()),
        ("blueprints", !extension.behaviours.is_empty()),
        ("runners", extension.runs.is_some()),
    ]
    .into_iter()
    .filter_map(|(name, present)| present.then_some(name))
}

impl Agents {
    pub fn check_extension(&self, name: &str, part: &str, project: Option<&str>) -> Result<()> {
        let all = self.inner.switches.lock().expect("agents lock");
        let Some(off) = all.get(name) else { return Ok(()) };
        for scope in [Some(""), project].into_iter().flatten() {
            let Some(disabled) = off.get(scope) else { continue };
            for key in ["enabled", part] {
                if disabled.contains(key) {
                    let where_ = if scope.is_empty() { String::new() } else { format!(" --project {scope}") };
                    let what = if key == "enabled" { String::new() } else { format!(" ({key})") };
                    return Err(Error::conflict(format!(
                        "Extension `{name}`{what} is off. Use `{} extension set {name} {key}=on{where_}` to turn it on.",
                        brand::CLI
                    )));
                }
            }
        }
        Ok(())
    }

    pub fn extension_settings(&self, extension: &Extension, project: Option<&str>) -> Value {
        settings(extension)
            .map(|key| (key.to_string(), json!(self.check_extension(&extension.name, key, project).is_ok())))
            .collect()
    }

    pub async fn switch_extension(
        &self,
        name: &str,
        key: &str,
        value: &str,
        project: Option<&str>,
        workspace: Option<&str>,
        by: &Principal,
    ) -> Result<Value> {
        by.require("admin")?;
        let _turn = self.inner.installing.lock().await;
        let extension = self
            .extension(name)
            .ok_or_else(|| Error::not_found(format!("No extension called `{name}` is installed.")))?;
        if !settings(&extension).any(|one| one == key) {
            return Err(Error::invalid(format!(
                "Extension `{name}` has no setting `{key}`. Choose {}.",
                settings(&extension).collect::<Vec<_>>().join(", ")
            )));
        }
        let on = match value {
            "on" | "true" => true,
            "off" | "false" => false,
            _ => return Err(Error::invalid(format!("Set `{key}` to on or off."))),
        };
        let scopes = match (project, workspace) {
            (Some(_), Some(_)) => return Err(Error::invalid("Choose one project or one workspace.")),
            (None, Some(workspace)) => {
                let projects = self.inner.studio.workspaces.asked(workspace, by).await?.projects;
                if projects.is_empty() {
                    return Err(Error::invalid("There are no projects in that workspace."));
                }
                projects
            }
            (Some(project), None) => {
                self.inner.studio.projects.get(project).await?;
                vec![project.to_string()]
            }
            (None, None) => vec![String::new()],
        };
        let mut next =
            self.inner.switches.lock().expect("agents lock").get(name).cloned().unwrap_or_default();
        let mut events = Vec::new();
        for scope in &scopes {
            let off = next.entry(scope.clone()).or_default();
            if on {
                off.remove(key);
            } else {
                off.insert(key.to_string());
            }
            if off.is_empty() {
                next.remove(scope);
            }
            let mut data = json!({"package":name,"setting":key,"on":on});
            if !scope.is_empty() {
                data["project"] = json!(scope);
            }
            events.push(data);
        }
        let source = Source::actor(by.actor());
        let kept = json!(next);
        let package = name.to_string();
        self.inner
            .journal
            .write(move |writing| {
                writing.keep(SWITCHES, &package, &kept)?;
                for data in events {
                    writing.say("package.changed", source.clone(), data)?;
                }
                Ok(())
            })
            .await?;
        self.inner.switches.lock().expect("agents lock").insert(name.into(), next);
        if workspace.is_some() {
            return Ok(
                json!({"name":name,"workspace":workspace,"projects":scopes.iter().map(|p|json!({"project":p,"settings":self.extension_settings(&extension,Some(p))})).collect::<Vec<_>>()}),
            );
        }
        Ok(json!({"name":name,"project":project,"settings":self.extension_settings(&extension, project)}))
    }
}

impl Agents {
    /// Presence only. Never read credentials or ask the program.
    pub fn signin_files(&self, extension: &Extension) -> Vec<(String, bool)> {
        let home =
            self.inner.config.user_home.clone().or_else(|| {
                std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(Into::into)
            });
        extension
            .wall
            .signin
            .iter()
            .map(|path| (path.clone(), home.as_ref().is_some_and(|dir| dir.join(path).exists())))
            .collect()
    }
}
