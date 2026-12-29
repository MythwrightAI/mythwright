//! A run a behaviour decides: the third way a run's steps come about,
//! beside a text's list (`run::run_steps`) and what a carry does
//! (`carry::steps`).
//!
//! The behaviour is asked what is next, with a view made from what the
//! run recorded (`runs::asked`). Each decision it answers that is not yet
//! one of the run's is begun as a step keyed by the decision's key,
//! through the same machinery every step goes through (`step::exec_step`:
//! its records, held where they can be, its checkpoints, its log,
//! `again`), with what it was decided as written in its record. It is
//! asked again each time one of them ends, and the run ends when it
//! answers that it does, or fails when an asking fails.
//!
//! Stopped anywhere, a run is taken up from its rows: the steps that were
//! in hand are taken up as any step is, as they were decided, and the
//! behaviour is asked again with the view the rows make, which is the
//! view it was asked with or one where a step in hand has since ended. So
//! nothing done is done again. The asking itself writes nothing, but for
//! one count kept with the run (`runs.asked_again`): a run taken up with
//! an asking due is counted, and at the third time running it is failed
//! and not asked again, so that a behaviour that takes the daemon down
//! with it cannot loop the factory.
//!
//! A behaviour is asked on the run's own task: a behaviour that ships
//! answers in microseconds, and an asking that waited on a thread of its
//! own would leave the runner looking at rest while it was not.

use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::time::Instant;

use behaviour::{ASKED_AGAIN, Answer, Behaviour, Decision, Meta};
use kernel::Fields;
use runs::{StepInfo, StepStatus};
use serde_json::{Map, Value, json};
use tokio::task::JoinSet;

use crate::engine::Engine;
use crate::listens::{Listening, Listens};
use crate::run::{Halt, RunCx, Steps};
use crate::step::{self, End, StepResult};

pub(crate) use runs::decided::Decided;

impl Engine {
    /// Installs what finds a behaviour by name, once, for every conductor
    /// of the factory. With nothing installed, a run that would ask one
    /// fails, saying so, and nothing else changes.
    pub fn set_behaviours(&self, behaviours: Arc<dyn behaviour::Behaviours>) {
        let _ = self.inner.behaviours.set(behaviours);
    }

    /// Installs the most a run decides, once, for every conductor of the
    /// factory: what a factory is given in place of
    /// `behaviour::MOST_DECIDED`.
    pub fn set_most_decided(&self, most: usize) {
        let _ = self.inner.most_decided.set(most);
    }

    /// The most a run decides here. Only a run's own asking reads it (`ask`):
    /// a handler's first look and a rule are passed by or answered only by
    /// an ending, which no count of decisions refuses. A blueprint asked
    /// once through the API (`modules::kept::asked`) is read against
    /// `behaviour::MOST_DECIDED` whatever the factory was given: it knows
    /// no conductor, and only a factory that is its own test is given
    /// another.
    pub(crate) fn most_decided(&self) -> usize {
        self.inner.most_decided.get().copied().unwrap_or(behaviour::MOST_DECIDED)
    }

    fn behaviour(&self, name: &str, version: Option<&str>) -> Result<Arc<dyn Behaviour>, String> {
        // A kept source has already begun. Resolve its version even when
        // the provider has stopped accepting new applications.
        if version.is_some()
            && let Some(behaviours) = self.inner.behaviours.get()
        {
            return behaviours.find(name, version);
        }
        self.behaviour_found(None, name, version)
    }

    /// The behaviour `name` (at `version`, or what begins in `project`
    /// finds under the name: the project's own, the factory's, or what
    /// ships), or why there is none.
    pub fn behaviour_found(
        &self,
        project: Option<&str>,
        name: &str,
        version: Option<&str>,
    ) -> Result<Arc<dyn Behaviour>, String> {
        match self.inner.behaviours.get() {
            Some(behaviours) => behaviours.find_for(project, name, version),
            None => Err(format!("no blueprints are installed here, so `{name}` cannot be asked")),
        }
    }

    /// Whether `source` names a version somebody loaded (a project's own or
    /// the factory's), and not one of what ships.
    pub fn loaded_source(&self, source: &str) -> bool {
        let Some((name, version)) = behaviour::of_source(source) else { return false };
        self.inner.behaviours.get().is_some_and(|behaviours| behaviours.loaded(name, version))
    }

