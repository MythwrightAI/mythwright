//! Whose an event is, and whether an instance hears it with nothing said.
//!
//! An event is a project's, or nobody's. It is the project its data
//! names (`project`), since what it is about says more than who said it:
//! a card of a project that is moved is that project's whoever moved it.
//! Where its data names none it is the project of the instance that said
//! it. And where there is neither it is nobody's, which is to say the
//! factory's own: that the daemon started, that a device joined, what a
//! caller outside said.
//!
//! A handler or a `wait` that says no `scope` hears what is its own
//! instance's project's and what is nobody's; an instance that is in no
//! project hears what is nobody's. Hearing another project's takes
//! saying so (`scope: fleet`). A project is what will have a journal and
//! a conductor of its own, so what something hears beyond its own has to
//! be read from its text and never assumed.
//!
//! A text taken by a program from before the word `project` said nothing
//! and heard the whole factory. It goes on doing so, read as it was
//! meant, until somebody applies it again: which it is, is kept with the
//! text (`Definition::heard`, `instances.heard`).

use kernel::{Event, Principal, Source};
use serde_json::{Value, json};

use crate::engine::{Engine, Live};

/// What a text taken by this program says of how it reads no `scope`.
pub(crate) const PROJECT: &str = "project";

/// The mark of a text this program takes: it hears by project.
pub(crate) fn taken() -> Option<String> {
    Some(PROJECT.to_string())
}

/// The project an event's own data names, if it names one.
pub fn named(event: &Event) -> Option<&str> {
    event.data.get("project").and_then(Value::as_str).filter(|project| !project.is_empty())
}

impl Engine {
    /// The project of the process `process`, from what is in hand alone, with no lookup: `Some(None)` for one of
    /// no project, and nothing for one not in hand (for who is told what it said, `journal::Opened`).
    pub fn whose_now(&self, process: &str) -> Option<Option<String>> {
        let project = |live: std::sync::Arc<Live>| live.meta.lock().expect("live lock").project.clone();
        if let Some(live) = self.live(process) {
            return Some(project(live));
        }
        let others = self.others();
        if let Some(live) = others.iter().find_map(|other| other.live(process)) {
            return Some(project(live));
        }
        std::iter::once(self)
            .chain(others.iter())
            .find_map(|one| one.inner.whose.lock().expect("engine lock").get(process).cloned())
    }

    /// Membership for a recorded process comes from today's lookup (decision 0012, PM8).
    /// The device cannot look up actors on the hub. Only the gateway marks their commands.
    pub(crate) fn recorded_now(&self, principal: &Principal) -> Principal {
        let mut now = principal.clone();
        if principal.kind != kernel::PrincipalKind::Hub
            && let Some(opens) = self.journal().opens_now(&principal.actor())
        {
            now.opens = opens;
        }
        now
    }

    /// For internal reconciliation as the holder of an existing process.
    /// A fresh request always keeps its own project restrictions.
    pub fn holder_now(&self, process: &runs::ProcessInfo) -> Principal {
        self.recorded_now(&process.principal)
    }

    /// Each step uses the applier's current membership. Losing the
    /// process's own project is said once each time ([`Engine::quiet_now`]).
    pub(crate) fn acting_now(
        &self,
        principal: &Principal,
        process: &str,
        project: Option<&str>,
    ) -> Principal {
        match project.filter(|project| !project.is_empty()) {
            Some(project) => self.quiet_now(principal, process, project),
            None => self.recorded_now(principal),
        }
    }

    /// Forgets that `process` was said to have gone quiet where its project is open again, as it is asked whether it
    /// hears something: one that does nothing but listen has no step that would find it so.
    pub(crate) fn hears_again(&self, now: &Principal, process: &str) {
        let quiet = self.inner.unopened.lock().expect("engine lock").contains(process);
        if quiet
            && let Some(Some(project)) = self.whose_now(process)
            && now.opens(&project)
        {
            self.quiet_now(now, process, &project);
        }
    }

