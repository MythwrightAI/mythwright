//! Who opens which project, and which workspace's own channels and pages (card 934, `docs/design/members.md`;
//! decision 0012): the owner's "we invite to workspace but they can only open certain spaces".
//!
//! Two tables in the factory's database, each change one write with its event (M1): a project's members
//! (`project_members`) and a workspace's (`workspace_members`), each a person (`user:<id>`), an agent
//! (`agent:<name>`) or a group (`group:<id>`), groups never nested. A workspace member's reach is `whole` (every
//! project of the workspace that is open to it, and those they are named on) or `named` (only those they are named
//! on); a project closed to its workspace lets nobody in but its named members, and a row naming somebody directly
//! decides their reach over any group's (M2). Membership gives nobody a scope (M4); it is changed by `admin` alone
//! (M5), and every change says `withdrawn`, so that what follows somebody once let in asks again (M1).
//!
//! What is made after the upgrade is given its rows in the write that makes it (§4): a project's maker is named on
//! it, and it opens to its workspace as the workspace's `new_projects_open` says; a workspace's maker is `whole` in
//! it, and so is everybody `whole` somewhere, but an agent that is held, where the factory's `new_workspaces_open`
//! says so; a slot is named on its project alone for local approval. An ordinary slot is `whole` in every workspace where its maker opens
//! everything. Made by anybody else it is `whole` only where its maker is, so that nobody gives an agent more than they
//! open, and is let into a workspace made later only as its maker is (`crate::heldto`, card 1517): one there before that was
//! so is left as it is. An account invited with nothing said is `whole` in every workspace.
//!
//! Kept in memory, as groups are (`crate::groups`), and put there only once the write that says it is kept
//! (`Writing::once_kept`): the memory never says more than the rows.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

use journal::{Journal, Writing};
use kernel::{Error, Opens, Principal, Result, Source};
use rusqlite::{OptionalExtension, params};
use serde::Serialize;
use serde_json::json;

use crate::heldto;
pub use crate::heldto::{HELD, Whole};

/// The tables, and the factory's own defaults of what is made after (§4).
pub(crate) const SCHEMA: &[&str] = &["
    CREATE TABLE project_members (
        project TEXT NOT NULL,
        member TEXT NOT NULL,
        by TEXT NOT NULL,
        at INTEGER NOT NULL,
        PRIMARY KEY (project, member)
    );
    CREATE TABLE workspace_members (
        workspace TEXT NOT NULL,
        member TEXT NOT NULL,
        reach TEXT NOT NULL CHECK (reach IN ('whole', 'named')),
        by TEXT NOT NULL,
        at INTEGER NOT NULL,
        PRIMARY KEY (workspace, member)
    );
    CREATE TABLE project_reach (
        project TEXT PRIMARY KEY,
        open_to_workspace INTEGER NOT NULL,
        by TEXT NOT NULL,
        at INTEGER NOT NULL
    );
    CREATE TABLE workspace_reach (
        workspace TEXT PRIMARY KEY,
        new_projects_open INTEGER NOT NULL,
        by TEXT NOT NULL,
        at INTEGER NOT NULL
    );
    CREATE TABLE member_defaults (
        name TEXT PRIMARY KEY,
        value INTEGER NOT NULL
    );
"];

/// What a workspace member opens of it (M2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Reach {
    Whole,
    Named,
}

impl Reach {
    pub fn parse(word: &str) -> Result<Reach> {
        match word.trim() {
            "whole" => Ok(Reach::Whole),
            "named" => Ok(Reach::Named),
            other => Err(Error::invalid(format!(
                "`{other}` is no reach: say `whole` (every project of the workspace open to it) or `named` (only the projects they are named on)"
            ))),
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            Reach::Whole => "whole",
            Reach::Named => "named",
        }
    }
}

/// What an invitation gives whoever it lets in (M6): a workspace with a reach, and the projects they are named on. One
/// that names projects is `named`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, serde::Deserialize)]
pub struct Grant {
    pub workspace: String,
    pub reach: Reach,
    #[serde(default)]
    pub projects: Vec<String>,
}

impl Grant {
    /// What it comes to for whoever it lets in, as rows of `kept`: for working out what they would open.
    pub fn given(&self, member: &str, kept: &mut Kept) {
        kept.workspaces.entry(self.workspace.clone()).or_default().insert(member.to_string(), self.reach);
        for project in &self.projects {
            kept.projects.entry(project.clone()).or_default().insert(member.to_string());
        }
    }
}

