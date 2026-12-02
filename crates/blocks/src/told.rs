//! Words the daemon tells agents itself (an agent's brief, how it ends a
//! turn, a checklist, what a judge is shown of an entry), beside those a
//! behaviour asks in with `text.put`: each a file of `prompts/` with
//! blanks, read as it is told, so that words a person changed while the
//! daemon runs are told from the next time, and nothing is built again.
//!
//! A file is found where the runner finds words (`conductor::words`): a
//! project's own first (`prompts/<name>` of the factory's place for the
//! project), then the factory's, which are those that ship unless the
//! factory made them its own (its application project's `prompts/`).
//! Each is held to what its blanks are handed ([`Prompt::takes`]) and to
//! the blanks it must say ([`Prompt::needs`]): those whose words the
//! daemon reads back from what the agent answers (`STEP <n>: done`,
//! `DECISION: <word>`), so that a file that no longer tells the agent
//! how to say it is never told. One that will not do is passed over for
//! the next, and the words as this program ships them, built into it, are
//! always there to be told; what a person changed of the factory's that
//! will not do is said to them where the factory's parts are looked at
//! (`shaped`), with [`Prompt::unfit`]'s sentence.

use conductor::Engine;
use serde_json::{Map, Value};

/// A file of words the daemon fills and tells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Prompt {
    /// What it is among the words that ship (`std/prompts/brief.md`).
    pub name: &'static str,
    /// What it says as it ships, built into the program.
    pub ships: &'static str,
    /// The blanks it is handed, each by its name (`${name}`).
    pub takes: &'static [&'static str],
    /// Those of them it must say: what fills them is what the agent is
    /// told to write and the daemon reads back.
    pub needs: &'static [&'static str],
}

/// A [`Prompt`] of a file of `behaviours/std/prompts/`, its text built in.
///
/// `blocks::prompt!("brief.md", takes: ["name"], needs: [])`
#[macro_export]
macro_rules! prompt {
    ($file:literal, takes: [$($take:literal),* $(,)?], needs: [$($need:literal),* $(,)?]) => {
        $crate::told::Prompt {
            name: concat!("std/prompts/", $file),
            ships: include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../behaviours/std/prompts/", $file)),
            takes: &[$($take),*],
            needs: &[$($need),*],
        }
    };
}

impl Prompt {
    /// What it is called among a project's own words, and in the factory's
    /// application project: `prompts/<name>`.
    pub fn own_name(&self) -> &'static str {
        self.name.strip_prefix("std/").unwrap_or(self.name)
    }

    /// Why `text` will not do as its words, a sentence; nothing where it
    /// will: a blank that is not one it is handed, or works something out,
    /// and a blank it must say that it does not.
    pub fn unfit(&self, text: &str) -> Option<String> {
        let handed: Map<String, Value> =
            self.takes.iter().map(|name| (name.to_string(), Value::Null)).collect();
        if let Err(why) = crate::parts::filled(text, Some(&handed)) {
            let takes: Vec<String> = self.takes.iter().map(|name| format!("`${{{name}}}`")).collect();
            let takes = if takes.is_empty() { "none".to_string() } else { takes.join(", ") };
            return Some(format!("{why}; its blanks are {takes}"));
        }
        let says = crate::parts::blanks_of(text);
        let missing: Vec<String> = self
            .needs
            .iter()
            .filter(|need| !says.iter().any(|said| said == *need))
            .map(|need| format!("`${{{need}}}`"))
            .collect();
        (!missing.is_empty()).then(|| {
            format!(
                "it does not say {}, which is what the agent is told to write and what is read back from its \
                 answer: put it back where the agent is told how to end",
                missing.join(" or ")
            )
        })
    }

    /// Its words, with each blank filled from `with`: the project's own
    /// where `project` has them, else the factory's; each only where it will
    /// do ([`Prompt::unfit`]), and else as this program ships them. Words
    /// emptied are told as nothing.
    pub fn told(&self, engine: Option<&Engine>, project: Option<&str>, with: &[(&str, &str)]) -> String {
        let with: Map<String, Value> =
            with.iter().map(|(name, value)| (name.to_string(), Value::String(value.to_string()))).collect();
        let own =
            engine.zip(project).and_then(|(engine, project)| engine.own_words(project, self.own_name()));
        let factory = engine.and_then(|engine| engine.shipped_words(self.name));
        for text in own.into_iter().chain(factory) {
            if self.unfit(&text).is_none()
                && let Ok(told) = crate::parts::filled(&text, Some(&with))
            {
                return told;
            }
        }
        crate::parts::filled(self.ships, Some(&with)).unwrap_or_else(|_| self.ships.to_string())
    }
}