    /// Whoever applied `process`, as they are now. Where they no longer open its own project that is said, once until
    /// they open it again, so that an administrator can apply it again; where they do, that it was said is forgotten,
    /// so that losing it another time is said another time.
    ///
    /// What they open is looked up here, and never handed in: whoever asks may have looked it up and then waited, and
    /// would say or forget it for a time that is over. The look-up and the mark are under one lock, so the mark is
    /// always what the last look-up found. The look-up is answered from memory (`journal::Opened`) and asks nothing of
    /// the engine.
    fn quiet_now(&self, applier: &Principal, process: &str, project: &str) -> Principal {
        let mut quiet = self.inner.unopened.lock().expect("engine lock");
        let now = self.recorded_now(applier);
        if now.opens(project) {
            quiet.remove(process);
            return now;
        }
        let newly = quiet.insert(process.to_string());
        drop(quiet);
        if newly {
            let said = json!({ "instance": process, "project": project, "applier": now.actor() });
            let journal = self.journal().clone();
            self.spawn(async move {
                let _ = journal.emit("instance.unopened", Source::actor("system"), said).await;
            });
        }
        now
    }

    /// Says so where `process` was not handed `event` only because its
    /// applier, as they are `now`, no longer opens its own project. It
    /// begins no step for what it is not told of, so without this it
    /// would go quiet with nobody told why.
    pub(crate) async fn say_unheard(&self, now: &Principal, process: &str, event: &Event) {
        let Some(Some(project)) = self.whose_now(process) else { return };
        if now.opens(&project) || !self.may_hear(now, &event.topic) {
            return;
        }
        let opening = Principal { opens: kernel::Opens::project(&project), ..now.clone() };
        if self.told(&opening, event).await {
            self.quiet_now(now, process, &project);
        }
    }

    /// The project `event` is of; none where it is nobody's.
    pub async fn whose(&self, event: &Event) -> Option<String> {
        // The factory's own place for tables (`@`) is no project's.
        if let Some(named) = named(event) {
            return (!kernel::place::is_factory(named)).then(|| named.to_string());
        }
        let said_by = event.source.instance.as_deref()?;
        if let Some(live) = self.live(said_by) {
            return live.meta.lock().expect("live lock").project.clone();
        }
        // In another conductor's hand: what a project's instance has
        // other parts of the factory say for it is kept in the
        // factory's journal, and is heard by every conductor.
        let others = self.others();
        if let Some(live) = others.iter().find_map(|other| other.live(said_by)) {
            return live.meta.lock().expect("live lock").project.clone();
        }
        // Said by one that is no longer in hand: as it was written down.
        // Kept for the next event it says, which is seldom far behind.
        if let Some(known) = self.inner.whose.lock().expect("engine lock").get(said_by) {
            return known.clone();
        }
        let mut found = self.inner.store.project_of(said_by).await.ok().flatten();
        for other in &others {
            if found.is_some() {
                break;
            }
            found = other.inner.store.project_of(said_by).await.ok().flatten();
        }
        let project = found.flatten();
        self.keep_whose(said_by, project.clone());
        project
    }

    /// Keeps whose the instance `id` is, which is no longer in hand.
    pub(crate) fn keep_whose(&self, id: &str, project: Option<String>) {
        let mut kept = self.inner.whose.lock().expect("engine lock");
        if kept.len() >= KEPT {
            kept.clear();
        }
        kept.insert(id.to_string(), project);
    }

