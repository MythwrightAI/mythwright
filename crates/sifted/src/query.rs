//! What somebody typed into a search, read as what it asks: words (the
//! last perhaps unfinished), phrases in quotes, words left out (`-word`),
//! and filters (`kind:`, `project:`, `by:`, `label:`, `before:`,
//! `after:`, and any other `field:value`).
//!
//! A pure function of the text ([`read`]), the same wherever a search is
//! typed: `mw search`, the API's `q` and the client's box, which shows
//! each filter as a chip of its own.

/// A day or a time before now, that a search's `before:` or `after:` says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum When {
    /// The beginning of a day, in days since 1970 began (UTC).
    Day(i64),
    /// The beginning of the day so many days before today: `today` is
    /// nought, `yesterday` one.
    DaysAgo(i64),
    /// So long before now, in milliseconds: `7d`, `2w`, `12h`.
    Ago(i64),
}

impl When {
    /// When it is, in milliseconds since 1970, where it is now `now`.
    pub fn at(&self, now: i64) -> i64 {
        const DAY: i64 = 86_400_000;
        match *self {
            When::Day(days) => days * DAY,
            When::DaysAgo(days) => (now.div_euclid(DAY) - days) * DAY,
            When::Ago(ms) => now - ms,
        }
    }
}

/// What a search asks.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Query {
    /// Words, each of which is to be found.
    pub words: Vec<String>,
    /// Whether the last word may be the beginning of a longer one: it is
    /// unless it is followed by a space.
    pub unfinished: bool,
    /// Phrases, each of which is to be found as written.
    pub phrases: Vec<String>,
    /// Words and phrases nothing found may say.
    pub without: Vec<String>,
    /// Of any of these kinds (`kind:card`): as the index calls them.
    pub kinds: Vec<String>,
    pub projects: Vec<String>,
    /// Written by any of these (`by:ada`).
    pub by: Vec<String>,
    /// Carrying each of these labels.
    pub labels: Vec<String>,
    pub after: Option<When>,
    pub before: Option<When>,
    /// Any other `field:value`, each to be held.
    pub fields: Vec<(String, String)>,
    /// What was typed as a filter and says nothing a filter can take, a
    /// sentence each (`before:soon`): passed over.
    pub unread: Vec<String>,
}

/// What a kind is called in a filter, and the kind the index knows it as.
const KINDS: &[(&str, &str)] = &[
    ("row", "record"),
    ("rows", "record"),
    ("records", "record"),
    ("files", "file"),
    ("messages", "message"),
    ("cards", "card"),
    ("documents", "document"),
    ("docs", "document"),
    ("doc", "document"),
    ("topics", "topic"),
    ("projects", "project"),
    ("channels", "channel"),
    ("people", "person"),
    ("agents", "agent"),
    ("runs", "run"),
];

/// The filters that are not fields, as they are typed.
pub const FILTERS: &[&str] = &["kind", "project", "by", "label", "before", "after"];

/// The kind `said` names.
pub fn kind(said: &str) -> String {
    let said = said.to_lowercase();
    KINDS.iter().find(|(one, _)| *one == said).map_or(said, |(_, kind)| kind.to_string())
}

/// The words of a piece of text, as the index splits them: runs of
/// letters, digits and `_`.
pub fn words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric() && c != '_')
        .filter(|word| !word.is_empty())
        .map(str::to_string)
        .collect()
}

/// A piece of the text, as it was typed.
#[derive(Debug)]
struct Piece {
    /// Begun with `-`.
    out: bool,
    /// `key:` before it, where it has one.
    key: Option<String>,
    text: String,
    /// In quotes.
    quoted: bool,
}

/// The text cut at its spaces, but those in quotes.
fn pieces(text: &str) -> (Vec<Piece>, bool) {
    let mut pieces = Vec::new();
    let mut chars = text.chars().peekable();
    let mut ended_spaced = true;
    while let Some(&c) = chars.peek() {
        if c.is_whitespace() {
            chars.next();
            ended_spaced = true;
            continue;
        }
        ended_spaced = false;
        let mut out = false;
        if c == '-' {
            chars.next();
            out = true;
        }
        let mut written = String::new();
        let mut key = None;
        let mut quoted = false;
        loop {
            match chars.peek() {
                None => break,
                Some(c) if c.is_whitespace() => break,
                Some('"') => {
                    chars.next();
                    quoted = true;
                    let mut inside = String::new();
                    for c in chars.by_ref() {
                        if c == '"' {
                            break;
                        }
                        inside.push(c);
                    }
                    written.push_str(&inside);
                }
                Some(':') if key.is_none() && !quoted && is_key(&written) => {
                    chars.next();
                    key = Some(std::mem::take(&mut written).to_lowercase());
                }
                Some(&c) => {
                    chars.next();
                    written.push(c);
                }
            }
        }
        pieces.push(Piece { out, key, text: written, quoted });
    }
    (pieces, ended_spaced)
}

