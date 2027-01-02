//! What changing a collection's records asks of the other tables of its
//! project: whether a record of one that steers another may be written
//! (`steered`), and whether a row is the one an agent is brought up by.
//! What a behaviour says a collection is, and what reading and changing
//! one takes of whoever does it, is `typed::declared`, offered here under
//! the names it had.

use kernel::{Error, Principal, Result};
use serde_json::{Map, Value, json};

pub use ::typed::declared::*;

use crate::collections::Collection;

use crate::models::contest::Contest;
use kernel::BoxFut;
use std::sync::{Arc, OnceLock};

#[derive(Clone, Default)]
pub(crate) struct Checks {
    mode: Arc<OnceLock<CheckMode>>,
    model: Arc<OnceLock<ResolveModel>>,
    contest: Arc<OnceLock<CheckContest>>,
    /// Whether nobody can say who wrote the rows but that they could write in the project's folder
    /// ([`crate::Records::from_the_folder`]).
    unsaid: bool,
}

type CheckContest =
    Box<dyn Fn(crate::Collections, String, Contest, Principal) -> BoxFut<'static, Result<()>> + Send + Sync>;
type ResolveModel = Box<dyn Fn(String) -> BoxFut<'static, Result<String>> + Send + Sync>;
type CheckMode = Box<dyn Fn(&str, &str) -> Result<()> + Send + Sync>;

impl crate::Collections {
    pub fn resolve_models_with(
        &self,
        resolve: impl Fn(String) -> BoxFut<'static, Result<String>> + Send + Sync + 'static,
    ) {
        let _ = self.checks.model.set(Box::new(resolve));
    }

    /// Ask the keeper of installed packages which modes a program accepts.
    pub fn check_modes_with(&self, check: impl Fn(&str, &str) -> Result<()> + Send + Sync + 'static) {
        let _ = self.checks.mode.set(Box::new(check));
    }

    /// Ask the contest action about the fleet and any shared comparison.
    pub fn check_contests_with(
        &self,
        check: impl Fn(crate::Collections, String, Contest, Principal) -> BoxFut<'static, Result<()>>
        + Send
        + Sync
        + 'static,
    ) {
        let _ = self.checks.contest.set(Box::new(check));
    }

    /// Checks that need the rest of the factory, for both individual
    /// writes and rows applied together from a settings file.
    pub(crate) async fn check_row(
        &self,
        collection: &Collection,
        data: &mut Map<String, Value>,
        was: Option<&Map<String, Value>>,
        by: &Principal,
    ) -> Result<()> {
        self.steered(collection, by).await?;
        self.may_name(collection, data, was, by).await?;
        crate::models::fleet_folders(collection, data, was)?;
        if let Some((adapter, mode)) = crate::models::fleet_mode(collection, data, was)
            && let Some(check) = self.checks.mode.get()
        {
            check(adapter, mode)?;
        }
        if let Some((adapter, true)) = crate::models::fleet_program(collection, data, was)
            && let Some(resolve) = self.checks.model.get()
        {
            let id = resolve(adapter.to_owned()).await?;
            data.insert("model".into(), json!(id));
        }
        if let Some(test) = Contest::changed(collection, data, was)
            && let Some(check) = self.checks.contest.get()
        {
            check(self.clone(), collection.project.clone(), test, by.clone()).await?;
        }
        Ok(())
    }