    /// Whether this name finds a shipped version for `project`, or for the
    /// factory where none is said. What decides whom something runs as says
    /// the project: with none, its own replacement is not seen.
    pub fn ships_for(&self, name: &str, project: Option<&str>) -> bool {
        self.behaviour_source_in(name, project).is_some_and(|source| !self.loaded_source(&source))
    }

    /// The source a name finds for what begins in `project`: a behaviour of
    /// that name (`name@version`, or the name alone for the project's own,
    /// else the factory's current, else the latest that ships).
    pub async fn source_named(&self, name: &str, project: Option<&str>) -> Option<String> {
        self.behaviour_source_in(name, project)
    }

    /// Whether `name` names a version (`name@version`) that is not there for
    /// `who`: one loaded for projects they do not open. Asked wherever
    /// somebody names what is to begin, or writes it down to be begun, and
    /// then answered as a name nobody has. A name alone hides nothing: it
    /// finds what the project it is begun in has.
    pub fn hides(&self, name: &str, who: &kernel::Principal) -> bool {
        let name = name.strip_prefix(behaviour::SOURCE).unwrap_or(name);
        let Some((name, version)) = behaviour::split(name) else { return false };
        self.inner.behaviours.get().is_some_and(|behaviours| behaviours.hidden_from(name, version, who))
    }

    /// [`Engine::source_named`], for `who`, who names it: nothing, where it
    /// is a version that is not there for them ([`Engine::hides`]).
    pub async fn source_named_by(
        &self,
        name: &str,
        project: Option<&str>,
        who: &kernel::Principal,
    ) -> Option<String> {
        match self.hides(name, who) {
            true => None,
            false => self.source_named(name, project).await,
        }
    }

    /// The source of a version that is written down already (in a row, an
    /// environment, a project in the Trash), for `Apply::source`: what was
    /// written goes on, whoever has it begun. Nothing for a name alone,
    /// which is found as it is begun.
    pub async fn source_written(&self, name: &str, project: Option<&str>) -> Option<String> {
        behaviour::split(name)?;
        self.source_named(name, project).await
    }

    /// What an instance of the behaviour named `name` keeps as its source,
    /// where one is named so: `name@version`, or the name alone.
    pub(crate) fn behaviour_source(&self, name: &str) -> Option<String> {
        self.behaviour_source_in(name, None)
    }

    pub(crate) fn behaviour_source_in(&self, name: &str, project: Option<&str>) -> Option<String> {
        let (named, version) = match behaviour::split(name) {
            Some((named, version)) => (named, Some(version)),
            None => (name, None),
        };
        let found = self.behaviour_found(project, named, version).ok()?;
        Some(format!("{}{}", behaviour::SOURCE, found.meta().named()))
    }

    /// What a behaviour says of itself, for whatever shows one by what it
    /// is rather than by a text: `name@version`, the name alone for its
    /// latest or current one, or an instance's source that names one.
    /// Nothing, where no behaviour is found so.
    pub fn behaviour_meta(&self, name: &str) -> Option<Meta> {
        let name = name.strip_prefix(behaviour::SOURCE).unwrap_or(name);
        let (named, version) = match behaviour::split(name) {
            Some((named, version)) => (named, Some(version)),
            None => (name, None),
        };
        Some(self.behaviour(named, version).ok()?.meta().clone())
    }

    /// Whether an instance of `source` keeps nothing as it goes, where
    /// `source` names a behaviour (what it says of itself); nothing, for a
    /// text, whose own words say it.
    pub fn behaviour_keeps_nothing(&self, source: &str) -> Option<bool> {
        let (name, version) = behaviour::of_source(source)?;
        Some(self.behaviour(name, Some(version)).ok()?.meta().keeps_nothing)
    }

    /// The params a behaviour named `name` takes, as a text's are read,
    /// where `name` names one: for what fits what it hands on to what it
    /// calls by name, which reads a text's own otherwise.
    pub fn behaviour_params(&self, name: &str) -> Option<Vec<runs::Param>> {
        self.behaviour_params_in(name, None)
    }