/// Everything kept of membership, as the rows say it.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Kept {
    /// Each project's named members.
    pub projects: BTreeMap<String, BTreeSet<String>>,
    /// Each workspace's members, with their reach.
    pub workspaces: BTreeMap<String, BTreeMap<String, Reach>>,
    /// The projects closed to their workspace (`open_to_workspace` false): every other is open.
    pub closed: BTreeSet<String>,
    /// The workspaces whose new projects are made closed to them (`new_projects_open` false).
    pub shut: BTreeSet<String>,
    /// Whether a workspace made after the upgrade takes in everybody `whole` somewhere (§4).
    pub new_workspaces_open: bool,
    /// Which workspace each project is in, as the workspaces' rows say it (`workspaces`), kept here so that what a
    /// principal opens is worked out without asking anything (`Kept::opened`). Not handed out.
    #[serde(skip)]
    pub placed: BTreeMap<String, String>,
    /// The accounts that own the factory, who open every project by role: kept here so that an event's actor is
    /// answered without asking anything (`Identity::opens_of_actor`). Not handed out.
    #[serde(skip)]
    pub owners: BTreeSet<String>,
}

impl Kept {
    /// What `member`, in `groups`, opens (M3, decision 0012), but by holding `everywhere`: the projects they are named
    /// on, directly or through a group, and those of each workspace they are `whole` in that are open to it; and the own
    /// channels and pages of each workspace they are a member of, whatever their reach.
    pub fn opened(&self, member: &str, groups: &[String]) -> Opens {
        let through: Vec<String> = groups.iter().map(|group| format!("group:{group}")).collect();
        let is = |one: &String| one == member || through.contains(one);
        let mut projects: BTreeSet<String> = self
            .projects
            .iter()
            .filter(|(_, named)| named.iter().any(is))
            .map(|(project, _)| project.clone())
            .collect();
        let workspaces: BTreeSet<String> = self
            .workspaces
            .keys()
            .filter(|workspace| self.reach_of(workspace, member, groups).is_some())
            .cloned()
            .collect();
        let whole: BTreeSet<&String> = workspaces
            .iter()
            .filter(|workspace| self.reach_of(workspace, member, groups) == Some(Reach::Whole))
            .collect();
        projects.extend(
            self.placed
                .iter()
                .filter(|(project, workspace)| whole.contains(workspace) && !self.closed.contains(*project))
                .map(|(project, _)| project.clone()),
        );
        Opens::Only { projects, workspaces }
    }

    /// `member`'s reach in `workspace`, where they are one of it, as somebody in `groups` (M2): a row naming them
    /// directly decides it over any of a group's; where there is none, a group's `whole` over a group's `named`.
    pub fn reach_of(&self, workspace: &str, member: &str, groups: &[String]) -> Option<Reach> {
        let members = self.workspaces.get(workspace)?;
        if let Some(reach) = members.get(member) {
            return Some(*reach);
        }
        let through: Vec<Reach> =
            groups.iter().filter_map(|group| members.get(&format!("group:{group}")).copied()).collect();
        if through.contains(&Reach::Whole) {
            return Some(Reach::Whole);
        }
        through.first().copied()
    }

    /// Whether `member`, in `groups`, opens `project` of `workspace` (M3), but by holding `everywhere`: named on it,
    /// directly or through a group, or `whole` in its workspace where it is open to it.
    pub fn opens(&self, project: &str, workspace: Option<&str>, member: &str, groups: &[String]) -> bool {
        if let Some(named) = self.projects.get(project)
            && (named.contains(member)
                || groups.iter().any(|group| named.contains(&format!("group:{group}"))))
        {
            return true;
        }
        !self.closed.contains(project)
            && workspace
                .is_some_and(|workspace| self.reach_of(workspace, member, groups) == Some(Reach::Whole))
    }

    /// Who opens `project` by being `whole` in `workspace`, where it is open to it, and not named on it: as the rows
    /// say them, a group as a group.
    pub fn through(&self, project: &str, workspace: Option<&str>) -> BTreeSet<String> {
        let named = self.projects.get(project);
        let Some(members) = workspace.and_then(|workspace| self.workspaces.get(workspace)) else {
            return BTreeSet::new();
        };
        if self.closed.contains(project) {
            return BTreeSet::new();
        }
        members
            .iter()
            .filter(|(member, reach)| {
                **reach == Reach::Whole && named.is_none_or(|named| !named.contains(*member))
            })
            .map(|(member, _)| member.clone())
            .collect()
    }
}

/// Who `member` is, as a member is said: a person, an agent or a group.
pub fn checked_member(member: &str) -> Result<String> {
    let member = member.trim();
    let ok = ["user:", "agent:", "group:"]
        .iter()
        .any(|kind| member.strip_prefix(kind).is_some_and(|rest| !rest.is_empty()));
    if !ok {
        return Err(Error::invalid(format!(
            "`{member}` is nobody who can be a member: say `user:<id>` of a person, `agent:<name>` of an agent or `group:<id>` of a group"
        )));
    }
    Ok(member.to_string())
}