    /// Refuses a row that newly names a version of a blueprint which is not
    /// there for `by` (`typed::begins`): what begins it later is the
    /// factory, which asks nobody, so it is asked here, once, of whoever
    /// writes it. One kept for a project they do not open and one nobody has
    /// are refused in the same words, since being told which is learning of
    /// it (decision 0012). Whoever opens every project may write one that is
    /// not loaded yet, as anybody may a name alone: nothing is kept from
    /// them, and the work says what it did not find. A row given back from
    /// the Trash was written before, and is not asked again. Where a change
    /// is asked for and another makes it (`told::Asks`), it is asked of
    /// whoever asks: a check of the row as the other answers for them alone.
    ///
    /// What the row hands to a blueprint it names (a segment's `with`) may
    /// name a version too, which is begun with it and is asked in the same
    /// way (`Engine::may_name_in`). `data` is the whole row.
    ///
    /// Rows nobody can say the writer of ([`crate::Records::from_the_folder`])
    /// are asked for as of somebody who opens the row's project alone,
    /// whoever they are written as and whatever that one opens.
    pub async fn may_begin(
        &self,
        collection: &Collection,
        data: &Map<String, Value>,
        was: Option<&Map<String, Value>>,
        by: &Principal,
    ) -> Result<()> {
        let project = Some(collection.project.as_str());
        let alone;
        let by = match self.checks.unsaid {
            true => {
                alone = by.opening_alone(project);
                &alone
            }
            false => by,
        };
        if by.opens.every() {
            return Ok(());
        }
        let named = ::typed::begins::versions(collection, data, was);
        let handed = ::typed::begins::handed(collection, data, was);
        let any = !named.is_empty() || !handed.is_empty();
        let Some(engine) = self.said_by.engine().filter(|_| any) else { return Ok(()) };
        for (cell, name) in named {
            if engine.source_named_by(&name, project, by).await.is_none() {
                return Err(Error::invalid(format!(
                    "the `{cell}` of `{}` names the blueprint `{name}`, and there is none: `{} blueprint list` says \
                     which there are",
                    collection.name,
                    brand::CLI
                )));
            }
        }
        for one in handed {
            // One nobody has takes no settings: its work says that there is none.
            if let Some(source) = engine.source_named(&one.name, project).await {
                engine.may_name_in(&source, project, &one.with, one.had.as_ref(), by).await?;
            }
        }
        Ok(())
    }
}

impl crate::Records {
    /// To write rows with that somebody saved in the project's folder, and
    /// nobody can say who: a blueprint's version they newly name is one the
    /// project itself has, or none ([`crate::Collections::may_begin`]). All
    /// else is asked of whoever they are written as.
    pub fn from_the_folder(&self) -> crate::Records {
        let mut records = self.clone();
        records.collections.checks.unsaid = true;
        records
    }

    /// An unchanged row needs a new writer exactly when the fleet would refuse its old one.
    pub(crate) async fn writer_holds(&self, actor: &str, scope: &str) -> Result<bool> {
        Ok(actor == "system" || self.identity.holder(actor).await?.is_some_and(|who| who.can(scope)))
    }

    /// Whether `actor` may say now what the factory's watcher does, as an
    /// actor who wrote one of its rules is kept. Nobody, where none is.
    pub async fn directs_watcher(&self, actor: &str) -> Result<bool> {
        let held = self.identity.holder(actor).await?;
        Ok(actor == "system" || held.is_some_and(|who| kernel::principal::may_direct_watcher(&who).is_ok()))
    }

    /// Whether `actor`, who wrote a row of `table`, may be its writer still.
    pub(crate) async fn writer_may(&self, table: &Collection, actor: &str) -> Result<bool> {
        match watcher_rules(table) {
            true => self.directs_watcher(actor).await,
            false => self.writer_holds(actor, "agents:write").await,
        }
    }

    /// Keep every shipped row even when packages or the rest of the
    /// fleet are not yet in place. Later edits use the ordinary checks.
    pub fn as_shipped(&self) -> crate::Records {
        let mut records = self.clone();
        records.collections.checks =
            Checks { model: self.collections.checks.model.clone(), ..Default::default() };
        records
    }
}

impl crate::Collections {
    /// Refuses unless `by` could write each record of the collection this
    /// one steers, as each stands: what its cells say giving them their
    /// values takes, and each scope a list of its own gives. Asked
    /// wherever a record of a collection that steers another is added or
    /// changed. What is done with what those records give goes by what a
    /// record here says, with the authority of whatever reads the two; so
    /// a record here is written by somebody who could have written those,
    /// and is no way round what they hold. A collection that is not there
    /// has no records to steer.
    pub async fn steered(&self, collection: &Collection, by: &Principal) -> Result<()> {
        let Some(name) = &collection.steers else { return Ok(()) };
        let Some(steered) = self.find(&collection.project, name).await? else { return Ok(()) };
        for record in self.records(&steered).await? {
            let said = record
                .data
                .iter()
                .filter(|(_, value)| !value.is_null() && *value != &json!("") && *value != &json!([]))
                .map(|(name, value)| (name.as_str(), value, Some(value)));
            crate::fields::may_set(&steered, &record.data, said, by).map_err(|refused| {
                Error::denied(format!(
                    "a record of `{}` steers the records of `{name}`, and is added or changed only by whoever \
                     could write each of those as it stands. Of {}: {}",
                    collection.name, record.id, refused.message
                ))
            })?;
        }
        Ok(())
    }

