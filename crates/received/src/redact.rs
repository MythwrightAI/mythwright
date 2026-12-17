//! What a project's telemetry is redacted by, before anything of it is kept (card 1122, O8; `docs/design/otel.md`
//! §10): as OpenTelemetry's own practice has it, redacted where it is received and never after, an allowlist over a
//! blocklist, and a value a person groups by hashed rather than kept.
//!
//! - **The project's own secrets** (those its environments keep): wherever one's text appears inside a value, it is
//!   [`SECRET`]. Always on. A secret shorter than [`SHORTEST_SECRET`] is not sought: it cannot be told from text.
//! - **Known patterns**, each on unless the project turns it off ([`Pattern`]): bearer tokens, the values of
//!   `Authorization` and `Cookie` headers (an attribute named for one, `http.request.header.authorization`), private key
//!   blocks, card numbers (Luhn-checked), emails.
//! - **Only the keys named** ([`Rules::allowed`]): where a project names them, every other attribute is dropped, but
//!   those a row is made of ([`ALWAYS_KEPT`]).
//! - **Hashed keys** ([`Rules::hashed`]): a value of a key a project groups by is kept as a keyed hash, the same for
//!   the same value within the project and another in another project, never the value.
//!
//! - **An attribute's name** is masked as its value is ([`Redaction::names`], card 1542): an application may as well
//!   key something by a secret or an address. Two names that come to one word are told apart, so neither value is lost.
//!   What a project names (the keys kept, the keys hashed) and a header are known by the name as it was sent.
//!
//! What is redacted is what a decoder reads, before an item is made of it ([`Redacting`], a [`Sink`] in front of
//! another): so no item, no event and no row is made of anything unredacted, and a digest an item's id is made of is
//! of what is redacted too. What it did is counted by rule ([`Counts`]), never what it found.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use hmac::{Hmac, KeyInit, Mac};
use regex_lite::{Captures, Regex};
use serde_json::{Map, Value, json};
use sha2::Sha256;

use crate::model::{Log, Metric, Point, Resource, Scope, Sink, Span};
use crate::value::{Any, Attrs, Writer, hex};

/// What a project's secret is masked as, wherever it appears.
pub const SECRET: &str = "‹secret›";
/// A secret shorter than this many bytes is not sought: a word that short is found in ordinary text.
pub const SHORTEST_SECRET: usize = 6;
/// The attributes a row is made of, which an allowlist keeps whatever it names: a span's and a log's service and
/// instance, and a span's route. Their values are masked as any other.
pub const ALWAYS_KEPT: [&str; 3] = ["service.name", "service.instance.id", "http.route"];
/// The most keys a project may name in each of its lists, and the most bytes of one.
pub const MOST_KEYS: usize = 200;
pub const MOST_KEY_BYTES: usize = 255;
/// What a hashed value is kept as: this, then 16 hex digits.
pub const HASHED: &str = "hash:";

/// A pattern masked wherever it is found, each on unless a project turns it off.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Pattern {
    Bearer,
    Headers,
    PrivateKeys,
    Cards,
    Emails,
}

impl Pattern {
    pub const ALL: [Pattern; 5] =
        [Pattern::Bearer, Pattern::Headers, Pattern::PrivateKeys, Pattern::Cards, Pattern::Emails];

    /// Its word in the setting and in the counts.
    pub fn word(self) -> &'static str {
        match self {
            Pattern::Bearer => "bearer",
            Pattern::Headers => "headers",
            Pattern::PrivateKeys => "private_keys",
            Pattern::Cards => "cards",
            Pattern::Emails => "emails",
        }
    }

    /// What it is masked as.
    pub fn mark(self) -> &'static str {
        match self {
            Pattern::Bearer => "‹bearer›",
            Pattern::Headers => "‹header›",
            Pattern::PrivateKeys => "‹private key›",
            Pattern::Cards => "‹card›",
            Pattern::Emails => "‹email›",
        }
    }

    fn of_word(word: &str) -> Option<Pattern> {
        Pattern::ALL.into_iter().find(|pattern| pattern.word() == word)
    }
}

