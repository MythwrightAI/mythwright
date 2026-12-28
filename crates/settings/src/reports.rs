//! Where a project's fleet reports: the team's `channel`.
//!
//! A fleet reports in a channel: what becomes of its cards is said there,
//! its agents are in it, and those whose row says they listen answer what
//! is said there. Unless its team says otherwise, that is the project's
//! own channel, called after the project, as it always was. The team may
//! name another (`channel = "self-education"` in the team's file,
//! `fleet channel <project> <channel>`), and the fleets of several
//! projects may then report in one channel, a workspace's say.
//!
//! What is kept of it is the fleet's own setting, the `channel` its
//! instance is applied with, as the fleet's other settings are its
//! instance's (`docs/working/behaviours.md`, *As built: the board, the
//! fleet and a project's setting up*): nothing is kept beside it, so the
//! fleet, what it attaches and what it starts are handed it as they
//! always were, and a fleet from before, applied with its project's name,
//! reports where it did. The team's file says it and changes it: naming
//! another channel applies the fleet again with it, as whoever changed
//! it, which brings the fleet there (its agents made members, its stages
//! reporting there) and says so in both channels. The channel is handed
//! to the fleet by its id, so that it is found however it is renamed.
//!
//! Checked before anything is written: a channel that is not there, or
//! that whoever names it may not read; one kept to its members, which
//! the project's people would not all read; and one archived, where
//! nothing is said.

use kernel::{Error, ErrorKind, Principal, Result};
use runner::{Apply, ProcessFilter, ProcessInfo, RunStatus};
use serde::Serialize;
use serde_json::json;

use crate::Settings;

/// What the fleet that ships is called, by the name its instances are
/// found by.
const FLEET: &str = "std/fleet";

/// Where a project's fleet reports, as its team says it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Reports {
    /// The channel, by its name; nothing for the project's own.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel: Option<String>,
    /// Its id, where it is not the project's own.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Whether the fleet was moved there by this asking.
    pub moved: bool,
    /// The fleet's instance.
    pub instance: String,
}

/// The channel a fleet is applied with, by its name or id, where it says
/// one other than its project's own (which empty, or the project's name,
/// is).
fn said_of(fleet: &ProcessInfo, project: &str) -> Option<String> {
    let said = fleet.params.get("channel").and_then(|said| said.as_str()).unwrap_or_default();
    let said = said.trim().trim_start_matches('#');
    (!said.is_empty() && said != project).then(|| said.to_string())
}

impl Settings {
    /// The fleet that ships that is alive for `project`, where it has one.
    pub(crate) async fn fleet_of(&self, project: &str) -> Result<Option<ProcessInfo>> {
        let Some(engine) = &self.engine else { return Ok(None) };
        let filter = ProcessFilter {
            live_only: true,
            project: Some(project.to_string()),
            behaviour: Some(FLEET.to_string()),
            limit: 1,
            ..ProcessFilter::default()
        };
        Ok(engine.processes(filter).await?.into_iter().next())
    }

    /// The channel `project`'s fleet reports in, by its name, where it is
    /// not the project's own; nothing where it is, or where there is no
    /// fleet. One that is not there now is said as it was named.
    pub async fn channel_said(&self, project: &str) -> Option<String> {
        let fleet = self.fleet_of(project).await.ok()??;
        let said = said_of(&fleet, project)?;
        let channels = &self.studio().channels;
        let found = match channels.may_find(&said, &Principal::system()).await {
            Ok(reader) => channels.get(&reader, &said).await.ok(),
            Err(_) => None,
        };
        match found {
            Some(channel) if channel.name == project => None,
            Some(channel) => Some(channel.name),
            None => Some(said),
        }
    }

    /// The channel `named` (by its name or id) as the fleet is to be
    /// handed it, by `by`: its id, or the project's id for the project's
    /// own (`None`, or one called after the project). Refused, with what
    /// to do, for one that is not there or that `by` may not read, one
    /// kept to its members, and one archived.
    pub async fn channel_for(&self, project: &str, named: Option<&str>, by: &Principal) -> Result<String> {
        let named = named.map(|named| named.trim().trim_start_matches('#')).filter(|named| !named.is_empty());
        let Some(named) = named.filter(|named| *named != project) else { return Ok(project.to_string()) };
        let channels = &self.studio().channels;
        let cli = brand::CLI;
        let missing = || {
            Error::not_found(format!(
                "there is no channel #{named} for `{project}`'s fleet to report in: make it first (`{cli} channel \
                 create {named} --workspace <workspace>`), or name one there is (`{cli} channel list`)"
            ))
        };
        let reader = match channels.may_read(named, by).await {
            Ok(reader) => reader,
            Err(refused) if refused.kind == ErrorKind::NotFound => return Err(missing()),
            Err(refused) => return Err(refused),
        };
        let channel = channels.get(&reader, named).await.map_err(|_| missing())?;
        if channel.kept || channel.conversation {
            return Err(Error::invalid(format!(
                "#{named} is private, read by its members alone, and what `{project}`'s fleet says there would not \
                 be read by everybody who works on `{project}`: name an open channel, or open this one first \
                 (`{cli} channel open {named}`)"
            )));
        }
        if channel.archived.is_some() {
            return Err(Error::invalid(format!(
                "#{} is archived, and nothing is said in it: give it back first (`{cli} channel unarchive {}`), \
                 or name another",
                channel.name, channel.name
            )));
        }
        if channel.name == project {
            return Ok(project.to_string());
        }
        Ok(channel.id)
    }