/// What is kept, and how it is changed once a write is kept.
#[derive(Clone)]
pub struct Membered {
    kept: Arc<Mutex<Kept>>,
    withdrawn: Arc<tokio::sync::watch::Sender<u64>>,
}

impl Membered {
    pub(crate) async fn open(
        journal: &Journal,
        withdrawn: Arc<tokio::sync::watch::Sender<u64>>,
    ) -> Result<Membered> {
        journal.db().migrate("membered", SCHEMA).await?;
        let membered = Membered { kept: Arc::default(), withdrawn };
        membered.reload(journal).await?;
        Ok(membered)
    }

    /// Reads every row again into memory: after the step that gives everybody their rows at the upgrade.
    pub async fn reload(&self, journal: &Journal) -> Result<()> {
        let kept = journal.db().call(read_all).await?;
        *self.kept.lock().expect("membered lock") = kept;
        self.say_withdrawn();
        Ok(())
    }

    /// What `read` makes of what is kept now, without a copy of it.
    pub fn with<T>(&self, read: impl FnOnce(&Kept) -> T) -> T {
        read(&self.kept.lock().expect("membered lock"))
    }

    /// What is kept now.
    pub fn kept(&self) -> Kept {
        self.kept.lock().expect("membered lock").clone()
    }

    fn say_withdrawn(&self) {
        self.withdrawn.send_modify(|count| *count += 1);
    }

    /// Changes the memory as `change` says once the write is kept, and then says `withdrawn`.
    fn once_kept(&self, writing: &mut Writing<'_>, change: impl FnOnce(&mut Kept) + 'static) {
        let me = self.clone();
        writing.once_kept(move || {
            change(&mut me.kept.lock().expect("membered lock"));
            me.say_withdrawn();
        });
    }

    /// Names `member` on `project`, in `writing`.
    pub fn name_on(
        &self,
        writing: &mut Writing<'_>,
        project: &str,
        member: &str,
        by: &Source,
    ) -> rusqlite::Result<()> {
        let at = writing.ts();
        writing.transaction().execute(
            "INSERT OR REPLACE INTO project_members (project, member, by, at) VALUES (?1, ?2, ?3, ?4)",
            params![project, member, who(by), at],
        )?;
        writing.say_here(
            "identity.member.named",
            by.clone(),
            json!({ "project": project, "member": member }),
        )?;
        let (project, member) = (project.to_string(), member.to_string());
        self.once_kept(writing, move |kept| {
            kept.projects.entry(project).or_default().insert(member);
        });
        Ok(())
    }

    /// Takes `member` off `project`, in `writing`: whether they were on it.
    pub fn take_off(
        &self,
        writing: &mut Writing<'_>,
        project: &str,
        member: &str,
        by: &Source,
    ) -> rusqlite::Result<bool> {
        let gone = writing.transaction().execute(
            "DELETE FROM project_members WHERE project = ?1 AND member = ?2",
            params![project, member],
        )?;
        if gone == 0 {
            return Ok(false);
        }
        writing.say_here(
            "identity.member.taken_off",
            by.clone(),
            json!({ "project": project, "member": member }),
        )?;
        let (project, member) = (project.to_string(), member.to_string());
        self.once_kept(writing, move |kept| {
            if let Some(named) = kept.projects.get_mut(&project) {
                named.remove(&member);
            }
        });
        Ok(true)
    }

    /// Puts `member` in `workspace` with `reach`, or changes their reach, in `writing`.
    pub fn put_in(
        &self,
        writing: &mut Writing<'_>,
        workspace: &str,
        member: &str,
        reach: Reach,
        by: &Source,
    ) -> rusqlite::Result<()> {
        let at = writing.ts();
        writing.transaction().execute(
            "INSERT OR REPLACE INTO workspace_members (workspace, member, reach, by, at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![workspace, member, reach.word(), who(by), at],
        )?;
        writing.say_here(
            "identity.member.put",
            by.clone(),
            json!({ "workspace": workspace, "member": member, "reach": reach.word() }),
        )?;
        let (workspace, member) = (workspace.to_string(), member.to_string());
        self.once_kept(writing, move |kept| {
            kept.workspaces.entry(workspace).or_default().insert(member, reach);
        });
        Ok(())
    }

    /// Takes `member` out of `workspace`, in `writing`: whether they were in it.
    pub fn take_out(
        &self,
        writing: &mut Writing<'_>,
        workspace: &str,
        member: &str,
        by: &Source,
    ) -> rusqlite::Result<bool> {
        let gone = writing.transaction().execute(
            "DELETE FROM workspace_members WHERE workspace = ?1 AND member = ?2",
            params![workspace, member],
        )?;
        if gone == 0 {
            return Ok(false);
        }
        writing.say_here(
            "identity.member.taken_out",
            by.clone(),
            json!({ "workspace": workspace, "member": member }),
        )?;
        let (workspace, member) = (workspace.to_string(), member.to_string());
        self.once_kept(writing, move |kept| {
            if let Some(members) = kept.workspaces.get_mut(&workspace) {
                members.remove(&member);
            }
        });
        Ok(true)
    }

