//! A caller: someone outside who proves each thing they say by signing it.
//!
//! A key in an address (the daemon's `routes::outside`) says who is
//! calling by what the address holds, so whoever reads the address can call. A service that
//! signs what it sends proves more: that it holds a secret the address
//! never carries, and that what arrived is what it sent. A caller is the
//! description of one such service (which header its signature is in, what
//! it signed, with which of the factory's secrets, and the one topic it may
//! say) and the check of a call against that description.
//!
//! The proof is HMAC-SHA256, which is what such services sign with, and is
//! the `hmac` crate's: nothing here works a proof out for itself. What
//! differs from one service to the next is only where things are put, so
//! that is all a description says:
//!
//! - **where the signature is**: a header, and what comes before the
//!   signature in it (`sha256=`, `v1=`, `v1,`). A header may hold several,
//!   as it does while a service changes its secret; any one may match.
//! - **what was signed**: a line with `{body}` in it, and `{time}` or
//!   `{header:<name>}` where the service signs those too.
//! - **when it was signed**, where the service says: a call older than
//!   `within`, a day at most, is not taken, and one that was taken is not
//!   taken again while it could still be sent again ([`Caller::once`]).
//! - **whose it is**: the project a caller is given to, where whoever
//!   describes it says one ([`Caller::of`]). Most services know nothing of
//!   the factory's projects, and one that writes a `project` of its own
//!   says nothing by it of who here is to hear.
//!
//! A service that signs no time can be sent again by anyone who saw the
//! call, for as long as its secret stands. That is the service's choice
//! and not something that can be made up for here; `docs/behaviours.md`
//! says so where it describes callers.
//!
//! It came out of the daemon (`api`), which offers it under the name it
//! always had (`api::callers`): a caller is a kind of credential, which is
//! this crate's, and what it was handed of a request (its headers) it is
//! handed as a lookup by name, which the route answers from the request.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use behaviour::RESERVED_TOPICS;
use behaviour::is_topic;
use hmac::{Hmac, KeyInit, Mac};
use journal::Once;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use sha2::Sha256;

/// Where callers are kept in the journal's small durable state. Not in a
/// copy of the factory: a copy must not answer for the one it was taken of,
/// and has none of its secrets to check with.
pub const KEPT_AS: &str = "callers";

/// How many signatures one header may offer. A service that is changing its
/// secret sends two; more than a few is somebody making work.
const OFFERED: usize = 8;

/// How old a call may be at most, whatever its caller says. What was taken
/// is kept for as long as it is good, and is good to whoever saw it pass.
const MOST: i64 = 24 * 3600 * 1000;

/// How something is written down as text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Written {
    /// As it is.
    Text,
    #[default]
    Hex,
    Base64,
}

fn as_text() -> Written {
    Written::Text
}

fn the_body() -> String {
    "{body}".to_string()
}

