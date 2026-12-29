//! The authority and text an unfinished handler takes up together.
use super::{Arc, Handler, Principal, Shape};
pub(super) type Began = (Arc<Shape>, Principal, Option<String>);
impl Handler {
    /// The text a run of this handler began with and the authority that
    /// text had, when it is not the one in force: the instance took
    /// another text where it was while the run was under way, and the
    /// conductor was then stopped. The run is finished as it began.
    pub(super) async fn began_with(&self, revision: &str) -> Option<Began> {
        let meta = self.live.meta();
        if revision == meta.revision {
            return None;
        }
        let versions = self.engine.inner.store.versions(&self.live.id, 1000).await.ok()?;
        let version = versions.into_iter().find(|version| version.revision == revision)?;
        // But a behaviour that took the place of the text goes on with
        // what the text's run had done, under its steps' names.
        let asked = self.live.shape().flow.asked.is_some();
        if asked && behaviour::of_source(&version.source).is_none() {
            return None;
        }
        let shape = self.engine.compile(&meta.behaviour, &version.source, meta.project.as_deref()).ok()?;
        // Only if that text still has this handler; otherwise it is the
        // text in force that finishes it.
        shape.triggers.iter().any(|trigger| trigger.name == self.trigger.name).then(|| {
            match version.principal {
                Some(by) => (shape, by, version.shipped_only),
                None => (shape, self.principal.clone(), self.restriction.clone()),
            }
        })
    }
}