static BEARER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\bbearer\s+[A-Za-z0-9\-._~+/]{8,}=*").expect("the bearer pattern"));
static PRIVATE_KEY: LazyLock<Regex> = LazyLock::new(|| {
    // To its end, or to the end of the text where it was cut before it.
    Regex::new(r"(?s)-----BEGIN [A-Z0-9 ]*PRIVATE KEY-----.*?(?:-----END [A-Z0-9 ]*PRIVATE KEY-----|\z)")
        .expect("the private key pattern")
});
static CARD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b[2-6](?:[ -]?[0-9]){12,18}\b").expect("the card pattern"));
static EMAIL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"[A-Za-z0-9._%+\-]+@[A-Za-z0-9\-]+(?:\.[A-Za-z0-9\-]+)*\.[A-Za-z]{2,}")
        .expect("the email pattern")
});

/// Whether `key` names an `Authorization` or `Cookie` header, alone or as the last word of an attribute's key
/// (`http.request.header.authorization`, `http.response.header.set-cookie`).
pub fn is_header(key: &str) -> bool {
    let last = key.rsplit('.').next().unwrap_or_default().to_ascii_lowercase();
    matches!(last.as_str(), "authorization" | "proxy-authorization" | "cookie" | "set-cookie")
}

/// Whether the digits of `text` (13 to 19 of them) pass Luhn's check, as a card's number does.
pub fn luhn(text: &str) -> bool {
    let digits: Vec<u32> = text.chars().filter_map(|letter| letter.to_digit(10)).collect();
    if !(13..=19).contains(&digits.len()) {
        return false;
    }
    let sum: u32 = digits
        .iter()
        .rev()
        .enumerate()
        .map(|(at, digit)| match at % 2 {
            1 if *digit * 2 > 9 => digit * 2 - 9,
            1 => digit * 2,
            _ => *digit,
        })
        .sum();
    sum.is_multiple_of(10)
}

/// `text` with `pattern` masked where it is found, or nothing where it is not. `Headers` is found by a key, not in a
/// text, and finds nothing here.
pub fn masked(pattern: Pattern, text: &str) -> Option<String> {
    let found =
        |regex: &Regex| regex.is_match(text).then(|| regex.replace_all(text, pattern.mark()).into_owned());
    match pattern {
        Pattern::Headers => None,
        Pattern::Bearer if text.len() >= 15 => found(&BEARER),
        Pattern::PrivateKeys if text.contains("PRIVATE KEY-----") => found(&PRIVATE_KEY),
        Pattern::Emails if text.contains('@') => found(&EMAIL),
        Pattern::Cards if text.bytes().filter(u8::is_ascii_digit).count() >= 13 => {
            let mut any = false;
            let out = CARD.replace_all(text, |caps: &Captures| match luhn(&caps[0]) {
                true => {
                    any = true;
                    pattern.mark().to_string()
                }
                false => caps[0].to_string(),
            });
            any.then(|| out.into_owned())
        }
        _ => None,
    }
}

/// What a project says of redaction, kept with its telemetry's setting.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Rules {
    /// The patterns it turned off; every other is on.
    pub off: BTreeSet<Pattern>,
    /// The attribute keys it keeps, where it names them; every key where it does not.
    pub allowed: Option<Vec<String>>,
    /// The attribute keys whose values it keeps hashed.
    pub hashed: Vec<String>,
}

impl Rules {
    pub fn on(&self, pattern: Pattern) -> bool {
        !self.off.contains(&pattern)
    }

    /// As it is kept and said: `{ "patterns": { "bearer": true, … }, "allowed": null | [..], "hashed": [..] }`.
    pub fn said(&self) -> Value {
        let patterns: Map<String, Value> =
            Pattern::ALL.iter().map(|one| (one.word().to_string(), json!(self.on(*one)))).collect();
        json!({ "patterns": patterns, "allowed": self.allowed, "hashed": self.hashed })
    }

    /// What was kept, read as it was said; what it does not say, as it is unless said.
    pub fn read(kept: &Value) -> Rules {
        Rules::default().changed(kept).unwrap_or_default()
    }

