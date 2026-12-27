//! One project's work held (decision 0048): nothing new begins for it, what
//! is in hand is ended and kept, and going on takes it up once, as a start of
//! the daemon takes up what the one before left.
//!
//! A project whose journal keeps what is run for it has a conductor of its
//! own ([`crate::set`]), which is halted alone and started again alone. That
//! the project is held is a row of its own journal, written with its event in
//! one write: from that write its conductor begins nothing (no handler's run,
//! no step of a run under way, nothing applied), and a start of the daemon
//! passes it over. What it keeps is read as ever, from its rows.
//!
//! How far it has come is in the row ([`Stands`]), so that a daemon stopped
//! anywhere in between is taken up by the next: held half way, the rest of it
//! is done as it starts; going on half way, it goes on.
//!
//! The runner ends its own work. What is at work for the project beside it
//! (the programs of its steps, what its agents have in hand) is ended by what
//! keeps it, which the runner knows nothing of: each is asked as the conductor
//! has been halted ([`AroundHold`], [`Engine::on_hold`]).
//!
//! **What is let finish.** Waited for before the conductor is halted, since cut
//! half way it would leave something outside half done ([`Engine::finishing_of`]):
//! a step that says `finish: true`; an action that says so of itself
//! (`behaviour::ActionSpec::finishes`: a merge, a push, a site published); what
//! runs a program under one of the project's environments, which is a deploy;
//! and what cannot be done twice and has kept no place to be taken up from.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use kernel::{BoxFut, Error, Result, Source};
use runs::StepStatus;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::sync::Notify;
use tokio::sync::broadcast::error::RecvError;

use crate::engine::Engine;
use crate::set::standing;

/// Where a project's hold is kept, in its own journal.
const KEPT: (&str, &str) = ("project", "held");

/// How far a hold has come.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stands {
    /// Nothing new begins, and what is in hand is being ended.
    Holding,
    /// Nothing of it is at work.
    Held,
    /// It goes on: what a behaviour does as it does may be owed still.
    GoingOn,
}

/// Which of the two choices of a stop's confirmation was made.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum How {
    /// What is at work is cut now, but for what may not be cut half way, which finishes first.
    #[default]
    Terminate,
    /// What is at work finishes, agents' turns among it, and nothing new begins.
    Safe,
}

/// Why, since when and by whom a project's work is held.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hold {
    pub stands: Stands,
    #[serde(default)]
    pub how: How,
    pub since: i64,
    /// Who pressed, as an actor and by name; and through what, where an app's key was used.
    pub by: String,
    pub by_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub through: Option<String>,
    /// Until when, where it was said.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until: Option<i64>,
    /// Whether the services its work started go on while it is stopped, as the blueprint that stopped it says.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub keeps_services: bool,
}

/// A step under way as its project is held, and what its action had kept to be taken up from.
#[derive(Clone, Debug)]
pub struct InHand {
    pub run: String,
    pub step: String,
    pub saved: Value,
}

/// What keeps work for a project beside its conductor, and ends it as the project's work is held: asked once the
/// conductor has been halted, so that nothing of the runner waits on what is ended.
pub trait AroundHold: Send + Sync {
    /// Nothing new begins for `project` from now: told in the write that says it is being stopped, before anything of
    /// it is waited for.
    fn stopping(&self, _project: String) {}
    /// What `project` has at work here now, each in plain words, for the confirmation and for a safe stop to wait on.
    /// Nothing is at work where nothing is said.
    fn at_work(&self, _project: String) -> BoxFut<'static, Vec<String>> {
        Box::pin(async { Vec::new() })
    }
    /// Ends what `project` has in hand here and keeps it to be taken up: what was ended, each in words. Asked again by
    /// the next start where the daemon was stopped in the middle of it, and then it ends what is left.
    fn ended(&self, project: String) -> BoxFut<'static, Vec<String>>;
    /// `project`'s work goes on: its conductor has taken up what it left.
    fn goes_on(&self, project: String) -> BoxFut<'static, ()>;
    /// `project`'s work is turned down as `quiet` says (how low its programs run, how many of its turns at once); or
    /// back on, with nothing.
    fn quiet(&self, _project: String, _quiet: Option<&crate::quieted::Quieted>) {}
}