fn five_minutes() -> String {
    "5m".to_string()
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Caller {
    /// The one topic a call that checks is said as.
    pub topic: String,
    /// Which of the factory's secrets the caller signs with, by name.
    pub secret: String,
    /// The header its signature is sent in.
    pub header: String,
    /// What comes before the signature in that header.
    #[serde(default)]
    pub prefix: String,
    /// How the signature is written.
    #[serde(default)]
    pub encoding: Written,
    /// How the secret is written: most are the key as they are, and some
    /// are the key in base64.
    #[serde(default = "as_text")]
    pub key: Written,
    /// What was signed.
    #[serde(default = "the_body")]
    pub signed: String,
    /// The header that says when it was signed, when that is not the header
    /// the signature is in.
    #[serde(default)]
    pub time_header: String,
    /// What comes before the time in its header.
    #[serde(default)]
    pub time_prefix: String,
    /// How old a call may be.
    #[serde(default = "five_minutes")]
    pub within: String,
    /// Nothing signed before this is taken, in milliseconds since 1970:
    /// where `within` was made longer, what was too old by then stays so
    /// ([`Caller::after`]). The daemon's to say, and nobody's who
    /// describes one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub not_before: Option<i64>,
    /// The project what it sends is of, by its id: whoever describes a
    /// caller says it, and nothing a service writes does ([`Caller::of`]).
    /// Written only where there is one: a program from before knows no
    /// such field, and could not read a caller that has it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
    /// When that project was made, in milliseconds since 1970: what tells
    /// it from another made since under its id. The daemon's to say.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_made: Option<i64>,
}

/// Whose what a caller sends is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Of<'a> {
    /// Nobody said: what it sends may name a project itself.
    Unsaid,
    /// This project's.
    Project(&'a str),
    /// This project's, which is not there: in the Trash or deleted, whether
    /// or not another was made under its id since.
    Gone(&'a str),
}

/// Where what a service wrote is kept, of what an event carries, where the
/// daemon says something else in its place ([`Of::placed`]).
pub const SENT: &str = "sent";

impl Of<'_> {
    /// What the event of a call carries, of what was `sent`: the project it
    /// is of is said in `project`, where whatever reads whose an event is
    /// looks. What the service wrote there itself is under [`SENT`], as it
    /// wrote it, and everything else is as it came.
    ///
    /// One whose project is not there is said to be of the factory's own
    /// place with no page's place beside it, which only whoever opens every
    /// project is told of (`journal`'s `whose`): neither a project the
    /// service names, nor a workspace, nor its topic has anybody else hear.
    pub fn placed(&self, sent: Value) -> Value {
        let (project, written): (&str, &[&str]) = match self {
            Of::Unsaid => return sent,
            Of::Project(project) => (project, &["project"]),
            Of::Gone(_) => (kernel::place::FACTORY, &["project", "place"]),
        };
        let mut data = match sent {
            Value::Object(data) => data,
            other => return other,
        };
        let mut own = Map::new();
        for key in written {
            if data.get(*key).is_some_and(|one| *key != "project" || one != project) {
                own.extend(data.remove_entry(*key));
            }
        }
        if !own.is_empty() {
            // And what it called by that very word, so that nothing of it is lost.
            own.extend(data.remove_entry(SENT));
            data.insert(SENT.into(), own.into());
        }
        data.insert("project".into(), project.into());
        data.into()
    }
}

/// Whether a caller, as it is `kept`, says no project. Read from what is
/// kept and not from a [`Caller`], so that one this program cannot read is
/// asked all the same.
pub fn unplaced(kept: &Value) -> bool {
    kept.get("project").and_then(Value::as_str).is_none_or(str::is_empty)
}

/// Why `name` may not be a caller's name, if it may not. A name is the end
/// of an address, and is said in events.
pub fn misnamed(name: &str) -> Option<String> {
    let mut letters = name.chars();
    let right = letters.next().is_some_and(|first| first.is_ascii_lowercase() || first.is_ascii_digit())
        && letters.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '-' | '_'))
        && name.len() <= 100;
    (!right).then(|| {
        format!(
            "`{name}` cannot be a caller's name: use lowercase letters, digits, `-` and `_`, beginning with a \
             letter or a digit, such as `payments`"
        )
    })
}