    /// Says whether `project` is open to its workspace's `whole` members, in `writing`.
    pub fn open_to_workspace(
        &self,
        writing: &mut Writing<'_>,
        project: &str,
        open: bool,
        by: &Source,
    ) -> rusqlite::Result<()> {
        let at = writing.ts();
        writing.transaction().execute(
            "INSERT OR REPLACE INTO project_reach (project, open_to_workspace, by, at) VALUES (?1, ?2, ?3, ?4)",
            params![project, open, who(by), at],
        )?;
        writing.say_here(
            "identity.member.open",
            by.clone(),
            json!({ "project": project, "open_to_workspace": open }),
        )?;
        let project = project.to_string();
        self.once_kept(writing, move |kept| {
            if open {
                kept.closed.remove(&project);
            } else {
                kept.closed.insert(project);
            }
        });
        Ok(())
    }

    /// Says whether a workspace's new projects are made open to it, in `writing`.
    pub fn new_projects_open(
        &self,
        writing: &mut Writing<'_>,
        workspace: &str,
        open: bool,
        by: &Source,
    ) -> rusqlite::Result<()> {
        let at = writing.ts();
        writing.transaction().execute(
            "INSERT OR REPLACE INTO workspace_reach (workspace, new_projects_open, by, at) VALUES (?1, ?2, ?3, ?4)",
            params![workspace, open, who(by), at],
        )?;
        writing.say_here(
            "identity.member.new_projects",
            by.clone(),
            json!({ "workspace": workspace, "new_projects_open": open }),
        )?;
        let workspace = workspace.to_string();
        self.once_kept(writing, move |kept| {
            if open {
                kept.shut.remove(&workspace);
            } else {
                kept.shut.insert(workspace);
            }
        });
        Ok(())
    }

    /// Says whether a workspace made from now takes in everybody `whole` somewhere, in `writing`.
    pub fn new_workspaces_open(
        &self,
        writing: &mut Writing<'_>,
        open: bool,
        by: &Source,
    ) -> rusqlite::Result<()> {
        writing.transaction().execute(
            "INSERT OR REPLACE INTO member_defaults (name, value) VALUES ('new_workspaces_open', ?1)",
            params![open],
        )?;
        writing.say_here(
            "identity.member.new_workspaces",
            by.clone(),
            json!({ "new_workspaces_open": open }),
        )?;
        self.once_kept(writing, move |kept| kept.new_workspaces_open = open);
        Ok(())
    }

    /// Says, in the write that moves `project` from `was` to `into`, who gains it and who loses it by it: the members
    /// `whole` in one and not the other who are not named on it, where it is open to its workspace (§4).
    pub fn moved(
        &self,
        writing: &mut Writing<'_>,
        project: &str,
        was: Option<&str>,
        into: &str,
        by: &Source,
    ) -> rusqlite::Result<()> {
        let kept = self.kept();
        let (before, after) = (kept.through(project, was), kept.through(project, Some(into)));
        let gains: Vec<&String> = after.difference(&before).collect();
        let loses: Vec<&String> = before.difference(&after).collect();
        writing.say_here(
            "identity.member.moved",
            by.clone(),
            json!({ "project": project, "was": was, "workspace": into, "gains": gains, "loses": loses }),
        )?;
        let (project, into) = (project.to_string(), into.to_string());
        self.once_kept(writing, move |kept| {
            kept.placed.insert(project, into);
        });
        Ok(())
    }

    /// Takes a workspace's members and its defaults with it, in the write that removes it (§4): its members keep what
    /// they hold elsewhere.
    pub fn workspace_gone(&self, writing: &mut Writing<'_>, workspace: &str) -> rusqlite::Result<()> {
        let transaction = writing.transaction();
        transaction.execute("DELETE FROM workspace_members WHERE workspace = ?1", [workspace])?;
        transaction.execute("DELETE FROM workspace_reach WHERE workspace = ?1", [workspace])?;
        let workspace = workspace.to_string();
        self.once_kept(writing, move |kept| {
            kept.workspaces.remove(&workspace);
            kept.shut.remove(&workspace);
        });
        Ok(())
    }

    /// `project` put in `workspace` by what keeps every project in one, in `writing`: a project from before that was in
    /// none (`workspaces::Workspaces::settle`).
    pub fn placed(&self, writing: &mut Writing<'_>, project: &str, workspace: &str) {
        let (project, workspace) = (project.to_string(), workspace.to_string());
        self.once_kept(writing, move |kept| {
            kept.placed.insert(project, workspace);
        });
    }

