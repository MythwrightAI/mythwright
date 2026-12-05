//! What a number a field holds may be, as its table declares it: at
//! least (`least`) and at most (`most`) so many, and what to do for more
//! (`beyond`), said to whoever gives it another.
//!
//! Said by the table, not by what reads it, so that a number nothing
//! could act on is refused where it is written, from every door alike (a
//! record written through the API or the client, a settings file, a row a
//! behaviour lays), before anything has acted on it: the fleet's team
//! says how many agents a row brings up, and one asked for more than a
//! role can bring up was taken and then failed where it was arranged.
//! What a row already holds is not asked again when the table is declared
//! with a bound it is past: it is read as it is, and what acts on it says
//! what is wrong where it acts.

use kernel::{Error, Result};
use serde::{Deserialize, Serialize};
use serde_json::{Number, Value};

/// What a number may be: at least `least`, at most `most`, each where it
/// is said.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Within {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub least: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub most: Option<i64>,
    /// What to do for more than `most`, said after the refusal of more.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub beyond: Option<String>,
}

/// What a field says a number of it may be, where it says anything: what
/// it declares as `least`, `most` and `beyond`, in that order.
pub fn declared(name: &str, kind: &str, said: [Option<&Value>; 3]) -> Result<Option<Within>> {
    let [least, most, beyond] = said.map(|said| said.filter(|value| !value.is_null()));
    if least.is_none() && most.is_none() && beyond.is_none() {
        return Ok(None);
    }
    if kind != "number" {
        return Err(Error::invalid(format!(
            "the field `{name}` is a `{kind}` and says `least`, `most` or `beyond`, which are for a `number`: \
             what it may be at least and at most"
        )));
    }
    let whole = |key: &str, said: Option<&Value>, like: i64| match said {
        None => Ok(None),
        Some(value) => value.as_i64().map(Some).ok_or_else(|| {
            Error::invalid(format!(
                "the field `{name}` says `{key}: {value}`, and it is a whole number, as in `{key}: {like}`"
            ))
        }),
    };
    let (least, most) = (whole("least", least, 0)?, whole("most", most, 100)?);
    if let (Some(least), Some(most)) = (least, most)
        && least > most
    {
        return Err(Error::invalid(format!(
            "the field `{name}` says it is at least {least} and at most {most}, and nothing is both"
        )));
    }
    let beyond = match beyond {
        None => None,
        Some(Value::String(words)) if most.is_some() && !words.trim().is_empty() => {
            Some(words.trim().to_string())
        }
        Some(_) => {
            return Err(Error::invalid(format!(
                "the field `{name}` says `beyond`, which is what to do for more than its `most`, in words: say \
                 `most` with it, as in `most: 100, beyond: \"add another row\"`"
            )));
        }
    };
    Ok(Some(Within { least, most, beyond }))
}

/// Refuses `number` given to the field `name` where it is not what
/// `within` says it may be, in a sentence that says what it may be and,
/// past its most, what to do for more.
pub fn holds(name: &str, within: &Within, number: &Number) -> Result<()> {
    let Some(given) = number.as_f64() else { return Ok(()) };
    let may = match (within.least, within.most) {
        (Some(least), Some(most)) => format!("from {least} to {most}"),
        (Some(least), None) => format!("at least {least}"),
        (None, Some(most)) => format!("at most {most}"),
        (None, None) => return Ok(()),
    };
    let under = within.least.is_some_and(|least| given < least as f64);
    let over = within.most.is_some_and(|most| given > most as f64);
    if !under && !over {
        return Ok(());
    }
    let more = match (&within.beyond, over) {
        (Some(beyond), true) => format!(": {beyond}"),
        _ => String::new(),
    };
    Err(Error::invalid(format!("`{name}` is {may}, and {number} was given{more}")))
}
