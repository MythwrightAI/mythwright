//! A way of a comparison that reads other words where a file is named.
//!
//! What an agent is told is a file of words a behaviour names as it
//! decides `text.put` (`conductor::words`), and the question somebody
//! running a fleet asks first of it is whether other words would do
//! better. That is a comparison whose ways differ in nothing else: the
//! same behaviour, the same agents, and under one way the decision that
//! names `std/prompts/review-seat.md` is given another file in its place.
//!
//! - **A way says which** ([`Reads`], by the file's name as it ships). It
//!   is checked when the comparison is started: the file stood in for is
//!   one of the words that ship, the file read instead is there (words
//!   that ship, or the project's own, `prompts/<file>`), and it has no
//!   blank the file it stands in for has not.
//! - **Which words is settled when the comparison begins**: kept by their
//!   revision, and written down for each thing started under the way
//!   (`Comparisons::keep_reads`), so that a file that changes half way is
//!   not read half way.
//! - **The step asks before it reads** (`Comparisons::read_instead`): of
//!   what started it, and of what started that, whether a way gave it
//!   other words for this file. Nothing is asked where no way of any
//!   comparison ever did.

use std::collections::{BTreeMap, HashMap};

use kernel::{Error, Result};
use serde_json::json;

pub use kernel::compared::Reads;

use crate::Comparisons;
use crate::compared::Way;

/// Where what each thing started under a way reads instead is kept: by
/// the instance that started it and the key it was started under. It is
/// that instance's, and is kept beside its rows, in the journal of the
/// conductor that runs it (`conductor::Engine::kept_beside`): a project's
/// in the project's own file.
pub(crate) const NAMESPACE: &str = "compared.reads";

/// How far up from a step what started it is looked for.
const DEEPEST: usize = 64;

/// What is kept for one thing started under a way: for each file linked,
/// the revision of the words read in its place.
pub(crate) type Kept = BTreeMap<String, String>;

fn place(parent: &str, key: &str) -> String {
    format!("{parent}\n{key}")
}

impl Comparisons {
    /// Holds what the way `way` reads instead to being something that can
    /// be: each file it names is words that ship or the project's own; the file read in its
    /// place is there; and it has no blank that the first has not. What
    /// was found is kept on the way.
    pub(crate) async fn reads_checked(&self, way: &mut Way, project: Option<&str>) -> Result<()> {
        let folder = conductor::words::FOLDER;
        for (linked, reads) in way.prompts.iter_mut() {
            for name in [linked, &reads.name] {
                if !conductor::words::is_words(name) || !projects::own::is_safe_name(name) {
                    return Err(Error::invalid(format!(
                        "the way `{}` reads another file where one is named, and `{name}` is not the name of \
                         such a file: it is one of a `{folder}/`, such as `std/{folder}/review-seat.md`",
                        way.name
                    )));
                }
            }
            let own = |name: &str| project.and_then(|project| self.engine.own_words(project, name));
            let Some(stood_in) = self.engine.shipped_words(linked).or_else(|| own(linked)) else {
                return Err(Error::invalid(format!(
                    "the way `{}` reads `{}` in place of `{linked}`, and no words ship under that name, nor are                      any the project's own",
                    way.name, reads.name
                )));
            };
            let words = self.engine.shipped_words(&reads.name).or_else(|| own(&reads.name));
            let Some(words) = words else {
                return Err(Error::not_found(format!(
                    "the way `{}` reads `{}` in place of `{linked}`, and there is no such file: write it as \
                     `@blueprints/{}` among the project's files",
                    way.name, reads.name, reads.name
                )));
            };
            // What is handed the file stood in for is what fills its blanks.
            let handed = blocks::parts::blanks_of(&stood_in);
            let names: Vec<&str> = handed.iter().map(String::as_str).collect();
            if let Some(why) = blocks::parts::unfit(&words, &names) {
                return Err(Error::invalid(format!(
                    "the way `{}` reads `{}` in place of `{linked}`, and it cannot be filled as that file is: \
                     {why}. What is handed: {}",
                    way.name,
                    reads.name,
                    names.join(", ")
                )));
            }
            let revision = kernel::text::revision(&words);
            self.engine.keep_words(&revision, &words).await;
            (reads.revision, reads.handed) = (Some(revision), handed);
        }
        Ok(())
    }

