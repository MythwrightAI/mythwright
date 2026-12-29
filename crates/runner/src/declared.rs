//! What a blueprint that ships may say by its own word, whoever applied it
//! (proposed decision 0060): the topics its meta declares (`says`), of its
//! own project, where another that ships and declares that it starts it
//! (`starts`) started it. Nothing else: every action it decides is asked of
//! its applier as it always was, and one somebody loaded, or a package
//! brings, gets nothing by what it declares.
//!
//! What is applied by hand is its applier's, and says what its applier may:
//! everything it is told is that one's word. So a part applied by itself
//! gets no voice by shipping, and neither does one whose settings somebody
//! changed where it runs ([`BY_HAND`]), until what started it starts it
//! again with its own.
//!
//! What ships is asked of what is found to run, and not of its name: a
//! text of one's own under a name that ships is the one that is found
//! first, and is not what ships ([`behaviour::Behaviours::ships`]).

use std::sync::Arc;

use behaviour::{Behaviour, Labels};
use kernel::{BoxFut, Fields, Result};
use runs::Shape;
use serde_json::Value;

use crate::engine::Engine;
use crate::run::RunCx;

/// Answers whose the things are that an event names by their ids: the
/// project of each, for what a step says of itself. The runner knows no
/// such thing, and is handed what does ([`Engine::set_whose_named`]).
pub type WhoseNamed = Arc<dyn Fn(Fields) -> BoxFut<'static, Result<Vec<String>>> + Send + Sync>;

/// The label of an instance whose settings are not the word of what ships
/// that started it: somebody changed them where it runs, a comparison did,
/// or what started it was no such part. Nobody can say it: a label of
/// somebody's own never begins so (`behaviour::labels::given`).
pub(crate) const BY_HAND: &str = "_by_hand";

/// Whether the names `declared` say `name`, whatever version it is asked at.
fn declares(declared: &[String], name: &str) -> bool {
    let bare = kernel::text::unversioned(name);
    declared.iter().any(|one| one == bare)
}

impl Engine {
    /// Installs what answers whose the things are that an event names,
    /// once, for every conductor of the factory. With nothing installed no
    /// part says anything by its own word.
    pub fn set_whose_named(&self, whose: WhoseNamed) {
        let _ = self.inner.set.whose_named.set(whose);
    }

    /// What ships at `version` of `name`; nothing, where what is found there is not the program's own.
    fn shipped(&self, name: &str, version: &str) -> Option<Arc<dyn Behaviour>> {
        let behaviours = self.inner.behaviours.get()?;
        behaviours.ships(name, version).then(|| behaviours.find(name, Some(version)).ok())?
    }

    fn shipped_as(&self, shape: &Shape) -> Option<Arc<dyn Behaviour>> {
        let asked = shape.flow.asked.as_ref()?;
        self.shipped(&asked.name, &asked.version)
    }

    /// Whether the instance `id` runs what ships and declares that it starts the blueprint `name`: as it is in hand,
    /// or as it was written down where it is taken up after what it started.
    async fn is_started_by(&self, id: &str, name: &str) -> bool {
        let found = match self.live(id) {
            Some(live) => self.shipped_as(&live.shape()),
            None => self.process(id).await.ok().and_then(|row| {
                let (name, version) = behaviour::of_source(&row.source)?;
                self.shipped(name, version)
            }),
        };
        found.is_some_and(|found| declares(&found.meta().starts, name))
    }

    /// Whether a step of `cx` may say `topic` with what it carries (`said`): whoever applied it may
    /// (`emit:<topic>`), or it is the part's own word. That is so where all of these hold, each asked as it is said:
    ///
    /// - what runs ships, and declares that very topic;
    /// - it was started by an instance of what ships, which declares that it starts it, with settings of its own;
    /// - it is in a project, and what it says names that project or none;
    /// - each thing it names by its id is that project's, or nobody's any more.
    pub(crate) async fn may_say(&self, cx: &RunCx, topic: &str, said: &Fields) -> Result<bool> {
        if cx.principal.can(&format!("emit:{topic}")) {
            return Ok(true);
        }
        let its = self.shipped_as(&cx.shape);
        let Some(its) = its.filter(|its| its.meta().says.iter().any(|one| one == topic)) else {
            return Ok(false);
        };
        let meta = cx.live.meta();
        // The run's own too: one begun on settings changed by hand goes on with them once they are put right.
        let by_hand = meta.labels.contains_key(BY_HAND) || cx.labels.contains_key(BY_HAND);
        let (Some(project), Some(parent), false) = (meta.project, meta.parent, by_hand) else {
            return Ok(false);
        };
        let own = match said.get("project") {
            None | Some(Value::Null) => true,
            Some(named) => named.as_str().is_some_and(|named| named.is_empty() || named == project),
        };
        if !own || !self.is_started_by(&parent, &its.meta().name).await {
            return Ok(false);
        }
        let Some(whose) = self.inner.set.whose_named.get() else { return Ok(false) };
        Ok(whose(said.clone()).await?.iter().all(|one| *one == project))
    }

    /// Marks in `labels`, which `name` is about to be started under by an instance running `shape` for `project`,
    /// whether its settings are that one's own word ([`BY_HAND`]): it ships and declares that it starts it, and no
    /// comparison handed other settings in their place (`changed`). Only what declares that it says something is
    /// marked, since nothing else reads it.
    pub(crate) fn mark_told(
        &self,
        (shape, name): (&Shape, &str),
        project: Option<&str>,
        changed: bool,
        labels: &mut Labels,
    ) {
        // Never the mark of what starts it, whose own settings they are not.
        labels.remove(BY_HAND);
        let own = !changed && self.shipped_as(shape).is_some_and(|its| declares(&its.meta().starts, name));
        if own {
            return;
        }
        let (bare, version) = match behaviour::split(name) {
            Some((bare, version)) => (bare, Some(version)),
            None => (name, None),
        };
        if self.behaviour_found(project, bare, version).is_ok_and(|found| !found.meta().says.is_empty()) {
            labels.insert(BY_HAND.into(), "started".into());
        }
    }
}