    /// `project` forgotten, in the write that forgets it: in no workspace, so opened by naming alone while it is gone.
    pub fn forgot(&self, writing: &mut Writing<'_>, project: &str) {
        let project = project.to_string();
        self.once_kept(writing, move |kept| {
            kept.placed.remove(&project);
        });
    }

    /// The account `id` made the factory's owner, in the write that makes it.
    pub fn owner_made(&self, writing: &mut Writing<'_>, id: &str) {
        let id = id.to_string();
        self.once_kept(writing, move |kept| {
            kept.owners.insert(id);
        });
    }

    // ---- what is made after the upgrade (§4), each in the write that makes it ----

    /// A project made in `workspace` by `maker`: its maker named on it, and open to its workspace as the workspace says.
    /// A project made anew under the id of one deleted before begins with nobody that one had.
    pub fn made_project(
        &self,
        writing: &mut Writing<'_>,
        project: &str,
        workspace: Option<&str>,
        maker: &Source,
    ) -> rusqlite::Result<()> {
        let transaction = writing.transaction();
        transaction.execute("DELETE FROM project_members WHERE project = ?1", [project])?;
        transaction.execute("DELETE FROM project_reach WHERE project = ?1", [project])?;
        let (anew, placed) = (project.to_string(), workspace.map(str::to_string));
        self.once_kept(writing, move |kept| {
            kept.projects.remove(&anew);
            kept.closed.remove(&anew);
            if let Some(placed) = placed {
                kept.placed.insert(anew, placed);
            }
        });
        if let Some(actor) = maker.actor.as_deref().filter(|actor| is_member(actor)) {
            self.name_on(writing, project, actor, maker)?;
        }
        let shut = workspace.is_some_and(|workspace| self.kept().shut.contains(workspace));
        if shut {
            self.open_to_workspace(writing, project, false, maker)?;
        }
        Ok(())
    }

    /// A workspace made by `maker`: its maker `whole` in it, and where the factory says so, everybody `whole` somewhere
    /// but an agent that is held, which comes in with its maker alone however it is `whole` elsewhere (card 1809).
    pub fn made_workspace(
        &self,
        writing: &mut Writing<'_>,
        workspace: &str,
        maker: &Source,
    ) -> rusqlite::Result<()> {
        let kept = self.kept();
        let held = heldto::held(writing.transaction())?;
        let mut whole: BTreeSet<String> = BTreeSet::new();
        if let Some(actor) = maker.actor.as_deref().filter(|actor| is_member(actor)) {
            whole.insert(actor.to_string());
        }
        if kept.new_workspaces_open {
            for members in kept.workspaces.values() {
                whole.extend(
                    members
                        .iter()
                        .filter(|(member, reach)| **reach == Reach::Whole && !heldto::is_held(&held, member))
                        .map(|(member, _)| member.clone()),
                );
            }
        }
        // Unrestricted slots join every workspace. Others follow their maker or stay on their project alone.
        heldto::joins(&held, slots(writing.transaction())?, &mut whole);
        for member in whole {
            self.put_in(writing, workspace, &member, Reach::Whole, maker)?;
        }
        Ok(())
    }

    /// An account made with an invitation that said nothing of where: `whole` in every workspace, as every account
    /// is at the upgrade (M6).
    pub fn made_account(
        &self,
        writing: &mut Writing<'_>,
        member: &str,
        grant: Option<&Grant>,
        by: &Source,
    ) -> rusqlite::Result<()> {
        // An invitation that said where: that workspace, with its reach, and the projects it names (M6).
        if let Some(grant) = grant {
            self.put_in(writing, &grant.workspace, member, grant.reach, by)?;
            for project in &grant.projects {
                self.name_on(writing, project, member, by)?;
            }
            return Ok(());
        }
        for workspace in workspaces(writing.transaction())? {
            self.put_in(writing, &workspace, member, Reach::Whole, by)?;
        }
        Ok(())
    }

    /// A slot is named on its project. Only ordinary slots follow their maker into workspaces.
    pub fn made_slot(
        &self,
        writing: &mut Writing<'_>,
        agent: &str,
        project: Option<&str>,
        whole: &Whole,
        by: &Source,
    ) -> rusqlite::Result<()> {
        let member = format!("agent:{agent}");
        if let Some(project) = project.filter(|project| !project.is_empty()) {
            self.name_on(writing, project, &member, by)?;
        }
        let into: Vec<String> = match whole {
            Whole::ProjectOnly => return writing.keep(HELD, agent, &json!({"project_only": true})),
            Whole::Everywhere => {
                writing.forget(HELD, agent)?;
                workspaces(writing.transaction())?
            }
            Whole::Where { workspaces: allowed, by } => {
                writing.keep(HELD, agent, &json!({ "by": by }))?;
                workspaces(writing.transaction())?.into_iter().filter(|one| allowed.contains(one)).collect()
            }
        };
        for workspace in into {
            self.put_in(writing, &workspace, &member, Reach::Whole, by)?;
        }
        Ok(())
    }
}

