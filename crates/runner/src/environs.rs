//! A project's environments: the runner's side. What one is, and how
//! it is kept, is `environments` (`project`, `kept`); what is here finds
//! the conductor that keeps what is the project's (whose own journal is
//! the project's, where it has one), and says what an instance runs
//! under for its life (`ProcessInfo::environment`) and reads of it, from
//! what is held for every conductor (`environments::held`).

pub use environments::flagged::{Expected, Flagged, Flagging};
use environments::held::Chosen;
pub use environments::kept::in_use;
use environments::kept::{self, missing};
pub use environments::last;
pub use environments::project::{
    Changed, Ended, Environment, NAMESPACE, Ran, Secret, Variable, deploy_refused, key, secret_refused,
    sought,
};
use environments::rules::Entering;
use kernel::{Principal, PrincipalKind, Result, Source};
use serde_json::{Value, json};

use crate::engine::{Engine, Live};
use crate::{Apply, ProcessInfo};

impl Engine {
    /// `project`'s environments, by name.
    pub async fn environments_of(&self, project: &str) -> Result<Vec<Environment>> {
        kept::of(&self.keeper_of(project).await.inner.own, project).await
    }

    /// What something asked of `project` as a matter of course runs under
    /// (`environments::held::taken`): the one `asked` names, else none or
    /// its only one; refused, naming them, where it has several and names
    /// none. One named that the project does not have, or for what is of no
    /// project, is refused here, before anything is kept of what asks.
    pub async fn environment_taken(
        &self,
        project: Option<&str>,
        asked: Option<&str>,
    ) -> Result<Option<String>> {
        let asked = asked.filter(|asked| !asked.is_empty());
        let Some(project) = project else {
            return match asked {
                None => Ok(None),
                Some(asked) => Err(kernel::Error::invalid(format!(
                    "`{asked}` would be an environment of a project's, and this is of no project: name none"
                ))),
            };
        };
        let names: Vec<String> =
            self.environments_of(project).await?.into_iter().map(|one| one.name).collect();
        if let Some(asked) = asked.filter(|asked| !names.iter().any(|name| name == asked)) {
            return Err(missing(project, asked));
        }
        environments::held::taken(project, &names, asked).map_err(kernel::Error::invalid)
    }

    /// `project`'s environment called `name`, where it has one.
    pub async fn environment_of(&self, project: &str, name: &str) -> Result<Option<Environment>> {
        kept::one(&self.keeper_of(project).await.inner.own, project, name).await
    }

    /// Makes an environment of `project` called `name` (`kept::make`).
    pub async fn make_environment(
        &self,
        project: &str,
        name: &str,
        by: &Principal,
        source: Source,
    ) -> Result<Environment> {
        let keeper = self.keeper_of(project).await;
        kept::make((&keeper.inner.own, &self.inner.environs), project, name, by, source).await
    }

    /// Changes `project`'s environment called `name` by `change`
    /// (`kept::change`).
    pub async fn change_environment(
        &self,
        project: &str,
        name: &str,
        change: impl FnOnce(&mut Environment) -> Result<Changed>,
        by: &Principal,
        source: Source,
    ) -> Result<(Environment, Changed)> {
        let keeper = self.keeper_of(project).await;
        kept::change((&keeper.inner.own, &self.inner.environs), project, name, change, by, source).await
    }

    /// Says a project's feature flag in one of its environments: its
    /// variable written, with what is said of it, as one write
    /// (`environments::flagged`).
    pub async fn set_flag(&self, flagging: Flagging<'_>, by: &Principal, source: Source) -> Result<Flagged> {
        let keeper = self.keeper_of(flagging.project).await;
        environments::flagged::set((&keeper.inner.own, &self.inner.environs), flagging, by, source).await
    }

