//! What the runner asks of pins and vouching that the keeping of texts can
//! answer itself: a text by its version, what a part below the top of a
//! tree is held to, what is unpinned below an instance, and what a tree
//! reaches by name. They were the runner's (`conductor::pinned`,
//! `conductor::vouched`) and need nothing of it but what is handed in, so
//! they are here, where what they read is kept.

use std::collections::BTreeSet;
use std::collections::HashSet;

use blueprint::ActionSpec;
use kernel::{Error, Result};
use runs::{InstanceFilter, InstanceInfo};

use crate::library::Library;
use crate::pinned::Pins;
use crate::{Runner, Texts};

impl Texts {
    /// The text of `name` that calls itself `version`, of those the
    /// factory has: the one there now, or one a running tree reached or
    /// was moved from, which is kept by its revision for as long as that
    /// tree may be put back on it. `keepers` is every conductor's keeping
    /// of texts, this one's among them. Nothing else is kept, and nothing
    /// of a project's own file is: only what ships is pinned. Where it is
    /// not kept that is said, with what there is and what to do.
    pub async fn text_at(
        &self,
        keepers: &[&Texts],
        name: &str,
        version: &str,
        project: Option<&str>,
    ) -> Result<String> {
        let library = &self.library;
        let Some(now) = library.load(name, project) else {
            return Err(Error::not_found(format!("there is no blueprint called `{name}`")));
        };
        let there = blueprint::version(&now);
        if there.as_deref() == Some(version) {
            return Ok(now);
        }
        let mut looked = BTreeSet::new();
        let mut found: Vec<String> = Vec::new();
        let mut others = BTreeSet::new();
        // What any tree of the factory is held to, in whichever
        // conductor's keeping.
        for keeper in keepers {
            keeper.at_version(name, version, &mut looked, &mut found, &mut others).await;
        }
        // Laid out again or with a comment written in it, a text is
        // another revision of the same version: any of those is it. Two
        // that mean different things under one version are not.
        if let Some(first) = found.first() {
            if found.iter().all(|other| blueprint::means_the_same(first, other)) {
                return Ok(first.clone());
            }
            return Err(Error::conflict(format!(
                "is `{name}` at version {version}, and the factory has kept {} texts that call themselves that \
                 and do not mean the same. Put the one you mean in the project under a name of its own and name \
                 that as the way",
                found.len()
            )));
        }
        let has = match there {
            Some(there) => format!("What is there now calls itself version {there}"),
            None => "What is there now says no version".to_string(),
        };
        let kept = match others.is_empty() {
            true => "nothing else of it is kept".to_string(),
            false => format!(
                "what is kept besides is version {}",
                others.into_iter().collect::<Vec<_>>().join(", ")
            ),
        };
        let whose = match library.is_own(name, project) {
            true => " It is the project's own file here, and no earlier text of a project's file is kept.",
            false => "",
        };
        let put = match crate::library::folder_of(library.as_ref(), project).path() {
            Some(path) => format!("the project's `{path}/`"),
            None => format!(
                "a folder of the project's own blueprints, which it keeps none of now (`{} project blueprints {} \
                 --usual`),",
                brand::CLI,
                project.unwrap_or("<project>")
            ),
        };
        Err(Error::not_found(format!(
            "is `{name}` at version {version}, and the factory has not kept that version. {has}, and {kept}: a \
             text that ships is kept only while a running tree was started with it or can be put back on \
             it.{whose} To compare with a text that is not kept, put it in {put} under a name of its own and \
             name that as the way"
        )))
    }

    /// Takes away what is pinned for each live instance under `instance`,
    /// as somebody takes what ships at it: what is under it goes by what
    /// it is pinned to from now, and a part somebody once took by itself
    /// does not hold what is under it to what it reached then. Each with
    /// what it had, to be put back where what moved it does not go through.
    pub async fn unpin_below(&self, instance: &str) -> Vec<(String, Option<Pins>)> {
        let mut was = Vec::new();
        let mut parents = vec![instance.to_string()];
        while let Some(parent) = parents.pop() {
            let filter = InstanceFilter {
                parent: Some(parent),
                live_only: true,
                limit: 100_000,
                ..Default::default()
            };
            for child in self.store.instances(filter).await.unwrap_or_default() {
                if let Some(pins) = self.pins(&child.id).await {
                    self.put_pins(&child.id, None).await;
                    was.push((child.id.clone(), Some(pins)));
                }
                parents.push(child.id);
            }
        }
        was
    }

    /// What a part below the top of its tree, taken by itself, is held to
    /// beside what it `reached`: each other name that ships which what is
    /// above it is held to, as it is now. A name only known as a step runs
    /// is held to at the top of the tree ([`Texts::pin_later`]), and what
    /// a part under this one starts by such a name moves with the rest.
    pub async fn held_above(
        &self,
        runner: &dyn Runner,
        instance: &InstanceInfo,
        reached: &[(String, String)],
    ) -> Vec<(String, String)> {
        let project = instance.project.as_deref();
        let mut more: Vec<(String, String)> = Vec::new();
        let mut at = instance.parent.clone();
        while let Some(above) = at {
            for name in self.pins(&above).await.map(|pins| pins.texts.into_keys()).unwrap_or_default() {
                let known = reached.iter().chain(&more).any(|(one, _)| *one == name);
                if !known
                    && self.holds(&name, project)
                    && let Some(there) = self.library.load(&name, project)
                {
                    more.push((name, there));
                }
            }
            at = runner.above(&above).await.and_then(|(_, parent)| parent);
        }
        more
    }
}

/// Whether the tree `root` is at the top of reaches `name`, by what its
/// texts as they are now name ([`blueprint::names::of`]) and the files
/// they link, all the way down. `actions` is every action there is here.
pub fn reaches(
    library: &dyn Library,
    actions: &[ActionSpec],
    root: &InstanceInfo,
    name: &str,
    project: &str,
) -> bool {
    let known = |one: &str| library.load(one, Some(project)).is_some();
    let first = match root.source.is_empty() {
        true => library.load(&root.blueprint, Some(project)).unwrap_or_default(),
        false => root.source.clone(),
    };
    let mut seen = HashSet::from([root.blueprint.clone()]);
    let mut texts = vec![(root.blueprint.clone(), first)];
    while let Some((of, text)) = texts.pop() {
        let mut named: Vec<String> =
            blueprint::names::of(&text, &known, actions).into_iter().map(|one| one.name).collect();
        if let Some(read) = blueprint::check(&text, &blueprint::NoCatalog).blueprint {
            let links = blueprint::parts::linked(&read);
            named.extend(links.into_iter().map(|link| blueprint::parts::linked_as(&of, link.from)));
        }
        for one in named {
            if one == name {
                return true;
            }
            if seen.insert(one.clone())
                && let Some(text) = library.load(&one, Some(project))
            {
                texts.push((one, text));
            }
        }
    }
    false
}

/// Whether what a tree goes on with under a name that is `linked` (a
/// words file, [`crate::library::is_linked`]) or not is the same as what
/// is `there` now: words are the same only where they are the same
/// words; a blueprint laid out another way is the same.
pub fn same_as_there(given: &str, there: &str, linked: bool) -> bool {
    given == there || (!linked && blueprint::means_the_same(given, there))
}