/// What a stop would come to for a project now, for its confirmation: what is cut where terminate is chosen, and what
/// finishes first whichever is chosen, each in plain words.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct AtWork {
    pub cut: Vec<String>,
    pub finishes: Vec<String>,
}

/// How long what behaviours do as their project's work is held is given, altogether; and the same as it goes on.
pub const AROUND: std::time::Duration = std::time::Duration::from_secs(10);

/// What a conductor keeps of being held.
#[derive(Default)]
pub(crate) struct Holding {
    held: Mutex<Option<Hold>>,
    /// Shared with whoever pressed Start before its blueprint runs. The
    /// answer survives replacement of the conductor and an immediate retry.
    start: Mutex<Arc<OnceLock<Result<()>>>>,
    /// Nothing new is begun: what is asked at each step and each handler's run.
    nothing_new: AtomicBool,
    /// The steps waited for before it is halted, each by a number of its own, with what it is called and which it is.
    finishing: Mutex<BTreeMap<u64, Finishing>>,
    next: AtomicU64,
    pub(crate) told: Notify,
    /// How its project's work is turned down, where it is ([`crate::quieted`]).
    pub(crate) quiet: Mutex<Option<crate::quieted::Quieted>>,
    /// How many times that was written since the conductor was made.
    pub(crate) quiet_writes: AtomicU64,
}

struct Finishing {
    run: String,
    step: String,
    /// Said by the step itself, whatever its action keeps.
    said: bool,
}

/// A step that is let finish, for as long as it is under way.
pub(crate) struct Finishes {
    engine: Engine,
    nth: u64,
}

impl Drop for Finishes {
    fn drop(&mut self) {
        let holding = &self.engine.inner.holding;
        holding.finishing.lock().expect("holding lock").remove(&self.nth);
        holding.told.notify_waiters();
    }
}

tokio::task_local! {
    /// Set for what a step's action does: what it asks of a held project waits until that goes on, where what a person
    /// asks is refused.
    static WITHIN_A_STEP: ();
}

/// What a step's action does, known as such.
pub(crate) async fn within_a_step<T>(work: impl Future<Output = T>) -> T {
    WITHIN_A_STEP.scope((), work).await
}

impl Engine {
    /// How this conductor's project is held, as its row said when the conductor was made.
    pub(crate) async fn read_hold(&self) -> Result<()> {
        self.read_quiet().await?;
        let kept = self.inner.own.kv_get(KEPT.0, KEPT.1).await?;
        let hold: Option<Hold> = kept.and_then(|kept| serde_json::from_value(kept).ok());
        self.take_hold(hold);
        Ok(())
    }

    fn take_hold(&self, hold: Option<Hold>) {
        let holding = &self.inner.holding;
        // Going on, it begins nothing still until the conductor started in its place takes it up: what waits at a gate
        // here waits for good, and is taken up there. One made reads the row anew.
        match hold.as_ref().map(|hold| hold.stands) {
            Some(Stands::GoingOn) => {}
            held => holding.nothing_new.store(held.is_some(), Ordering::SeqCst),
        }
        *holding.held.lock().expect("holding lock") = hold;
        holding.told.notify_waiters();
        self.inner.set.told.notify_waiters();
    }

    /// Whether this conductor begins nothing new.
    pub(crate) fn is_held(&self) -> bool {
        self.inner.holding.nothing_new.load(Ordering::SeqCst)
    }

    /// How `project`'s work is held; nothing where it is not.
    pub fn hold_of(&self, project: &str) -> Option<Hold> {
        let one = self.inner.set.of(project)?;
        one.inner.holding.held.lock().expect("holding lock").clone()
    }

    /// Waits until how `project` is held is as `wanted` says: asked with how far its hold has come, nothing where there
    /// is none.
    pub async fn until_held(&self, project: &str, wanted: impl Fn(Option<Stands>) -> bool) {
        loop {
            // Listening before looking, so that a change in between is heard.
            let told = self.inner.set.told.notified();
            tokio::pin!(told);
            told.as_mut().enable();
            if wanted(self.hold_of(project).map(|hold| hold.stands)) || self.front().is_halting() {
                return;
            }
            told.await;
        }
    }