/// A part of what was signed.
enum Part<'a> {
    Said(&'a str),
    Body,
    Time,
    Header(&'a str),
}

/// A call that checked.
#[derive(Debug, PartialEq, Eq)]
pub struct Proved {
    /// The signature that matched: the bytes it stood for, as hex.
    pub signature: String,
    /// When the caller says it signed, in milliseconds since 1970, if it
    /// says.
    pub at: Option<i64>,
}

impl Caller {
    /// Whether the caller says when it signed.
    pub fn timed(&self) -> bool {
        !self.time_header.is_empty() || !self.time_prefix.is_empty()
    }

    fn time_header(&self) -> &str {
        if self.time_header.is_empty() { &self.header } else { &self.time_header }
    }

    /// How old a call may be, in milliseconds: never more than a day, for
    /// one described as longer before there was a most.
    pub fn within_ms(&self) -> Result<i64, String> {
        let within = kernel::duration::parse(&self.within).map_err(|err| format!("`within`: {err}"))?;
        Ok(i64::try_from(within).unwrap_or(MOST).min(MOST))
    }

    /// This description as it is kept in place of `before`, the one there
    /// was, at `now`. What was taken is remembered until its signature
    /// stops being good, and then let go; a longer `within` would make it
    /// good again with nobody remembering it. So what was too old when it
    /// was made longer is never taken.
    pub fn after(self, before: Option<&Caller>, now: i64) -> Caller {
        let Some(before) = before else { return Caller { not_before: None, ..self } };
        let (was, is) = (before.within_ms().unwrap_or(MOST), self.within_ms().unwrap_or(MOST));
        let not_before = if is > was { Some(now - was) } else { None };
        Caller { not_before: not_before.max(before.not_before), ..self }
    }

    /// This caller given to `project`, by its id and when it was made; or
    /// to none. Everything else of it stays as it is.
    pub fn given(self, project: Option<(String, i64)>) -> Caller {
        let (project, project_made) = project.unzip();
        Caller { project, project_made, ..self }
    }

    /// The project it was given to, as [`Caller::given`] takes one.
    pub fn given_to(&self) -> Option<(String, i64)> {
        self.project.clone().zip(self.project_made)
    }

    /// Whose what it sends is, where the project there is now under the id
    /// it was given to was made at `made` (nothing where there is none).
    pub fn of(&self, made: Option<i64>) -> Of<'_> {
        match self.project.as_deref() {
            None => Of::Unsaid,
            Some(project) if made.is_some() && made == self.project_made => Of::Project(project),
            Some(project) => Of::Gone(project),
        }
    }

    /// What a call that `name` proved is said once for, where it says when
    /// it was signed: its signature, for as long as it is good, which is
    /// `within` after it was signed and not after it came.
    pub fn once(&self, name: &str, proved: &Proved) -> Option<Once> {
        let until = proved.at? + self.within_ms().unwrap_or(MOST);
        Some(Once { of: format!("caller:{name}"), what: proved.signature.clone(), until })
    }

    fn parts(&self) -> Result<Vec<Part<'_>>, String> {
        let (mut parts, mut rest) = (Vec::new(), self.signed.as_str());
        while let Some(open) = rest.find('{') {
            let Some(close) = rest[open..].find('}') else {
                break;
            };
            let (before, name) = (&rest[..open], &rest[open + 1..open + close]);
            if !before.is_empty() {
                parts.push(Part::Said(before));
            }
            parts.push(match name {
                "body" => Part::Body,
                "time" => Part::Time,
                _ => match name.strip_prefix("header:").map(str::trim).filter(|name| !name.is_empty()) {
                    Some(header) => Part::Header(header),
                    None => {
                        return Err(format!(
                            "`signed` has `{{{name}}}` in it, and what can stand there is `{{body}}`, `{{time}}` or \
                             `{{header:<name>}}`"
                        ));
                    }
                },
            });
            rest = &rest[open + close + 1..];
        }
        if !rest.is_empty() {
            parts.push(Part::Said(rest));
        }
        Ok(parts)
    }

    /// Why this is not a description of a caller, if it is not.
    pub fn refused(&self) -> Option<String> {
        if !is_topic(&self.topic) {
            return Some(format!("`{}` is not a topic; use lowercase words joined by dots", self.topic));
        }
        if RESERVED_TOPICS.contains(&self.topic.split('.').next().unwrap_or_default()) {
            return Some(format!(
                "`{}` is in a namespace only the system may publish under; a caller says a topic of your \
                 blueprint's own",
                self.topic
            ));
        }
        if self.header.trim().is_empty() || self.header.contains(char::is_whitespace) {
            return Some("`header` is the name of the header the caller's signature is sent in".to_string());
        }
        if self.encoding == Written::Text {
            return Some("a signature is written as `hex` or as `base64`".to_string());
        }
        let parts = match self.parts() {
            Ok(parts) => parts,
            Err(why) => return Some(why),
        };
        let has = |wanted: fn(&Part<'_>) -> bool| parts.iter().any(wanted);
        if !has(|part| matches!(part, Part::Body)) {
            return Some(
                "`signed` has no `{body}` in it: a signature that does not cover what was sent would let anything \
                 be sent under it"
                    .to_string(),
            );
        }
        match (self.timed(), has(|part| matches!(part, Part::Time))) {
            (true, false) => {
                return Some(
                    "the caller says when it signed, and `signed` has no `{time}` in it: a time that was not \
                     signed can be written by anyone, and proves nothing"
                        .to_string(),
                );
            }
            (false, true) => {
                return Some(
                    "`signed` has `{time}` in it, and nothing says where the time is: give `time_header`, or \
                     `time_prefix` if it is in the header the signature is in"
                        .to_string(),
                );
            }
            _ => {}
        }
        match kernel::duration::parse(&self.within) {
            Err(err) => Some(format!("`within`: {err}")),
            Ok(within) if i64::try_from(within).is_ok_and(|within| within <= MOST) => None,
            Ok(_) => Some(format!(
                "`within` is a day at most (`1d`), and this says `{}`: what a service sent is good to whoever \
                 saw it pass for that long. Five minutes is what most services need",
                self.within
            )),
        }
    }

    /// Whether `body`, sent with the headers `headers` finds by name (each
    /// as text, or nothing where there is none that is text), was signed
    /// by a holder of `secret`; and if it was not, a sentence for whoever
    /// is setting the caller up. Never says anything of the secret.
    pub fn proves<'h>(
        &self,
        secret: &str,
        headers: impl Fn(&str) -> Option<&'h str>,
        body: &[u8],
        now: i64,
    ) -> Result<Proved, String> {
        let header = |name: &str| -> Result<&'h str, String> {
            headers(name).ok_or_else(|| format!("this call has no `{name}` header"))
        };
        let offered = after(header(&self.header)?, &self.prefix);
        if offered.is_empty() {
            return Err(format!(
                "the `{}` header has no signature after `{}` in it",
                self.header, self.prefix
            ));
        }
        let (time, at) = match self.timed() {
            false => ("", None),
            true => {
                let name = self.time_header();
                let said = after(header(name)?, &self.time_prefix).first().copied().unwrap_or_default();
                let number = said.parse::<i64>().ok().filter(|number| *number > 0).ok_or_else(|| {
                    format!("the `{name}` header does not say when this was signed, as a number")
                })?;
                // Seconds since 1970, as nearly every service says it, or
                // milliseconds: a number this large in seconds is thousands
                // of years off.
                let at = if number < 100_000_000_000 { number.saturating_mul(1000) } else { number };
                if (now - at).abs() > self.within_ms()? {
                    return Err(format!(
                        "this call says it was signed more than {} from now, and one that old is not taken",
                        kernel::duration::format(self.within_ms()? as u64)
                    ));
                }
                if self.not_before.is_some_and(|before| at < before) {
                    return Err(
                        "this call says it was signed before this caller was told to take older ones, when \
                                it was too old already"
                            .to_string(),
                    );
                }
                (said, Some(at))
            }
        };
        let key = match self.key {
            Written::Text => secret.as_bytes().to_vec(),
            other => read(secret.trim(), other).ok_or_else(|| {
                format!("the secret `{}` is not written the way this caller says", self.secret)
            })?,
        };
        let mut signing = Hmac::<Sha256>::new_from_slice(&key)
            .map_err(|_| format!("the secret `{}` cannot be signed with", self.secret))?;
        for part in self.parts()? {
            match part {
                Part::Said(text) => signing.update(text.as_bytes()),
                Part::Body => signing.update(body),
                Part::Time => signing.update(time.as_bytes()),
                Part::Header(name) => signing.update(header(name)?.as_bytes()),
            }
        }
        for signature in offered.into_iter().take(OFFERED) {
            // Compared in the same time whatever it is, which is the
            // crate's doing.
            // Remembered as the bytes it stands for, written one way: the
            // same signature in other letters is the same call sent again.
            let sent = read(signature, self.encoding);
            if let Some(sent) = sent.filter(|sent| signing.clone().verify_slice(sent).is_ok()) {
                let signature = sent.iter().map(|byte| format!("{byte:02x}")).collect();
                return Ok(Proved { signature, at });
            }
        }
        Err("the signature does not match what was sent: it was signed with another secret, or what arrived is not \
             what was signed"
            .to_string())
    }
}

