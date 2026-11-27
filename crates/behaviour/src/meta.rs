//! What a behaviour says of itself.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// What a behaviour says of itself: given once, when it is loaded, and
/// kept with the version.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Meta {
    /// What it is called.
    pub name: String,
    /// Which meaning of it this is: one text, or one program's code.
    pub version: String,
    /// Its settings, each with a kind, a default and a sentence.
    #[serde(default)]
    pub takes: Vec<Setting>,
    /// For a behaviour that stands: what it is begun for.
    #[serde(default)]
    pub hears: Vec<Hears>,
    /// The actions it may decide, by name, beside the runner's own
    /// ([`crate::OWN`]).
    #[serde(default)]
    pub does: Vec<String>,
    /// The outcomes it may end with.
    #[serde(default)]
    pub ends: Vec<String>,
    /// Words files it reads, by name: each is in the view it is shown.
    #[serde(default)]
    pub words: Vec<String>,
    /// Views and the answer each must give, run when it is loaded.
    #[serde(default)]
    pub cases: Vec<Case>,
}

/// One of a behaviour's settings.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Setting {
    pub name: String,
    /// `text`, `number`, `flag`, `list` or `table`.
    pub kind: String,
    /// What it is where nothing is said; none where it must be said.
    #[serde(default)]
    pub default: Option<Value>,
    /// What it is for, in a sentence.
    #[serde(default)]
    pub sentence: String,
}

/// Something a behaviour that stands is begun for: a run of it each time
/// an event on `on` is said that has each field of `where` as written.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hears {
    /// The topic (`*` one segment of it, `**` any number).
    pub on: String,
    /// Fields of the event's data and the value each must have: plain
    /// equalities. A value may name a setting (`${params.item}`), filled
    /// once when the behaviour begins to listen.
    #[serde(default, rename = "where")]
    pub matches: serde_json::Map<String, Value>,
    /// What events take their turn by, filled from the event
    /// (`${event.data.card}`); none where it hears one at a time.
    #[serde(default)]
    pub turn: Option<String>,
    /// Whose events: `project` (where nothing is said), `own` (its own
    /// and its children's) or `fleet` (the factory's). Beside the design,
    /// since what an instance says of itself (`instance.active`) carries
    /// nothing to match it by.
    #[serde(default)]
    pub scope: Option<String>,
}

/// A view and the answer a behaviour must give for it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Case {
    /// What the case is, in a few words, for the sentence that says it
    /// failed.
    #[serde(default)]
    pub name: String,
    pub view: Value,
    pub answer: Value,
}

impl Meta {
    /// What it was named with and its version, as a cell names it.
    pub fn named(&self) -> String {
        crate::named(&self.name, &self.version)
    }

    /// Runs its cases against `next`: the first that answers otherwise is
    /// said, by its name or its place.
    pub fn check_cases(&self, behaviour: &dyn crate::Behaviour) -> Result<(), String> {
        for (at, case) in self.cases.iter().enumerate() {
            let named = match case.name.is_empty() {
                true => format!("case {}", at + 1),
                false => format!("the case `{}`", case.name),
            };
            match behaviour.next(&case.view) {
                Ok(answer) if answer == case.answer => {}
                Ok(answer) => {
                    return Err(format!(
                        "`{}` answers {named} with {answer}, and the case says {}",
                        self.name, case.answer
                    ));
                }
                Err(failed) => return Err(format!("`{}` failed {named}: {failed}", self.name)),
            }
        }
        Ok(())
    }
}