    /// Whether a row of `name`, of `project`, steers something, or is
    /// steered (`steers`): what runs takes its direction from such a row,
    /// so a write of one is answered once what hears it has taken it. A
    /// collection that is not there steers nothing.
    pub async fn steering(&self, project: &str, name: &str) -> Result<bool> {
        let name = kernel::text::slug(name);
        let every = self.list(Some(project)).await?;
        let steers = |collection: &Collection| collection.name == name && collection.steers.is_some();
        let steered = |collection: &Collection| collection.steers.as_deref() == Some(name.as_str());
        Ok(every.iter().any(|collection| steers(collection) || steered(collection)))
    }
}

impl crate::Collections {
    /// Says what answers whether a record is an agent's own row. Said
    /// once, as the daemon starts; with nothing said no row is anybody's.
    pub fn own_rows_with(&self, own: OwnRow) {
        let _ = self.own.set(own);
    }

    /// Refuses an agent changing or taking away the row of a table whose
    /// rows give agents what they hold (a field that `takes: each`) that
    /// brings it up: what an agent holds and may reach is set by others,
    /// and never by itself, even within what it holds.
    pub async fn not_its_own(&self, collection: &Collection, id: &str, by: &Principal) -> Result<()> {
        let gives = collection.fields.iter().any(|field| field.takes_each);
        let Some(own) = self.own.get().filter(|_| gives && by.kind == kernel::PrincipalKind::Agent) else {
            return Ok(());
        };
        if !own(by.id.clone(), id.to_string()).await {
            return Ok(());
        }
        Err(Error::denied(format!(
            "{id} is the row `{}` is brought up by, and an agent never changes its own slot, even within what \
             it holds: what it may ask and reach is set by a person, or by an agent that holds what it gives. \
             Ask somebody who may change agents",
            by.id
        )))
    }
}

/// Whether the rows of `table` are the rules the factory's watcher goes by
/// (decision 0058): the watcher declared it, and writing it takes `admin`.
pub fn watcher_rules(table: &Collection) -> bool {
    table.name == "reminders"
        && table.owner.as_deref() == Some("std/keep-moving")
        && table.takes.as_deref() == Some("admin")
}

/// Whether each row of `table` keeps who authorized its cells
/// (`Record::written_by`), who is asked about again as the row is acted on.
pub(crate) fn keeps_writer(table: &Collection) -> bool {
    table.takes.as_deref() == Some("agents:write") || watcher_rules(table)
}

/// Whether applying a row of `table` that changes nothing still makes
/// whoever applies it its writer, where the one it has may not be that.
pub fn confirms(table: &Collection) -> bool {
    (table.name == "agents" && table.takes.as_deref() == Some("agents:write")) || watcher_rules(table)
}

/// Changing a declaration cannot vouch for rows written before the
/// table required permission to change agents.
pub fn guarded_rows(table: &Collection, scope: &str) -> Result<()> {
    if table.takes.as_deref() != Some(scope) {
        return Err(Error::denied(format!(
            "writing rows of `{}` must take `{scope}` before they can be used, so ask the owner to review the rows and recreate the table with that guard",
            table.name
        )));
    }
    Ok(())
}

impl crate::Studio {
    /// Check the rows about to be acted on, once per writer. Older rows
    /// may have been written by a deputy with more than the writer held.
    pub async fn check_writers(
        &self,
        table: &Collection,
        records: &[crate::Record],
        scope: &str,
        by: &Principal,
    ) -> Result<()> {
        by.require(scope)?;
        guarded_rows(table, scope)?;
        let mut checked = std::collections::BTreeSet::new();
        for row in records {
            let actor = row.written_by.as_deref().unwrap_or("");
            if checked.insert(actor) && !self.records.writer_holds(actor, scope).await? {
                let why = if actor.is_empty() {
                    format!("no writer is recorded for `{}`", row.id)
                } else {
                    format!("`{actor}`, the writer of `{}`, no longer holds `{scope}`", row.id)
                };
                return Err(Error::denied(format!(
                    "{why}, so ask someone with `{scope}` to review the team file and run `{} settings apply {} team`",
                    brand::CLI,
                    table.project
                )));
            }
        }
        Ok(())
    }
}
