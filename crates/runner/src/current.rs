//! Which definition an instance runs, and how it comes to run another.
//!
//! An instance keeps the behaviour and version it was applied with. A
//! later version of the behaviour does not move it: it did not ask.
//! Whoever is shown an instance is shown that version ([`Shown`]).
//!
//! **Done, by hand, or by a `start`.** One instance can be applied again
//! as it is, with the params, the key and the place it has
//! ([`Engine::apply_again`]), and a decision that starts a child that is
//! there applies it too. Both are applies like any other and go by the
//! rule ([`crate::update`]): the instance is carried over where its
//! behaviour says so (`Meta.carried`), or has its steps run again.
//!
//! **The look below.** Once an apply that somebody asked for has left an
//! instance as asked, what is below it is looked at once its steps settle
//! (a note kept with what it took, so that a conductor stopped first looks
//! as it starts). A child runs the behaviour it was started with, which
//! nothing here moves, so the look finds nothing to bring; the note is
//! kept and taken off as it always was, for a factory from before.

use crate::update::Again;
use std::sync::Arc;
use std::sync::atomic::Ordering;

use kernel::{Error, Principal, Result};
use serde::Serialize;
use serde_json::json;
use tokio::sync::OwnedMutexGuard;

use kernel::BoxFut;
use runs::Shape;
use runs::{Below, Definition, InstanceStatus, ProcessFilter, ProcessInfo, Say, Taken, to_say};

use crate::engine::{Applied, Apply, Engine, Live};
use crate::trigger;
use crate::whole::Whole;

/// An instance as it is shown: with the version of the behaviour it
/// runs, where it runs one.
#[derive(Clone, Debug, Serialize)]
pub struct Shown {
    #[serde(flatten)]
    pub instance: ProcessInfo,
    pub version: Option<String>,
    /// Its labels: its blueprint's, with what a person added and without
    /// what they took ([`Engine::labels_of`]).
    pub labels: Vec<String>,
    /// What it is called where a person sees it: what its blueprint says
    /// its processes are called, filled from its settings, else its
    /// blueprint and its key ([`Engine::process_name_of`]).
    pub process_name: String,
}

impl Live {
    /// The text in force and the authority it was applied with, read
    /// together: what starts work takes both from here, so that no text is
    /// ever run with the authority of whoever applied another.
    pub fn acting(&self) -> (Arc<Shape>, Principal) {
        let (shape, principal, _) = self.listening_as();
        (shape, principal)
    }

    /// A retiring handler keeps the restriction of its own holder. The
    /// text is read while the authority is held, so the two are one moment's.
    pub fn listening_as(&self) -> (Arc<Shape>, Principal, Option<String>) {
        let meta = self.meta.lock().expect("live lock");
        (self.shape(), meta.principal.clone(), meta.labels.get(Engine::SHIPPED_ONLY).cloned())
    }

    /// Notes that what is under it is to be looked at once the steps of
    /// this generation have settled, because somebody asked
    /// ([`crate::current`]). Kept as the generation and one more: an
    /// instance in hand begins at none, which is no note.
    pub(crate) fn owes_look(&self, generation: u64) {
        self.look_below.store(generation + 1, Ordering::SeqCst);
    }

    /// Takes that note, where it is this generation's, once: with how
    /// many texts it had taken owing a look by then.
    pub(crate) fn takes_look(&self) -> Option<u64> {
        let owed = self.generation.load(Ordering::SeqCst) + 1;
        let taken = self.look_below.compare_exchange(owed, 0, Ordering::SeqCst, Ordering::SeqCst);
        taken.ok().map(|_| self.looks.0.load(Ordering::SeqCst))
    }
}

impl Engine {
    /// The instances as they are shown: each with the version of the
    /// behaviour it runs.
    pub fn shown(&self, processes: Vec<ProcessInfo>) -> Vec<Shown> {
        let version = |process: &ProcessInfo| {
            behaviour::of_source(&process.source).map(|(_, version)| version.to_string())
        };
        processes
            .into_iter()
            .map(|process| Shown {
                version: version(&process),
                labels: self.labels_of(&process),
                process_name: self.process_name_of(&process),
                instance: process,
            })
            .collect()
    }

    /// One instance as it is shown.
    pub fn shown_one(&self, process: ProcessInfo) -> Shown {
        self.shown(vec![process]).remove(0)
    }

    /// Looks at every live instance below `root` and brings each that is
    /// behind to the text now there, when that can be done with nothing
    /// run again. `by` is whoever asked for `root` to be applied.
    pub(crate) async fn bring_below(&self, root: &str, by: &Principal) {
        let mut parents = vec![root.to_string()];
        while let Some(parent) = parents.pop() {
            let filter =
                ProcessFilter { parent: Some(parent), live_only: true, limit: 100_000, ..Default::default() };
            for child in self.inner.store.processes(filter).await.unwrap_or_default() {
                let id = child.id.clone();
                // One whose steps run again has what is under it looked at
                // once they settle, and not now: what they call and start
                // is brought by them first.
                if !self.bring(child, by).await {
                    parents.push(id);
                }
            }
        }
    }