    /// Keeps a change of a project's feature flag that waits for a
    /// go-ahead as the one asked last of it in its environment, and says
    /// it is asked, as one write (`environments::flagged::ask`).
    pub async fn ask_flag(
        &self,
        flagging: Flagging<'_>,
        asked: &str,
        by: &Principal,
        source: Source,
    ) -> Result<Flagged> {
        let keeper = self.keeper_of(flagging.project).await;
        environments::flagged::ask((&keeper.inner.own, &self.inner.environs), flagging, asked, by, source)
            .await
    }

    /// Keeps what `project`'s environment called `name` was last loaded
    /// with, and says so (`kept::ran`).
    pub async fn environment_ran(
        &self,
        project: &str,
        name: &str,
        ran: Ran,
        source: Source,
    ) -> Result<Environment> {
        let keeper = self.keeper_of(project).await;
        kept::ran((&keeper.inner.own, &self.inner.environs), project, name, ran, source).await
    }

    /// Says how the run `project`'s environment called `name` was last
    /// loaded by came out, once (`kept::ended`).
    pub async fn environment_ended(
        &self,
        (project, name): (&str, &str),
        run: &str,
        ended: Ended,
        source: Source,
    ) -> Result<kept::Said> {
        let keeper = self.keeper_of(project).await;
        kept::ended((&keeper.inner.own, &self.inner.environs), (project, name), run, ended, source).await
    }

    /// Says that what `project`'s environment called `name` was last loaded
    /// as was taken down, once (`kept::down`).
    pub async fn environment_down(
        &self,
        (project, name): (&str, &str),
        process: &str,
        at: i64,
        source: Source,
    ) -> Result<kept::Said> {
        let keeper = self.keeper_of(project).await;
        kept::down((&keeper.inner.own, &self.inner.environs), (project, name), process, at, source).await
    }

    /// Takes `project`'s environment called `name` away, refused while
    /// anything runs under it or an agent works under it, as `agents`
    /// comes to (`kept::remove`).
    pub async fn remove_environment(
        &self,
        (project, name): (&str, &str),
        agents: impl std::future::Future<Output = Result<Vec<String>>>,
        by: &Principal,
        source: Source,
    ) -> Result<Environment> {
        let (keeper, held) = (self.keeper_of(project).await, &self.inner.environs);
        let alive = keeper.inner.store.alive_of(Some(project));
        kept::remove((&keeper.inner.own, held), project, name, (alive, agents), (by, source)).await
    }

    /// Who `project`'s environments as a whole are kept to
    /// (`environments::members`): nobody, for open.
    pub async fn environments_page(&self, project: &str) -> Result<Vec<String>> {
        environments::members::page_of(&self.keeper_of(project).await.inner.own, project).await
    }

    /// Says who `project`'s environments as a whole are kept to, by
    /// `change` of who they are now (`environments::members::say_page`).
    pub async fn say_environments_page(
        &self,
        project: &str,
        change: impl FnOnce(&[String]) -> Result<Vec<String>>,
        by: &Principal,
        source: Source,
    ) -> Result<Vec<String>> {
        let keeper = self.keeper_of(project).await;
        environments::members::say_page(
            (&keeper.inner.own, &self.inner.environs),
            project,
            change,
            by,
            source,
        )
        .await
    }

    /// What is held of every project's environments, with the turn at
    /// changing them (`environments::held`).
    pub fn environments(&self) -> &std::sync::Arc<environments::held::Held> {
        &self.inner.environs
    }
}

impl Engine {
    /// An apply over an instance of `project` that names its environment,
    /// from what is not under it already (outside, or a step of a run under
    /// none): held to its rules as one made under it is.
    pub(crate) async fn held_naming(
        &self,
        request: &Apply,
        within: Option<&str>,
        existing: &ProcessInfo,
        caller: Option<&Source>,
    ) -> Result<()> {
        let asking = request.parent.as_deref().or(within).and_then(|at| self.live(at));
        let under = asking.map(|asking| asking.meta().environment).unwrap_or_default();
        let Some(named) = request.environment.as_deref().filter(|named| !named.is_empty() && *named != under)
        else {
            return Ok(());
        };
        let by = request.principal.actor();
        let entering = Entering::of(&by, &request.params, caller.and_then(|step| step.run.as_deref()))
            .managing(request.principal.can(environments::members::MANAGES));
        self.inner.environs.holding(existing.project.as_deref(), named, Some(entering)).await.map(drop)
    }

