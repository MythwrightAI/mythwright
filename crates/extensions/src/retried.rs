//! A turn tried once more where its program met a file of its own while
//! something else was writing it (card 644).
//!
//! A program reads its sign-in and its settings from files as it starts,
//! and the person's own copy of it rewrites them now and then: a turn
//! started in that moment finds one empty or half written and ends at
//! once, though nothing is wrong a second later. What such a failure looks
//! like is the package's to say, under `agent.retry`: the files, the words
//! its program says of one it could not read, and how soon a turn must
//! have ended to be such a failure. The application knows no program's
//! files, and tries a turn once more on what the package says and nothing
//! else (`agents::turns`).

use std::time::Duration;

use serde_json::Value;

use crate::adapter::Failure;
use crate::extension::Check;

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
    /// How soon a turn must have ended for its failure to be one of these.
    within: Duration,
    /// How long it waits before it is tried again.
    after: Duration,
}

const FIELDS: &[&str] = &["files", "says", "within", "after"];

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
        let files = words(check, "files");
        let says = words(check, "says").into_iter().map(|said| said.to_lowercase()).collect();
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
        Some(Retry { files, says, within, after })
    }

    /// The file a turn that failed as `failure` says met being written,
    /// where it is one of these: it ended within `within` of when its
    /// program was started (`took_ms` after), and what it said names one
    /// of the package's files and says one of its words of a file it could
    /// not read. `None` where it is any other failure.
    pub fn met(&self, failure: &Failure, took_ms: i64) -> Option<&str> {
        if took_ms < 0 || took_ms as u128 > self.within.as_millis() {
            return None;
        }
        let said = format!("{}\n{}", failure.message, failure.stderr).to_lowercase();
        if !self.says.iter().any(|word| said.contains(word.as_str())) {
            return None;
        }
        // The longest that is named: `.example/settings.json` and not a shorter name inside it.
        let named = self.files.iter().filter(|file| said.contains(&file.to_lowercase()));
        named.max_by_key(|file| file.len()).map(String::as_str)
    }

    /// How long it waits before the turn is tried again.
    pub fn after(&self) -> Duration {
        self.after
    }
}