    /// After the steps of an apply that somebody asked for have settled:
    /// looks below, as whoever that was.
    ///
    /// That it is owed is kept with the text, from the write that took
    /// it (`owes`, `below`), and the note is taken off when the look is
    /// done: a conductor stopped before then looks when it is started,
    /// as the steps it takes up settle or, where they had, at once
    /// (`Engine::resume`). The look is the same done twice. A text taken
    /// before it is over, whoever gives it, keeps it owed (`take_owing`), and
    /// it is done again once that text's steps have settled: so this one
    /// does not take the note off.
    pub(crate) async fn look_below(&self, live: &Arc<Live>) {
        if let Some(asked) = live.takes_look() {
            let holder = self.recorded_now(&live.meta().principal);
            self.bring_below(&live.id, &holder).await;
            let _turn = live.looks.1.lock().await;
            if live.looks.0.load(Ordering::SeqCst) == asked {
                let _ = self.inner.store.looked_below(&live.id).await;
            }
        }
    }

    /// Writes the text `live` takes, which says whether what is under it
    /// is owed a look from there: nothing where it was not written. In
    /// the turn a look takes its note off in, and counted where a look is
    /// owed, so that one under way does not take off what this kept.
    pub(crate) async fn take_owing(
        &self,
        live: &Live,
        taken: Taken,
        says: Vec<Say>,
    ) -> Result<Option<Below>> {
        let _turn = live.looks.1.lock().await;
        let now = self.inner.own.now_ms();
        let written = self.inner.store.update_process_definition(&live.id, taken, now, says).await?;
        if written.is_some_and(Below::owed) {
            live.looks.0.fetch_add(1, Ordering::SeqCst);
        }
        Ok(written)
    }

    /// For the look below a parent: what `instance` would be brought to,
    /// which is nothing, since a behaviour's instance runs the version it
    /// was started with until it is itself applied again. Whether its
    /// steps were run again.
    fn bring<'a>(&'a self, process: ProcessInfo, by: &'a Principal) -> BoxFut<'a, bool> {
        let _ = (process, by);
        Box::pin(async { false })
    }

    /// Gives `instance` the text `definition` where it is, as whoever the
    /// definition says applied it: nothing is run again and its state is
    /// kept. Called where nobody else is applying over it, by what has
    /// found that the text begins as its own does and that whoever asks
    /// may apply it ([`Engine::reapply`]). `during` is the place of the
    /// event that brought the asking about, if one did: what the text adds
    /// hears from there.
    ///
    /// Whole or not at all, whoever is waiting ([`Whole`]): `turn` is the
    /// instance's turn at being applied over, which goes with the work
    /// and is given back when the text is taken, or was refused.
    pub(crate) fn take_in_place(
        &self,
        live: &Arc<Live>,
        process: ProcessInfo,
        shape: Arc<Shape>,
        definition: Definition,
        during: Option<u64>,
        turn: OwnedMutexGuard<()>,
    ) -> Whole<(Result<()>, OwnedMutexGuard<()>), Engine> {
        let (engine, live) = (self.clone(), live.clone());
        Whole::of(self, async move {
            (engine.take_where_it_is(&live, process, shape, definition, during).await, turn)
        })
    }

    async fn take_where_it_is(
        &self,
        live: &Arc<Live>,
        process: ProcessInfo,
        shape: Arc<Shape>,
        definition: Definition,
        during: Option<u64>,
    ) -> Result<()> {
        let now = self.inner.own.now_ms();
        // The text is written as taken and said to be, as one write.
        let said = json!({
            "blueprint": process.behaviour,
            "revision": definition.revision,
            "from": process.revision,
            "in_place": true,
        });
        let says = vec![to_say("instance.updated", self.source_taking(live, &definition), said)];
        // What is said once that is said is the taken text's to hear. So
        // where a handler the text brings begins is taken before the
        // write and written with it, and the handlers there are are told
        // to take no more before it: what comes to one from here on has
        // no run and waits for the handler that follows it. Told after
        // the write, with other things asked of the database first, one
        // went on to handle in the text from before what whoever heard
        // `instance.updated` said next.
        let from = trigger::begins(self, during).await;
        let places = trigger::places_from(self, live, &shape, &from).await;
        trigger::retire(live);
        let taken = self.inner.store.take_text(&process.id, definition.clone(), places, now, says).await;
        if let Err(refused) = taken {
            // Nothing of it was changed: it listens again as it was.
            trigger::rearm(self, live, None).await;
            return Err(refused);
        }
        // A text it was waiting to be carried over to is called off: this
        // is the later asking, and the one that stands. What it was to be
        // carried over to went in the write, and what waits in hand to
        // carry it is let go of here, before anybody else has the
        // instance's turn: left waiting, the earlier text landed after
        // this one, when its handlers were next between runs.
        if let Some(waiting) = live.carrying.lock().expect("live lock").waiting.take() {
            waiting.cancel.cancel();
        }
        live.redefine(shape, definition, None);
        trigger::rearm(self, live, Some(from)).await;
        Ok(())
    }