    /// Every project whose work is held, or goes on with something owed still.
    pub fn holds(&self) -> Vec<(String, Hold)> {
        let every = self.every();
        every
            .iter()
            .filter_map(|one| {
                Some((one.inner.project.clone()?, self.hold_of(one.inner.project.as_deref()?)?))
            })
            .collect()
    }

    /// What a stop of `project` would come to now ([`AtWork`]).
    pub async fn at_work(&self, project: &str) -> AtWork {
        let mut cut = Vec::new();
        for one in self.beside_work() {
            cut.extend(one.at_work(project.to_string()).await);
        }
        let finishes =
            self.finishing_of(project).into_iter().map(|(_, step)| format!("the step `{step}`")).collect();
        AtWork { cut, finishes }
    }

    /// Refuses what somebody asks of a project whose work is held.
    pub fn not_held(&self, project: Option<&str>, what: &str) -> Result<()> {
        let held = project.and_then(|project| Some((project, self.hold_of(project)?)));
        match held {
            Some((project, hold)) if hold.stands != Stands::GoingOn => Err(Error::conflict(format!(
                "{what} was not done: the work of `{project}` is stopped ({} stopped it). Start it again first \
                 (`{} project start {project}`)",
                hold.by_name,
                brand::CLI
            ))),
            _ => Ok(()),
        }
    }

    /// The conductor `one`, once it begins things: a step's asking waits until its project goes on, and anybody else's
    /// is refused, `what` being what was asked.
    pub(crate) async fn begins(&self, one: Engine, what: &str) -> Result<Engine> {
        if !one.is_held() {
            return Ok(one);
        }
        if WITHIN_A_STEP.try_with(|()| ()).is_err() {
            self.not_held(one.inner.project.as_deref(), what)?;
        }
        Ok(one.when_up().await)
    }

    /// Asks `one`, too, as a project's work is held and as it goes on.
    pub fn on_hold(&self, one: Arc<dyn AroundHold>) {
        self.inner.hold_hooks.lock().expect("engine lock").push(one);
    }

    pub(crate) fn beside_work(&self) -> Vec<Arc<dyn AroundHold>> {
        self.inner.hold_hooks.lock().expect("engine lock").clone()
    }

    /// Holds `project`'s work. Nothing new begins for it once this answers; what is in hand is cut or let finish as the
    /// hold says, which `project.held` says has been done. Whether it changed anything: pressed again it is one, but for
    /// terminate pressed over a safe stop, which cuts now.
    pub async fn hold(&self, project: &str, hold: Hold) -> Result<bool> {
        let going_on =
            |engine: &Engine| engine.hold_of(project).is_some_and(|hold| hold.stands == Stands::GoingOn);
        // Pressed while it is being started again, it waits for the start to come to its end, and then holds: a stop
        // asked then is no mistake. One that starts in between, before this takes its turn, is waited for too.
        let _turn = loop {
            self.until_held(project, |stands| stands != Some(Stands::GoingOn)).await;
            let turn = self.inner.set.turns.lock().await;
            if !going_on(self) || self.front().is_halting() {
                break turn;
            }
        };
        let begun = self.begin_hold(project, hold).await?;
        // Terminate pressed over a safe stop is heard by the stop under way.
        if begun == Some(true) {
            let (front, project) = (self.front(), project.to_string());
            self.front().spawn(async move { front.end_in_hand(&project, true).await });
        }
        Ok(begun.is_some())
    }

    /// Ends or lets finish what `project` has in hand once its hold was begun, and says that it is held. `first`, what
    /// its behaviours do as it is held is done before; a daemon that starts in the middle of it does not do that again.
    /// Given up, nothing cut, where somebody has it go on meanwhile.
    async fn end_in_hand(&self, project: &str, first: bool) {
        if first {
            self.around_hold(project, AROUND).await;
        }
        if !self.in_hand_done(project).await {
            return;
        }
        let _turn = self.inner.set.turns.lock().await;
        // Started meanwhile, or the daemon is being stopped: the next one goes on from here.
        let holding = self.hold_of(project).is_some_and(|hold| hold.stands == Stands::Holding);
        if !holding || self.front().is_halting() {
            return;
        }
        self.halt_held(project).await;
        let mut ended = Vec::new();
        for one in self.beside_work() {
            ended.extend(one.ended(project.to_string()).await);
        }
        let _ = self.held(project, ended).await;
    }