    /// The project `event` is of, heard in the journal called `heard_in`:
    /// what a project's journal keeps is that project's, and what the
    /// factory's own keeps is whose [`Engine::whose`] says. Asked by what
    /// hears, which knows where it heard: a project's conductor would
    /// otherwise have to ask another's whose an instance is.
    /// The journal that keeps an event something this conductor runs
    /// says, by what the event carries: the journal of the project it
    /// names, where that is another than this conductor's and keeps
    /// what is run for it, or the factory's where that project is kept
    /// there; and this conductor's own for one that names its own
    /// project or none. So an event is heard by whoever it was always
    /// heard by: what a project's journal keeps is that project's
    /// ([`Engine::whose_heard`]), and what the factory's keeps is the
    /// project's it names.
    pub(crate) fn kept_in(&self, data: &Value) -> journal::Journal {
        let named = data.get("project").and_then(Value::as_str).filter(|project| !project.is_empty());
        match named {
            Some(named) if self.inner.project.as_deref() != Some(named) => {
                self.inner.factory.rows_of(named).unwrap_or_else(|| self.inner.factory.clone())
            }
            _ => self.inner.own.clone(),
        }
    }

    pub(crate) async fn whose_heard(&self, heard_in: &str, event: &Event) -> Option<String> {
        // Whose a project's journal is, is what the factory lists it as, and not what its name says: that is
        // the id the project had when the journal was made, and a project's id can change (card 1356).
        let listed = self.inner.factory.project_named(heard_in);
        match listed.or_else(|| journal::project_of(heard_in).map(str::to_string)) {
            Some(project) => Some(project),
            None => self.whose(event).await,
        }
    }

    /// Whether `live` hears `event`, heard in the journal called
    /// `heard_in`, where what would hear it said no `scope`: it is its
    /// own project's or nobody's. One whose text is from before hears
    /// everything, as it did.
    pub(crate) async fn within_reach(&self, live: &Live, heard_in: &str, event: &Event) -> bool {
        let (heard, own) = {
            let meta = live.meta.lock().expect("live lock");
            (meta.heard.clone(), meta.project.clone())
        };
        if heard.as_deref() != Some(PROJECT) {
            return true;
        }
        match self.whose_heard(heard_in, event).await {
            None => true,
            Some(of) => own.as_deref() == Some(of.as_str()),
        }
    }
}

impl Engine {
    /// The journals `live` hears events from: its own project's and the
    /// factory's own, which keeps what is nobody's; and every one, where
    /// what hears says the whole factory (`everywhere`) or its text is
    /// from before and hears everything.
    pub(crate) fn hears_from(&self, live: &Live, everywhere: bool) -> Vec<journal::Journal> {
        let (heard, project) = {
            let meta = live.meta.lock().expect("live lock");
            (meta.heard.clone(), meta.project.clone())
        };
        let factory = &self.inner.factory;
        if everywhere || heard.as_deref() != Some(PROJECT) {
            return factory.every();
        }
        // What is said of its project is kept in that project's journal:
        // this conductor's own, where it is the project's conductor.
        let own = match project == self.inner.project {
            true => self.inner.own.clone(),
            false => factory.of(project.as_deref()),
        };
        match own.name() == factory.name() {
            true => vec![own],
            false => vec![factory.clone(), own],
        }
    }
}

impl Engine {
    /// The root of the tree the instance `id` is in: what it was started
    /// under, and what that was, up to the one nothing started; itself,
    /// where nothing started it. From what is in hand, and from its row
    /// where it is not, as [`Engine::is_within`] reads it: one that has
    /// ended was of its tree when it spoke. Nothing where it cannot be
    /// read, or where the chain is deeper than any tree may be.
    pub(crate) async fn root_of(&self, id: &str) -> Option<String> {
        let mut current = id.to_string();
        for _ in 0..=crate::deepest::DEEPEST {
            let in_hand = self.live(&current).map(|live| live.meta.lock().expect("live lock").parent.clone());
            let parent = match in_hand {
                Some(parent) => parent,
                None => self.inner.store.parent_of(&current).await.ok()?,
            };
            match parent {
                Some(parent) => current = parent,
                None => return Some(current),
            }
        }
        None
    }