/// Who a row says made it: whoever did, or the factory itself.
fn who(by: &Source) -> &str {
    by.actor.as_deref().unwrap_or("system")
}

/// Whether an actor is one that can be a member: a person or an agent (a key, a device or the system cannot).
fn is_member(actor: &str) -> bool {
    actor.starts_with("user:") || actor.starts_with("agent:")
}

/// Every slot there is, where the factory keeps slots: none where it does not (a people suite alone).
fn slots(connection: &rusqlite::Connection) -> rusqlite::Result<Vec<String>> {
    let there: Option<String> = connection
        .query_row("SELECT name FROM sqlite_master WHERE type = 'table' AND name = 'slots'", [], |row| {
            row.get(0)
        })
        .optional()?;
    if there.is_none() {
        return Ok(Vec::new());
    }
    let mut asked = connection.prepare("SELECT name FROM slots ORDER BY name")?;
    let all = asked.query_map([], |row| row.get(0))?.collect::<rusqlite::Result<Vec<String>>>()?;
    Ok(all)
}

/// Every workspace there is, where the factory keeps workspaces: none where it does not (a people suite alone).
pub(crate) fn workspaces(connection: &rusqlite::Connection) -> rusqlite::Result<Vec<String>> {
    let there: Option<String> = connection
        .query_row("SELECT name FROM sqlite_master WHERE type = 'table' AND name = 'workspaces'", [], |row| {
            row.get(0)
        })
        .optional()?;
    if there.is_none() {
        return Ok(Vec::new());
    }
    let mut asked = connection.prepare("SELECT id FROM workspaces ORDER BY id")?;
    let all = asked.query_map([], |row| row.get(0))?.collect::<rusqlite::Result<Vec<String>>>()?;
    Ok(all)
}

/// Every row read into what is kept.
fn read_all(connection: &mut rusqlite::Connection) -> rusqlite::Result<Kept> {
    let mut kept = Kept { new_workspaces_open: true, ..Kept::default() };
    let mut asked = connection.prepare("SELECT project, member FROM project_members")?;
    for pair in asked.query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)))? {
        let (project, member) = pair?;
        kept.projects.entry(project).or_default().insert(member);
    }
    let mut asked = connection.prepare("SELECT workspace, member, reach FROM workspace_members")?;
    for row in asked.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?, row.get::<_, String>(2)?))
    })? {
        let (workspace, member, reach) = row?;
        let reach = if reach == "named" { Reach::Named } else { Reach::Whole };
        kept.workspaces.entry(workspace).or_default().insert(member, reach);
    }
    let mut asked = connection.prepare("SELECT project FROM project_reach WHERE open_to_workspace = 0")?;
    kept.closed = asked.query_map([], |row| row.get(0))?.collect::<rusqlite::Result<_>>()?;
    let mut asked =
        connection.prepare("SELECT workspace FROM workspace_reach WHERE new_projects_open = 0")?;
    kept.shut = asked.query_map([], |row| row.get(0))?.collect::<rusqlite::Result<_>>()?;
    let mut asked = connection.prepare("SELECT id FROM accounts WHERE role = 'owner'")?;
    kept.owners = asked.query_map([], |row| row.get(0))?.collect::<rusqlite::Result<_>>()?;
    if !workspaces(connection)?.is_empty() {
        let mut asked = connection.prepare(
            "SELECT w.project, w.workspace FROM workspace_projects w JOIN workspaces s ON s.id = w.workspace",
        )?;
        kept.placed =
            asked.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?.collect::<rusqlite::Result<_>>()?;
    }
    let open: Option<i64> = connection
        .query_row("SELECT value FROM member_defaults WHERE name = 'new_workspaces_open'", [], |row| {
            row.get(0)
        })
        .optional()?;
    kept.new_workspaces_open = open.is_none_or(|open| open != 0);
    Ok(kept)
}

/// What [`SEED`] is migrated under: written out where it is migrated too, where the steps' contract reads it.
pub const UPGRADE: &str = "membered.upgrade";

