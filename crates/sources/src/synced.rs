//! The door to a file kept in sync ([`Connects::sync`], [`Connects::keep`]):
//! a round begun by Sync now, as whoever presses it, who is asked where it
//! waits for somebody; and a pipeline connected once kept in sync from now
//! on, each row known by a key its table already holds once a row.

use kernel::{Error, Principal, PrincipalKind, Result};
use runner::Apply;
use serde_json::{Value, json};
use studio::Record;
use typed::contract::{self, CONTRACT, Contract, ON, TABLE};

use crate::door::{BLUEPRINT, Connects};
use crate::sync::{ROUND, redeclared};

/// The scopes a round takes: it runs blueprints, writes the table's rows, and may add fields to it.
pub(crate) const TAKES: [&str; 3] = ["blueprints:run", "records:write", "projects:write"];

/// What came of asking for a round: begun (its instance and run), or not,
/// one, or what connects the file, being under way already (its instance's
/// id and key).
pub enum Began {
    Round(Value),
    Busy(String, String),
}

impl Connects {
    /// The pipeline of `project` called `name`, and its contract, as `by` reads them.
    async fn pipeline(&self, project: &str, name: &str, by: &Principal) -> Result<(Record, Contract)> {
        self.studio.projects.get(project).await?;
        let missing = || {
            Error::not_found(format!(
                "`{project}` has no pipeline called `{name}` that fills a table; `{} pipeline list {project}` lists them",
                brand::CLI
            ))
        };
        let table = self.studio.collections.find(project, TABLE).await?.ok_or_else(missing)?;
        if table.model.as_deref() != Some(contract::MODEL) {
            return Err(missing());
        }
        let rows = self.studio.records.list(project, TABLE, by).await?;
        let row = rows
            .into_iter()
            .find(|row| row.data.get("title").and_then(Value::as_str).map(str::trim) == Some(name.trim()))
            .ok_or_else(missing)?;
        let text = row.data.get(CONTRACT).and_then(Value::as_str).unwrap_or_default();
        let contract = contract::read(text).map_err(|wrong| {
            Error::invalid(format!("the contract of {name} is refused: {}", wrong.join("; ")))
        })?;
        if contract.source.kind != "file" {
            return Err(Error::invalid(format!(
                "{name} fills its table as each `{}` is said: there is no file to sync",
                contract.source.topic
            )));
        }
        Ok((row, contract))
    }

    /// Begins a round of the pipeline `name` of `project`, kept in sync with
    /// a file, as `by`: the file read again and made the table's rows by its
    /// key, asking `by` where the round waits for somebody. Refused in a
    /// sentence where it is paused, connected once, or a round is under way.
    pub async fn sync(&self, project: &str, name: &str, by: &Principal) -> Result<Value> {
        if by.kind != PrincipalKind::User {
            return Err(Error::denied(
                "a round of a file kept in sync may ask whoever began it to approve what it writes: Sync now as a person",
            ));
        }
        for scope in TAKES {
            by.require(scope)?;
        }
        let (row, contract) = self.pipeline(project, name, by).await?;
        let cli = brand::CLI;
        if contract.sync.when == "once" {
            return Err(Error::conflict(format!(
                "{name} was connected once, and is not kept in sync: keep it in sync first, each row known by a field \
                 no two rows share (`{cli} pipeline keep {project} \"{name}\" <field>`)"
            )));
        }
        if row.data.get(ON).and_then(Value::as_bool) == Some(false) {
            return Err(Error::conflict(format!(
                "{name} is paused: resume it to sync it (`{cli} pipeline on {project} \"{name}\"`)"
            )));
        }
        let path = contract.source.path.clone();
        self.studio.projects.may_read_path(project, &path, by).await?;
        match self.begin(project, &row, &contract, by, ("asked", "")).await? {
            Began::Round(round) => Ok(json!({
                "instance": round["instance"], "run": round["run"], "pipeline": name, "path": path,
            })),
            Began::Busy(..) => Err(Error::conflict(format!(
                "a round of {name} is under way already: it ends first (where it waits for somebody, its line in their \
                 inbox says so)"
            ))),
        }
    }

    /// Each round of the pipeline of row `id` of `project` (`sync-<id>-<n>`),
    /// those under way and those that ended.
    pub(crate) async fn rounds(&self, project: &str, id: &str) -> Result<Vec<runner::ProcessInfo>> {
        let mine = format!("{ROUND}{id}-");
        Ok(self.going(project).await?.into_iter().filter(|one| one.key.starts_with(&mine)).collect())
    }

