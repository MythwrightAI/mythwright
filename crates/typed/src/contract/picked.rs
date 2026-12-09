//! Which of an event's items a pipeline writes (`[source] where`, card 1206 T1; `docs/design/telemetry-tables.md`
//! §2.3): conditions, each a field of the item (named as a field's `from` names it) and one word, every one to hold.
//! An item that does not pass is counted by the round that writes (`fill.items`) and no row is made of it. A filter
//! picks among what came; it cannot bring back what was never sent.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::*;

/// The words a condition may say, in the order they are written.
pub const WORDS: [&str; 5] = ["is", "in", "not", "starts", "at_least"];
/// The most conditions a `where` says, and the most values an `in` or a `not` lists.
pub const MOST_CONDITIONS: usize = 20;
pub const MOST_VALUES: usize = 100;

/// One condition: a field, and the one word it is held to.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Condition {
    pub field: String,
    /// The value whole, as text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is: Option<Value>,
    /// Any of these.
    #[serde(default, rename = "in", skip_serializing_if = "Option::is_none")]
    pub any: Option<Vec<Value>>,
    /// None of these: one value, or a list. An item that says nothing of the field is none of them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub not: Option<Value>,
    /// The text begins with this.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub starts: Option<String>,
    /// At least a number, or at least as severe as a log level (`info`, `WARN`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at_least: Option<Value>,
}

impl Condition {
    /// How many words it says.
    fn words(&self) -> usize {
        [
            self.is.is_some(),
            self.any.is_some(),
            self.not.is_some(),
            self.starts.is_some(),
            self.at_least.is_some(),
        ]
        .into_iter()
        .filter(|said| *said)
        .count()
    }

    /// Whether `item` holds to it.
    pub fn holds(&self, item: &Map<String, Value>) -> bool {
        let value = changing::at(item, &self.field).filter(|value| !value.is_null());
        if let Some(not) = &self.not {
            let Some(value) = value else { return true };
            let said = text(value);
            return match not {
                Value::Array(many) => !many.iter().any(|one| text(one) == said),
                one => text(one) != said,
            };
        }
        let Some(value) = value else { return false };
        if let Some(is) = &self.is {
            return text(value) == text(is);
        }
        if let Some(any) = &self.any {
            let said = text(value);
            return any.iter().any(|one| text(one) == said);
        }
        if let Some(starts) = &self.starts {
            return text(value).starts_with(starts.as_str());
        }
        match &self.at_least {
            Some(Value::Number(least)) => {
                number(value).zip(least.as_f64()).is_some_and(|(value, least)| value >= least)
            }
            Some(Value::String(level)) => received::severity_of_text(level)
                .zip(received::severity_of_text(&text(value)))
                .is_some_and(|(least, said)| said >= least),
            _ => true,
        }
    }

    /// What it says, as one line of words: `status is error`, `service in storefront, payments`.
    pub fn said(&self) -> String {
        let listed = |many: &[Value]| many.iter().map(text).collect::<Vec<_>>().join(", ");
        let word = match (&self.is, &self.any, &self.not, &self.starts, &self.at_least) {
            (Some(is), ..) => format!("is {}", text(is)),
            (_, Some(any), ..) => format!("in {}", listed(any)),
            (_, _, Some(Value::Array(many)), ..) => format!("not {}", listed(many)),
            (_, _, Some(not), ..) => format!("not {}", text(not)),
            (.., Some(starts), _) => format!("starts {starts}"),
            (.., Some(least)) => format!("at least {}", text(least)),
            _ => String::new(),
        };
        format!("{} {word}", self.field)
    }
}

fn text(value: &Value) -> String {
    kernel::text::display(value)
}

fn number(value: &Value) -> Option<f64> {
    match value {
        Value::Number(number) => number.as_f64(),
        Value::String(text) => text.trim().parse::<f64>().ok().filter(|n| n.is_finite()),
        _ => None,
    }
}

/// Whether `item` passes the `where` of `source`: every condition holds; with none, every item does.
pub fn picks(source: &Source, item: &Map<String, Value>) -> bool {
    source.r#where.iter().all(|condition| condition.holds(item))
}

