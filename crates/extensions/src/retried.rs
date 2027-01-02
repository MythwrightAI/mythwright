//! A file may be half written at startup and a shared sign-in can expire
//! at any time. The package names the failures that warrant one fresh start.

use std::time::Duration;

use serde_json::Value;

use crate::adapter::Failure;
use crate::extension::Check;

/// Which package rule matched the failure.
#[derive(Debug, PartialEq, Eq)]
pub enum Cause {
    File(String),
    Renewal,
}

/// What a package says under `agent.retry`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Retry {
    /// The files of its program's own that it reads as it starts, as its
    /// program names them where it says one could not be read
    /// (`.example.json`, `.example/settings.json`).
    files: Vec<String>,
    /// What its program says of a file it could not read: any of them,
    /// in any case (`empty`, `unexpected end of JSON input`).
    says: Vec<String>,
    /// What its program says when it cannot renew a shared sign-in.
    renewal: Vec<String>,
    /// How soon a file error must occur to count as a startup failure.
    within: Duration,
    /// How long it waits before it is tried again.
    after: Duration,
}

const FIELDS: &[&str] = &["files", "says", "renewal", "within", "after"];

/// How soon after it began a turn that met one has ended, where the package does not say.
const WITHIN: Duration = Duration::from_secs(10);
/// How long it waits before the turn is tried again, where the package does not say.
const AFTER: Duration = Duration::from_secs(2);

impl Retry {
    /// Reads what a manifest says under `agent.retry`.
    pub fn read(check: &mut Check, value: &Value) -> Option<Retry> {
        let at = "agent.retry";
        let map = check.fields(at, value, FIELDS)?;
        let words = |check: &mut Check, field: &str| -> Vec<String> {
            let at = format!("{at}.{field}");
            match map.get(field) {
                Some(Value::Array(items)) => {
                    let mut said = Vec::new();
                    for item in items {
                        match item.as_str().map(str::trim).filter(|item| !item.is_empty()) {
                            Some(item) => said.push(item.to_string()),
                            None => {
                                check.problem(&at, format!("lists {item}, which is not a word to look for"))
                            }
                        }
                    }
                    if said.is_empty() {
                        check.problem(&at, "is empty: it needs at least one");
                    }
                    said
                }
                None | Some(Value::Null) => {
                    check.problem(&at, "is needed");
                    Vec::new()
                }
                Some(_) => {
                    check.problem(&at, "must be a list");
                    Vec::new()
                }
            }
        };
        let lower =
            |items: Vec<String>| items.into_iter().map(|word| word.to_lowercase()).collect::<Vec<_>>();
        let renewal = if map.contains_key("renewal") { lower(words(check, "renewal")) } else { Vec::new() };
        let (files, says) = if renewal.is_empty() || map.contains_key("files") || map.contains_key("says") {
            (words(check, "files"), lower(words(check, "says")))
        } else {
            (Vec::new(), Vec::new())
        };
        let mut period = |field: &str, usual: Duration| match map.get(field) {
            None | Some(Value::Null) => usual,
            Some(Value::String(period)) => match kernel::duration::parse(period) {
                Ok(millis) if millis > 0 => Duration::from_millis(millis),
                Ok(_) => {
                    check.problem(&format!("{at}.{field}"), "must be longer than nothing");
                    usual
                }
                Err(why) => {
                    check.problem(&format!("{at}.{field}"), why);
                    usual
                }
            },
            Some(_) => {
                check.problem(&format!("{at}.{field}"), "must be a duration, such as 5s");
                usual
            }
        };
        let (within, after) = (period("within", WITHIN), period("after", AFTER));
        Some(Retry { files, says, renewal, within, after })
    }

    /// A sign-in can expire even after the program has worked for hours.
    pub fn met(&self, failure: &Failure, took_ms: i64) -> Option<Cause> {
        if took_ms < 0 {
            return None;
        }
        let said = format!("{}\n{}", failure.message, failure.stderr).to_lowercase();
        if self.renewal.iter().any(|word| said.contains(word)) {
            return Some(Cause::Renewal);
        }
        if took_ms as u128 > self.within.as_millis()
            || !self.says.iter().any(|word| said.contains(word.as_str()))
        {
            return None;
        }
        // The longest that is named: `.example/settings.json` and not a shorter name inside it.
        let named = self.files.iter().filter(|file| said.contains(&file.to_lowercase()));
        named.max_by_key(|file| file.len()).cloned().map(Cause::File)
    }

    /// How long it waits before the turn is tried again.
    pub fn after(&self) -> Duration {
        self.after
    }
}
