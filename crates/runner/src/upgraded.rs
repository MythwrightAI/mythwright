//! What a conductor does as it starts with what a program that ran texts
//! left alive, once: an instance of a text that ships (or that a package
//! brought) and that a behaviour took the place of is carried over to it
//! where it is (its key, parent, children, params, what it keeps and its
//! handlers' places), what its runs had done taken up by the behaviour
//! under the text's steps' names (`crate::asked`); a project's own fleet
//! text hands what it started up to the top and ends; and any other text
//! is over (`Engine::folded`), as one that keeps nothing always was.
//!
//! None of it reads a text: what it goes by is the rows. An instance's
//! name is what its text was called (`std/review`), which a behaviour
//! that took its place is called too; its source either names a behaviour
//! or is a text; its key, parent, params, what it keeps and where its
//! handlers had got to are carried as they are.

use kernel::{Result, Source};
use runs::{Definition, ProcessFilter, ProcessInfo, to_say};
use serde_json::json;

use crate::engine::Engine;

/// What a project's own fleet text was called: the text a project from
/// before was set going by, which started the fleet that ships.
pub const FLEET: &str = "fleet";

impl Engine {
    pub(crate) async fn carry_to_behaviours(&self) -> Result<()> {
        let live = ProcessFilter { live_only: true, limit: 100_000, ..Default::default() };
        let processes = self.inner.store.processes(live.clone()).await?;
        for info in &processes {
            self.carry_one(info).await?;
        }
        // A project's own fleet text only ever started the fleet that
        // ships, which is the project's rows and its settings now.
        let retired = processes.iter().filter(|one| {
            one.parent.is_none()
                && one.project.is_some()
                && one.behaviour == FLEET
                && behaviour::of_source(&one.source).is_none()
        });
        let retired: Vec<ProcessInfo> = retired.cloned().collect();
        if retired.is_empty() {
            return Ok(());
        }
        let now = self.inner.own.now_ms();
        for wrapper in retired {
            let below = ProcessFilter { parent: Some(wrapper.id.clone()), ..live.clone() };
            let children = self.inner.store.processes(below).await?;
            let up = children.iter().map(|child| {
                let key =
                    behaviour::split(&child.behaviour).map_or(child.behaviour.as_str(), |(name, _)| name);
                (child.id.clone(), key.to_string())
            });
            let note = format!(
                "`{}` is no longer run: what it started goes on as the project's own",
                wrapper.behaviour
            );
            let said = json!({ "blueprint": wrapper.behaviour, "why": "retired" });
            let over = crate::supervised::said(
                json!({ "status": "stopped", "key": wrapper.key }),
                wrapper.supervisor,
            );
            let says = vec![
                to_say("instance.stopped", Source::process(&wrapper.id), said),
                to_say("instance.finished", Source::process(&wrapper.id), over),
            ];
            self.inner.store.hand_up(&wrapper.id, up.collect(), note, now, says).await?;
        }
        Ok(())
    }

    /// Whether `info` runs a text still, once what could be carried over
    /// was: one that ships under a name no behaviour has, which what took
    /// the place of what started it does itself, or any other, which this
    /// program does not run. It is over, as one that keeps nothing is.
    pub(crate) fn folded(&self, info: &ProcessInfo) -> bool {
        behaviour::of_source(&info.source).is_none()
    }

    async fn carry_one(&self, info: &ProcessInfo) -> Result<()> {
        let name = info.behaviour.as_str();
        // What ships with the program or a package is named in its place
        // (`std/review`, `<package>/<name>`); a project's own text has a name
        // of its own, which no behaviour is taken to stand in for.
        if behaviour::of_source(&info.source).is_some() || !name.contains('/') {
            return Ok(());
        }
        let Some(source) = self.behaviour_source(name) else { return Ok(()) };
        let Some((behaviour, version)) = behaviour::of_source(&source) else { return Ok(()) };
        let named = behaviour::named(behaviour, version);
        let definition = Definition {
            labels: None,
            revision: kernel::text::revision(&source),
            source: source.clone(),
            params: info.params.clone(),
            principal: None,
            state: None,
            before: None,
            heard: info.heard.clone(),
        };
        let said = json!({
            "blueprint": named, "revision": definition.revision, "from": info.revision,
            "in_place": true, "upgraded": true,
        });
        let says = vec![to_say("instance.updated", Source::process(&info.id), said)];
        let now = self.inner.own.now_ms();
        self.inner.store.carry_to_behaviour(&info.id, &named, definition, now, says).await
    }
}