    /// The same, of what `name` finds for what begins in `project`: the
    /// project's own first.
    pub fn behaviour_params_in(&self, name: &str, project: Option<&str>) -> Option<Vec<runs::Param>> {
        let source = self.behaviour_source_in(name, project)?;
        Some(self.behaviour_checked(&source)?.ok()?.params)
    }

    /// What `given` hands an instance of `source`: all of it, but where
    /// `source` names a behaviour that takes settings beside those it
    /// names (`Meta::takes_more`), which is handed only those it names.
    pub(crate) fn handed(&self, source: &str, given: &Fields) -> Fields {
        let meta = behaviour::of_source(source)
            .and_then(|(name, version)| Some(self.behaviour(name, Some(version)).ok()?.meta().clone()));
        match meta {
            Some(meta) if meta.takes_more => given
                .iter()
                .filter(|(name, _)| meta.takes.iter().any(|setting| &setting.name == *name))
                .map(|(name, value)| (name.clone(), value.clone()))
                .collect(),
            _ => given.clone(),
        }
    }

    /// What a source that names a behaviour is checked as: what the
    /// behaviour says of itself, made a definition; or why it cannot be.
    /// Nothing, for a text.
    pub fn behaviour_checked(&self, source: &str) -> Option<Result<runs::Shape, String>> {
        let (name, version) = behaviour::of_source(source)?;
        let found = match self.behaviour(name, Some(version)) {
            Ok(found) => found,
            Err(why) => return Some(Err(why)),
        };
        let meta = found.meta();
        Some(self.needs_of(meta).map(|needs| runs::asked::shape_of(meta, needs)))
    }

    /// Whether the behaviour `shape` was made from uses `action` only where it is here ([`Meta::optional`]).
    pub(crate) fn uses_where_here(&self, shape: &runs::Shape, action: &str) -> bool {
        let Some(asked) = &shape.flow.asked else { return false };
        let found = self.behaviour(&asked.name, Some(&asked.version));
        found.is_ok_and(|found| found.meta().optional.iter().any(|one| one == action))
    }

    /// What whoever runs a behaviour that says `meta` of itself must hold:
    /// what each action it may decide needs, what it holds beyond them, and
    /// what starting and calling take; or why it cannot be run here.
    pub fn needs_of(&self, meta: &Meta) -> Result<Vec<String>, String> {
        let name = &meta.name;
        let mut needs = vec!["blueprints:run".to_string()];
        for does in meta.does.iter().filter(|does| !meta.optional.contains(does)) {
            match self.inner.registry.get(does) {
                Some(action) => needs.extend(action.spec().capability.clone()),
                None => {
                    // What is missing says why where it can: a package not installed.
                    return Err(match self.inner.registry.absent(does, false) {
                        Some(why) => format!("`{name}` may decide `{does}`, and {why}"),
                        None => format!("`{name}` may decide `{does}`, which is no action here"),
                    });
                }
            }
        }
        // What it holds beyond its actions, for what it calls or starts.
        needs.extend(meta.holds.iter().cloned());
        // What it requires of whoever applies it is asked of them as it is applied, and so must be askable.
        if let Some(wrong) = meta.requires.iter().find(|scope| !behaviour::requires_well(scope)) {
            return Err(format!("`{name}` {}", behaviour::requires_wrong(wrong)));
        }
        // One it uses only where it is may come after whoever loaded it vouched for what it takes, so what it takes
        // is what the rest of it holds, and never more: said here where it is here, and refused as it runs where not.
        for does in &meta.optional {
            let takes = self.inner.registry.get(does).and_then(|action| action.spec().capability.clone());
            if let Some(takes) =
                takes.filter(|takes| !needs.iter().any(|held| behaviour::grants(held, takes)))
            {
                return Err(format!(
                    "`{name}` may decide `{does}` where it is here, which takes `{takes}`: what an action it uses only \
                     where it is takes is held by what the blueprint holds, so add `{takes}` to its `holds`"
                ));
            }
        }
        let own = |does: &String| behaviour::OWN.contains(&does.as_str()) || meta.does.contains(does);
        let around = [
            (&meta.stops, "as it stops"),
            (&meta.held, "as its project's work is stopped"),
            (&meta.goes_on, "as that goes on"),
        ];
        for (list, when) in around {
            if let Some(stop) = list.iter().find(|stop| !own(&stop.does)) {
                let does = &stop.does;
                return Err(format!("`{name}` is to `{does}` {when}, which is not among what it may decide"));
            }
        }
        // What its processes are called is filled as each is read: a hole that cannot be read is said now.
        if let Err(unread) = runs::holes::holes(&meta.process_name) {
            return Err(format!("`{name}`'s `process_name` cannot be read: {unread}"));
        }
        needs.sort();
        needs.dedup();
        Ok(needs)
    }
}