    /// Waits until what `project`'s hold lets finish has finished: what may not be cut, and under a safe stop all that
    /// is at work beside its conductor. Looked at again each time either journal says something, or the hold changes.
    /// Whether it is still to be held: not where it was started meanwhile, or the daemon is being stopped.
    async fn in_hand_done(&self, project: &str) -> bool {
        let Some(one) = self.inner.set.of(project) else { return false };
        let (mut factory, mut own) = (self.journal().live(), one.own().live());
        loop {
            let told = one.inner.holding.told.notified();
            tokio::pin!(told);
            told.as_mut().enable();
            let Some(hold) = self.hold_of(project).filter(|hold| hold.stands == Stands::Holding) else {
                return false;
            };
            if self.front().is_halting() {
                return false;
            }
            let finished = self.finishing_of(project).is_empty();
            if finished && (hold.how == How::Terminate || self.at_work(project).await.cut.is_empty()) {
                return true;
            }
            let closed = |heard: std::result::Result<_, RecvError>| matches!(heard, Err(RecvError::Closed));
            tokio::select! {
                () = &mut told => {}
                heard = factory.recv() => if closed(heard) { return false },
                heard = own.recv() => if closed(heard) { return false },
            }
        }
    }

    /// Listen before asking a blueprint to start the project. A quick failure
    /// can have restored the hold before the press sees it change at all.
    pub async fn next_start(&self, project: &str) -> Option<impl Fn() -> Option<Result<()>> + use<>> {
        let _turn = self.inner.set.turns.lock().await;
        self.hold_of(project).filter(|hold| hold.stands != Stands::GoingOn)?;
        let one = self.inner.set.of(project)?;
        let answer = one.inner.holding.start.lock().expect("holding lock").clone();
        Some(move || answer.get().cloned())
    }

    /// Has `project`'s work go on from where it was ended, for whoever pressed, as an actor and by name. Whether it was
    /// held or being stopped. Being stopped, nothing more is cut: what may not be cut is waited for, and the conductor is
    /// started again on what it left. Once begun it is done though whoever asked goes away.
    pub async fn start_again(&self, project: &str, by: (&str, &str)) -> Result<bool> {
        let (was, going, reply) = {
            let _turn = self.inner.set.turns.lock().await;
            let Some(one) = self.inner.set.of(project) else { return Ok(false) };
            let Some(was) = self.hold_of(project).filter(|hold| hold.stands != Stands::GoingOn) else {
                return Ok(false);
            };
            let reply = std::mem::take(&mut *one.inner.holding.start.lock().expect("holding lock"));
            match one.going_on(&was, by).await {
                Ok(going) => (was, going, reply),
                Err(error) => {
                    let _ = reply.set(Err(error.clone()));
                    self.inner.set.told.notify_waiters();
                    return Err(error);
                }
            }
        };
        let (done, answer) = tokio::sync::oneshot::channel();
        let (front, project) = (self.front(), project.to_string());
        self.front().spawn(async move {
            front.finished_of(&project).await;
            let started = {
                let _turn = front.inner.set.turns.lock().await;
                let result = match front.started_again(&project).await {
                    Ok(_) => Ok(()),
                    Err(error) => Err(front.start_failed(&project, was, going, error).await),
                };
                let _ = reply.set(result.clone());
                front.inner.set.told.notify_waiters();
                result
            };
            let ok = started.is_ok();
            let _ = done.send(started.map(|_| true));
            if ok {
                front.after_going_on(&project).await;
            }
        });
        answer
            .await
            .map_err(|_| Error::unavailable("the daemon was stopped as it was asked to start this again"))?
    }

    async fn after_going_on(&self, project: &str) {
        for one in self.beside_work() {
            one.goes_on(project.to_string()).await;
        }
        self.around_going_on(project, AROUND).await;
        let _ = self.gone_on(project).await;
    }

