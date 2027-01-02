//! An ask of a project somebody does not open is not there for them
//! (decision 0012): they are not asked it, not shown it, and decide and take
//! back none of it, whatever scopes they hold. Asked in one place for all
//! three kinds of ask, before any scope is, so that every answer of it is
//! that of an ask that never was.

use kernel::parts;
use kernel::topics::Place;
use kernel::{Error, ErrorKind, Principal, Result};
use serde_json::{Map, Value};
use studio::{Collection, Record};

use crate::asks::{Ask, Asks};

/// Whether an ask of `project` is there for `who`: one of no project (a run
/// of the factory's own) is there for anybody.
pub(crate) fn opens(who: &Principal, project: &str) -> bool {
    project.is_empty() || who.opens(project)
}

/// That there is no ask `id`: the same words whether it never was or is kept from whoever asks.
pub(crate) fn none(id: &str) -> Error {
    Error::not_found(format!("there is no ask `{id}`"))
}

/// [`opens`], for what says why somebody may not decide: a sentence that does not say there is one.
pub(crate) fn there(who: &Principal, project: &str) -> std::result::Result<(), String> {
    if opens(who, project) { Ok(()) } else { Err("there is no such ask".to_string()) }
}

impl Ask {
    /// The project it is of, for a line about it: nothing, for one of no project.
    pub(crate) fn of_project(&self) -> Option<String> {
        Some(self.project.clone()).filter(|project| !project.is_empty())
    }
}

/// Refuses unless `who` may read `record` of `table`. Where it is is asked
/// before what they hold: a page is kept at the factory's own place, which
/// everybody opens, and held by a place of its own. One not opened is
/// `missing`, which the caller words as what was never there.
pub(crate) fn reads_row(
    table: &Collection,
    record: &Record,
    who: &Principal,
    missing: impl FnOnce() -> Error,
) -> Result<()> {
    if !who.opens.row_opened(&table.project, &table.name, &record.data) {
        return Err(missing());
    }
    table.may_read(who)
}

impl Asks {
    /// The cells of the record `ask` is about; none, where it is gone.
    async fn cells_now(&self, ask: &Ask) -> Result<Map<String, Value>> {
        match self.studio.collections.record(&ask.record).await {
            Ok((_, kept)) => Ok(kept.data),
            Err(gone) if gone.kind == ErrorKind::NotFound => Ok(Map::new()),
            Err(other) => Err(other),
        }
    }

    /// The ask `id`, for `who` to be shown, decide or take back. Of a page
    /// since taken away nobody can say where it was: it is there for whoever
    /// opens everything.
    pub(crate) async fn one_for(&self, who: &Principal, id: &str) -> Result<Ask> {
        let ask = self.one(id).await?;
        if !opens(who, &ask.project) {
            return Err(none(id));
        }
        if !ask.is_go() && !ask.is_take() && kernel::place::is_factory(&ask.project) {
            let cells = self.cells_now(&ask).await?;
            if !who.opens.row_opened(&ask.project, &ask.collection, &cells) {
                return Err(none(id));
            }
        }
        Ok(ask)
    }

    /// What a line about `ask` is held to, as its row says where it is
    /// (`kernel::Opens::row_opened`): the project the line says, and what
    /// else it keeps among its parts (`kernel::parts::opened`), since a line
    /// says one project. An ask of an agent's is the agent's project's, and
    /// is held to where it was asked beside it; a page is its own project's,
    /// and one of a workspace is held to that.
    pub(crate) async fn held_to(&self, ask: &Ask) -> Result<(Option<String>, Vec<Value>)> {
        if ask.is_take() || !kernel::place::is_factory(&ask.project) {
            return Ok((ask.of_project(), Vec::new()));
        }
        let cells = self.cells_now(ask).await?;
        let agent = cells
            .get(kernel::place::AGENT_PROJECT)
            .and_then(Value::as_str)
            .filter(|agent| ask.collection == kernel::place::AGENT_REQUESTS && !agent.is_empty())
            .map(str::to_string);
        let (own, workspace) = match Place::of(&cells) {
            Some(Place::Project(project)) => (Some(project), None),
            Some(Place::Workspace(workspace)) => (None, Some(workspace)),
            None => (None, None),
        };
        let mut beside: Vec<Value> = workspace.iter().map(|one| parts::held_to_workspace(one)).collect();
        if let (Some(agent), Some(own)) = (&agent, &own)
            && agent != own
        {
            beside.push(parts::held_to_project(own));
        }
        Ok((agent.or(own).or_else(|| ask.of_project()), beside))
    }
}