    /// These rules with what `asked` says in place of what they say, each part it names whole; refused, in a sentence,
    /// where anything of it cannot be.
    pub fn changed(&self, asked: &Value) -> Result<Rules, String> {
        let asked = match asked {
            Value::Null => return Ok(self.clone()),
            Value::Object(asked) => asked,
            _ => return Err("`redaction` is an object of `patterns`, `allowed` and `hashed`".into()),
        };
        let mut now = self.clone();
        for (name, value) in asked {
            match name.as_str() {
                "patterns" => {
                    let Some(patterns) = value.as_object() else {
                        return Err(
                            "`redaction.patterns` is an object of each pattern's word and true or false"
                                .into(),
                        );
                    };
                    for (word, on) in patterns {
                        let pattern = Pattern::of_word(word).ok_or_else(|| {
                            let words: Vec<&str> = Pattern::ALL.iter().map(|one| one.word()).collect();
                            format!("there is no pattern `{word}`: the patterns are {}", words.join(", "))
                        })?;
                        match on.as_bool() {
                            Some(true) => now.off.remove(&pattern),
                            Some(false) => now.off.insert(pattern),
                            None => return Err(format!("`redaction.patterns.{word}` is true or false")),
                        };
                    }
                }
                "allowed" if value.is_null() => now.allowed = None,
                "allowed" => now.allowed = Some(keys("allowed", value)?),
                "hashed" => now.hashed = keys("hashed", value)?,
                other => {
                    return Err(format!(
                        "`redaction` says `patterns`, `allowed` and `hashed`, and nothing called `{other}`"
                    ));
                }
            }
        }
        Ok(now)
    }
}

/// A list of attribute keys, each once, in the order said; refused where one is not a key.
fn keys(list: &str, value: &Value) -> Result<Vec<String>, String> {
    let Some(said) = value.as_array() else {
        return Err(format!("`redaction.{list}` is a list of attribute keys"));
    };
    if said.len() > MOST_KEYS {
        return Err(format!("`redaction.{list}` names at most {MOST_KEYS} keys"));
    }
    let mut keys: Vec<String> = Vec::new();
    for one in said {
        let key = one
            .as_str()
            .map(str::trim)
            .ok_or_else(|| format!("`redaction.{list}` holds only keys, as text"))?;
        if key.is_empty() || key.len() > MOST_KEY_BYTES || key.chars().any(char::is_control) {
            return Err(format!(
                "`redaction.{list}` holds a key that is empty, longer than {MOST_KEY_BYTES} bytes or not one line"
            ));
        }
        if !keys.iter().any(|known| known == key) {
            keys.push(key.to_string());
        }
    }
    Ok(keys)
}

/// How many values and names a request's redaction masked, by rule, and how many it dropped and hashed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub secrets: u64,
    pub masked: BTreeMap<Pattern, u64>,
    pub dropped: u64,
    pub hashed: u64,
}

impl Counts {
    /// As an event and the setting's last round say it: every rule, its count, and nothing of what it found.
    pub fn said(&self) -> Value {
        let mut masked = Map::new();
        masked.insert("secrets".into(), json!(self.secrets));
        for pattern in Pattern::ALL {
            masked.insert(pattern.word().into(), json!(self.masked.get(&pattern).copied().unwrap_or(0)));
        }
        json!({ "masked": masked, "dropped": self.dropped, "hashed": self.hashed })
    }
}

/// The keyed hash a text is kept as with `key`, as a project's redaction hashes an attribute's text (card 1206, T6: what
/// a table keeps hashed is the same hash of the same value).
pub fn hashed(key: &[u8], text: &str) -> String {
    hashed_any(key, &Any::Str(text.to_string()))
}

fn hashed_any(key: &[u8], value: &Any) -> String {
    let mut writer = Writer::new(usize::MAX, usize::MAX);
    writer.any(value);
    let mut keyed = Hmac::<Sha256>::new_from_slice(key).expect("HMAC takes a key of any length");
    keyed.update(writer.out.as_bytes());
    format!("{HASHED}{}", hex(&keyed.finalize().into_bytes()[..8]))
}

