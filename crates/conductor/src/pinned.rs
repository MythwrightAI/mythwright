//! What ships, as a running tree reached it: the runner's side.
//!
//! What a tree is held to is kept by `texts` (`texts::pinned`, which says
//! what is pinned, when the pins move and where they are kept), one
//! keeper for each conductor. What is here is what the runner does around
//! that: which conductor keeps an instance is asked first, what is in
//! hand is what answers who is above whom, and what asks every conductor
//! or reads through what was vouched for is put together here.

use std::collections::{BTreeMap, HashSet};

use kernel::Result;
use runs::InstanceInfo;
use texts::pinned::Asked;
pub(crate) use texts::pinned::{Before, Pins};
pub use texts::pinned::{Moved, Reached};

use crate::engine::Engine;

/// The words an instance is given for a file it links.
pub struct Linked {
    pub text: String,
    /// Where `text` is what the instance's tree is held to and the file
    /// is another now: the one there now.
    pub there: Option<String>,
}

/// What the keeping of texts reads of a request to apply.
fn asked(request: &crate::Apply) -> Asked<'_> {
    Asked {
        blueprint: &request.blueprint,
        sourced: request.source.is_some(),
        key: request.key.as_deref(),
        parent: request.parent.as_deref(),
        project: request.project.as_deref(),
        take: request.take,
    }
}

impl Engine {
    pub(crate) async fn pins(&self, instance: &str) -> Option<Pins> {
        self.inner.texts.pins(instance).await
    }

    pub(crate) async fn put_pins(&self, instance: &str, pins: Option<Pins>) {
        self.inner.texts.put_pins(instance, pins).await
    }

    /// Keeps a text by its revision, once, with what this conductor
    /// keeps: where the trees it is kept for are.
    pub async fn keep_text(&self, revision: &str, source: &str) {
        self.inner.texts.keep_text(revision, source).await
    }

    pub async fn text_of(&self, revision: &str) -> Option<String> {
        self.inner.texts.text_of(revision).await
    }

    /// The text of `name` that calls itself `version`, of those the
    /// factory has, in any conductor's keeping ([`texts::Texts::text_at`]).
    pub async fn text_at(&self, name: &str, version: &str, project: Option<&str>) -> Result<String> {
        let every = self.every();
        let keepers: Vec<&texts::Texts> = every.iter().map(|one| &one.inner.texts).collect();
        self.inner.texts.text_at(&keepers, name, version, project).await
    }

    /// Pins `instance` to `reached` ([`texts::Texts::pin`]).
    pub(crate) async fn pin(
        &self,
        instance: &str,
        project: Option<&str>,
        reached: &[(String, String)],
        own: Option<&str>,
    ) {
        self.inner.texts.pin(instance, project, reached, own).await
    }

    /// What an apply by somebody is checked against in place of the texts
    /// now there ([`texts::Texts::kept_reach`]).
    pub(crate) async fn kept_reach(&self, request: &crate::Apply, source: &str) -> BTreeMap<String, String> {
        self.inner.texts.kept_reach(self, &asked(request), source).await
    }

    /// Whether `request` brings `existing` to another text that ships
    /// under the name it was asked for by.
    pub(crate) fn comes_to_another(
        &self,
        request: &crate::Apply,
        existing: &InstanceInfo,
        source: &str,
    ) -> bool {
        self.inner.texts.comes_to_another(&asked(request), existing, source)
    }

    /// What somebody's apply of `instance` does about what it reaches, and
    /// what is said of it ([`texts::Texts::repin`]).
    pub(crate) async fn repin(
        &self,
        instance: &str,
        project: Option<&str>,
        reached: &[(String, String)],
        moved: Option<Option<&str>>,
    ) -> Reached {
        self.inner.texts.repin(instance, project, reached, moved).await
    }

    /// Takes away what is pinned for each live instance under `instance`
    /// ([`texts::Texts::unpin_below`]).
    pub(crate) async fn unpin_below(&self, instance: &str) -> Vec<(String, Option<Pins>)> {
        self.inner.texts.unpin_below(instance).await
    }