    /// Finishes what a daemon was in the middle of as it stopped, each project beside the others: a project being held
    /// is held, and one going on goes on. Asked as the daemon starts, once everything its conductors ask has been brought
    /// up.
    pub async fn finish_holds(&self) {
        self.quiet_in_time();
        let mut each = tokio::task::JoinSet::new();
        for (project, hold) in self.holds() {
            let front = self.front();
            each.spawn(async move {
                match hold.stands {
                    Stands::Holding => front.end_in_hand(&project, false).await,
                    Stands::GoingOn => front.after_going_on(&project).await,
                    Stands::Held => {}
                }
            });
        }
        while each.join_next().await.is_some() {}
    }

    /// Refuses where `project`'s work cannot be held by itself.
    pub async fn can_be_held(&self, project: &str) -> Result<()> {
        self.holds_by_itself(project).await.map(drop)
    }

    /// The conductor of `project` and of nothing else.
    async fn holds_by_itself(&self, project: &str) -> Result<Engine> {
        let one = self.of(Some(project)).await?;
        if one.inner.project.as_deref() != Some(project) {
            return Err(Error::conflict(format!(
                "the work of `{project}` cannot be stopped by itself: the project is from before each had a journal of \
                 its own, and its work is run with the factory's. Give it one first, with the factory stopped (`{} apart`)",
                brand::CLI
            )));
        }
        Ok(one)
    }

    /// Has nothing new begin for `project` from here on: its row and its event in one write, and what works beside the
    /// conductor told. What it changed: begun (`true`), terminate written over a safe stop (`false`), or nothing.
    async fn begin_hold(&self, project: &str, hold: Hold) -> Result<Option<bool>> {
        let one = self.holds_by_itself(project).await?;
        let data = |hold: &Hold| json!({ "until": hold.until, "how": hold.how });
        match self.hold_of(project) {
            // Only where the daemon is being stopped as it waited ([`Engine::hold`]).
            Some(was) if was.stands == Stands::GoingOn => {
                return Err(Error::unavailable(format!(
                    "the work of `{project}` was being started again as the daemon stopped, and is not stopped: \
                     stop it again once the daemon is started"
                )));
            }
            Some(was)
                if was.stands == Stands::Holding && was.how == How::Safe && hold.how == How::Terminate =>
            {
                let now = Hold { stands: Stands::Holding, how: How::Terminate, ..hold };
                one.keep_hold(&now, "project.holding", data(&now)).await?;
                return Ok(Some(false));
            }
            Some(_) => return Ok(None),
            None => {}
        }
        one.keep_hold(&hold, "project.holding", data(&hold)).await?;
        for beside in self.beside_work() {
            beside.stopping(project.to_string());
        }
        Ok(Some(true))
    }

    /// Writes how far a hold has come, and says it, in one write.
    async fn keep_hold(&self, hold: &Hold, topic: &'static str, data: Value) -> Result<()> {
        self.keep_hold_with(hold, topic, data, None).await
    }

    /// The same, with the spans its work was held kept anew in the same write ([`crate::heldtime`]).
    async fn keep_hold_with(
        &self,
        hold: &Hold,
        topic: &'static str,
        mut data: Value,
        spans: Option<Value>,
    ) -> Result<()> {
        data["project"] = json!(self.inner.project);
        data["by"] = json!(hold.by);
        data["by_name"] = json!(hold.by_name);
        if let Some(through) = &hold.through {
            data["through"] = json!(through);
        }
        if data["until"].is_null() {
            data.as_object_mut().map(|data| data.remove("until"));
        }
        let (one, hold) = (self.clone(), hold.clone());
        self.inner
            .own
            .write(move |writing| {
                writing.keep(KEPT.0, KEPT.1, &json!(hold))?;
                if let Some(spans) = &spans {
                    writing.keep(crate::heldtime::SPANS.0, crate::heldtime::SPANS.1, spans)?;
                }
                let source = Source::actor(hold.by.clone());
                writing.once_kept(move || one.take_hold(Some(hold)));
                writing.say(topic, source, data)
            })
            .await?;
        Ok(())
    }