/// One request's redaction: the project's rules, its secrets and its key, and what was done so far.
pub struct Redaction {
    rules: Rules,
    /// The longest first, so that one inside another is never left half masked.
    secrets: Vec<String>,
    key: Vec<u8>,
    pub counts: Counts,
}

impl Redaction {
    /// With `rules`, masking each of `secrets` long enough to be sought, and hashing with `key`.
    pub fn new(rules: Rules, secrets: Vec<String>, key: &[u8]) -> Redaction {
        let mut secrets: Vec<String> =
            secrets.into_iter().filter(|secret| secret.len() >= SHORTEST_SECRET).collect();
        secrets.sort_by(|one, other| other.len().cmp(&one.len()).then_with(|| one.cmp(other)));
        secrets.dedup();
        Redaction { rules, secrets, key: key.to_vec(), counts: Counts::default() }
    }

    /// One that does nothing: no secret, every pattern off, every key kept.
    pub fn none() -> Redaction {
        let rules = Rules { off: Pattern::ALL.into_iter().collect(), ..Rules::default() };
        Redaction::new(rules, Vec::new(), &[])
    }

    /// `text` with the project's secrets and every pattern on masked, each value counted once by each rule it met.
    pub fn text(&mut self, text: &str) -> String {
        let mut out: Option<String> = None;
        for secret in &self.secrets {
            let now = out.as_deref().unwrap_or(text);
            if now.contains(secret.as_str()) {
                out = Some(now.replace(secret.as_str(), SECRET));
                self.counts.secrets += 1;
            }
        }
        for pattern in [Pattern::PrivateKeys, Pattern::Bearer, Pattern::Cards, Pattern::Emails] {
            if !self.rules.on(pattern) {
                continue;
            }
            if let Some(changed) = masked(pattern, out.as_deref().unwrap_or(text)) {
                out = Some(changed);
                *self.counts.masked.entry(pattern).or_default() += 1;
            }
        }
        out.unwrap_or_else(|| text.to_string())
    }

    /// The keyed hash `value` is kept as: [`HASHED`] and 16 hex digits of an HMAC-SHA-256 of its written form.
    pub fn hash(&self, value: &Any) -> String {
        hashed_any(&self.key, value)
    }