    /// What a part below the top of its tree, taken by itself, is held to
    /// beside what it `reached` ([`texts::Texts::held_above`]).
    pub(crate) async fn held_above(
        &self,
        instance: &InstanceInfo,
        reached: &[(String, String)],
    ) -> Vec<(String, String)> {
        self.inner.texts.held_above(self, instance, reached).await
    }

    /// What is pinned for `instance` as it stands, to be put back if what
    /// moved it does not go through.
    pub(crate) async fn pinned_now(&self, instance: &str) -> Option<Pins> {
        self.pins(instance).await
    }

    /// Puts back what [`Engine::pinned_now`] gave.
    pub(crate) async fn pin_back(&self, instance: &str, was: Option<Pins>) {
        self.put_pins(instance, was).await;
    }

    /// The text that ships under `name` as `instance` reached it: of the
    /// nearest of itself and what is above it that has one pinned. Its
    /// revision and the text; nothing where none of them has, or the text
    /// was not kept.
    pub async fn pinned_for(&self, instance: &str, name: &str) -> Option<(String, String)> {
        // Followed, a text is read where it is whatever was reached before.
        if self.follows() {
            return None;
        }
        // What a tree reached is kept by the conductor that runs it.
        if let Some(keeper) = self.kept_by_another(instance).await {
            return Box::pin(keeper.pinned_for(instance, name)).await;
        }
        self.inner.texts.pinned_above(self, instance, name).await
    }

    /// The words `instance`, acting as `whom`, is given for the file it
    /// links as `name`. One that ships is the one its tree reached, as a
    /// blueprint it starts by name is, for as long as texts are held; one
    /// its tree never reached (linked by a name worked out as the step
    /// ran, or by a tree from before words were held) is held from now.
    /// A project's own is given as it was vouched for, and where texts
    /// are followed every one is read as it is.
    pub async fn linked_for(
        &self,
        instance: &str,
        whom: &kernel::Principal,
        name: &str,
        project: Option<&str>,
    ) -> Option<Linked> {
        let there = self.text_within(instance, whom, name, project).await;
        if !self.holds(name, project) {
            return there.map(|text| Linked { text, there: None });
        }
        match self.pinned_for(instance, name).await {
            Some((_, text)) => {
                let there = there.filter(|there| *there != text);
                Some(Linked { text, there })
            }
            None => {
                let text = there?;
                self.pin_later(instance, name, &text).await;
                Some(Linked { text, there: None })
            }
        }
    }

    /// The text under `name` that what is running in `project` goes on
    /// with, where a tree there is held to one: what somebody who wants
    /// that text as their own is handed, and not a later one the tree has
    /// not taken.
    pub async fn reached_in(&self, project: &str, name: &str) -> Option<String> {
        let roots = runs::InstanceFilter {
            live_only: true,
            roots_only: true,
            project: Some(project.to_string()),
            limit: 100_000,
            ..Default::default()
        };
        for root in crate::routed::instances(self, roots).await.unwrap_or_default() {
            if let Some((_, text)) = self.pinned_for(&root.id, name).await {
                return Some(text);
            }
        }
        None
    }

    /// A text that ships, reached by a step of `instance` under a name
    /// nothing above it had pinned: pinned from now, at the top of its
    /// tree ([`texts::Texts::pin_later`]).
    pub(crate) async fn pin_later(&self, instance: &str, name: &str, source: &str) {
        self.inner.texts.pin_later(self, instance, name, source).await
    }

    /// When the conductor starts ([`texts::Texts::pin_resumed`]): what
    /// comparisons still want of the kept texts is asked first.
    pub(crate) async fn pin_resumed(&self, live: &[InstanceInfo], alive: &[InstanceInfo]) {
        let alive: HashSet<&str> = alive.iter().map(|info| info.id.as_str()).collect();
        // A comparison's ways are texts kept the same way, once for the
        // factory, in the factory's journal.
        let wanted: HashSet<String> = match self.inner.project {
            None => self.compared_keeps(&alive).await.into_iter().collect(),
            Some(_) => HashSet::new(),
        };
        self.inner.texts.pin_resumed(live, &alive, wanted).await
    }
}
