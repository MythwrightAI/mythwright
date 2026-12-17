//! The board's work (decision 0012, §3): what a person sets going on a project's board is worked by its fleet's agents,
//! and asked of them as whoever applied its processes, never as that person. So nobody is left opening less than an
//! agent of a project they open: a change that would leave a person so is refused, naming the agents and how each is
//! narrowed to its own project; and so is one that would leave an agent opening more than a person of its project.
//! And an agent is narrowed to its own project by whoever manages the factory (`POST /agents/{name}/narrow`), who is
//! shown which open more than whoever made them (`GET /members/wider`, card 1517).

use axum::extract::{Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use kernel::{Error, Opens};
use serde_json::{Value, json};
use studio::membered::Kept;

use crate::http::ApiResult;
use crate::state::{App, Auth};

pub fn routes() -> Router<App> {
    Router::new().route("/agents/{name}/narrow", post(narrow)).route("/members/wider", get(wider))
}

/// How an agent is narrowed to its own project, said in every refusal.
fn narrowing(agent: &str) -> String {
    format!("`{} agent narrow {agent}`", brand::CLI)
}

/// Refuses where `member` would be left, after `change`, opening less than an agent of a project they would open, or
/// wider than a person of its own project: a person, an agent, or each of a group's people and agents, as the group's
/// rows give them what they open.
pub(super) async fn member_held(
    app: &App,
    member: &str,
    change: impl Fn(&mut Kept) + Clone,
) -> Result<(), Error> {
    let members = match member.strip_prefix("group:") {
        Some(group) => app.studio.identity.grouped().members(group),
        None => vec![member.to_string()],
    };
    let opener = app.studio.identity.opener();
    for one in members {
        let after = opener.opens_after(&one, change.clone());
        person_held(app, &one, &after).await?;
        agent_held(app, &one, after).await?;
    }
    Ok(())
}

/// Refuses where `member` joining `group` (or leaving it) would leave them, or anybody of a fleet they are of, opening
/// less than they can ask: a person or an agent, as the group's rows give them what they open.
pub(super) async fn grouped_held(app: &App, member: &str, group: &str, joining: bool) -> Result<(), Error> {
    let opener = app.studio.identity.opener();
    let mut groups = opener.groups_of(member);
    groups.retain(|one| one != group);
    if joining {
        groups.push(group.to_string());
    }
    let after = opener.opens_in(member, &groups);
    person_held(app, member, &after).await?;
    agent_held(app, member, after).await
}

/// The same of everybody: for a change that moves what many open at once (a project closed to its workspace, or
/// opened to it).
pub(super) async fn everyone_held(app: &App, change: impl Fn(&mut Kept) + Clone) -> Result<(), Error> {
    let opener = app.studio.identity.opener();
    for account in app.studio.identity.accounts().await? {
        let person = format!("user:{}", account.id);
        person_held(app, &person, &opener.opens_after(&person, change.clone())).await?;
    }
    for slot in app.agents.slots().await? {
        let agent = format!("agent:{}", slot.name);
        agent_held(app, &agent, opener.opens_after(&agent, change.clone())).await?;
    }
    Ok(())
}

/// Refuses where `member`, a person, would open less, after `change`, than an agent of a project they would open.
/// Refuses an invitation whose grant would leave whoever it lets in opening less than an agent of a project it names
/// or opens them (M6, §3): as naming them would be.
/// An invitation that says nothing of where puts whoever it lets in `whole` in every workspace; the groups it names
/// (card 1065) give them what those open besides.
pub(super) async fn invited_held(
    app: &App,
    grant: Option<&studio::membered::Grant>,
    groups: &[String],
) -> Result<(), Error> {
    const INVITED: &str = "user:";
    let workspaces: Vec<String> = match grant {
        Some(_) => Vec::new(),
        None => app.studio.workspaces.list().await?.into_iter().map(|one| one.id).collect(),
    };
    let after = app.studio.identity.opener().opens_after_in(INVITED, groups, |kept| match grant {
        Some(grant) => grant.given(INVITED, kept),
        None => {
            for workspace in workspaces {
                kept.workspaces
                    .entry(workspace)
                    .or_default()
                    .insert(INVITED.into(), studio::membered::Reach::Whole);
            }
        }
    });
    person_held(app, "whoever this invites", &after).await
}

/// Refuses where an agent of `project` (none for one of none) joining `groups` beside those it is in would open more
/// than a person of its project: asked at the door that adds one, before it is made (card 1065).
pub(super) async fn joining_held(
    app: &App,
    agent: &str,
    project: Option<&str>,
    groups: &[String],
) -> Result<(), Error> {
    let member = format!("agent:{agent}");
    let opener = app.studio.identity.opener();
    let mut all = opener.groups_of(&member);
    all.extend(groups.iter().cloned());
    let after = opener.opens_in(&member, &all);
    agent_held_in(app, agent, project.filter(|one| !one.is_empty()).map(str::to_string), after).await
}

async fn person_held(app: &App, member: &str, after: &Opens) -> Result<(), Error> {
    if !member.starts_with("user:") && !member.starts_with("whoever") {
        return Ok(());
    }
    let mut wider = Vec::new();
    for slot in app.agents.slots().await? {
        let Some(project) = slot.project.as_deref().filter(|project| !project.is_empty()) else { continue };
        if !after.project_opened(project) {
            continue;
        }
        let agent = app.agents.principal_of(&slot).opens;
        if !after.covers(&agent) {
            wider.push(format!(
                "`{}` of `{project}` (it opens {} too)",
                slot.name,
                after.beyond(&agent).join(", ")
            ));
        }
    }
    if wider.is_empty() {
        return Ok(());
    }
    let first =
        wider.first().map(|one| one.split('`').nth(1).unwrap_or_default().to_string()).unwrap_or_default();
    Err(Error::conflict(format!(
        "{member} would open less than an agent of a project they open, which works what they set going on its board: {}. \
         Narrow each to its own project first, as {}, or name them on what it opens",
        wider.join("; "),
        narrowing(&first)
    )))
}

/// Refuses where the agent `member` would open, after `change`, more than a person who opens its own project.
async fn agent_held(app: &App, member: &str, after: Opens) -> Result<(), Error> {
    let Some(name) = member.strip_prefix("agent:") else { return Ok(()) };
    let Ok(slot) = app.agents.slot(name).await else { return Ok(()) };
    agent_held_in(app, name, slot.project.filter(|project| !project.is_empty()), after).await
}

/// The same of the agent `name` of `project`, which may not be made yet.
async fn agent_held_in(
    app: &App,
    name: &str,
    project: Option<String>,
    mut after: Opens,
) -> Result<(), Error> {
    let Some(project) = project else { return Ok(()) };
    let opener = app.studio.identity.opener();
    if let Opens::Only { projects, .. } = &mut after {
        projects.insert(project.clone());
    }
    let mut narrower = Vec::new();
    for account in app.studio.identity.accounts().await? {
        let person = format!("user:{}", account.id);
        let theirs = opener.opens_of(&person, account.role == "owner");
        if theirs.project_opened(&project) && !theirs.covers(&after) {
            narrower.push(account.name);
        }
    }
    if narrower.is_empty() {
        return Ok(());
    }
    Err(Error::conflict(format!(
        "`{name}` works `{project}`'s board for whoever opens `{project}`, and {} would then open less than it: name them \
         on what it would open first, or leave it as it is",
        narrower.join(", ")
    )))
}

/// Refuses making or moving an agent into `project` to whoever does not open it, as for a project that is not there
/// (decision 0012, §3). An agent of no project is `whole` in every workspace, so making one, or moving one out of its
/// project, is for whoever opens all that: nobody gives an agent more than they open. There, what else making `spec`
/// asks is refused in its own words first, and moving takes what moving does.
pub(super) async fn may_place(
    app: &App,
    spec: Option<&agents::SlotSpec>,
    agent: &str,
    project: Option<&str>,
    who: &kernel::Principal,
) -> Result<(), Error> {
    if let Some(project) = project.filter(|project| !project.is_empty()) {
        if !who.opens(project) {
            return Err(Error::not_found(format!("there is no project `{project}`")));
        }
        return Ok(());
    }
    match spec {
        Some(spec) => app.agents.may_ensure(spec.clone(), who, false).await?,
        None => who.require("agents:write")?,
    }
    let workspaces: Vec<String> = app.studio.workspaces.list().await?.into_iter().map(|one| one.id).collect();
    let member = format!("agent:{}", kernel::text::slug(agent));
    let roving = app.studio.identity.opener().opens_after(&member, |kept| {
        for workspace in &workspaces {
            kept.workspaces
                .entry(workspace.clone())
                .or_default()
                .insert(member.clone(), studio::membered::Reach::Whole);
        }
    });
    if who.opens.covers(&roving) {
        return Ok(());
    }
    Err(Error::denied(format!(
        "an agent of no project opens every workspace, and so {}, more than you open: give it a project you open \
         (`{} agent add <name> --project P`, or `{} agent move <name> P`)",
        who.opens.beyond(&roving).join(", "),
        brand::CLI,
        brand::CLI
    )))
}

/// The agents that open more than whoever made them does now, each with who that is and which projects it opens beyond
/// them: one made before an agent was held to its maker, or whose maker opens less since. They are left as they are, for
/// whoever manages the factory to narrow. One whose maker is not known, or was no person and no agent, is not said.
async fn wider(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Value>> {
    who.require("admin")?;
    let asked =
        journal::EventQuery { topics: "agent.slot.created".into(), limit: 1_000_000, ..Default::default() };
    let mut made: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    for event in app.journal.read_every(asked).await? {
        // The last of a name: one taken away and brought in again is whoever's brought it in again.
        if let (Some(slot), Some(actor)) = (event.data["slot"].as_str(), &event.source.actor) {
            made.insert(slot.to_string(), actor.clone());
        }
    }
    let keys = app.studio.identity.credentials().await?;
    let accounts = app.studio.identity.accounts().await?;
    let opener = app.studio.identity.opener();
    let mut wider = Vec::new();
    for slot in app.agents.slots().await? {
        let Some(by) = made.get(&slot.name) else { continue };
        // A key is its maker's, and opens what they do.
        let maker = match by.strip_prefix("key:") {
            Some(id) => match keys.iter().find(|key| key.id == id) {
                Some(key) => format!("user:{}", key.subject),
                None => continue,
            },
            None => by.clone(),
        };
        if !maker.starts_with("user:") && !maker.starts_with("agent:") {
            continue;
        }
        let (theirs, its) = (opener.opens_of_actor(&maker), app.agents.principal_of(&slot).opens);
        if theirs.covers(&its) {
            continue;
        }
        let account = maker.strip_prefix("user:").and_then(|id| accounts.iter().find(|one| one.id == id));
        wider.push(json!({
            "agent": slot.name, "project": slot.project, "made_by": by,
            "made_by_name": account.map_or_else(|| maker.clone(), |one| one.name.clone()),
            "beyond": theirs.beyond(&its),
        }));
    }
    Ok(Json(json!({ "agents": wider })))
}

/// Narrows an agent to its own project: out of every workspace, and off every project but its own (decision 0012).
async fn narrow(State(app): State<App>, Auth(who): Auth, Path(name): Path<String>) -> ApiResult<Json<Value>> {
    who.require("admin")?;
    let slot = app.agents.slot(&kernel::text::slug(&name)).await?;
    let member = format!("agent:{}", slot.name);
    let kept = app.studio.identity.membered().kept();
    let own = slot.project.clone().filter(|project| !project.is_empty());
    let identity = &app.studio.identity;
    for (workspace, members) in &kept.workspaces {
        if members.contains_key(&member) {
            identity.take_member(workspace, &member, &who).await?;
        }
    }
    for (project, named) in &kept.projects {
        if named.contains(&member) && Some(project) != own.as_ref() {
            identity.unname_member(project, &member, &who).await?;
        }
    }
    if let Some(project) = &own {
        identity.name_member(project, &member, &who).await?;
    }
    Ok(Json(json!({ "agent": slot.name, "project": own, "opens": app.agents.principal_of(&slot).opens })))
}