    /// Does what each instance of `project` says it does as its project's work is held (`held` of its behaviour's
    /// meta), each beside the others, for at most `within` altogether: how many did not come to their end.
    async fn around_hold(&self, project: &str, within: std::time::Duration) -> usize {
        let Some(one) = self.inner.set.of(project) else { return 0 };
        one.around(within, |shape| &shape.on_held, "held").await
    }

    /// The same as it goes on (`goes_on`).
    async fn around_going_on(&self, project: &str, within: std::time::Duration) -> usize {
        let Some(one) = self.inner.set.of(project) else { return 0 };
        one.around(within, |shape| &shape.on_goes_on, "goes_on").await
    }

    async fn around(
        &self,
        within: std::time::Duration,
        list: impl Fn(&runs::model::Shape) -> &Vec<runs::model::Hook>,
        called: &'static str,
    ) -> usize {
        let lives: Vec<_> = self.inner.live.lock().expect("engine lock").values().cloned().collect();
        let mut doing = tokio::task::JoinSet::new();
        for live in lives.into_iter().filter(|live| !list(&live.shape()).is_empty()) {
            let (engine, hooks) = (self.clone(), list(&live.shape()).clone());
            doing.spawn(async move { crate::run::run_alone(&engine, &live, called, &hooks).await });
        }
        let out = self.journal().clock().sleep(within);
        tokio::pin!(out);
        loop {
            tokio::select! {
                done = doing.join_next() => if done.is_none() { return 0 },
                () = &mut out => {
                    let left = doing.len();
                    doing.abort_all();
                    return left;
                }
            }
        }
    }

    /// A step that is let finish where its project is held meanwhile. `said` where the step says so itself; otherwise
    /// only until its action has kept a place to be taken up from ([`Engine::placed`]).
    pub(crate) fn finishes(&self, run: &str, step: &str, said: bool) -> Finishes {
        let holding = &self.inner.holding;
        let nth = holding.next.fetch_add(1, Ordering::SeqCst);
        let one = Finishing { run: run.to_string(), step: step.to_string(), said };
        holding.finishing.lock().expect("holding lock").insert(nth, one);
        Finishes { engine: self.clone(), nth }
    }

    /// The action of this step has kept a place: cut, it is taken up from there.
    pub(crate) fn placed(&self, run: &str, step: &str) {
        let holding = &self.inner.holding;
        let mut finishing = holding.finishing.lock().expect("holding lock");
        finishing.retain(|_, one| one.said || one.run != run || one.step != step);
        drop(finishing);
        holding.told.notify_waiters();
    }

    /// The steps of `project` that are let finish, each as a run and the step's name.
    pub fn finishing_of(&self, project: &str) -> Vec<(String, String)> {
        let Some(one) = self.inner.set.of(project) else { return Vec::new() };
        let finishing = one.inner.holding.finishing.lock().expect("holding lock");
        finishing.values().map(|one| (one.run.clone(), one.step.clone())).collect()
    }

    /// Waits until no step of `project` is to be let finish.
    async fn finished_of(&self, project: &str) {
        let Some(one) = self.inner.set.of(project) else { return };
        loop {
            let told = one.inner.holding.told.notified();
            tokio::pin!(told);
            told.as_mut().enable();
            if self.finishing_of(project).is_empty() || one.is_halting() {
                return;
            }
            told.await;
        }
    }

    /// Halts the conductor of `project`, whose hold was begun, and waits until nothing it started is about: what was in
    /// progress stays marked so.
    async fn halt_held(&self, project: &str) {
        let Some(one) = self.inner.set.of(project) else { return };
        one.stand(standing::HELD);
        one.halt_own();
        self.halted_one(project).await;
    }

    /// The steps of `project` that were under way as it was halted.
    pub async fn in_hand_of(&self, project: &str) -> Result<Vec<InHand>> {
        let Some(one) = self.inner.set.of(project) else { return Ok(Vec::new()) };
        let mut all = Vec::new();
        for run in one.inner.store.unfinished_runs().await? {
            let Some(run) = one.inner.store.run(&run.id).await? else { continue };
            let under_way = run.steps.into_iter().filter(|step| step.status == StepStatus::Running);
            all.extend(under_way.map(|step| InHand { run: step.run, step: step.step, saved: step.saved }));
        }
        Ok(all)
    }

