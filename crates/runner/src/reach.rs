//! What a name, or a kept source, comes to: the definition an instance is
//! given.
//!
//! An instance runs a behaviour. What it keeps as its source names the
//! behaviour and its version (`behaviour:std/review@12`, as
//! [`behaviour::of_source`] reads it), and what it is given is made from
//! what that behaviour says of itself ([`Engine::behaviour_checked`]). A
//! name finds a behaviour of this program's, of a package or that the
//! factory keeps ([`Engine::source_named`]).
//!
//! A source that names no behaviour is a text of the language that was removed, which a program
//! from before ran and this one does not: a definition is refused for one,
//! saying so. What a factory from before left running on a text is carried
//! to its behaviour, or ended, as a conductor starts (`crate::upgraded`),
//! before anything asks for a definition of it.

use std::sync::Arc;

use kernel::{Error, Fields, Principal, PrincipalKind, Result, Source};
use runs::{ProcessInfo, Shape};

use crate::engine::{Apply, Engine};

/// A source read to be applied: the definition it is, and the params
/// asked as it takes them.
pub(crate) struct Read {
    pub source: String,
    pub shape: Arc<Shape>,
    pub params: kernel::Fields,
}

/// Whether `who` is the factory or a bot of its own, a conductor among
/// them, which names what a row or a setting names and answers nobody.
fn factorys(who: &Principal) -> bool {
    matches!(who.kind, PrincipalKind::System | PrincipalKind::Bot)
}

/// Why a source that names no behaviour is not run.
pub(crate) fn retired(name: &str) -> String {
    format!(
        "`{name}` is a text of the language that was removed, and this program runs blueprints only: start the blueprint that took its \
         place, or load one of your own (`blueprint load`)"
    )
}

/// How the limit is lifted from the process `root` and what it applies.
fn taken_over(root: &str) -> String {
    format!(
        "Someone with `blueprints:run` can run `{} apply --process {root} --force`. The process and the children it reapplies will run with their rights.",
        brand::CLI
    )
}

pub(crate) type Notice = Arc<dyn Fn(String, String) -> kernel::BoxFut<'static, ()> + Send + Sync>;
impl Engine {
    /// An inherited restriction for processes that borrow authority only for shipped code.
    pub const SHIPPED_ONLY: &'static str = "_shipped_only";

    /// Tell the people responsible for a project when a loan prevents work.
    pub fn on_restricted(&self, notice: Notice) {
        let _ = self.inner.set.restricted.set(notice);
    }

    /// Why `name`, which somebody loaded, may not be started under
    /// `process`, which is limited to what ships: for an action that asks
    /// before it changes anything, in the words the apply itself is refused
    /// in, and told to the same people.
    pub async fn refuses_loaded(&self, name: &str, process: &str, project: Option<&str>) -> Error {
        self.shipped_refusal(name, Some(process), project, false).await
    }

    /// Why a step of `process`, which is limited to what ships, may not do
    /// `action`: one that begins something of its own with what the process
    /// was lent, which the limit would not go down to. Told to the same
    /// people. Which actions those are is for each to say, before it reads
    /// or changes anything.
    pub async fn refuses_action(&self, action: &str, process: &str, project: Option<&str>) -> Error {
        let next = match self.limited_from(Some(process), false).await {
            (Some(root), _) => taken_over(&root),
            (None, started) => format!(
                "Start `{}` anew as someone with `blueprints:run` and the rights its steps need.",
                started.as_deref().unwrap_or(process)
            ),
        };
        let message = format!(
            "`{action}` was refused for process `{process}` because it runs on borrowed rights, which do not cover it. {next}"
        );
        self.restricted(project, message).await
    }

    pub(crate) async fn shipped_refusal(
        &self,
        name: &str,
        process: Option<&str>,
        project: Option<&str>,
        ending: bool,
    ) -> Error {
        let for_whom = process.map(|id| format!(" for process `{id}`")).unwrap_or_default();
        let next = match self.limited_from(process, ending).await {
            (Some(root), _) => taken_over(&root),
            (None, started) => format!(
                "Start `{}` anew as someone who may run `{name}` and has the rights its steps need.",
                started.as_deref().unwrap_or(name)
            ),
        };
        let message = format!(
            "Blueprint `{name}` could not run{for_whom} because borrowed rights allow only shipped blueprints. {next}"
        );
        self.restricted(project, message).await
    }

    /// Where the limit `process` is under comes from: the highest limited
    /// process that can be applied again, where there is one, and what the
    /// highest of them all runs. One that is `ending` is not itself applied again.
    async fn limited_from(&self, process: Option<&str>, ending: bool) -> (Option<String>, Option<String>) {
        let mut next = process.map(str::to_owned);
        let mut seen = std::collections::HashSet::new();
        let (mut root, mut started) = (None, None);
        while let Some(id) = next {
            if !seen.insert(id.clone()) {
                break;
            }
            let Ok(info) = self.process(&id).await else { break };
            if !info.labels.contains_key(Self::SHIPPED_ONLY) {
                break;
            }
            started = Some(info.behaviour);
            // An unsuccessful first run cannot be applied again. A standing
            // parent, however, can take over even when the child failed.
            if info.status == runs::InstanceStatus::Active && !(ending && Some(id.as_str()) == process) {
                root = Some(id);
            }
            next = info.parent;
        }
        (root, started)
    }

    /// The refusal `message`, told to the people responsible for `project`.
    async fn restricted(&self, project: Option<&str>, message: String) -> Error {
        if let (Some(project), Some(notice)) = (project, self.inner.set.restricted.get()) {
            notice(project.to_owned(), message.clone()).await;
        }
        Error::denied(message)
    }