    /// The turn for `info`, made under its environment (`Held::holding`),
    /// held to its rules where it `enters` it by naming it.
    pub(crate) async fn hold_made(
        &self,
        info: &ProcessInfo,
        enters: bool,
        caller: Option<&Source>,
    ) -> Result<Option<tokio::sync::MutexGuard<'_, ()>>> {
        let by = info.principal.actor();
        let manages = info.principal.can(environments::members::MANAGES);
        let entering = enters.then(|| {
            Entering::of(&by, &info.params, caller.and_then(|step| step.run.as_deref())).managing(manages)
        });
        self.inner.environs.holding(info.project.as_deref(), &info.environment, entering).await
    }

    /// What an instance of `project` applied under `environment` by
    /// `principal` reads as `environment` (`environments::held`): the
    /// marked variables alone where an agent applied it.
    pub(crate) fn environment_view(
        &self,
        project: Option<&str>,
        environment: &str,
        principal: &Principal,
    ) -> Value {
        // An agent the environment is kept from reads its name and nothing of it.
        if principal.kind == PrincipalKind::Agent && !self.admits(project, environment, principal) {
            return serde_json::json!({ "name": environment, "vars": {}, "secrets": {} });
        }
        self.inner.environs.view(project, environment, principal.kind == PrincipalKind::Agent)
    }

    /// Whether `principal` is let into `project`'s `environment` by who it
    /// is kept to: anybody, under none.
    fn admits(&self, project: Option<&str>, environment: &str, principal: &Principal) -> bool {
        match project.filter(|_| !environment.is_empty()) {
            Some(project) => self.inner.environs.admits(project, environment, &principal.actor()),
            None => true,
        }
    }

    /// The same, of an instance in hand.
    pub(crate) fn seen_by(&self, live: &Live) -> Value {
        let meta = live.meta();
        self.environment_view(meta.project.as_deref(), &meta.environment, &meta.principal)
    }

    /// Which secret `name`, written in the text of an instance in hand, is:
    /// the one name it is kept under (`environments::held::Held::secret`).
    pub(crate) fn secret_for(&self, live: &Live, name: &str) -> std::result::Result<String, String> {
        let meta = live.meta();
        let agent = meta.principal.kind == PrincipalKind::Agent;
        if agent && !self.admits(meta.project.as_deref(), &meta.environment, &meta.principal) {
            return Err(environments::rules::not_a_member(
                meta.project.as_deref().unwrap_or_default(),
                &meta.environment,
            ));
        }
        self.inner.environs.secret(meta.project.as_deref(), &meta.environment, name, agent)
    }

    /// The environment what `request` asks for runs under
    /// (`environments::held::chosen`): its parent's, the one it names, or
    /// none, or for somebody who names none the only one its project has;
    /// refused where it has several. Whether it comes to it from outside,
    /// by naming it or as the only one, and is held to its rules.
    pub(crate) async fn environment_for(
        &self,
        request: &Apply,
        parent: Option<&str>,
        person: bool,
    ) -> Result<(String, bool)> {
        let under = match parent.map(|parent| (parent, self.live(parent))) {
            None => None,
            Some((_, Some(live))) => Some(live.meta().environment),
            Some((parent, None)) => {
                Some(self.inner.store.process(parent).await?.map(|info| info.environment).unwrap_or_default())
            }
        };
        let key = request.key.as_deref().unwrap_or(&request.behaviour);
        let project = request.project.as_deref();
        let (project, name) =
            match environments::held::chosen(under, request.environment.as_deref(), key, project, person)? {
                Chosen::Is(environment) => return Ok((environment, false)),
                Chosen::Named(project, name) => (project, name),
                Chosen::OneOf(project) => {
                    let name = kept::none_named(&self.keeper_of(&project).await.inner.own, &project).await?;
                    if name.is_empty() {
                        return Ok((name, false));
                    }
                    (project, name)
                }
            };
        let held = self.environment_of(&project, &name).await?.ok_or_else(|| missing(&project, &name))?;
        self.inner.environs.put(&project, &held);
        Ok((name, true))
    }
}