    /// The names among `keys` that hold something to be masked, each with what it is kept as: masked as a value is, and
    /// counted once. Where that is already a name there, it is that and a number (`‹email› 2`), in the order they came;
    /// a name said twice is one name. Those a row is made of ([`ALWAYS_KEPT`]) are left as they are.
    fn names<'k>(&mut self, keys: impl Iterator<Item = &'k str> + Clone) -> BTreeMap<String, String> {
        let mut seen: BTreeSet<&str> = BTreeSet::new();
        let mut changed: Vec<(&str, String)> = Vec::new();
        let mut taken: BTreeSet<String> = BTreeSet::new();
        for key in keys.filter(|key| seen.insert(key)) {
            let masked = if ALWAYS_KEPT.contains(&key) { key.to_string() } else { self.text(key) };
            if masked == key {
                taken.insert(masked);
            } else {
                changed.push((key, masked));
            }
        }
        let mut names = BTreeMap::new();
        for (key, masked) in changed {
            let mut name = masked.clone();
            let mut nth = 1;
            while !taken.insert(name.clone()) {
                nth += 1;
                name = format!("{masked} {nth}");
            }
            names.insert(key.to_string(), name);
        }
        names
    }

    /// A value with every text in it masked.
    fn any(&mut self, value: &mut Any) {
        match value {
            Any::Str(text) => *text = self.text(text),
            Any::Array(values) => values.iter_mut().for_each(|one| self.any(one)),
            Any::List(attrs) => self.under(attrs),
            _ => {}
        }
    }

    /// A value under its key: a header's masked whole, any other's texts masked.
    fn keyed(&mut self, key: &str, value: &mut Any) {
        if self.rules.on(Pattern::Headers) && is_header(key) {
            *value = Any::Str(Pattern::Headers.mark().into());
            *self.counts.masked.entry(Pattern::Headers).or_default() += 1;
        } else {
            self.any(value);
        }
    }

    /// The values of a `kvlistValue`, each under its key, and the keys.
    fn under(&mut self, attrs: &mut Attrs) {
        for (key, value) in attrs.iter_mut() {
            self.keyed(key, value);
        }
        self.renamed(attrs);
    }

    /// `attrs` with their names masked: after their values, which go by the names as they were sent.
    fn renamed(&mut self, attrs: &mut Attrs) {
        let names = self.names(attrs.iter().map(|(key, _)| key.as_str()));
        for (key, _) in attrs.iter_mut() {
            if let Some(name) = names.get(key) {
                key.clone_from(name);
            }
        }
    }

    /// Attributes as the project keeps them: those not named dropped where it names any, those it groups by hashed,
    /// and every other masked, its name too.
    pub fn attrs(&mut self, attrs: &mut Attrs) {
        if let Some(allowed) = &self.rules.allowed {
            let before = attrs.len();
            attrs.retain(|(key, _)| ALWAYS_KEPT.contains(&key.as_str()) || allowed.contains(key));
            self.counts.dropped += (before - attrs.len()) as u64;
        }
        for (key, value) in attrs.iter_mut() {
            if self.rules.hashed.contains(key) {
                *value = Any::Str(self.hash(value));
                self.counts.hashed += 1;
            } else {
                self.keyed(key, value);
            }
        }
        self.renamed(attrs);
    }

    /// A JSON value with every text in it masked, every key too, and the value of every key that names a header: what is said on a
    /// telemetry topic by another way than the OTLP routes, which has no attributes to keep or hash.
    pub fn json(&mut self, value: &mut Value) {
        match value {
            Value::String(text) => *text = self.text(text),
            Value::Array(values) => values.iter_mut().for_each(|one| self.json(one)),
            Value::Object(fields) => {
                for (key, one) in fields.iter_mut() {
                    if self.rules.on(Pattern::Headers) && is_header(key) && !one.is_null() {
                        *one = Value::String(Pattern::Headers.mark().into());
                        *self.counts.masked.entry(Pattern::Headers).or_default() += 1;
                    } else {
                        self.json(one);
                    }
                }
                let names = self.names(fields.keys().map(String::as_str));
                if !names.is_empty() {
                    let was = std::mem::take(fields);
                    fields.extend(
                        was.into_iter().map(|(key, one)| (names.get(&key).cloned().unwrap_or(key), one)),
                    );
                }
            }
            _ => {}
        }
    }
}

/// A [`Sink`] that redacts each thing a decoder reads before it hands it on.
pub(crate) struct Redacting<'a> {
    pub redaction: &'a mut Redaction,
    pub inner: &'a mut dyn Sink,
}

impl Sink for Redacting<'_> {
    fn resource(&mut self, mut resource: Resource) {
        self.redaction.attrs(&mut resource.attrs);
        self.inner.resource(resource);
    }

    fn scope(&mut self, mut scope: Scope) {
        scope.name = self.redaction.text(&scope.name);
        scope.version = self.redaction.text(&scope.version);
        self.redaction.attrs(&mut scope.attrs);
        self.inner.scope(scope);
    }

    fn span(&mut self, mut span: Span) {
        span.name = self.redaction.text(&span.name);
        span.status_message = self.redaction.text(&span.status_message);
        span.exception = span.exception.map(|said| self.redaction.text(&said));
        self.redaction.attrs(&mut span.attrs);
        self.inner.span(span);
    }

    fn metric(&mut self, mut metric: Metric) {
        metric.name = self.redaction.text(&metric.name);
        metric.unit = self.redaction.text(&metric.unit);
        self.inner.metric(metric);
    }

    fn point(&mut self, mut point: Point) {
        self.redaction.attrs(&mut point.attrs);
        self.inner.point(point);
    }

    fn log(&mut self, mut log: Log) {
        log.severity_text = self.redaction.text(&log.severity_text);
        if let Some(body) = log.body.as_mut() {
            self.redaction.any(body);
        }
        self.redaction.attrs(&mut log.attrs);
        self.inner.log(log);
    }
}
