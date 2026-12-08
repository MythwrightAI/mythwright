//! Where the words an agent is asked in are found: files of Markdown with
//! blanks (`std/prompts/review-seat.md`), which a behaviour names as it
//! decides `text.put` (`blocks::parts`), or says it reads (`Meta.words`).
//!
//! What ships is built into the program with the behaviours that read it,
//! and is the program's, as they are: a behaviour and its words are
//! released together, so nothing holds an instance to the words it began
//! with. A project's own words (a role's prompt, `text.put`'s `own:`) are
//! files of the factory's place for the project's own. Whoever starts the
//! node says where both are ([`Engine::set_words`]); with nothing said, no
//! words are found, and a decision that needs one fails saying so.

use std::sync::Arc;

use crate::engine::Engine;

pub use runs::words::{Defaults, FOLDER, KIND, Words, is_words, linked_as};

impl Engine {
    /// Installs where words are found, once, for every conductor of the
    /// factory.
    pub fn set_words(&self, words: Arc<dyn Words>) {
        let _ = self.inner.words.set(words);
    }

    /// The words that ship under `name`.
    pub fn shipped_words(&self, name: &str) -> Option<String> {
        self.inner.words.get()?.shipped(name)
    }

    /// A words file handed with the behaviour `named` as it was loaded.
    pub fn words_beside(&self, named: &str, file: &str) -> Option<String> {
        self.inner.words.get()?.beside(named, file)
    }

    /// A file of `project`'s own words.
    pub fn own_words(&self, project: &str, name: &str) -> Option<String> {
        self.inner.words.get()?.own(project, name)
    }
}

impl Engine {
    /// Keeps `text` by its `revision`, in the factory's journal, for what
    /// reads words by what they were when it was asked for (a way of a
    /// comparison that reads other words).
    pub async fn keep_words(&self, revision: &str, text: &str) {
        let journal = &self.inner.factory;
        if journal.kv_get(runs::beside::TEXTS, revision).await.ok().flatten().is_none() {
            let _ =
                journal.kv_set(runs::beside::TEXTS, revision, &serde_json::json!({ "source": text })).await;
        }
    }

    /// The words kept by `revision`, in the journal of this conductor or
    /// the factory's.
    pub async fn words_of(&self, revision: &str) -> Option<String> {
        let mut kept = self.inner.own.kv_get(runs::beside::TEXTS, revision).await.ok().flatten();
        if kept.is_none() {
            kept = self.inner.factory.kv_get(runs::beside::TEXTS, revision).await.ok().flatten();
        }
        Some(kept?["source"].as_str()?.to_string())
    }
}

impl Engine {
    /// Installs what the factory applies behaviours with unless told, once.
    pub fn set_defaults(&self, defaults: Arc<dyn Defaults>) {
        let _ = self.inner.defaults.set(defaults);
    }

    /// `given`, with what the factory gives the behaviour `name` unless told
    /// for each setting of `takes` it does not say.
    pub(crate) fn with_defaults(
        &self,
        name: &str,
        takes: &[runs::Param],
        mut given: kernel::Fields,
    ) -> kernel::Fields {
        let Some(own) =
            self.inner.defaults.get().and_then(|defaults| defaults.of(kernel::text::unversioned(name)))
        else {
            return given;
        };
        for (setting, value) in own {
            if takes.iter().any(|param| param.name == setting) && !given.contains_key(&setting) {
                given.insert(setting, value);
            }
        }
        given
    }
}