/// The key an environment's deploy is applied under in its project.
pub fn deploy_key(environment: &str) -> String {
    format!("deploy-{environment}")
}

impl Engine {
    /// What is read of `project` once to say what each of its environments
    /// last ran: its latest runs, and the instances alive and lately made,
    /// each as far as `last` bounds it.
    pub async fn environments_read(&self, project: &str) -> Option<last::Read> {
        let of = |live_only| crate::ProcessFilter {
            live_only,
            project: Some(project.to_string()),
            limit: last::THINGS,
            ..crate::ProcessFilter::default()
        };
        let newest = self.processes(of(false)).await.ok()?;
        // Of each run only its id, its instance, when it began and how it went are taken: nothing of what set
        // it off or what its steps gave, which only `api::handed` hands out (the API suite's `told.rs`).
        let runs = self.recent_runs(last::RUNS, Some(project.to_string())).await.ok()?;
        let whole = newest.len() < last::THINGS && runs.len() < last::RUNS;
        let mut seen = std::collections::HashSet::new();
        let things = self.processes(of(true)).await.ok()?.into_iter().chain(newest);
        let things = things.filter(|one| seen.insert(one.id.clone())).map(|one| last::Thing {
            live: one.status.is_live(),
            by_name: one.principal.name,
            id: one.id,
            parent: one.parent,
            environment: one.environment,
            behaviour: one.behaviour,
            key: one.key,
        });
        let runs = runs.into_iter().map(|run| last::Once {
            status: run.status.as_str().to_string(),
            id: run.id,
            process: run.instance,
            started: run.started,
        });
        Some(last::Read { runs: runs.collect(), things: things.collect(), whole })
    }

    /// The run of an environment's deploy that is newer than what the
    /// environment keeps of its last, said as what it keeps is: the newest
    /// instance under its key (`deploy-<env>`) of the behaviour it says or
    /// last ran, and the newest run of that instance's steps, where that is
    /// not the run kept. The branch is what the instance was handed, and the
    /// commit too where it takes one; otherwise the commit is not known, and
    /// is said as nothing.
    pub async fn deploy_newer(&self, project: &str, shown: &Value) -> Option<Value> {
        let key = deploy_key(shown["name"].as_str()?);
        let kept = &shown["ran"];
        let mut names: Vec<&str> =
            [shown["deploy"].as_str(), kept["blueprint"].as_str()].into_iter().flatten().collect();
        names.dedup();
        let mut newest: Option<crate::ProcessInfo> = None;
        for behaviour in names {
            let filter = crate::ProcessFilter {
                project: Some(project.to_string()),
                behaviour: Some(behaviour.to_string()),
                roots_only: true,
                limit: 50,
                ..crate::ProcessFilter::default()
            };
            for one in self.processes(filter).await.ok()? {
                if one.key == key && newest.as_ref().is_none_or(|was| one.created > was.created) {
                    newest = Some(one);
                }
            }
        }
        let process = newest?;
        // Only its id, its flow and when it began are taken: how it went is read through `api::handed` after.
        let runs = self.runs(&process.id, 20).await.ok()?;
        let run = runs.into_iter().find(|run| run.flow == "main")?;
        let same = kept["instance"].as_str() == Some(process.id.as_str())
            && kept["run"].as_str() == Some(run.id.as_str());
        if same {
            return None;
        }
        let param =
            |name: &str| process.params.get(name).and_then(Value::as_str).unwrap_or_default().to_string();
        Some(json!({
            "branch": param("branch"),
            "commit": param("commit"),
            "blueprint": process.behaviour,
            "at": run.started,
            "by": process.principal.actor(),
            "by_name": process.principal.name,
            "instance": process.id,
            "run": run.id,
        }))
    }
}
