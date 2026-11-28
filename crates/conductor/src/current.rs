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
//! **The look below, which brings nothing.** A text's child that shipped
//! was brought, once its parent's steps settled, to the text the tree
//! above it was held to. A child runs the behaviour it was started with,
//! which nothing moves, so nothing is looked at below a parent now; the
//! note that a look is owed is still kept with what is taken and taken
//! off once the steps settle, as it always was, so that a factory from
//! before is left with none owed.

use std::sync::Arc;
use std::sync::atomic::Ordering;

use kernel::{Error, Principal, Result};
use serde::Serialize;

use runs::{Below, InstanceInfo, InstanceStatus, Say, Taken};

use crate::engine::{Applied, Apply, Engine, Live};

/// An instance as it is shown: with the version of the behaviour it
/// runs, where it runs one.
#[derive(Clone, Debug, Serialize)]
pub struct Shown {
    #[serde(flatten)]
    pub instance: InstanceInfo,
    pub version: Option<String>,
}

impl Live {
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
    pub fn shown(&self, instances: Vec<InstanceInfo>) -> Vec<Shown> {
        let version = |instance: &InstanceInfo| {
            behaviour::of_source(&instance.source).map(|(_, version)| version.to_string())
        };
        instances.into_iter().map(|instance| Shown { version: version(&instance), instance }).collect()
    }

    /// One instance as it is shown.
    pub fn shown_one(&self, instance: InstanceInfo) -> Shown {
        self.shown(vec![instance]).remove(0)
    }

    /// After the steps of an apply that somebody asked for have settled:
    /// takes off the note that a look below is owed, which brings nothing
    /// now ([`crate::current`]).
    ///
    /// The note is kept with the text, from the write that took it
    /// (`owes`, `below`): a conductor stopped before then takes it off
    /// when it is started, as the steps it takes up settle or, where they
    /// had, at once (`Engine::resume`). A text taken before it is over,
    /// whoever gives it, keeps it owed (`take_owing`), and it is taken off
    /// once that text's steps have settled: so this one does not.
    pub(crate) async fn look_below(&self, live: &Arc<Live>) {
        if let Some(asked) = live.takes_look() {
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
        let written = self.inner.store.update_instance_definition(&live.id, taken, now, says).await?;
        if written.is_some_and(Below::owed) {
            live.looks.0.fetch_add(1, Ordering::SeqCst);
        }
        Ok(written)
    }

    /// Applies the live instance `id` again as it is: the text now there
    /// for its blueprint, with the params, the key and the place it has,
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
        self.apply_again_taking(id, by, force, take).await
    }

    /// The same, as `apply_again` does.
    async fn apply_again_taking(&self, id: &str, by: Principal, force: bool, take: bool) -> Result<Applied> {
        // Before anything is said of the instance: it needs what applying needs.
        by.require("blueprints:run")?;
        // Noted before it is read: what is asked is what it has, and it
        // may be given something else before this has its turn.
        let at = crate::update::mark();
        let instance = self.instance(id).await?;
        // Applied again by the conductor that keeps it.
        let conductor = self.of(instance.project.as_deref()).await?;
        if !Arc::ptr_eq(&conductor.inner, &self.inner) {
            return Box::pin(conductor.apply_again_taking(id, by, force, take)).await;
        }
        let (mut name, key) = (instance.blueprint.clone(), instance.key.clone());
        if take && let Some((bare, _)) = behaviour::of_source(&instance.source) {
            name = bare.to_string();
        }
        if !instance.status.is_live() {
            let was = match instance.status {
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
        if let Some(there) = self.source_named(&name, instance.project.as_deref()).await
            && let Ok(blueprint) = self.check_own(&there)
            && let Err(wrong) = blueprint.resolve_params(&instance.params)
        {
            return Err(Error::invalid(format!(
                "`{key}` cannot be applied again with the params it was started with: {wrong}. Nothing \
                 was changed. Stop it and let what started it start it again."
            )));
        }
        let request = Apply {
            blueprint: name,
            source: None,
            params: instance.params,
            key: Some(instance.key),
            parent: instance.parent,
            target: instance.target,
            project: instance.project,
            principal: by,
            force,
            labels: instance.labels,
            environment: (!instance.environment.is_empty()).then_some(instance.environment),
        };
        self.apply_read(request, Some(at)).await
    }
}

impl Engine {
    /// Which blueprints are in use where: each project, with the name of
    /// each blueprint that has an instance alive there, at any depth. Asked
    /// of the instances as they are, so it is as true with ten thousand of
    /// them as with ten.
    pub async fn in_use(&self) -> Result<Vec<(String, String)>> {
        crate::routed::in_use(self).await
    }
}