/// What follows `prefix` in `value` wherever a part of it begins (at the
/// start, or after a comma or a space), up to the next comma or space.
/// With no prefix, every part.
fn after<'a>(value: &'a str, prefix: &str) -> Vec<&'a str> {
    let ends = |c: char| c == ',' || c == ' ';
    if prefix.is_empty() {
        return value.split(ends).filter(|part| !part.is_empty()).collect();
    }
    let mut found = Vec::new();
    for (at, _) in value.char_indices() {
        let begins = at == 0 || value[..at].ends_with(ends);
        if let (true, Some(rest)) = (begins, value[at..].strip_prefix(prefix)) {
            let part = rest.split(ends).next().unwrap_or_default();
            if !part.is_empty() {
                found.push(part);
            }
        }
    }
    found
}

/// The bytes `text` stands for.
fn read(text: &str, written: Written) -> Option<Vec<u8>> {
    match written {
        Written::Text => Some(text.as_bytes().to_vec()),
        Written::Base64 => STANDARD.decode(text).ok(),
        Written::Hex => {
            let digits = text.as_bytes();
            if !digits.len().is_multiple_of(2) {
                return None;
            }
            digits
                .chunks(2)
                .map(|pair| {
                    let digit = |byte: u8| (byte as char).to_digit(16).map(|digit| digit as u8);
                    Some(digit(pair[0])? << 4 | digit(pair[1])?)
                })
                .collect()
        }
    }
}