fn is_key(text: &str) -> bool {
    text.chars().next().is_some_and(char::is_alphabetic)
        && text.chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '-'))
}

/// Days since 1970 began of a day written `2026-11-29`.
pub fn day(text: &str) -> Option<i64> {
    let mut parts = text.splitn(3, '-');
    let year: i64 = parts.next()?.parse().ok()?;
    let month: i64 = parts.next()?.parse().ok()?;
    let day: i64 = parts.next()?.parse().ok()?;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) || text.len() != 10 {
        return None;
    }
    // A civil date to days (Howard Hinnant's way).
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let yoe = year - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146_097 + doe - 719_468)
}

/// A day or a time before now, as `before:` and `after:` take it.
pub fn when(text: &str) -> Option<When> {
    let text = text.trim().to_lowercase();
    match text.as_str() {
        "today" => return Some(When::DaysAgo(0)),
        "yesterday" => return Some(When::DaysAgo(1)),
        _ => {}
    }
    if let Some(days) = day(&text) {
        return Some(When::Day(days));
    }
    if let Some(weeks) = text.strip_suffix('w').and_then(|n| n.parse::<i64>().ok()) {
        return Some(When::Ago(weeks * 7 * 86_400_000));
    }
    kernel::duration::parse(&text).ok().map(|ms| When::Ago(ms as i64))
}

/// What `text` asks.
pub fn read(text: &str) -> Query {
    let (pieces, ended_spaced) = pieces(text);
    let mut query = Query::default();
    let mut last_word_at_end = false;
    let count = pieces.len();
    for (at, piece) in pieces.into_iter().enumerate() {
        let last = at + 1 == count;
        last_word_at_end = false;
        let value = piece.text.trim().to_string();
        match piece.key.as_deref() {
            // `kind:` alone is a filter still being typed: nothing yet.
            Some(_) if value.is_empty() => {}
            Some("kind") if !piece.out => query.kinds.push(kind(&value)),
            Some("project") if !piece.out => query.projects.push(value.to_lowercase()),
            Some("by") if !piece.out => query.by.push(value.to_lowercase()),
            Some("label") if !piece.out => query.labels.push(value.to_lowercase()),
            Some(key @ ("before" | "after")) if !piece.out => match when(&value) {
                Some(when) if key == "before" => query.before = Some(when),
                Some(when) => query.after = Some(when),
                None => query.unread.push(format!(
                    "`{key}:{value}` says no day: write a day (`2026-11-01`), `today`, `yesterday` or a time before now (`7d`, `2w`)"
                )),
            },
            Some(key) if !piece.out => query.fields.push((key.to_string(), value)),
            Some(key) => query.without.extend(words(&format!("{key} {value}"))),
            None if piece.out => {
                if piece.quoted {
                    query.without.extend(Some(value).filter(|value| !words(value).is_empty()));
                } else {
                    query.without.extend(words(&value));
                }
            }
            None if piece.quoted => query.phrases.extend(Some(value).filter(|value| !words(value).is_empty())),
            None => {
                let found = words(&value);
                last_word_at_end = last && !found.is_empty() && value.ends_with(|c: char| c.is_alphanumeric() || c == '_');
                query.words.extend(found);
            }
        }
    }
    query.unfinished = last_word_at_end && !ended_spaced;
    query
}

impl Query {
    /// Whether it asks for anything to be found: a word, a phrase, or a
    /// filter (which lists what it holds).
    pub fn asks(&self) -> bool {
        !self.words.is_empty() || !self.phrases.is_empty() || self.filters()
    }

    /// Whether it holds what is found to anything beside its kinds and projects.
    pub fn narrowed(&self) -> bool {
        !self.by.is_empty()
            || !self.labels.is_empty()
            || self.after.is_some()
            || self.before.is_some()
            || !self.fields.is_empty()
            || !self.without.is_empty()
            || !self.phrases.is_empty()
    }

    fn filters(&self) -> bool {
        !self.kinds.is_empty()
            || !self.projects.is_empty()
            || !self.by.is_empty()
            || !self.labels.is_empty()
            || self.after.is_some()
            || self.before.is_some()
            || !self.fields.is_empty()
    }

    /// The words and phrases, as a person would type them: what is shown
    /// as searched instead where some were tried as words near them.
    pub fn said(&self) -> String {
        let mut said: Vec<String> = self.words.clone();
        said.extend(self.phrases.iter().map(|phrase| format!("\"{phrase}\"")));
        said.join(" ")
    }
}