    /// The words `way` reads instead as a thing is started under it: for
    /// each file it names, the revision of those kept when the comparison
    /// began.
    pub(crate) fn reads_now(way: &Way) -> Kept {
        let kept = way.prompts.iter();
        kept.filter_map(|(linked, reads)| Some((linked.clone(), reads.revision.clone()?))).collect()
    }

    async fn reads_kept(&self) {
        let kept = &self.kept.reads;
        if kept.lock().expect("reads lock").is_some() {
            return;
        }
        // From every journal a conductor keeps its rows in, the factory's
        // first: where a program from before kept one there for an
        // instance of a project's, what its own journal says stands.
        let mut all: HashMap<String, Kept> = HashMap::new();
        for journal in self.engine.own_journals() {
            for (place, kept) in journal.kv_list(NAMESPACE).await.unwrap_or_default() {
                if let Ok(reads) = serde_json::from_value(kept) {
                    all.insert(place, reads);
                }
            }
        }
        kept.lock().expect("reads lock").get_or_insert(all);
    }

    /// Writes down what the child `parent` starts under `key` reads
    /// instead; with nothing, what was kept for an earlier one of that key
    /// is taken away.
    pub(crate) async fn keep_reads(&self, parent: &str, key: &str, reads: Kept) {
        self.reads_kept().await;
        let place = place(parent, key);
        let had = {
            let mut kept = self.kept.reads.lock().expect("reads lock");
            let all = kept.get_or_insert_with(HashMap::new);
            match reads.is_empty() {
                true => all.remove(&place).is_some(),
                false => all.insert(place.clone(), reads.clone()).as_ref() != Some(&reads),
            }
        };
        if had {
            let value = if reads.is_empty() { serde_json::Value::Null } else { json!(reads) };
            let beside = self.engine.kept_beside(parent).await;
            let _ = beside.kv_set(NAMESPACE, &place, &value).await;
            // Taken away, it is taken out of the factory's journal too,
            // where a program from before kept every one of them.
            let factory = self.engine.journal();
            if reads.is_empty() && beside.name() != factory.name() {
                let _ = factory.kv_set(NAMESPACE, &place, &serde_json::Value::Null).await;
            }
        }
    }

    /// The words `instance` is to read where it links `name`, where a way
    /// of a comparison gave what started it, or anything above that,
    /// other words for that file.
    pub(crate) async fn read_instead(&self, instance: &str, name: &str) -> Option<String> {
        self.reads_kept().await;
        if self.kept.reads.lock().expect("reads lock").as_ref().is_none_or(HashMap::is_empty) {
            return None;
        }
        let mut at = instance.to_string();
        for _ in 0..DEEPEST {
            let (key, parent) = self.engine.above(&at).await?;
            let parent = parent?;
            let revision = {
                let kept = self.kept.reads.lock().expect("reads lock");
                kept.as_ref()
                    .and_then(|all| all.get(&place(&parent, &key)))
                    .and_then(|reads| reads.get(name).cloned())
            };
            if let Some(revision) = revision {
                return self.engine.words_of(&revision).await;
            }
            at = parent;
        }
        None
    }

    /// As the factory's conductor starts: what was kept for things started
    /// by instances that are no longer alive is put away.
    pub(crate) async fn reads_tidied(&self) {
        self.reads_kept().await;
        let places: Vec<String> = {
            let kept = self.kept.reads.lock().expect("reads lock");
            kept.as_ref().map(|all| all.keys().cloned().collect()).unwrap_or_default()
        };
        if places.is_empty() {
            return;
        }
        let live = conductor::InstanceFilter { live_only: true, limit: 100_000, ..Default::default() };
        let Ok(alive) = self.engine.instances_written(live).await else { return };
        let alive: std::collections::HashSet<&str> = alive.iter().map(|one| one.id.as_str()).collect();
        for place in places {
            if let Some((parent, key)) = place.split_once('\n')
                && !alive.contains(parent)
            {
                self.keep_reads(parent, key, Kept::new()).await;
            }
        }
    }
}