    /// What of the pipeline of row `id` of `project`, which reads the file
    /// at `path`, is under way: a round of it, or what connects that file
    /// and has kept this pipeline ([`Connects::keeps`]), which has read it
    /// and is known to have only once it has ended; its instance's id and
    /// key. And how many rounds there have been: the connecting is none.
    pub(crate) async fn under_way(
        &self,
        project: &str,
        id: &str,
        path: &str,
    ) -> Result<(Option<(String, String)>, usize)> {
        let mine = format!("{ROUND}{id}-");
        let (rounds, others): (Vec<_>, Vec<_>) =
            self.going(project).await?.into_iter().partition(|one| one.key.starts_with(&mine));
        let named = |one: &runner::ProcessInfo| (one.id.clone(), one.key.clone());
        let mut busy = rounds.iter().find(|one| one.status.is_live()).map(named);
        for one in others.iter().filter(|one| one.status.is_live()) {
            if busy.is_some() {
                break;
            }
            if self.keeps(one, id, path).await? {
                busy = Some(named(one));
            }
        }
        Ok((busy, rounds.len()))
    }

    /// Begins a round of the pipeline of `row`, as `by`, begun for `began`
    /// (`asked`: Sync now; `every`, `at` or `watch`: by itself) and saying
    /// `late` where it was due while the factory was stopped; or nothing,
    /// a round of it, or what connects its file, being under way. The
    /// row's turn is held from the look to the begun, so that a Sync now
    /// and a time come at once begin one.
    pub(crate) async fn begin(
        &self,
        project: &str,
        row: &Record,
        contract: &Contract,
        by: &Principal,
        (began, late): (&str, &str),
    ) -> Result<Began> {
        let _turn = self.studio.collections.changing(&row.id).await;
        let path = contract.source.path.clone();
        let (busy, rounds) = self.under_way(project, &row.id, &path).await?;
        if let Some((id, key)) = busy {
            return Ok(Began::Busy(id, key));
        }
        let private = self.studio.projects.takes_to_read(project, &path).is_some();
        let mut asked = Apply::new(BLUEPRINT, by.clone());
        asked.project = Some(project.to_string());
        asked.key = Some(format!("{ROUND}{}-{}", row.id, rounds + 1));
        asked.environment = Some(String::new());
        for (param, value) in [
            ("project", json!(project)),
            ("path", json!(path)),
            ("pipeline", json!(row.id)),
            ("names_only", json!(private)),
            ("sync", json!(true)),
            ("began", json!(began)),
            ("late", json!(late)),
        ] {
            asked.params.insert(param.into(), value);
        }
        let applied = self.engine.apply(asked).await?;
        Ok(Began::Round(json!({ "instance": applied.instance, "run": applied.run })))
    }

    /// Keeps the pipeline `name` of `project`, connected once from a file,
    /// in sync with it from now on, each row known by the field `key`: its
    /// next version, and its table kept by it (what a person writes there
    /// is made what the file says by the next round). Refused in a sentence
    /// where two rows of the table say the same of `key`, or one says nothing.
    pub async fn keep(&self, project: &str, name: &str, key: &str, by: &Principal) -> Result<Record> {
        for scope in TAKES {
            by.require(scope)?;
        }
        let (row, mut contract) = self.pipeline(project, name, by).await?;
        if contract.sync.when != "once" {
            return Err(Error::conflict(format!(
                "{name} is kept in sync already, by `{}`",
                contract.sync.key
            )));
        }
        let key = key.trim();
        if !contract.fields.iter().any(|field| field.to == key) {
            let fields: Vec<&str> = contract.fields.iter().map(|field| field.to.as_str()).collect();
            return Err(Error::invalid(format!(
                "`{key}` is none of the fields {name} writes, which a row is known by: one of {}",
                fields.join(", ")
            )));
        }
        let table = kernel::text::slug(&contract.fills);
        let mut seen: std::collections::HashMap<String, String> = Default::default();
        for one in self.studio.records.list(project, &table, by).await? {
            let value = one.data.get(key).filter(|value| !value.is_null() && **value != json!(""));
            let Some(value) = value else {
                return Err(Error::conflict(format!(
                    "{} says nothing of `{key}`, and a table kept in sync knows each row by it: give it one first, or \
                     choose another field",
                    one.id
                )));
            };
            if let Some(before) = seen.insert(kernel::text::display(value), one.id.clone()) {
                return Err(Error::conflict(format!(
                    "{before} and {} say the same of `{key}`, and a table kept in sync knows each row by it: make each \
                     one's its own first, or choose another field",
                    one.id
                )));
            }
        }
        contract.sync.when = "asked".into();
        contract.sync.key = key.to_string();
        let wrong = contract::check(&contract);
        if !wrong.is_empty() {
            return Err(Error::invalid(format!("it cannot be kept in sync: {}", wrong.join("; "))));
        }
        redeclared(&self.studio, project, &contract, by).await?;
        let cells = serde_json::Map::from_iter([(CONTRACT.to_string(), json!(contract::render(&contract)))]);
        self.studio.records.update(&row.id, cells, by, None).await
    }
}