/// Refuses `by` applying `shape` where it does not hold what the blueprint `requires` of whoever applies it,
/// naming each, before anything is started or changed: a person, a key, a step or what another instance starts alike.
pub(crate) fn required(shape: &runs::Shape, by: &kernel::Principal) -> kernel::Result<()> {
    let wanting: Vec<&str> =
        shape.requires.iter().filter(|scope| !by.can(scope)).map(String::as_str).collect();
    if wanting.is_empty() {
        return Ok(());
    }
    let lacking: Vec<String> = wanting.iter().map(|scope| format!("`{scope}`")).collect();
    Err(kernel::Error::denied(format!(
        "{} is not allowed to apply `{}`: it requires {} of whoever applies it, which {} does not hold, and \
         nothing was started or changed. {}",
        by.name,
        kernel::text::unversioned(&shape.name),
        lacking.join(", "),
        by.name,
        given_how(by, &wanting)
    )))
}

/// How `by` comes to hold `scopes`, with the command that does it, in a sentence: a key holds what it was made with,
/// a person is given it, an agent has it among its scopes. Said where applying is refused for want of it, so that
/// whoever is refused knows at once what to ask for, and of whom.
fn given_how(by: &kernel::Principal, scopes: &[&str]) -> String {
    let cli = brand::CLI;
    let each = |flag: &str| scopes.iter().map(|scope| format!("{flag}{scope}")).collect::<Vec<_>>().join(" ");
    match by.kind {
        _ if by.key.is_some() => format!(
            "A key holds what it was made with: make one that holds it besides (`{cli} key <name> {}` with \
             the others it needs)",
            each("--scope ")
        ),
        kernel::PrincipalKind::User => format!(
            "Somebody holding it and `admin` gives it (the factory's owner holds both): {}",
            scopes.iter().map(|scope| format!("`{cli} give <email> {scope}`")).collect::<Vec<_>>().join(", ")
        ),
        kernel::PrincipalKind::Agent => format!(
            "A person holding it gives it to the agent among its scopes: `{cli} agent set {} {}`, with every \
             scope it holds now, since `--scope` says the whole of what it holds",
            by.name,
            each("--scope ")
        ),
        _ => "Whoever applies it for them must hold it".to_string(),
    }
}

/// What an instance of `shape`, read from `source`, is keyed by where
/// nothing says its key: what it is called, and for a behaviour the name
/// alone, without its version, so that it is the instance the text it
/// stands in for was keyed as, and applying it over that one brings that
/// one to it.
pub(crate) fn keyed(shape: &runs::Shape, source: &str) -> String {
    match behaviour::of_source(source) {
        Some((name, _)) => name.to_string(),
        None => shape.name.clone(),
    }
}

impl Engine {
    /// Whether the behaviour `asked`, of `live`'s handler, would end a run
    /// begun for `event` at once having decided nothing: then no run is
    /// begun, as none is for a text's handler whose `when` does not hold.
    /// It is asked as the run would ask it first, with nothing done; a
    /// behaviour that cannot be found or asked is not passed by here, so
    /// that its run says why.
    pub(crate) fn passes_by(
        &self,
        live: &crate::engine::Live,
        handler: &str,
        asked: &runs::model::Asked,
        event: &Value,
    ) -> bool {
        let Ok(behaviour) = self.behaviour(&asked.name, Some(&asked.version)) else { return false };
        let meta = live.meta();
        let process = self.shown_to_its_behaviour(live);
        let words = self.words_for(behaviour.meta());
        let mut view = runs::asked::view(&meta.params, words, event, &meta.state, &[], process);
        view.by = handler.to_string();
        // Shown what its run would be shown: one that reads the profile's variables is passed by on what they say
        // (card 1312: an agent's reactions told by the factory which emoji it puts as it takes a turn).
        let mut scope = self.base_scope(live);
        view.profile = scope.remove("profile").unwrap_or_default();
        view.environment = scope.remove("environment").unwrap_or_default();
        let answered = catch_unwind(AssertUnwindSafe(|| behaviour.next(&view.to_value())));
        let Ok(Ok(answer)) = answered else { return false };
        matches!(behaviour::read(behaviour.meta(), &view, &answer), Ok(Answer::End { .. }))
    }
}

