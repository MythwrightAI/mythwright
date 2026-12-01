//! What a saved request checks of each answer it is given, as Postman's
//! tests do: its status, a value of the JSON that came back found by a
//! path (equal to something, there at all, or matching a pattern), and how
//! soon it came. Functions of plain values, with their cases in the
//! suite's `checks.rs`.
//!
//! The checks are kept with the request, a line each, as its query and
//! headers are:
//!
//! ```text
//! status is 200
//! status is 2xx
//! $.data.title equals "Pack an order"
//! $.data.labels[0] exists
//! $.id matches ^shop-\d+$
//! within 500 ms
//! ```
//!
//! What came of each is kept with the answer it was run on, a line each
//! (`passed: status is 200`, `failed: status is 200: it was 404`), and
//! whether every one held.

use kernel::{Error, Result};
use serde_json::Value;

/// One check, as it is read from its line.
#[derive(Clone, Debug, PartialEq)]
pub enum Check {
    /// The status is this one (`200`), or of this hundred (`2xx`, held as `2`).
    Status(Status),
    /// A value found by a path in the JSON that came back.
    Value { path: Vec<Step>, written: String, is: Is },
    /// It was answered within so many milliseconds.
    Within(u64),
}

/// A status a check asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Exactly(u16),
    Of(u16),
}

/// What a value found by a path is to be.
#[derive(Clone, Debug, PartialEq)]
pub enum Is {
    /// Equal to this, as JSON: a number to the same number however it is written.
    Equals(Value),
    /// There at all, whatever it is, `null` included.
    Exists,
    /// Text that this pattern finds something in (a value that is not
    /// text is matched as its JSON is written).
    Matches(String),
}

/// One step of a path into JSON: a key of an object, or a place in a list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    Key(String),
    At(usize),
}

/// What came of one check on one answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Came {
    /// The check as it is written.
    pub check: String,
    pub passed: bool,
    /// Why it failed, where it did: what was found instead.
    pub why: Option<String>,
}

impl Came {
    /// The line it is kept as: `passed: <check>`, or `failed: <check>: <why>`.
    pub fn line(&self) -> String {
        match (&self.why, self.passed) {
            (_, true) => format!("passed: {}", self.check),
            (Some(why), false) => format!("failed: {}: {why}", self.check),
            (None, false) => format!("failed: {}", self.check),
        }
    }
}

/// What an answer is, as far as a check reads it.
#[derive(Clone, Copy, Debug)]
pub struct Answer<'a> {
    pub status: u16,
    pub ms: u64,
    /// What came back, as text: read as JSON by a check of a value.
    pub body: &'a str,
}

/// Each check of the lines `said`, with the line it was read from: a line
/// of nothing is passed over, and one that is no check is refused by what
/// it says.
pub fn read(said: &str) -> Result<Vec<(String, Check)>> {
    let mut read = Vec::new();
    for line in said.lines().map(str::trim).filter(|line| !line.is_empty()) {
        read.push((line.to_string(), check(line)?));
    }
    Ok(read)
}

