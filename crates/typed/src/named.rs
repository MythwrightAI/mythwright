//! A list each of whose words names something held by a scope of its own (`takes: { each: run }`).
//!
//! What an agent's row in a fleet activates is blueprints, each applied as whoever applied the fleet. Writing
//! one is having it applied, so it takes what applying that one takes (`run:<name>`, decision 0033), which is
//! less than applying any (`blueprints:run`) and holds no other. So a list may say the area its words are held
//! under: each word written takes that area's scope of it (`run:beta` of `beta`), and a word that stands for
//! others takes what is written beside it (`usual: run:std/agent-reactions`), and the list left empty takes what
//! the words it stands for take (`unsaid: [usual]`). What a record says stands while it says it: adding the
//! record or changing any cell of it takes it ([`crate::stood`]).

use std::collections::BTreeMap;

use kernel::{Error, Principal, Result};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::fields::{EACH, Field};
use crate::takes::Takes;

/// What a list says its words are held by.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Named {
    /// The area each word is held under: a word written takes `<area>:<word>`.
    pub area: String,
    /// The words that stand for others, each with what giving it takes in the place of a scope of its own.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub words: BTreeMap<String, Takes>,
}

/// Reads what the field `name`, a `kind`, says its words are held by: only a mapping that says `each`, which only
/// a list may say. Anything else is none, and read as it always was.
pub fn read(name: &str, kind: &str, said: Option<&Value>) -> Result<Option<Named>> {
    let Some(Value::Object(said)) = said else { return Ok(None) };
    let Some(area) = said.get(EACH) else { return Ok(None) };
    if kind != "list" {
        return Err(Error::invalid(format!(
            "the field `{name}` says `takes: {{ {EACH}: ... }}`, which is for a list whose words each take a scope of \
             their own, and it is a `{kind}`"
        )));
    }
    let area = area.as_str().map(str::trim).unwrap_or_default();
    // An area whose scopes are each a word of somebody's own, said whole: `run`, `emit`, `private`, `extensions`.
    if area.contains(':') || !kernel::principal::named(&format!("{area}:word")) {
        return Err(Error::invalid(format!(
            "the field `{name}` says each of its words takes a scope under `{area}`, which is no area whose scopes \
             are each a word of one's own; say one such as `takes: {{ {EACH}: run }}`, where writing `beta` takes \
             `run:beta`"
        )));
    }
    let mut words = BTreeMap::new();
    for (word, scopes) in said.iter().filter(|(word, _)| *word != EACH) {
        let takes = Takes::read(name, Some(word), Some(scopes))?;
        if takes.is_empty() {
            return Err(Error::invalid(format!(
                "the field `{name}` says what giving it `{word}` takes, and that is a scope or a list of them, as in \
                 `takes: {{ {EACH}: {area}, {word}: {area}:other }}`"
            )));
        }
        words.insert(word.clone(), takes);
    }
    Ok(Some(Named { area: area.to_string(), words }))
}

impl Named {
    /// As a declaration writes it.
    pub fn written(&self) -> Value {
        let mut written = Map::new();
        written.insert(EACH.into(), json!(self.area));
        for (word, takes) in &self.words {
            written.insert(word.clone(), json!(takes.scopes()));
        }
        Value::Object(written)
    }

    /// The scopes giving the list `value` takes, each once in the order written: of each word, its area's scope
    /// of it, or what a word that stands for others takes; of no word, what the words `unsaid` take.
    pub fn scopes(&self, value: &Value, unsaid: &[String]) -> Vec<String> {
        let mut scopes: Vec<String> = Vec::new();
        for word in words(value, unsaid) {
            for scope in self.taken(&word) {
                if !scopes.contains(&scope) {
                    scopes.push(scope);
                }
            }
        }
        scopes
    }

    /// What writing `word` takes: its area's scope of it, or what a word that stands for others takes.
    fn taken(&self, word: &str) -> Vec<String> {
        match self.words.get(word) {
            Some(takes) => takes.scopes().to_vec(),
            None => vec![format!("{}:{word}", self.area)],
        }
    }

    /// Every scope it could take: its whole area and what each word that stands for others takes. What holding
    /// that takes is asked of whoever would declare the list again without it.
    pub fn every(&self) -> Vec<String> {
        let mut every = vec![self.area.clone()];
        every.extend(self.words.values().flat_map(|takes| takes.scopes().iter().cloned()));
        every
    }
}

/// The words a list's value holds, each trimmed, none empty; where it holds none, those it stands for (`unsaid`).
fn words(value: &Value, unsaid: &[String]) -> Vec<String> {
    let all = match value {
        Value::Null => Vec::new(),
        Value::Array(each) => each.iter().map(kernel::text::display).collect(),
        one => vec![kernel::text::display(one)],
    };
    let said: Vec<String> =
        all.into_iter().map(|word| word.trim().to_string()).filter(|word| !word.is_empty()).collect();
    if said.is_empty() { unsaid.to_vec() } else { said }
}

/// The refusal of `by` giving `field` of `table` the value `value`, where they lack a scope it then takes: one of
/// applying a blueprint (`run:`) in the words applying it is refused in ([`Principal::require_apply`]), any
/// other in the words of what it takes.
pub fn refusal(field: &Field, table: &str, value: &Value, by: &Principal) -> Option<Error> {
    let named = field.takes_named.as_ref()?;
    let (word, lacking) = words(value, &field.unsaid).into_iter().find_map(|word| {
        named.taken(&word).into_iter().find(|scope| !by.can(scope)).map(|scope| (word, scope))
    })?;
    let doing = match crate::fields::nothing(value) || value.as_array().is_some_and(Vec::is_empty) {
        true => format!("leaving `{}` of `{table}` empty, which stands for `{word}`", field.name),
        false => format!("writing `{word}` into `{}` of `{table}`", field.name),
    };
    let one = lacking.strip_prefix(kernel::principal::RUN).and_then(|rest| rest.strip_prefix(':'));
    Some(match one.map(|name| by.require_apply(name)) {
        Some(Err(refused)) => Error::denied(format!("{doing}: {}", refused.message)),
        _ => {
            Error::denied(format!("{doing}: that takes holding `{lacking}`, which {} does not hold", by.name))
        }
    })
}