impl Engine {
    /// The words files `meta` names, each as it is found: those that ship, else those handed with it.
    fn words_for(&self, meta: &Meta) -> Map<String, Value> {
        let mut words = Map::new();
        for word in &meta.words {
            let name = crate::words::linked_as(&meta.name, word);
            if let Some(text) = self.shipped_words(&name).or_else(|| self.words_beside(&meta.named(), word)) {
                words.insert(word.clone(), Value::String(text));
            }
        }
        words
    }

    /// What a behaviour is shown of the instance it runs as: its id, key,
    /// name and parent, its project, what it is attached to (a text's
    /// `target.id`), and the device it runs on.
    pub(crate) fn shown_to_its_behaviour(&self, live: &crate::engine::Live) -> Map<String, Value> {
        let meta = live.meta();
        let shown = json!({
            "id": live.id, "key": meta.key, "name": meta.behaviour, "parent": meta.parent,
            "project": meta.project, "target": meta.target, "device": self.own().device(),
        });
        shown.as_object().cloned().unwrap_or_default()
    }

    /// Asks the behaviour called `name` once, shown `about` and nothing
    /// done, as a rule is asked (who work goes to, which sign-in a turn is
    /// handed): what its ending says, or why it could not say. Nothing
    /// where there is no behaviour of that name. A rule does nothing, so an
    /// answer with something to do is no answer.
    pub fn ask_once(&self, name: &str, about: Map<String, Value>) -> Option<Result<Value, String>> {
        let behaviour = self.behaviour(name, None).ok()?;
        let view = behaviour::View { about, ..behaviour::View::default() };
        let answered = catch_unwind(AssertUnwindSafe(|| behaviour.next(&view.to_value())));
        Some(match answered {
            Err(panicked) => Err(format!("its `next` failed: {}", panicked_with(panicked.as_ref()))),
            Ok(Err(failed)) => Err(failed.0),
            Ok(Ok(answer)) => match behaviour::read(behaviour.meta(), &view, &answer) {
                Ok(Answer::End { said, .. }) => Ok(said),
                Ok(_) => Err("answered with something to do; a rule is asked once and says, with `end` and \
                              `said`, and does nothing"
                    .to_string()),
                Err(why) => Err(why),
            },
        })
    }
}

