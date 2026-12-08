//! What is wrong with a manifest, collected as it is read: each a sentence
//! saying where. Every part of a manifest is read through one, so that all
//! that is wrong is said at once. It came out of [`crate::extension`] when
//! that file was at its ceiling.

use serde_json::{Map, Value, json};

use crate::extension::Args;
use crate::reading::expr;
use crate::reading::template::{self, Cond, Template};

/// Collects what is wrong with a manifest, each as a sentence saying where.
pub struct Check {
    pub(crate) problems: Vec<String>,
}

impl Check {
    pub fn problem(&mut self, at: &str, what: impl std::fmt::Display) {
        self.problems.push(format!("`{at}` {what}"));
    }

    /// The fields of a mapping, refusing any that are not known: a manifest
    /// that accepts anything cannot say what was misspelled.
    pub fn fields<'a>(
        &mut self,
        at: &str,
        value: &'a Value,
        known: &[&str],
    ) -> Option<&'a Map<String, Value>> {
        let Some(map) = value.as_object() else {
            self.problem(at, "must be a mapping");
            return None;
        };
        for key in map.keys().filter(|key| !known.contains(&key.as_str())) {
            self.problem(
                &format!("{at}.{key}"),
                format!("is not a known field; it can have: {}", known.join(", ")),
            );
        }
        Some(map)
    }

    pub fn text(&mut self, at: &str, value: Option<&Value>, needed: bool) -> String {
        match value {
            Some(Value::String(text)) if !text.trim().is_empty() => text.trim().to_string(),
            None | Some(Value::Null) if !needed => String::new(),
            None | Some(Value::Null) => {
                self.problem(at, "is needed");
                String::new()
            }
            Some(_) => {
                self.problem(at, "must be text");
                String::new()
            }
        }
    }

    pub fn template(&mut self, at: &str, value: Option<&Value>) -> Option<Template> {
        let text = match value? {
            Value::String(text) => text.clone(),
            Value::Null => return None,
            other => expr::display(other),
        };
        match Template::parse(&text) {
            Ok(template) => Some(template),
            Err(err) => {
                self.problem(at, format!("does not read as an expression: {}", err.message));
                None
            }
        }
    }

    pub fn cond(&mut self, at: &str, value: Option<&Value>) -> Option<Cond> {
        let text = match value? {
            Value::String(text) => text.clone(),
            Value::Null => return None,
            other => expr::display(other),
        };
        match Cond::parse(&text) {
            Ok(cond) => Some(cond),
            Err(err) => {
                self.problem(at, format!("does not read as a condition: {}", err.message));
                None
            }
        }
    }

    /// A list whose every `${ }` reads; the values are kept as written and
    /// filled in when used.
    pub fn list(&mut self, at: &str, value: Option<&Value>) -> Vec<Value> {
        let items = match value {
            Some(Value::Array(items)) => items.clone(),
            None | Some(Value::Null) => return Vec::new(),
            Some(_) => {
                self.problem(at, "must be a list");
                return Vec::new();
            }
        };
        for item in &items {
            template::each_template(item, &mut |text| {
                if let Err(err) = Template::parse(text) {
                    self.problem(
                        at,
                        format!("has `{text}`, which does not read as an expression: {}", err.message),
                    );
                }
            });
        }
        items
    }

    /// How a program is started: a list of entries, each a list of
    /// arguments that are always passed, or a mapping with `when` and
    /// `args` (and `each`, a list they are passed once for each of). An agent's turn and a package's action say it the same way.
    pub fn args(&mut self, at: &str, value: Option<&Value>) -> Vec<Args> {
        let mut args = Vec::new();
        for (index, entry) in value.and_then(Value::as_array).into_iter().flatten().enumerate() {
            let at = format!("{at}[{index}]");
            match entry {
                Value::Array(_) => {
                    args.push(Args { when: None, each: None, args: self.list(&at, Some(entry)) })
                }
                Value::String(_) => {
                    args.push(Args { when: None, each: None, args: self.list(&at, Some(&json!([entry]))) })
                }
                _ => {
                    if let Some(map) = self.fields(&at, entry, &["when", "each", "args"]) {
                        let when = self.cond(&format!("{at}.when"), map.get("when"));
                        let each = self.template(&format!("{at}.each"), map.get("each"));
                        args.push(Args {
                            when,
                            each,
                            args: self.list(&format!("{at}.args"), map.get("args")),
                        });
                    }
                }
            }
        }
        if value.is_some_and(|value| !value.is_array() && !value.is_null()) {
            self.problem(at, "must be a list");
        }
        args
    }
}