    /// Whether `event` was said by an instance of the tree `hearer` is
    /// in (`scope: tree`): by a run of something started under the same
    /// root, the hearer and the root themselves among them.
    ///
    /// This is what holds a word that passes between the parts of one
    /// thing somebody applied to those parts. A topic says only that
    /// whoever said it may say that topic (`emit:<topic>`), and whoever
    /// may is not thereby one of the parts: so what is said from outside,
    /// which no instance said, is never of a tree, and neither is what a
    /// step of something applied apart says, whatever both carry. Which
    /// instance said an event is written by the runner as it is said
    /// ([`crate::run::RunCx::source`]), and nothing a sender writes
    /// reaches it. Where either root cannot be read, it is not heard.
    pub(crate) async fn same_tree(&self, event: &Event, hearer: &str) -> bool {
        let Some(said_by) = event.source.instance.as_deref() else { return false };
        self.of_one_tree(said_by, hearer).await
    }

    /// Whether the instances `one` and `other` are of one tree: started under the same root, either of them the
    /// root itself among them. Where either root cannot be read, they are not.
    pub async fn of_one_tree(&self, one: &str, other: &str) -> bool {
        if one == other {
            return true;
        }
        match (self.root_of(one).await, self.root_of(other).await) {
            (Some(theirs), Some(own)) => theirs == own,
            _ => false,
        }
    }
}

/// How many instances that are gone are remembered by project at most.
const KEPT: usize = 4096;

impl Engine {
    // A local applier can have lost membership since it was recorded.
    // Hub commands keep the reach sent by the hub, including after a restart.
    pub(crate) fn opens_for(&self, by: &Principal, project: Option<&str>) -> bool {
        let Some(project) = project else { return true };
        by.opens(project)
            && (!matches!(by.kind, kernel::PrincipalKind::User | kernel::PrincipalKind::Agent)
                || self.journal().opens_now(&by.actor()).is_none_or(|now| now.project_opened(project)))
    }

    pub(crate) fn may_apply_params(&self, by: &Principal, params: &kernel::Fields) -> kernel::Result<()> {
        if let Some(project) = params.get("project").and_then(Value::as_str).filter(|p| !p.is_empty())
            && !self.opens_for(by, Some(project))
        {
            return Err(kernel::Error::not_found(format!("there is no project `{project}`")));
        }
        Ok(())
    }

    pub(crate) fn may_apply_in(&self, request: &crate::Apply) -> kernel::Result<()> {
        if let Some(project) = request.project.as_deref()
            && !self.opens_for(&request.principal, Some(project))
        {
            return Err(kernel::Error::not_found(format!("there is no project `{project}`")));
        }
        self.may_apply_params(&request.principal, &request.params)
    }

    pub(crate) fn may_act_on(&self, info: &runs::ProcessInfo, by: &Principal) -> kernel::Result<()> {
        if !self.opens_for(by, info.project.as_deref()) {
            return Err(kernel::Error::not_found(format!("there is no instance `{}`", info.id)));
        }
        Ok(())
    }

    /// Resolve a caller's instance before checking anything specific to its definition.
    pub async fn process_for(&self, id: &str, by: &Principal) -> kernel::Result<runs::ProcessInfo> {
        let info = self.process(id).await?;
        self.may_act_on(&info, by)?;
        Ok(info)
    }

    /// A caller's stop, as distinct from teardown by the engine itself.
    pub async fn stop_by(&self, id: &str, by: &Principal) -> kernel::Result<()> {
        self.process_for(id, by).await?;
        self.stop(id).await
    }

    /// The owning instance is authoritative even for a run without a triggering event.
    pub async fn run_for(&self, id: &str, by: &Principal) -> kernel::Result<runs::RunInfo> {
        let run = self.run(id).await?;
        if !by.opens.every() && self.process_for(&run.instance, by).await.is_err() {
            return Err(kernel::Error::not_found(format!("there is no run `{id}`")));
        }
        Ok(run)
    }
}