/// Runs what the behaviour the run's flow is asked of decides, until it
/// ends the run, an asking fails, or the run is stopped. `prior` is what
/// the run's steps were recorded as before a restart.
pub(crate) async fn steps(cx: &Arc<RunCx>, prior: Vec<StepInfo>, resumed: bool) -> Steps {
    let mut settled: BTreeMap<String, StepResult> = BTreeMap::new();
    let none = |halt| Steps { settled: BTreeMap::new(), views: Fields::new(), halt: Some(halt) };
    let Some(asked) = cx.flow().asked.clone() else { return none(Halt::Failed("it asks nothing".into())) };
    // An unfinished handler can run a different version from the live one.
    if cx.labels.contains_key(Engine::SHIPPED_ONLY)
        && cx.engine.loaded_source(&format!("behaviour:{}@{}", asked.name, asked.version))
    {
        let project = cx.live.meta().project;
        let why = cx.engine.shipped_refusal(&asked.name, Some(&cx.live.id), project.as_deref(), false).await;
        return none(Halt::Failed(why.message));
    }
    let behaviour = match cx.engine.behaviour(&asked.name, Some(&asked.version)) {
        Ok(behaviour) => behaviour,
        Err(why) => return none(Halt::Failed(why)),
    };
    // What was decided before a stop, in the order it began; and what a
    // text did that the run was carried over from (`crate::upgraded`):
    // done, it is shown as decided; in hand, it is taken up once the
    // behaviour decides it again under the step's name.
    let (mut rows, mut texts): (Vec<StepInfo>, BTreeMap<String, StepInfo>) = (Vec::new(), BTreeMap::new());
    // The steps of a decision over a list of decisions are that
    // decision's to take up (`each`, a task): its items' own rows, named
    // under its key, are no decision of the run's, and none a text left.
    let decided: Vec<String> =
        prior.iter().filter(|row| row.decided.is_some()).map(|row| runs::within::task(&row.step)).collect();
    let prior = prior.into_iter().filter(|row| {
        row.decided.is_some() || !decided.iter().any(|task| row.step.starts_with(task.as_str()))
    });
    for mut row in prior {
        match (&row.decided, row.status) {
            (Some(_), _) => rows.push(row),
            (None, StepStatus::Running) => drop(texts.insert(row.step.clone(), row)),
            (None, StepStatus::Ok | StepStatus::Failed) => {
                row.decided = Some(json!({ "key": row.step, "do": "" }));
                rows.push(row);
            }
            (None, _) => {}
        }
    }
    let mut running: JoinSet<(String, StepResult)> = JoinSet::new();
    let mut halt = None;
    for row in &rows {
        let Some(decision) = runs::asked::decided(row) else { continue };
        cx.decided.note(&decision);
        cx.decided.written(&row.step);
        match row.status.is_settled() {
            true => {
                cx.decided.ended_already(&row.step);
                drop(settled.insert(row.step.clone(), StepResult::from_info(row)));
            }
            false => begin(cx, &mut running, &decision, Some(row.clone()), None),
        }
    }
    // Ended by a decision before the stop (`end`), it is ended still, as
    // it said, and is not asked again.
    if let Some(end) = settled.values().find_map(|result| result.end.clone()) {
        halt = Some(match end.failed {
            false => Halt::Ended(end),
            true => Halt::Failed(end.reason.unwrap_or_else(|| "ended as failed".into())),
        });
        cx.cancel.cancel();
    }
    // Failed by what may not fail before the stop, it is failed still, and
    // is not asked again.
    let failed = settled.iter().find(|(_, result)| result.status == StepStatus::Failed && !result.tolerated);
    if let Some((key, result)) = failed.filter(|_| halt.is_none()) {
        halt = Some(Halt::Failed(crate::why::within(key, result.error.as_deref().unwrap_or_default())));
        cx.cancel.cancel();
    }
    // Being cancelled when the conductor stopped, it is cancelled still;
    // but for a run whose behaviour ended it with a step in hand, which its
    // end called off: stopped in that moment, the step is written as called
    // off and the end is not yet, and asked again it ends as it decided
    // (an answer is what the rows make, the same every time).
    if settled.values().any(|result| result.status == StepStatus::Cancelled) {
        if halt.is_none() {
            let view = view(cx, behaviour.meta(), &rows).await;
            if let Ok(Answer::End { outcome, said }) = ask(cx, behaviour.as_ref(), &view) {
                cx.decided.end(outcome, said);
                halt = Some(Halt::Ended(End { failed: false, reason: None }));
            }
        }
        cx.cancel.cancel();
    }
    // Taken up with nothing in hand, it was being asked, or was about to
    // be: that is counted, and at the third time running not done again.
    let mut counted = false;
    if resumed && running.is_empty() && !cx.cancel.is_cancelled() {
        match cx.engine.inner.store.asked_again(&cx.run_id).await {
            Ok(times) if times >= ASKED_AGAIN => {
                let times = if times == 3 { "three".to_string() } else { times.to_string() };
                halt = Some(Halt::Failed(format!(
                    "it was being asked when the daemon stopped, {times} times running, and is not asked again"
                )));
            }
            Ok(times) => counted = times > 0,
            Err(_) => {}
        }
    }
    // Taken up with its last asking's answer in hand, it is asked next as
    // one of that ends, as it would have been had it not been stopped
    // (`runs::asked::answered`).
    let answered = resumed && !running.is_empty() && runs::asked::answered(&rows);
    let mut asking = halt.is_none() && !answered;
    loop {
        if asking && halt.is_none() && !cx.cancel.is_cancelled() {
            asking = false;
            // Its project's work is being stopped: the run is asked by the conductor started as that goes on.
            if cx.engine.is_held() {
                return std::future::pending().await;
            }
            let view = view(cx, behaviour.meta(), &rows).await;
            match ask(cx, behaviour.as_ref(), &view) {
                Err(why) => {
                    halt = Some(Halt::Failed(why));
                    cx.cancel.cancel();
                }
                Ok(Answer::End { outcome, said }) => {
                    cx.decided.end(outcome, said);
                    halt = Some(Halt::Ended(End { failed: false, reason: None }));
                    cx.cancel.cancel();
                }
                Ok(answer) => {
                    let fresh = runs::asked::fresh(&answer, &view);
                    // A condition the runner cannot read fails the run,
                    // and is never passed over by it.
                    if let Some(why) = fresh.iter().find_map(runs::asked::unreadable) {
                        halt = Some(Halt::Failed(why));
                        cx.cancel.cancel();
                    }
                    let asked = runs::asked::asking(&rows, fresh.len());
                    let fresh = if halt.is_none() { fresh } else { Vec::new() };
                    for decision in &fresh {
                        cx.decided.note_asked(decision, Some(&asked));
                        rows.push(in_hand(cx, decision));
                    }
                    // Its waits first, and what is beside them once each
                    // has where it listens from written down.
                    let (waits, beside): (Vec<_>, Vec<_>) = fresh.iter().partition(|one| one.does == "wait");
                    let listens = (!waits.is_empty() && fresh.len() > 1).then(|| Listens::of(waits.len()));
                    for decision in waits {
                        let listening = listens.as_ref().map(Listens::one);
                        begin(cx, &mut running, decision, texts.remove(&decision.key), listening);
                    }
                    let listened = match &listens {
                        Some(listens) => listens.all().await,
                        None => true,
                    };
                    for decision in beside.into_iter().filter(|_| listened) {
                        begin(cx, &mut running, decision, texts.remove(&decision.key), None);
                    }
                }
            }
            if std::mem::take(&mut counted) && halt.is_none() {
                let _ = cx.engine.inner.store.asked_whole(&cx.run_id).await;
            }
        }
        let Some(joined) = running.join_next().await else { break };
        let (key, result) = match joined {
            Ok(finished) => finished,
            Err(err) => {
                halt.get_or_insert(Halt::Failed(format!("a step crashed: {err}")));
                cx.cancel.cancel();
                continue;
            }
        };
        if let Some(row) = rows.iter_mut().find(|row| row.step == key) {
            (row.attempt, row.started, row.finished) =
                (result.attempts, result.started, Some(result.finished));
            row.status = result.status;
            row.output = result.output.clone();
            row.error = result.error.clone();
        }
        // One that ended the run (`end`) ends it, as it said: well, or as
        // failed, with why.
        if let Some(end) = result.end.clone() {
            halt.get_or_insert(match end.failed {
                false => Halt::Ended(end),
                true => Halt::Failed(end.reason.unwrap_or_else(|| "ended as failed".into())),
            });
            cx.cancel.cancel();
        }
        // What may not fail (`fail`) fails the run, as a text's step does.
        if result.status == StepStatus::Failed && !result.tolerated {
            let error = result.error.clone().unwrap_or_default();
            halt.get_or_insert(Halt::Failed(crate::why::within(&key, &error)));
            cx.cancel.cancel();
        }
        settled.insert(key, result);
        asking = true;
    }
    Steps { settled, views: Fields::new(), halt }
}

