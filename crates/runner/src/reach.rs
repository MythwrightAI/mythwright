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
use runs::{InstanceStatus, ProcessInfo, RunStatus, Shape};

use crate::engine::{Apply, Engine};

/// Who names what is applied, and so whom a version is asked for.
pub(crate) enum Names {
    /// Somebody, or something on their behalf.
    Somebody,
    /// A step, or what an instance attaches.
    Step(Step),
}

/// The step that names something: its instance's id, and its run's where that is known.
pub(crate) struct Step {
    instance: String,
    run: Option<String>,
    /// It may not name what it names, and is let on to that only where it is under way already.
    only_there: bool,
}

impl Names {
    /// Who asks for an apply: the step `caller`, something the instance `within` does, or somebody.
    pub(crate) fn of(caller: Option<&Source>, within: Option<&str>) -> Names {
        let instance = caller.map(|step| step.instance.clone().unwrap_or_default());
        let run = caller.and_then(|step| step.run.clone());
        match instance.or_else(|| within.map(str::to_string)) {
            Some(instance) => Names::Step(Step { instance, run, only_there: false }),
            None => Names::Somebody,
        }
    }
}

/// A version named to be begun, in what the setting `setting` of the blueprint `of` is handed.
#[derive(PartialEq)]
struct Named {
    setting: String,
    of: String,
    name: String,
}

/// A version of another project's that a step of a loaded text is refused ([`Engine::refused_to`]).
#[derive(Clone, Debug, PartialEq)]
pub struct Refused {
    /// The name as it is written, with its version or alone.
    pub named: String,
    /// The version it finds (`name@version`).
    pub version: String,
    /// The setting it is handed in, where the step does not begin it itself.
    pub setting: Option<String>,
}