    /// The definition to apply for `request`, with the params it was asked
    /// with.
    pub(crate) async fn read(
        &self,
        request: &Apply,
        caller: Option<Source>,
        within: Option<&str>,
    ) -> Result<Read> {
        let (name, project) = (request.behaviour.as_str(), request.project.as_deref());
        let source = match &request.source {
            Some(source) => source.clone(),
            None => self.source_named(name, project).await.ok_or_else(|| self.none_called(name, project))?,
        };
        // This restriction travels with calls across restarts. Check the actual version,
        // since a local replacement may have been selected since the parent began.
        if request.labels.contains_key(Self::SHIPPED_ONLY) && self.loaded_source(&source) {
            let caller = caller.as_ref().and_then(|s| s.instance.as_deref()).or(within);
            // A direct reapply comes by key, without a calling step.
            let existing = match (caller, request.key.as_deref()) {
                (None, Some(key)) => {
                    self.inner.store.live_process_by_key(request.parent.as_deref(), key, project).await?
                }
                _ => None,
            };
            let process =
                caller.or_else(|| existing.as_ref().map(|p| p.id.as_str())).or(request.parent.as_deref());
            return Err(self.shipped_refusal(name, process, project, false).await);
        }
        let shape = self.compile_new(name, &source, project)?;
        // A behaviour that takes settings beside those it names is handed only those it names.
        let given = self.with_defaults(name, &shape.params, self.handed(&source, &request.params));
        let params = shape.resolve_params(&given).map_err(Error::invalid)?;
        Ok(Read { source, shape, params })
    }

    /// Why `name` begins nothing in `project`.
    fn none_called(&self, name: &str, project: Option<&str>) -> Error {
        // Where what finds blueprints says more of the name than that it is none (one retired), that.
        let said =
            self.behaviour_found(project, name, None).err().filter(|why| !why.contains("no blueprint"));
        Error::not_found(said.unwrap_or_else(|| format!("there is no blueprint called `{name}`")))
    }

    /// Refuses what somebody asks to begin by a version that is not there
    /// for them ([`Engine::hides`]), in the words [`Engine::read`] refuses
    /// one nobody has in. Not asked of a source that is given, which was
    /// found already; nor of the factory and its conductors, which name
    /// what a row or a setting names and answer nobody.
    pub(crate) fn may_name(&self, request: &Apply) -> Result<()> {
        let found = request.source.is_some() || factorys(&request.principal);
        if found || !self.hides(&request.behaviour, &request.principal) {
            return Ok(());
        }
        Err(self.none_called(&request.behaviour, request.project.as_deref()))
    }

    /// [`Engine::may_name_in`] of what somebody applies, over what is
    /// `there` under its key already. Where its source is given, what it is
    /// handed was written down, or was asked by whoever gave it.
    pub(crate) async fn may_hand(
        &self,
        request: &Apply,
        read: &Read,
        there: Option<&ProcessInfo>,
    ) -> Result<()> {
        if request.source.is_some() {
            return Ok(());
        }
        let (project, had) = (request.project.as_deref(), there.map(|there| &there.params));
        self.may_name_in(&read.source, project, &read.params, had, &request.principal).await
    }

    /// Refuses what somebody hands to the blueprint `source` names where a
    /// setting of it that names blueprints (`Setting::offers`) names a
    /// version that is not there for them in `project`: it is begun by what
    /// takes the setting, as theirs, and that asks nobody. One hidden from
    /// them and one nobody has are refused in the same words, before
    /// anything is made. A name in what `had` holds in the same setting goes
    /// on, so that somebody else can change the rest of it.
    ///
    /// Not asked of the factory and its conductors, nor of whoever opens
    /// every project, who may name one that is loaded later. A name without
    /// a version is found as it is begun, and finds nothing hidden.
    pub async fn may_name_in(
        &self,
        source: &str,
        project: Option<&str>,
        params: &Fields,
        had: Option<&Fields>,
        by: &Principal,
    ) -> Result<()> {
        if factorys(by) || by.opens.every() {
            return Ok(());
        }
        let Some(meta) = self.behaviour_meta(source) else { return Ok(()) };
        for setting in meta.takes.iter().filter(|setting| setting.names_blueprints()) {
            let said =
                |params: &Fields| params.get(&setting.name).map(behaviour::names_in).unwrap_or_default();
            let before = had.map(said).unwrap_or_default();
            for name in said(params) {
                let asked = behaviour::split(&name).is_some() && !before.contains(&name);
                if asked && self.source_named_by(&name, project, by).await.is_none() {
                    return Err(Error::invalid(format!(
                        "`{}` of `{}` names `{name}`, which is no blueprint here: `{} blueprint list` says which \
                         there are",
                        setting.name,
                        meta.name,
                        brand::CLI
                    )));
                }
            }
        }
        Ok(())
    }

    /// What `source` is checked as: what the behaviour it names says of
    /// itself, made a definition; or why it cannot be.
    pub(crate) fn check_own(&self, source: &str) -> std::result::Result<Shape, String> {
        match self.behaviour_checked(source) {
            Some(checked) => checked,
            None => {
                Err(retired(&source.lines().next().unwrap_or_default().chars().take(80).collect::<String>()))
            }
        }
    }

    /// The definition of a source that is already an instance's.
    pub fn compile(&self, name: &str, source: &str, project: Option<&str>) -> Result<Arc<Shape>> {
        self.compile_new(name, source, project)
    }

    /// The definition of a source an instance is to be given.
    pub fn compile_new(&self, name: &str, source: &str, project: Option<&str>) -> Result<Arc<Shape>> {
        let _ = project;
        match self.behaviour_checked(source) {
            Some(Ok(shape)) => Ok(Arc::new(shape)),
            Some(Err(why)) => Err(Error::invalid(why)),
            None => Err(Error::invalid(retired(name))),
        }
    }
}