/// The check one line says.
pub fn check(line: &str) -> Result<Check> {
    let wrong = |why: &str| {
        Error::invalid(format!(
            "`{line}` is no check{why}: a check is a line, as `status is 200`, `status is 2xx`, \
             `$.data.title equals \"Shop\"`, `$.data.id exists`, `$.id matches ^shop-` or `within 500 ms`"
        ))
    };
    let words: Vec<&str> = line.split_whitespace().collect();
    let first = words.first().map(|word| word.to_ascii_lowercase()).unwrap_or_default();
    if first == "status" {
        let said = match words.get(1).map(|word| word.to_ascii_lowercase()) {
            Some(word) if word == "is" => words.get(2..).unwrap_or_default(),
            _ => words.get(1..).unwrap_or_default(),
        };
        let [status] = said else { return Err(wrong(": say one status after `status is`")) };
        return status_of(status).map(Check::Status).ok_or_else(|| {
            wrong(&format!(
                ": `{status}` is no status, which is a number from 100 to 599 or a hundred of them, as `2xx`"
            ))
        });
    }
    if first == "within" {
        let said: String = words.get(1..).unwrap_or_default().concat().to_ascii_lowercase();
        return within(&said).map(Check::Within).ok_or_else(|| {
            wrong(&format!(": `{}` is no time to be answered in, which is a number of milliseconds, as `500 ms`, or seconds, as `2 s`", words.get(1..).unwrap_or_default().join(" ")))
        });
    }
    if first.starts_with('$') {
        let (written, rest) = split_path(line);
        let path = path(written)?;
        let rest = rest.trim_start();
        let (verb, value) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
        let value = value.trim();
        let is = match verb.to_ascii_lowercase().as_str() {
            "exists" if value.is_empty() => Is::Exists,
            "equals" if !value.is_empty() => {
                Is::Equals(serde_json::from_str(value).unwrap_or_else(|_| Value::String(value.to_string())))
            }
            "matches" if !value.is_empty() => {
                regex_lite::Regex::new(value)
                    .map_err(|err| wrong(&format!(": `{value}` is no pattern ({err})")))?;
                Is::Matches(value.to_string())
            }
            _ => {
                return Err(wrong(
                    ": after a path comes `equals` and a value, `exists`, or `matches` and a pattern",
                ));
            }
        };
        return Ok(Check::Value { path, written: written.to_string(), is });
    }
    Err(wrong(""))
}

/// `200` as exactly that, `2xx` as any of the two hundreds.
fn status_of(said: &str) -> Option<Status> {
    let said = said.to_ascii_lowercase();
    if let Some(hundred) = said.strip_suffix("xx") {
        let hundred: u16 = hundred.parse().ok()?;
        return (1..=5).contains(&hundred).then_some(Status::Of(hundred));
    }
    let status: u16 = said.parse().ok()?;
    (100..=599).contains(&status).then_some(Status::Exactly(status))
}

/// A time to be answered in, written together: `500ms`, `500`, `2s`.
fn within(said: &str) -> Option<u64> {
    let (number, times) = match said.strip_suffix("ms") {
        Some(number) => (number, 1),
        None => match said.strip_suffix('s') {
            Some(number) => (number, 1000),
            None => (said, 1),
        },
    };
    let number: u64 = number.parse().ok()?;
    (number > 0).then(|| number.saturating_mul(times))
}

/// The path at the head of a line, and what comes after it: a path ends at
/// the first space that is not inside `["…"]`.
fn split_path(line: &str) -> (&str, &str) {
    let mut quoted = false;
    let mut escaped = false;
    for (at, letter) in line.char_indices() {
        match letter {
            _ if escaped => escaped = false,
            '\\' if quoted => escaped = true,
            '"' => quoted = !quoted,
            letter if letter.is_whitespace() && !quoted => return (&line[..at], &line[at..]),
            _ => {}
        }
    }
    (line, "")
}

/// The steps a path says, from the top of the JSON (`$`): `.key`, `[2]`,
/// and `["a key with spaces"]`, as the client writes where two answers
/// differ.
pub fn path(said: &str) -> Result<Vec<Step>> {
    let wrong = |why: &str| {
        Error::invalid(format!(
            "`{said}` is no path {why}: a path begins `$` and goes on by `.key`, `[0]` or `[\"a key\"]`, as \
             `$.data.labels[0]`"
        ))
    };
    let Some(mut rest) = said.strip_prefix('$') else { return Err(wrong("into what came back")) };
    let mut steps = Vec::new();
    while !rest.is_empty() {
        if let Some(after) = rest.strip_prefix('.') {
            let end = after.find(['.', '[']).unwrap_or(after.len());
            let key = &after[..end];
            if key.is_empty() {
                return Err(wrong("(a `.` with no key after it)"));
            }
            steps.push(Step::Key(key.to_string()));
            rest = &after[end..];
        } else if let Some(after) = rest.strip_prefix("[\"") {
            let mut key = String::new();
            let mut escaped = false;
            let mut end = None;
            for (at, letter) in after.char_indices() {
                match letter {
                    _ if escaped => {
                        key.push(letter);
                        escaped = false;
                    }
                    '\\' => escaped = true,
                    '"' => {
                        end = Some(at);
                        break;
                    }
                    letter => key.push(letter),
                }
            }
            let Some(end) = end else { return Err(wrong("(a quoted key that is not closed)")) };
            rest = after[end + 1..]
                .strip_prefix(']')
                .ok_or_else(|| wrong("(a quoted key not closed by `]`)"))?;
            steps.push(Step::Key(key));
        } else if let Some(after) = rest.strip_prefix('[') {
            let end = after.find(']').ok_or_else(|| wrong("(a `[` not closed)"))?;
            let at: usize =
                after[..end].trim().parse().map_err(|_| wrong("(a place in a list is a number from 0)"))?;
            steps.push(Step::At(at));
            rest = &after[end + 1..];
        } else {
            return Err(wrong("(after `$` comes `.`, or `[`)"));
        }
    }
    Ok(steps)
}