/// How many of an instance's runs, and of the texts it was given, are looked through for the text a step is of.
const LOOKED_THROUGH: usize = 200;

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

    /// Refuses what is asked to begin by a version that is not there for
    /// whoever names it ([`Engine::hides`]), in the words [`Engine::read`]
    /// refuses one nobody has in. Not asked of a source that is given,
    /// which was found already.
    ///
    /// **Somebody** is asked by what they open; the factory and its
    /// conductors are not, which name what a row or a setting names and
    /// answer nobody. **A step** is asked by whose text it is: one that
    /// ships names what a row says, and its writer was asked. One somebody
    /// loaded finds what its own project finds, whoever it runs as
    /// ([`Engine::finder`]), the factory's own among them, since a text
    /// somebody wrote is not the factory's.
    ///
    /// What such a step asked for before is not taken from it: where that
    /// is under way still, asked for as it was, the step is let on to it
    /// and to nothing else (`Step::only_there`).
    pub(crate) async fn may_name(&self, request: &Apply, names: &mut Names) -> Result<()> {
        let (name, by) = (&request.behaviour, &request.principal);
        if request.source.is_some() || behaviour::split(name).is_none() {
            return Ok(());
        }
        let refused = match names {
            Names::Somebody => !factorys(by) && self.hides(name, by),
            Names::Step(step) => {
                let finder = self.finder(step, request.project.as_deref(), by).await;
                step.only_there = self.hides(name, &finder) && self.names_as_loaded(step).await?;
                step.only_there && !self.in_hand(request).await?
            }
        };
        match refused {
            true => Err(self.none_called(name, request.project.as_deref())),
            false => Ok(()),
        }
    }

    /// The same of the versions named in what is handed over
    /// ([`Engine::may_name_in`]), over what is `there` under its key
    /// already. Where somebody gives its source, what it is handed was
    /// written down, or was asked by whoever gave it; a step's is asked
    /// all the same.
    pub(crate) async fn may_hand(
        &self,
        request: &Apply,
        names: &Names,
        read: &Read,
        there: Option<&ProcessInfo>,
    ) -> Result<()> {
        let (project, had) = (request.project.as_deref(), there.map(|there| &there.params));
        match names {
            Names::Somebody if request.source.is_some() => Ok(()),
            Names::Somebody => {
                self.may_name_in(&read.source, project, &read.params, had, &request.principal).await
            }
            // What was under way as it was named came to its end since.
            Names::Step(step) if step.only_there && there.is_none() => {
                Err(self.none_called(&request.behaviour, project))
            }
            Names::Step(step) => {
                self.step_may_hand(step, (&read.source, project), (&read.params, had), &request.principal)
                    .await
            }
        }
    }

    /// [`Engine::may_hand`], for the step `step`.
    async fn step_may_hand(
        &self,
        step: &Step,
        (source, project): (&str, Option<&str>),
        (params, had): (&Fields, Option<&Fields>),
        by: &Principal,
    ) -> Result<()> {
        // What a step begins so is begun in its own project, where a name alone finds nothing hidden.
        let new = self.newly_named((source, project), params, had);
        if new.is_empty() {
            return Ok(());
        }
        let finder = self.finder(step, project, by).await;
        match self.unfound(&new, project, &finder).await {
            Some(refused) if self.names_as_loaded(step).await? => Err(refused),
            _ => Ok(()),
        }
    }

    /// Refuses what a step of `instance` is about to have begun by an
    /// action that applies as somebody would (`Engine::apply`), where the
    /// step's text is one somebody loaded and may not name it: the
    /// blueprint `name`, for `project`, and what `params` hand it. Every
    /// such action asks this before it makes anything, or a loaded text
    /// would find through it what its own project does not.
    ///
    /// Such an action may begin it in **another project** than the step's.
    /// A name alone finds that project's own there, before the factory's
    /// and what ships. So it is asked there of the version it finds, both
    /// the one to begin and those handed over, and one nobody has is
    /// refused here too, in the same words: refused later it would tell the
    /// two apart. In the step's own project a name alone goes on, there or
    /// not yet.
    pub async fn may_begin_for(
        &self,
        instance: &str,
        (name, project): (&str, Option<&str>),
        params: &Fields,
        by: &Principal,
    ) -> Result<()> {
        let Some(finder) = self.loaded_finder(instance, project, by).await? else { return Ok(()) };
        let elsewhere = self.project_of(instance, project).await.as_deref() != project;
        let source = self.source_named(name, project).await;
        let found = source.as_ref().is_some_and(|source| !self.hides(source, &finder));
        if self.hides(name, &finder) || (elsewhere && !found) {
            // Said as for no project: what this one has under the name is not told by the words either.
            return Err(self.none_called(name, None));
        }
        // One nobody has is refused by the apply, in the same words.
        let Some(source) = source else { return Ok(()) };
        let mut new = Vec::new();
        self.named_in((&source, project), params, elsewhere, &mut new);
        self.unfound(&new, project, &finder).await.map_or(Ok(()), Err)
    }

    /// Refuses what an event hands over (`params`) to be given to the
    /// blueprint `source` names, in `project`, by what ships and asks
    /// nobody: it is asked here of whoever said the event, before anything
    /// is begun. All it hands is asked, whatever was there before.
    ///
    /// `asker` is who said it, by what they open now. One that is gone
    /// opens nothing. Where a step said it, `step` is its instance and its
    /// run. One of a text somebody loaded is asked as such a step is
    /// ([`Engine::finder`]), since whom it runs as may open everything;
    /// and in another project than its own a name with no version is asked
    /// there too, as [`Engine::may_begin_for`] asks it. One whose instance
    /// is not known here opens nothing.
    pub async fn may_hand_said(
        &self,
        (source, project): (&str, Option<&str>),
        params: &Fields,
        asker: Option<&Principal>,
        step: Option<(&str, Option<&str>)>,
    ) -> Result<()> {
        let gone = Principal {
            kind: PrincipalKind::User,
            id: String::new(),
            name: "somebody who is gone".into(),
            scopes: Vec::new(),
            key: None,
            held_back: Vec::new(),
            opens: kernel::Opens::nothing(),
        };
        let by = asker.unwrap_or(&gone);
        if let Some((instance, run)) = step {
            let step =
                Step { instance: instance.to_string(), run: run.map(str::to_string), only_there: false };
            if self.names_as_loaded(&step).await? {
                let elsewhere = self.project_of(instance, None).await.as_deref() != project;
                let finder = self.finder(&step, None, by).await;
                let mut new = Vec::new();
                self.named_in((source, project), params, elsewhere, &mut new);
                return self.unfound(&new, project, &finder).await.map_or(Ok(()), Err);
            }
        }
        self.may_name_in(source, project, params, None, by).await
    }

    /// Whom an action asks a version for that a step of `instance` names,
    /// where somebody loaded the step's text ([`Engine::finder`]). Nobody,
    /// where the text ships, or where somebody asked at a door and there is
    /// no instance: they are asked as themselves.
    pub async fn loaded_finder(
        &self,
        instance: &str,
        project: Option<&str>,
        by: &Principal,
    ) -> Result<Option<Principal>> {
        let step = Step { instance: instance.to_string(), run: None, only_there: false };
        if instance.is_empty() || !self.names_as_loaded(&step).await? {
            return Ok(None);
        }
        Ok(Some(self.finder(&step, project, by).await))
    }

    /// Whom a version is asked for where a step of a loaded text names it:
    /// `by`, whom the step runs as, opening nothing but the project of the
    /// step's instance (the one it is begun in, `project`, where the
    /// instance is another device's), and that only where they open it
    /// themselves. So what they find both find: the project alone, and
    /// `by`.
    async fn finder(&self, step: &Step, project: Option<&str>, by: &Principal) -> Principal {
        let project = self.project_of(&step.instance, project).await;
        by.opening_alone(project.as_deref().filter(|project| by.opens(project)))
    }

    /// The project `instance` runs in, where it runs in one; `project`,
    /// where it is not known here.
    async fn project_of(&self, instance: &str, project: Option<&str>) -> Option<String> {
        let known = match self.whose_now(instance) {
            None => self.process(instance).await.ok().map(|asked| asked.project),
            known => known,
        };
        known.unwrap_or_else(|| project.map(str::to_string))
    }

    /// Whether what `step` names is named by a text somebody loaded: the
    /// one its run began on, where its instance has been given another
    /// since. One whose instance is not known here (another device's) or
    /// whose text is not, is taken to be, so that nothing is found by not
    /// being known.
    async fn names_as_loaded(&self, step: &Step) -> Result<bool> {
        let Ok(asked) = self.process(&step.instance).await else { return Ok(true) };
        let store = &self.keeper(&asked.id).await.inner.store;
        let runs = match &step.run {
            Some(run) => store.run_row(run).await?.into_iter().collect(),
            // An action says its instance and not its run: any that is under way may have asked.
            None => {
                let mut runs = store.runs(&asked.id, LOOKED_THROUGH).await?;
                runs.retain(|run| run.status == RunStatus::Running);
                runs
            }
        };
        let mut revisions: Vec<&str> = runs.iter().map(|run| run.revision.as_str()).collect();
        if revisions.is_empty() {
            revisions.push(&asked.revision);
        }
        if revisions.iter().all(|revision| *revision == asked.revision) {
            return Ok(self.loaded_source(&asked.source));
        }
        let versions = store.versions(&asked.id, LOOKED_THROUGH).await?;
        Ok(revisions.iter().any(|revision| {
            let text = versions.iter().find(|version| version.revision == **revision);
            text.is_none_or(|text| self.loaded_source(&text.source))
        }))
    }

    /// Whether what `request` asks for is under way already, that very
    /// text with those very params: asked again as a step cut short is done
    /// again, it is waited for, and nothing is begun.
    async fn in_hand(&self, request: &Apply) -> Result<bool> {
        let (name, project) = (request.behaviour.as_str(), request.project.as_deref());
        let Some(source) = self.source_named(name, project).await else { return Ok(false) };
        let named = behaviour::of_source(&source).map_or(name, |(name, _)| name);
        let key = request.key.as_deref().unwrap_or(named);
        let store = &self.inner.store;
        let there = store.live_process_by_key(request.parent.as_deref(), key, project).await?;
        let Some(there) = there.filter(|there| there.source == source) else { return Ok(false) };
        let shape = self.compile_new(name, &source, project)?;
        let given = self.with_defaults(name, &shape.params, self.handed(&source, &request.params));
        if !shape.resolve_params(&given).is_ok_and(|params| params == there.params) {
            return Ok(false);
        }
        let run = store.last_main_run(&there.id).await?;
        Ok(there.status == InstanceStatus::Starting
            || run.is_some_and(|run| run.status == RunStatus::Running))
    }

    /// Refuses what somebody hands to the blueprint `source` names where a
    /// setting of it that names blueprints (`Setting::offers`), or a cell
    /// of a row it is handed (`Setting::offers_in`), names a version that
    /// is not there for them in `project`: it is begun by what takes the
    /// setting, as theirs, and that asks nobody. One hidden from them and
    /// one nobody has are refused in the same words, before anything is
    /// made. What a row hands to the blueprint it names (`with`) is read by
    /// that one's settings in turn. A name in what `had` holds in the same
    /// setting goes on, so that somebody else can change the rest of it.
    ///
    /// Not asked of the factory and its conductors, nor of whoever opens
    /// every project, who may name one that is loaded later: a text of
    /// somebody's that runs as either is asked another way
    /// ([`Engine::may_hand`]), and so is a file nobody can say the writer
    /// of, by handing over somebody who opens its project alone
    /// (`Principal::opening_alone`). A name without a version is found as it is begun, and
    /// finds nothing hidden.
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
        let new = self.newly_named((source, project), params, had);
        self.unfound(&new, project, by).await.map_or(Ok(()), Err)
    }

    /// Why one of `new` cannot be handed over: the first that `who` does
    /// not find in `project`, or that finds there what is hidden from them.
    async fn unfound(&self, new: &[Named], project: Option<&str>, who: &Principal) -> Option<Error> {
        for Named { setting, of, name } in new {
            let found = self.source_named_by(name, project, who).await;
            if found.is_none_or(|source| self.hides(&source, who)) {
                return Some(Error::invalid(format!(
                    "`{setting}` of `{of}` names `{name}`, which is no blueprint here: `{} blueprint list` says \
                     which there are",
                    brand::CLI
                )));
            }
        }
        None
    }

    /// Each version `params` names to be begun by the blueprint `source`
    /// names, but those `had` names in the same setting.
    fn newly_named(
        &self,
        (source, project): (&str, Option<&str>),
        params: &Fields,
        had: Option<&Fields>,
    ) -> Vec<Named> {
        let mut now = Vec::new();
        self.named_in((source, project), params, false, &mut now);
        if let Some(had) = had.filter(|_| !now.is_empty()) {
            let mut before = Vec::new();
            self.named_in((source, project), had, false, &mut before);
            now.retain(|named| !before.contains(named));
        }
        now
    }

    /// What a step of a text somebody loaded, of an instance in `own`, is
    /// refused where it begins `name` in `project` and hands it `params`:
    /// each version kept that is another project's, as
    /// [`Engine::may_begin_for`] and the apply itself ask it (the name's
    /// own, or else those handed over). For a list of what will stop, made
    /// before anything runs: nothing is begun or refused by it.
    ///
    /// It is asked as for a step that runs as somebody who opens `own`. What
    /// nobody has is not another project's, and is left out. So is that what
    /// is under way already may go on.
    pub fn refused_to(
        &self,
        own: Option<&str>,
        (name, project): (&str, Option<&str>),
        params: &Fields,
    ) -> Vec<Refused> {
        match self.refused_as(own, (name, project)) {
            Some(refused) => vec![refused],
            None => self.refused_in(own, (name, project), params),
        }
    }

    /// The version `name` finds in `project`, where it is hidden from a step
    /// of `own`. A name alone is asked in another project only, as a step's is.
    fn refused_as(&self, own: Option<&str>, (name, project): (&str, Option<&str>)) -> Option<Refused> {
        if own == project && behaviour::split(name).is_none() {
            return None;
        }
        let source = self.behaviour_source_in(name, project)?;
        let version = source.strip_prefix(behaviour::SOURCE).unwrap_or(&source).to_string();
        let hidden = self.hides(&source, &Principal::system().opening_alone(own));
        hidden.then(|| Refused { named: name.to_string(), version, setting: None })
    }

    /// The same of what `params` hand to `name` alone: what an event hands
    /// a pipeline, whose name a row said ([`Engine::may_hand_said`]).
    pub fn refused_in(
        &self,
        own: Option<&str>,
        (name, project): (&str, Option<&str>),
        params: &Fields,
    ) -> Vec<Refused> {
        let Some(source) = self.behaviour_source_in(name, project) else { return Vec::new() };
        let mut handed = Vec::new();
        self.named_in((&source, project), params, own != project, &mut handed);
        let refused = handed.into_iter().filter_map(|Named { setting, name, .. }| {
            let refused = self.refused_as(own, (&name, project))?;
            Some(Refused { setting: Some(setting), ..refused })
        });
        refused.collect()
    }

    /// Each version named in `params`, handed to the blueprint `source`
    /// names, and in what those they name are handed there; with those named
    /// with no version, where they are to be asked too (`alone`).
    fn named_in(
        &self,
        (source, project): (&str, Option<&str>),
        params: &Fields,
        alone: bool,
        found: &mut Vec<Named>,
    ) {
        let Some(it) = behaviour::of_source(source)
            .and_then(|(name, version)| self.behaviour_found(project, name, Some(version)).ok())
        else {
            return;
        };
        for setting in &it.meta().takes {
            for begins in params.get(&setting.name).map(|value| setting.begins(value)).unwrap_or_default() {
                if alone || behaviour::split(&begins.name).is_some() {
                    let (setting, of) = (setting.name.clone(), it.meta().name.clone());
                    found.push(Named { setting, of, name: begins.name.clone() });
                }
                if !begins.with.is_empty()
                    && let Some(source) = self.behaviour_source_in(&begins.name, project)
                {
                    self.named_in((&source, project), &begins.with, alone, found);
                }
            }
        }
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
