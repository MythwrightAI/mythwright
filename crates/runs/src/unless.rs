//! What a stop is asked to leave be (`unless` of the decision `stop`): an
//! instance that says something of itself, a param or a label compared
//! with a value.
//!
//! A stop by name stops whatever is alive under the name when it comes to
//! stop it, and that may have been started since whoever asked for the
//! stop looked: an instance ended and another begun under the same name
//! in between. What each was started with tells them apart, and is asked
//! of the one found at the moment it is found, which is the one stopped
//! or left; one that says nothing of it is not left.

use behaviour::Labels;
use kernel::Fields;
use serde_json::Value;

/// One instance's say compared with a value.
#[derive(Clone, Debug, PartialEq)]
pub struct Unless {
    at: At,
    compared: Compared,
    value: Value,
}

#[derive(Clone, Debug, PartialEq)]
enum At {
    Param(String),
    Label(String),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Compared {
    Is,
    Below,
    AtLeast,
}

/// Each way of comparing, by its word.
const COMPARED: &[(&str, Compared)] =
    &[("is", Compared::Is), ("below", Compared::Below), ("at_least", Compared::AtLeast)];

impl Unless {
    /// What `unless` says: `param` or `label`, the name; and one of `is`,
    /// `below` or `at_least`, with the value.
    pub fn read(said: &Value) -> Result<Unless, String> {
        let Some(said) = said.as_object() else {
            return Err(format!(
                "`unless` is a mapping that names a param or a label of the instance (`param` or `label`) and \
                 compares it with a value (`is`, `below` or `at_least`); it is {said}"
            ));
        };
        let name = |key: &str| said.get(key).and_then(Value::as_str).filter(|name| !name.is_empty());
        let at = match (name("param"), name("label")) {
            (Some(param), None) => At::Param(param.into()),
            (None, Some(label)) => At::Label(label.into()),
            _ => {
                return Err(
                    "`unless` names one param (`param`) or one label (`label`) of the instance it finds"
                        .into(),
                );
            }
        };
        let mut compared = COMPARED.iter().filter(|(word, _)| said.contains_key(*word));
        let (Some((word, compared)), None) = (compared.next(), compared.next()) else {
            return Err("`unless` compares with one value: `is`, `below` or `at_least`".into());
        };
        let value = said[*word].clone();
        if *compared != Compared::Is && value.as_f64().is_none() {
            return Err(format!("`unless` compares `{word}` with a number; it is {value}"));
        }
        if let Some(other) =
            said.keys().find(|key| !["param", "label"].contains(&key.as_str()) && key.as_str() != *word)
        {
            return Err(format!(
                "`unless` names a param or a label and compares it with one value; `{other}` is neither"
            ));
        }
        Ok(Unless { at, compared: *compared, value })
    }

    /// Whether an instance started with `params` and `labels` is to be left
    /// be. One that says nothing of what is named, or says what cannot be
    /// compared with the value, is not.
    pub fn holds(&self, params: &Fields, labels: &Labels) -> bool {
        let said = match &self.at {
            At::Param(name) => params.get(name).cloned(),
            At::Label(name) => labels.get(name).map(|label| Value::String(label.clone())),
        };
        let Some(said) = said.filter(|said| !said.is_null()) else { return false };
        let number = |value: &Value| match value {
            Value::String(text) => text.trim().parse::<f64>().ok(),
            other => other.as_f64(),
        };
        match self.compared {
            Compared::Is => {
                said == self.value
                    || matches!((number(&said), self.value.as_f64()), (Some(a), Some(b)) if a == b)
            }
            Compared::Below => matches!((number(&said), number(&self.value)), (Some(a), Some(b)) if a < b),
            Compared::AtLeast => matches!((number(&said), number(&self.value)), (Some(a), Some(b)) if a >= b),
        }
    }
}
