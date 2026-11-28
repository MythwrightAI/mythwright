//! What a conductor does as it starts with what a program that ran texts
//! left alive, once: an instance of a text that ships and that a behaviour
//! took the place of is carried over to it where it is (its key, parent,
//! children, params, what it keeps and its handlers' places), what its
//! runs had done taken up by the behaviour under the text's steps' names
//! (`crate::asked`); and a project's own text that is no longer run hands
//! what it started up to the top and ends. A comparison's runs as asked.

use kernel::{Result, Source};
use runs::{Definition, InstanceFilter, InstanceInfo, to_say};
use serde_json::json;

use crate::engine::Engine;

impl Engine {
    pub(crate) async fn carry_to_behaviours(&self) -> Result<()> {
        let live = InstanceFilter { live_only: true, limit: 100_000, ..Default::default() };
        let instances = self.inner.store.instances(live.clone()).await?;
        for info in &instances {
            self.carry_one(info).await?;
        }
        let library = &self.inner.library;
        let retired = instances.iter().filter(|one| {
            one.parent.is_none()
                && behaviour::of_source(&one.source).is_none()
                && library.retired(&one.blueprint, one.project.as_deref())
        });
        let retired: Vec<InstanceInfo> = retired.cloned().collect();
        if retired.is_empty() {
            return Ok(());
        }
        let now = self.inner.own.now_ms();
        for wrapper in retired {
            let below = InstanceFilter { parent: Some(wrapper.id.clone()), ..live.clone() };
            let children = self.inner.store.instances(below).await?;
            let up = children.iter().map(|child| {
                let key =
                    behaviour::split(&child.blueprint).map_or(child.blueprint.as_str(), |(name, _)| name);
                (child.id.clone(), key.to_string())
            });
            let note = format!(
                "`{}` is no longer run: what it started goes on as the project's own",
                wrapper.blueprint
            );
            let said = json!({ "blueprint": wrapper.blueprint, "why": "retired" });
            let over = json!({ "status": "stopped", "key": wrapper.key });
            let says = vec![
                to_say("instance.stopped", Source::instance(&wrapper.id), said),
                to_say("instance.finished", Source::instance(&wrapper.id), over),
            ];
            self.inner.store.hand_up(&wrapper.id, up.collect(), note, now, says).await?;
        }
        Ok(())
    }

    /// Whether `info` runs a text that ships under a name no behaviour
    /// has: one that what took the place of what started it does itself.
    pub(crate) fn folded(&self, info: &InstanceInfo) -> bool {
        let (name, project) = (info.blueprint.as_str(), info.project.as_deref());
        // What a race was asked to run, it runs.
        self.inner.behaviours.get().is_some()
            && behaviour::of_source(&info.source).is_none()
            && !info.labels.contains_key(kernel::compared::COMPARED)
            && !self.inner.library.is_own(name, project)
            && texts::library::is_standard(name)
            && self.behaviour_source(name).is_none()
    }

    async fn carry_one(&self, info: &InstanceInfo) -> Result<()> {
        let (name, project) = (info.blueprint.as_str(), info.project.as_deref());
        let compared = info.labels.contains_key(kernel::compared::COMPARED);
        // What ships with the program; a package's texts are its own, kept
        // by their versions for what was applied with them.
        if compared
            || !texts::library::is_standard(name)
            || behaviour::of_source(&info.source).is_some()
            || self.inner.library.is_own(name, project)
        {
            return Ok(());
        }
        let Some(source) = self.behaviour_source(name) else { return Ok(()) };
        let Some((behaviour, version)) = behaviour::of_source(&source) else { return Ok(()) };
        let named = behaviour::named(behaviour, version);
        let definition = Definition {
            revision: blueprint::revision(&source),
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
        let says = vec![to_say("instance.updated", Source::instance(&info.id), said)];
        let now = self.inner.own.now_ms();
        self.inner.store.carry_to_behaviour(&info.id, &named, definition, now, says).await
    }
}