/// Begins `decision` as a step of the run: anew, or taken up from `prior`;
/// a wait beside others with its part in what they wait for ([`Listens`]).
fn begin(
    cx: &Arc<RunCx>,
    running: &mut JoinSet<(String, StepResult)>,
    decision: &Decision,
    prior: Option<StepInfo>,
    listening: Option<Listening>,
) {
    let step = runs::asked::step_of(decision);
    // A wait for an event begun anew has its place in the journals now, before what is decided after it is begun:
    // what the next says (a question in a channel whose answer it waits for) is after it (card 1487).
    let waits = decision.does == "wait" && decision.with.get("event").is_some();
    if prior.is_none() && waits {
        cx.decided.place(&decision.key, cx.engine.inner.factory.now().kept());
    }
    let mut scope = cx.scope(&Fields::new());
    // A decision over a list is handed its items beside what a step is.
    if let Some(items) = behaviour::each::items(decision) {
        scope.insert(runs::asked::EACH.into(), Value::Array(items));
    }
    let (cx, key) = (cx.clone(), decision.key.clone());
    // A step is a task of its own, and what it says is as deep in a chain
    // of events as what its run is handling.
    let chain = kernel::chain::current();
    running.spawn(crate::meets::carried(kernel::chain::within(chain, async move {
        (key, step::exec_step(cx, step, scope, prior, listening).await)
    })));
}