/// What `path` finds in `value`, where it finds anything.
pub fn at<'a>(value: &'a Value, path: &[Step]) -> Option<&'a Value> {
    path.iter().try_fold(value, |value, step| match step {
        Step::Key(key) => value.as_object()?.get(key),
        Step::At(at) => value.as_array()?.get(*at),
    })
}

/// Whether two values are the same as JSON: a number the same number
/// however it was written (`5` and `5.0`).
pub fn same(one: &Value, other: &Value) -> bool {
    match (one, other) {
        (Value::Number(one), Value::Number(other)) => one.as_f64() == other.as_f64(),
        (Value::Array(one), Value::Array(other)) => {
            one.len() == other.len() && one.iter().zip(other).all(|(one, other)| same(one, other))
        }
        (Value::Object(one), Value::Object(other)) => {
            one.len() == other.len()
                && one.iter().all(|(key, value)| other.get(key).is_some_and(|theirs| same(value, theirs)))
        }
        _ => one == other,
    }
}

/// What came of `check`, written `written`, on `answer`.
pub fn held(written: &str, check: &Check, answer: Answer) -> Came {
    let came = |why: Option<String>| Came { check: written.to_string(), passed: why.is_none(), why };
    match check {
        Check::Status(Status::Exactly(status)) => {
            came((answer.status != *status).then(|| format!("it was {}", answer.status)))
        }
        Check::Status(Status::Of(hundred)) => {
            came((answer.status / 100 != *hundred).then(|| format!("it was {}", answer.status)))
        }
        Check::Within(most) => came((answer.ms > *most).then(|| format!("it took {} ms", answer.ms))),
        Check::Value { path, written: at_said, is } => {
            let Ok(body) = serde_json::from_str::<Value>(answer.body) else {
                return came(Some("what came back is not JSON".into()));
            };
            let found = at(&body, path);
            came(match (is, found) {
                (_, None) => Some(format!("nothing is at `{at_said}`")),
                (Is::Exists, Some(_)) => None,
                (Is::Equals(wanted), Some(found)) => {
                    (!same(wanted, found)).then(|| format!("it was {}", shown(found)))
                }
                (Is::Matches(pattern), Some(found)) => {
                    let text = match found {
                        Value::String(text) => text.clone(),
                        other => other.to_string(),
                    };
                    // Read when it was kept; a pattern that no longer reads is a check that fails.
                    match regex_lite::Regex::new(pattern) {
                        Ok(pattern) if pattern.is_match(&text) => None,
                        Ok(_) => Some(format!("it was {}", shown(found))),
                        Err(err) => Some(format!("the pattern does not read ({err})")),
                    }
                }
            })
        }
    }
}

/// Every check of `said` on `answer`, in order: none where it says none.
pub fn run(said: &str, answer: Answer) -> Result<Vec<Came>> {
    Ok(read(said)?.iter().map(|(written, check)| held(written, check, answer)).collect())
}

/// Whether everything that came of the checks passed: nothing where there was none to run.
pub fn passed(came: &[Came]) -> Option<bool> {
    (!came.is_empty()).then(|| came.iter().all(|one| one.passed))
}

/// A value as a failed check says it was: short enough to read on one line.
fn shown(value: &Value) -> String {
    let text = value.to_string();
    match text.char_indices().nth(80) {
        Some((at, _)) => format!("{}…", &text[..at]),
        None => text,
    }
}