/// The conditions of a `where` as TOML wrote them, what is wrong said a sentence each.
pub(super) fn read(value: &toml::Value, wrong: &mut Vec<String>) -> Vec<Condition> {
    let toml::Value::Array(items) = value else {
        wrong.push(
            "`[source] where` is a list of conditions, each a field and one word: `where = [{ field = \"status\", \
             is = \"error\" }]`"
                .into(),
        );
        return Vec::new();
    };
    let mut conditions = Vec::new();
    for (at, item) in items.iter().enumerate() {
        let named = format!("condition {} of `[source] where`", at + 1);
        let toml::Value::Table(cells) = item else {
            wrong.push(format!("{named} is written `{{ field = \"status\", is = \"error\" }}`"));
            continue;
        };
        let mut condition = Condition::default();
        for (key, value) in cells {
            let json = super::reading::json(value);
            let listed = |wrong: &mut Vec<String>| match &json {
                Value::Array(many)
                    if !many.is_empty() && many.iter().all(|one| !one.is_array() && !one.is_object()) =>
                {
                    Some(many.clone())
                }
                _ => {
                    wrong.push(format!(
                        "{named}: `{key}` is a list of at least one value, as `in = [\"storefront\"]`"
                    ));
                    None
                }
            };
            let single = |wrong: &mut Vec<String>| match &json {
                Value::Array(_) | Value::Object(_) => {
                    wrong.push(format!("{named}: `{key}` is one value, as `{key} = \"error\"`"));
                    None
                }
                one => Some(one.clone()),
            };
            match key.as_str() {
                "field" => match &json {
                    Value::String(field) => condition.field = field.trim().to_string(),
                    _ => wrong.push(format!("{named}: `field` is words, the name of what an item says")),
                },
                "is" => condition.is = single(wrong),
                "in" => condition.any = listed(wrong),
                "not" => {
                    condition.not = match &json {
                        Value::Array(_) => listed(wrong).map(Value::Array),
                        _ => single(wrong),
                    }
                }
                "starts" => match &json {
                    Value::String(starts) => condition.starts = Some(starts.clone()),
                    _ => wrong.push(format!("{named}: `starts` is words, what the text begins with")),
                },
                "at_least" => match &json {
                    Value::Number(_) => condition.at_least = Some(json.clone()),
                    Value::String(level) if received::severity_of_text(level).is_some() => {
                        condition.at_least = Some(json.clone())
                    }
                    _ => wrong.push(format!(
                        "{named}: `at_least` is a number, or a log level (trace, debug, info, warn, error or fatal)"
                    )),
                },
                other => wrong.push(format!(
                    "{named}: `{other}` is no word of a condition, which says `field` and one of {}",
                    WORDS.join(", ")
                )),
            }
        }
        conditions.push(condition);
    }
    conditions
}

/// What is wrong with the `where` of `contract`, a sentence each.
pub(super) fn check(contract: &Contract) -> Vec<String> {
    let source = &contract.source;
    let mut wrong = Vec::new();
    if source.r#where.is_empty() {
        return wrong;
    }
    if source.kind != "event" || source.items.is_empty() {
        wrong.push(
            "`[source] where` picks among an event's items: say it of an event that carries them (`items = \
             \"items\"`)"
                .into(),
        );
    }
    if source.r#where.len() > MOST_CONDITIONS {
        wrong.push(format!("`[source] where` says at most {MOST_CONDITIONS} conditions"));
    }
    for (at, condition) in source.r#where.iter().enumerate() {
        let named = format!("condition {} of `[source] where`", at + 1);
        if condition.field.is_empty() {
            wrong.push(format!("{named} names no field: `field = \"status\"`"));
        }
        match condition.words() {
            0 => wrong.push(format!("{named} says no word: one of {}", WORDS.join(", "))),
            1 => {}
            _ => wrong.push(format!("{named} says one word, and it says more: one condition each")),
        }
        let many = condition.any.as_ref().map_or(0, Vec::len)
            + condition.not.as_ref().and_then(Value::as_array).map_or(0, Vec::len);
        if many > MOST_VALUES {
            wrong.push(format!("{named} lists at most {MOST_VALUES} values"));
        }
    }
    wrong
}

/// The `where` of `source` written as TOML, a condition a line; nothing where it says none.
pub(super) fn render(source: &Source, out: &mut String) {
    if source.r#where.is_empty() {
        return;
    }
    let quoted = |value: &Value| match value {
        Value::String(text) => Value::String(text.clone()).to_string(),
        other => other.to_string(),
    };
    out.push_str("where = [\n");
    for condition in &source.r#where {
        let word = match condition {
            Condition { is: Some(is), .. } => format!("is = {}", quoted(is)),
            Condition { any: Some(any), .. } => {
                format!("in = [{}]", any.iter().map(quoted).collect::<Vec<_>>().join(", "))
            }
            Condition { not: Some(Value::Array(many)), .. } => {
                format!("not = [{}]", many.iter().map(quoted).collect::<Vec<_>>().join(", "))
            }
            Condition { not: Some(not), .. } => format!("not = {}", quoted(not)),
            Condition { starts: Some(starts), .. } => {
                format!("starts = {}", quoted(&Value::String(starts.clone())))
            }
            Condition { at_least: Some(least), .. } => format!("at_least = {}", quoted(least)),
            _ => continue,
        };
        out.push_str(&format!(
            "  {{ field = {}, {word} }},\n",
            quoted(&Value::String(condition.field.clone()))
        ));
    }
    out.push_str("]\n");
}