/// The step that gives everybody their rows at the upgrade (§5), in a list of its own, run once every table it reads
/// is there (after workspaces and slots are opened): every account but the owner and every slot `whole` in every
/// workspace, and every slot named on its project, as one made after is. Every project is open to its workspace and every workspace's new projects open, which is what no row
/// says; and the factory's new workspaces open, likewise. A factory made fresh has nobody to give rows to.
pub const SEED: &[&str] = &["
    INSERT OR IGNORE INTO workspace_members (workspace, member, reach, by, at)
        SELECT w.id, 'user:' || a.id, 'whole', 'upgrade', 0 FROM workspaces w, accounts a WHERE a.role = 'member';
    INSERT OR IGNORE INTO workspace_members (workspace, member, reach, by, at)
        SELECT w.id, 'agent:' || s.name, 'whole', 'upgrade', 0 FROM workspaces w, slots s;
    INSERT OR IGNORE INTO project_members (project, member, by, at)
        SELECT s.project, 'agent:' || s.name, 'upgrade', 0 FROM slots s WHERE s.project IS NOT NULL AND s.project != '';
"];

/// Who opens what, answered from memory alone ([`crate::Identity::opener`]).
#[derive(Clone)]
pub struct Opener {
    membered: Membered,
    groups: crate::groups::Groups,
}

impl Opener {
    pub(crate) fn membered(&self) -> &Membered {
        &self.membered
    }

    pub(crate) fn groups(&self) -> &crate::groups::Groups {
        &self.groups
    }

    /// What `actor` opens now (decision 0012): every project, for the owner, by role; else what the rows say of them
    /// and of the groups they are in.
    pub fn opens_of(&self, actor: &str, owner: bool) -> Opens {
        if owner {
            return Opens::Every;
        }
        let groups: Vec<String> = self.groups.of(actor).into_iter().map(|group| group.id).collect();
        self.membered.with(|kept| kept.opened(actor, &groups))
    }

    /// What `actor` would open were what is kept changed as `change` says, nothing changed in fact: for a change that
    /// is refused where it would leave somebody opening less than what they can ask (decision 0012, §3).
    pub fn opens_after(&self, actor: &str, change: impl FnOnce(&mut Kept)) -> Opens {
        if actor.strip_prefix("user:").is_some_and(|id| self.membered.with(|kept| kept.owners.contains(id))) {
            return Opens::Every;
        }
        let groups: Vec<String> = self.groups.of(actor).into_iter().map(|group| group.id).collect();
        let mut kept = self.membered.kept();
        change(&mut kept);
        kept.opened(actor, &groups)
    }

    /// What `actor` would open as a member of `groups` alone, by their ids, the rows as they are: for joining or
    /// leaving a group, refused where it would leave somebody opening less than what they can ask (decision 0012).
    pub fn opens_in(&self, actor: &str, groups: &[String]) -> Opens {
        if actor.strip_prefix("user:").is_some_and(|id| self.membered.with(|kept| kept.owners.contains(id))) {
            return Opens::Every;
        }
        self.membered.with(|kept| kept.opened(actor, groups))
    }

    /// What `actor` would open as a member of `groups` alone, were what is kept changed as `change` says: for whoever
    /// an invitation lets in, and the groups it names (card 1065).
    pub fn opens_after_in(&self, actor: &str, groups: &[String], change: impl FnOnce(&mut Kept)) -> Opens {
        let mut kept = self.membered.kept();
        change(&mut kept);
        kept.opened(actor, groups)
    }

    /// The ids of the groups `actor` is in now.
    pub fn groups_of(&self, actor: &str) -> Vec<String> {
        self.groups.of(actor).into_iter().map(|group| group.id).collect()
    }

    /// What the actor of an event opens now, asked where nothing can be waited for (who may be told what was said,
    /// `journal::Journal::may_tell_as`): a person by their account, the owner every project; an agent by its rows; the
    /// factory itself every project; a conductor its project, the factory's every one; anybody else, a key or a
    /// caller from outside included, nothing.
    pub fn opens_of_actor(&self, actor: &str) -> Opens {
        match actor.split_once(':') {
            Some(("user", id)) => {
                let owner = self.membered.with(|kept| kept.owners.contains(id));
                self.opens_of(actor, owner)
            }
            Some(("agent", _)) => self.opens_of(actor, false),
            // A conductor opens its own project; the factory's, every one (`kernel::Principal::conductor`).
            Some(("conductor", place)) if kernel::place::is_factory(place) => Opens::Every,
            Some(("conductor", project)) => Opens::project(project),
            None if actor == "system" => Opens::Every,
            _ => Opens::nothing(),
        }
    }
}

impl crate::Identity {
    /// What is kept of membership ([`Membered`]).
    pub fn membered(&self) -> &Membered {
        &self.membered
    }

    /// What `actor` opens now (decision 0012): every project, for the owner, by role; else what the rows say of them
    /// and of the groups they are in.
    pub fn opens_of(&self, actor: &str, owner: bool) -> Opens {
        self.opener().opens_of(actor, owner)
    }

    /// What the actor of an event opens now ([`Opener::opens_of_actor`]).
    pub fn opens_of_actor(&self, actor: &str) -> Opens {
        self.opener().opens_of_actor(actor)
    }

    /// What answers who opens what from memory alone, holding no journal: for what the journal asks as it tells
    /// (`journal::Opened`), which the journal holds.
    pub fn opener(&self) -> Opener {
        Opener { membered: self.membered.clone(), groups: self.groups.clone() }
    }

    /// What a key made by the account `maker` opens: its maker's, at each request; nothing, where they are gone.
    pub(crate) async fn opens_of_maker(&self, maker: &str) -> Opens {
        match self.account(maker).await {
            Ok(account) => self.opens_of(&format!("user:{}", account.id), account.role == "owner"),
            Err(_) => Opens::nothing(),
        }
    }

    /// Gives everybody there was before membership their rows, once ([`SEED`]): run as the daemon starts, once the
    /// workspaces and the slots are there and before anybody is answered. Read into memory again after.
    pub async fn upgrade_members(&self) -> Result<()> {
        self.journal.db().migrate("membered.upgrade", SEED).await?;
        self.membered.reload(&self.journal).await
    }

    /// Names `member` on `project` (M5).
    pub async fn name_member(&self, project: &str, member: &str, by: &Principal) -> Result<()> {
        by.require("admin")?;
        let member = self.known_member(member).await?;
        let (membered, project, source) =
            (self.membered.clone(), project.to_string(), Source::actor(by.actor()));
        self.journal.write(move |writing| membered.name_on(writing, &project, &member, &source)).await?;
        Ok(())
    }

    /// Takes `member` off `project` (M5).
    pub async fn unname_member(&self, project: &str, member: &str, by: &Principal) -> Result<()> {
        by.require("admin")?;
        let member = checked_member(member)?;
        let (membered, project, source) =
            (self.membered.clone(), project.to_string(), Source::actor(by.actor()));
        let gone = self
            .journal
            .write(move |writing| membered.take_off(writing, &project, &member, &source))
            .await?
            .0;
        if !gone {
            return Err(Error::not_found("they are not named on that project: nothing was changed"));
        }
        Ok(())
    }

    /// Puts `member` in `workspace` with `reach`, or changes their reach (M5).
    pub async fn put_member(
        &self,
        workspace: &str,
        member: &str,
        reach: Reach,
        by: &Principal,
    ) -> Result<()> {
        by.require("admin")?;
        let member = self.known_member(member).await?;
        let (membered, workspace, source) =
            (self.membered.clone(), workspace.to_string(), Source::actor(by.actor()));
        self.journal
            .write(move |writing| membered.put_in(writing, &workspace, &member, reach, &source))
            .await?;
        Ok(())
    }

    /// Takes `member` out of `workspace` (M5).
    pub async fn take_member(&self, workspace: &str, member: &str, by: &Principal) -> Result<()> {
        by.require("admin")?;
        let member = checked_member(member)?;
        let (membered, workspace, source) =
            (self.membered.clone(), workspace.to_string(), Source::actor(by.actor()));
        let gone = self
            .journal
            .write(move |writing| membered.take_out(writing, &workspace, &member, &source))
            .await?
            .0;
        if !gone {
            return Err(Error::not_found("they are not a member of that workspace: nothing was changed"));
        }
        Ok(())
    }

    /// Says whether `project` is open to its workspace's `whole` members (M5).
    pub async fn open_project(&self, project: &str, open: bool, by: &Principal) -> Result<()> {
        by.require("admin")?;
        let (membered, project, source) =
            (self.membered.clone(), project.to_string(), Source::actor(by.actor()));
        self.journal
            .write(move |writing| membered.open_to_workspace(writing, &project, open, &source))
            .await?;
        Ok(())
    }

    /// Says whether a workspace's new projects are made open to it (M5, §4).
    pub async fn set_new_projects_open(&self, workspace: &str, open: bool, by: &Principal) -> Result<()> {
        by.require("admin")?;
        let (membered, workspace, source) =
            (self.membered.clone(), workspace.to_string(), Source::actor(by.actor()));
        self.journal
            .write(move |writing| membered.new_projects_open(writing, &workspace, open, &source))
            .await?;
        Ok(())
    }

    /// Says whether a workspace made from now takes in everybody `whole` somewhere (M5, §4).
    pub async fn set_new_workspaces_open(&self, open: bool, by: &Principal) -> Result<()> {
        by.require("admin")?;
        let (membered, source) = (self.membered.clone(), Source::actor(by.actor()));
        self.journal.write(move |writing| membered.new_workspaces_open(writing, open, &source)).await?;
        Ok(())
    }

    /// A member as said, where it names somebody there: a person by their account, a group by its id. An agent is
    /// looked for where agents are kept, by whoever asks (the API's route).
    async fn known_member(&self, member: &str) -> Result<String> {
        let member = checked_member(member)?;
        if let Some(account) = member.strip_prefix("user:") {
            self.account(account).await?;
        }
        if let Some(group) = member.strip_prefix("group:")
            && self.groups.found(group).is_none_or(|found| found.id != group)
        {
            return Err(Error::not_found(format!("there is no group `{group}`: say a group by its id")));
        }
        Ok(member)
    }
}