    /// Has `project`'s fleet report in `channel` (by its name or id; the
    /// project's own where none is said), as `by`: the fleet applied again
    /// with it, and waited for, so that its agents are in the channel by
    /// the answer. Said to `by` as where it reports now. Refused where the
    /// project has no fleet, and for a channel [`Settings::channel_for`]
    /// refuses.
    pub async fn report_in(&self, project: &str, channel: Option<&str>, by: &Principal) -> Result<Reports> {
        by.require("projects:write")?;
        self.studio().projects.get(project).await?;
        let reports = self.moved_to(project, channel, by).await?;
        // The team's file says it, where it is kept.
        if let Some(kind) = crate::file::kind("team") {
            let _ = self.look(project, kind).await;
        }
        Ok(reports)
    }

    /// Whether `by` may have `project`'s fleet report in `channel`, said
    /// before anything is written: there is a fleet, they may apply it,
    /// and the channel is one it may report in.
    pub(crate) async fn may_move(&self, project: &str, channel: Option<&str>, by: &Principal) -> Result<()> {
        let (Some(engine), Some(fleet)) = (&self.engine, self.fleet_of(project).await?) else {
            return Err(no_fleet(project));
        };
        by.require("blueprints:run")?;
        // Applied again as them, it is held to what they hold: what it
        // does is said whole here, where one scope at a time would be
        // found only once the rest of a file was written.
        let holds = engine.behaviour_meta(&fleet.behaviour).map(|meta| meta.holds).unwrap_or_default();
        let lacks: Vec<String> =
            holds.iter().filter(|scope| !by.can(scope)).map(|scope| format!("`{scope}`")).collect();
        if !lacks.is_empty() {
            return Err(Error::denied(format!(
                "`{project}`'s fleet is moved by applying it again as you, and it takes {}, which you do not \
                 hold: have whoever may apply it say where it reports",
                lacks.join(", ")
            )));
        }
        self.channel_for(project, channel, by).await.map(|_| ())
    }

    /// [`Settings::report_in`], with nothing looked at after.
    pub(crate) async fn moved_to(
        &self,
        project: &str,
        channel: Option<&str>,
        by: &Principal,
    ) -> Result<Reports> {
        self.may_move(project, channel, by).await?;
        let (Some(engine), Some(fleet)) = (&self.engine, self.fleet_of(project).await?) else {
            return Err(no_fleet(project));
        };
        let handed = self.channel_for(project, channel, by).await?;
        // Where it reports now, by the same id, however it was named.
        let was = match said_of(&fleet, project) {
            None => project.to_string(),
            Some(said) => {
                let channels = &self.studio().channels;
                match channels.may_find(&said, &Principal::system()).await {
                    Ok(reader) => channels.get(&reader, &said).await.map_or(said, |channel| channel.id),
                    Err(_) => said,
                }
            }
        };
        let moved = was != handed;
        if moved {
            let mut params = fleet.params.clone();
            params.insert("channel".into(), json!(handed));
            let request = Apply {
                supervisor: None,
                behaviour: fleet.behaviour.clone(),
                // The version it runs, whoever says where it reports.
                source: engine.source_written(&fleet.behaviour, Some(project)).await,
                params,
                key: Some(fleet.key.clone()),
                parent: fleet.parent.clone(),
                target: fleet.target.clone(),
                project: Some(project.to_string()),
                principal: by.clone(),
                force: false,
                labels: fleet.labels.clone(),
                environment: Some(fleet.environment.clone()),
            };
            let applied = engine.apply(request).await?;
            if let Some(run) = &applied.run {
                let finished = engine.wait_run(run).await?;
                if finished.status != RunStatus::Ok {
                    let why = finished.error.unwrap_or_else(|| "its run did not finish well".into());
                    return Err(Error::conflict(format!(
                        "`{project}`'s fleet was applied again to report there, and failed: {why}"
                    )));
                }
            }
        }
        let channel = self.channel_said(project).await;
        let id = (handed != project).then_some(handed);
        Ok(Reports { channel, id, moved, instance: fleet.id })
    }
}

/// Why a project with no fleet is not told where it reports.
fn no_fleet(project: &str) -> Error {
    Error::not_found(format!(
        "`{project}` has no fleet to report anywhere: give it one first (`{cli} fleet init {project}`)",
        cli = brand::CLI
    ))
}