/// The row a decision has in the view from when it is begun until its
/// step ends.
fn in_hand(cx: &RunCx, decision: &Decision) -> StepInfo {
    StepInfo {
        run: cx.run_id.clone(),
        step: decision.key.clone(),
        status: StepStatus::Running,
        attempt: 0,
        tolerated: false,
        output: Value::Null,
        error: None,
        saved: Value::Null,
        started: 0,
        finished: None,
        decided: cx.decided.of(&decision.key),
    }
}

/// What the behaviour is shown now: its settings, its words, what set the run off, what its instance
/// keeps, and every decision of the run so far.
async fn view(cx: &RunCx, meta: &Meta, rows: &[StepInfo]) -> behaviour::View {
    let live = cx.live.meta();
    let words = cx.engine.words_for(meta);
    let process = cx.engine.shown_to_its_behaviour(&cx.live);
    let mut view = runs::asked::view(&live.params, words, &cx.event, &live.state, rows, process);
    view.by = cx.flow_id.strip_prefix("on.").unwrap_or_default().to_string();
    view.run = json!({ "id": cx.run_id, "flow": cx.flow_id }).as_object().cloned().unwrap_or_default();
    // Asked as it is carried over: what it was, as a text's `was`.
    if cx.flow_id == crate::carry::FLOW {
        view.by = crate::carry::FLOW.to_string();
        view.was = crate::carry::was(&cx.live);
    }
    let mut scope = cx.engine.base_scope(&cx.live);
    view.profile = scope.remove("profile").unwrap_or_default();
    view.environment = scope.remove("environment").unwrap_or_default();
    view
}

/// Asks `behaviour` what is next for `view`, and reads its answer; or why
/// that could not be done, as a sentence. Measured, whichever it was.
fn ask(cx: &RunCx, behaviour: &dyn Behaviour, view: &behaviour::View) -> Result<Answer, String> {
    let shown = view.to_value();
    let began = Instant::now();
    let answered = catch_unwind(AssertUnwindSafe(|| behaviour.next_spending(&shown)));
    let took = began.elapsed().as_secs_f64() * 1000.0;
    let (read, spent) = match answered {
        Err(panicked) => (Err(format!("its `next` failed: {}", panicked_with(panicked.as_ref()))), None),
        Ok((Err(failed), spent)) => (Err(failed.0), spent),
        Ok((Ok(answer), spent)) => {
            (behaviour::read_within(behaviour.meta(), view, &answer, cx.engine.most_decided()), spent)
        }
    };
    // Said by what it is said of everywhere else (`behaviour`), with its
    // version, so that what is measured has no label a behaviour could give.
    let named = behaviour.meta().named();
    let of = [("blueprint", named.as_str())];
    let labels = crate::labels::beside(&of, &cx.labels);
    cx.engine.own().measure("blueprint.asked", &labels, took, read.is_ok());
    // What it cost in fuel, where it is held to fuel: how near a call came to running out shows before one does.
    if let Some(spent) = spent {
        cx.engine.own().measure(FUEL, &labels, spent as f64, read.is_ok());
    }
    read
}

/// What one asking of a behaviour held to fuel spent of it, in instructions.
const FUEL: &str = "blueprint.fuel_count";

/// What a behaviour written in Rust panicked with.
fn panicked_with(panicked: &(dyn std::any::Any + Send)) -> String {
    match (panicked.downcast_ref::<&str>(), panicked.downcast_ref::<String>()) {
        (Some(said), _) => said.to_string(),
        (_, Some(said)) => said.clone(),
        _ => "it panicked".to_string(),
    }
}