    /// Writes anew what a step of `project` is taken up from, where what it had kept is gone with its program.
    pub async fn take_up_from(&self, project: &str, of: &InHand, saved: Value) -> Result<()> {
        let Some(one) = self.inner.set.of(project) else { return Ok(()) };
        one.inner.store.save_checkpoint(&of.run, &of.step, saved).await
    }

    /// Says that `project`'s work is held: nothing of it is at work, `ended` being what was cut, in words.
    async fn held(&self, project: &str, ended: Vec<String>) -> Result<()> {
        let (Some(one), Some(hold)) = (self.inner.set.of(project), self.hold_of(project)) else {
            return Ok(());
        };
        let hold = Hold { stands: Stands::Held, ..hold };
        one.keep_hold(&hold, "project.held", json!({ "until": hold.until, "ended": ended })).await
    }

    /// Writes that this project's work goes on, for `by`, as an actor and by name.
    async fn going_on(&self, was: &Hold, by: (&str, &str)) -> Result<Hold> {
        let (since, cut) = (was.since, was.stands == Stands::Held);
        let hold = Hold {
            stands: Stands::GoingOn,
            by: by.0.into(),
            by_name: by.1.into(),
            until: None,
            ..was.clone()
        };
        let now = self.journal().now_ms();
        let data = json!({ "held_ms": now - since, "cut": cut });
        let spans = self.spans_with(since, now).await;
        self.keep_hold_with(&hold, "project.going_on", data, Some(spans)).await?;
        Ok(hold)
    }

    async fn start_failed(&self, project: &str, mut was: Hold, going: Hold, error: Error) -> Error {
        let mut why = Error::unavailable(format!(
            "Could not start `{project}`: {}. Please press Start again.",
            error.message
        ));
        let Some(one) = self.inner.set.of(project) else { return why };
        // A start during a stop interrupted it before the work beside
        // the conductor had been ended. Finish that stop as well.
        if was.stands == Stands::Holding {
            for beside in self.beside_work() {
                beside.ended(project.to_string()).await;
            }
            was.stands = Stands::Held;
        }
        // The row belongs to whoever stopped it, the event to whoever tried to start it.
        let data =
            json!({ "project": project, "by": going.by, "by_name": going.by_name, "error": why.message });
        let (held, restored) = (one.clone(), was.clone());
        let written = one
            .inner
            .own
            .write(move |writing| {
                writing.keep(KEPT.0, KEPT.1, &json!(restored))?;
                writing.once_kept(move || held.take_hold(Some(restored)));
                writing.say("project.start_failed", Source::actor(going.by), data)
            })
            .await;
        if let Err(write) = written {
            one.take_hold(Some(was));
            why.message.push_str(&format!(
                " The stop could not be saved ({}). Restarting the daemon will resume the project.",
                write.message
            ));
        }
        why
    }

    /// Starts the conductor of `project`, whose work goes on, on what it left, as a start of the daemon would: halted
    /// first where it was still being stopped, which cuts nothing beside it. How many instances it brought back.
    async fn started_again(&self, project: &str) -> Result<usize> {
        let Some(one) = self.inner.set.of(project) else { return Ok(0) };
        if one.stands() != standing::HELD {
            self.halt_held(project).await;
        }
        self.start_one(project).await
    }

    /// What `project` was owed as it went on has been done: nothing more is kept of its hold.
    async fn gone_on(&self, project: &str) -> Result<()> {
        let Some(one) = self.inner.set.of(project) else { return Ok(()) };
        let own = one.inner.own.clone();
        let project = project.to_string();
        own.write(move |writing| {
            // Only the write that removes the pending start can announce its completion.
            let hold = writing.kept(KEPT.0, KEPT.1)?.and_then(|row| serde_json::from_value::<Hold>(row).ok());
            let Some(hold) = hold.filter(|hold| hold.stands == Stands::GoingOn) else {
                return Ok(());
            };
            let data = json!({ "project": project, "by": hold.by, "by_name": hold.by_name });
            writing.forget(KEPT.0, KEPT.1)?;
            writing.once_kept(move || one.take_hold(None));
            writing.say("project.back_on", Source::actor(hold.by), data)?;
            Ok(())
        })
        .await?;
        Ok(())
    }
}