    /// Applies the live instance `id` again as it is: the text now there
    /// for its behaviour, with the params, the key and the place it has,
    /// for `by`. An apply like any other, by the one rule
    /// ([`crate::update`]): it is carried over, takes the text where it
    /// is, or has its steps run again.
    ///
    /// With `take`, it is applied by what its behaviour's name finds now
    /// for its project, and not the version it runs: a project's own
    /// loaded since, the factory's, or what ships once a project's own is
    /// taken away. What is below it keeps what it runs, and is applied
    /// again on its own to take it.
    pub async fn apply_again(&self, id: &str, by: Principal, force: bool, take: bool) -> Result<Applied> {
        self.again(id, by, (force, take), kernel::Fields::new(), None, Again::Factory).await
    }

    /// Applies an instance again for an authenticated caller, overriding
    /// only the settings in `changed`. Only this path can surrender a loan
    /// on the caller's authority. For a refresh as the recorded holder
    /// use [`Self::apply_again`], even when forcing the steps to run.
    pub async fn apply_again_by_caller(
        &self,
        id: &str,
        by: Principal,
        (force, take): (bool, bool),
        changed: kernel::Fields,
    ) -> Result<Applied> {
        self.again(id, by, (force, take), changed, None, Again::Caller).await
    }

    /// Applies the live instance `id` again as it is, for `by`, with the
    /// text `source` names (`behaviour:<name>@<version>`) and no other: a
    /// take somebody approved of that version, which a version loaded in
    /// the meantime is not to stand in for.
    pub async fn apply_again_to(&self, id: &str, by: Principal, source: String) -> Result<Applied> {
        self.again(id, by, (false, true), kernel::Fields::new(), Some(source), Again::Factory).await
    }

    async fn again(
        &self,
        id: &str,
        by: Principal,
        (force, take): (bool, bool),
        changed: kernel::Fields,
        source: Option<String>,
        origin: Again,
    ) -> Result<Applied> {
        let by = by.for_later();
        // Noted before it is read: what is asked is what it has, and it
        // may be given something else before this has its turn.
        let at = crate::update::mark();
        let process = self.process_for(id, &by).await?;
        self.may_apply_params(&by, &process.params)?;
        self.may_apply_params(&by, &changed)?;
        by.require_applying()?;
        // Applied again by the conductor that keeps it.
        let conductor = self.of(process.project.as_deref()).await?;
        if !Arc::ptr_eq(&conductor.inner, &self.inner) {
            return Box::pin(conductor.again(id, by, (force, take), changed, source, origin)).await;
        }
        let (mut name, key) = (process.behaviour.clone(), process.key.clone());
        if take && let Some((bare, _)) = behaviour::of_source(&process.source) {
            name = bare.to_string();
        }
        by.require_apply(&name)?;
        if !process.status.is_live() {
            let was = match process.status {
                InstanceStatus::Done => "has finished",
                InstanceStatus::Failed => "has failed",
                _ => "was stopped",
            };
            return Err(Error::conflict(format!(
                "`{key}` {was}, so there is nothing running to apply `{name}` over. Apply `{name}` to start it."
            )));
        }
        // Said here, where it can be said what to do about it: it was
        // started with params that only what started it knows how to give.
        let there = match &source {
            Some(pinned) => Some(pinned.clone()),
            None => self.source_named(&name, process.project.as_deref()).await,
        };
        if let Some(there) = there
            && let Ok(shape) = self.check_own(&there)
            && let Err(wrong) = shape.resolve_params(&process.params)
        {
            return Err(Error::invalid(format!(
                "`{key}` cannot be applied again with the params it was started with: {wrong}. Nothing \
                 was changed. Stop it and let what started it start it again."
            )));
        }
        let mut labels = process.labels;
        if origin == Again::Caller && force && by.can("blueprints:run") {
            labels.remove(Self::SHIPPED_ONLY);
        }
        // Settings somebody changes of what another started are their word, and no longer that one's.
        if process.parent.is_some()
            && changed.iter().any(|(name, value)| process.params.get(name) != Some(value))
        {
            labels.insert(crate::declared::BY_HAND.into(), "changed".into());
        }
        let mut params = process.params;
        params.extend(changed);
        let request = Apply {
            supervisor: None,
            behaviour: name,
            source,
            params,
            key: Some(process.key),
            parent: process.parent,
            target: process.target,
            project: process.project,
            principal: by,
            force,
            labels,
            environment: (!process.environment.is_empty()).then_some(process.environment),
        };
        self.apply_read(request, Some((at, origin))).await
    }
}

impl Engine {
    /// Which behaviours are in use where: each project, with the name of
    /// each behaviour that has an instance alive there, at any depth. Asked
    /// of the instances as they are, so it is as true with ten thousand of
    /// them as with ten.
    pub async fn in_use(&self) -> Result<Vec<(String, String)>> {
        crate::routed::in_use(self).await
    }
}
