//! A page's layout blocks and their ids (card 1221), as the daemon reads a
//! page's Markdown: what `GET /api/pages/{id}/blocks` lists, so that a
//! blueprint, `mw` and an agent say "block `hero` of page X" as the client's
//! Design panel does. The client reads them the same (the classic client's `src/blockids.ts`,
//! the classic client's `src/laidblocks.ts`), case for case (`crates/kernel/tests/cases/blockidcases.json`).
//!
//! A **layout block** is a fenced block in one of [`LANGUAGES`]. Its **id**
//! is a line `id: <id>` among the `key: value` lines at its top (empty lines
//! before them passed over): letters, digits, `-` and `_`, beginning with a
//! letter or a digit, 40 at most ([`named`]). It is written in the block's own
//! text and nowhere else, so it stays the block's as its words change, as it
//! is moved, as blocks are put before it, and as an agent writes the block
//! again keeping that line; a block that says none is listed with none.
//!
//! A block inside another (a button in a column) is listed after it, naming
//! it by its place in the list; a tabs block is no layout block, and what it
//! holds is the page's. Where two say one id, the first keeps it and the
//! second is said to be `again`.

/// The languages of the blocks that lay a page out, as the client keeps them (`LAYOUT_LANGUAGES`).
pub const LANGUAGES: &[&str] = &["columns", "section", "cards", "button", "gallery", "component", "form"];
/// The layout blocks that hold blocks of their own.
const HOLDING: &[&str] = &["section", "columns", "cards"];
/// The most characters an id is.
pub const LONGEST_ID: usize = 40;
/// How many words a block is known by in a list.
pub const WORDS: usize = 8;

/// A layout block of a page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Laid {
    /// Its id, where it says one that reads.
    pub id: Option<String>,
    /// Its language: one of [`LANGUAGES`].
    pub kind: String,
    /// Its first words, to know it by in a list.
    pub words: String,
    /// The block it is inside, by its place in the list.
    pub within: Option<usize>,
    /// Whether an earlier block of the page says the same id.
    pub again: bool,
    /// What is wrong with the line saying its id, where something is.
    pub wrong: Option<String>,
    /// The keys of its style it says, as written, each with what is wrong with it ([`super::styled`]).
    pub keys: Vec<super::styled::StyleKey>,
}

/// A line written `key: value`: its key and its value, trimmed.
fn keyed(line: &str) -> Option<(&str, &str)> {
    let line = line.trim();
    // Parted at its first colon by place, as a line of words is no actor's name.
    let colon = line.find(':')?;
    let (key, value) = (&line[..colon], &line[colon + 1..]);
    let key = key.trim_end_matches([' ', '\t']);
    let mut letters = key.chars();
    let first_ok = letters.next().is_some_and(|c| c.is_ascii_alphabetic());
    let rest_ok = letters.all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'));
    if !first_ok || !rest_ok || key.len() != key.trim_start().len() {
        return None;
    }
    // After the colon, nothing, or white space before the value.
    if !value.is_empty() && !value.starts_with([' ', '\t']) {
        return None;
    }
    Some((key, value.trim()))
}

/// Whether `id` is one: letters, digits, `-` and `_`, beginning with a letter or a digit, [`LONGEST_ID`] at most.
pub fn is_id(id: &str) -> bool {
    id.len() <= LONGEST_ID
        && id.chars().next().is_some_and(|c| c.is_ascii_alphanumeric())
        && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// A block's text read for its id: the id (none where it says none) and the rest, that line taken out; or what is
/// wrong with it, in a sentence.
pub fn named(text: &str) -> Result<(Option<String>, String), String> {
    let lines: Vec<&str> = text.split('\n').collect();
    let mut found: Vec<(usize, &str)> = Vec::new();
    let mut begun = false;
    for (at, line) in lines.iter().enumerate() {
        if line.trim().is_empty() && !begun {
            continue;
        }
        let Some((key, value)) = keyed(line) else { break };
        begun = true;
        if key == "id" {
            found.push((at, value));
        }
    }
    match found.as_slice() {
        [] => Ok((None, text.to_string())),
        [(at, value)] => {
            if !is_id(value) {
                let said = if value.is_empty() { "Nothing" } else { value };
                return Err(format!(
                    "{said} is no id: an id is letters, digits, - and _, {LONGEST_ID} at most, as id: hero."
                ));
            }
            let rest: Vec<&str> =
                lines.iter().enumerate().filter(|(n, _)| n != at).map(|(_, line)| *line).collect();
            Ok((Some(value.to_string()), rest.join("\n")))
        }
        _ => Err("A block says its id once: take out the second line id:.".into()),
    }
}

/// `prefix` taken off the front of `said` where what follows it is white space, and the white space after it.
fn off(said: &str, prefix: impl Fn(&str) -> usize) -> &str {
    let n = prefix(said);
    if n > 0 && said[n..].starts_with([' ', '\t']) { said[n..].trim_start() } else { said }
}

/// A line's words with its marks of Markdown taken off: a heading's, a quote's, an item's and its box's, a link's;
/// its first [`WORDS`].
pub fn words_of(line: &str) -> String {
    let mut said = line.trim();
    said = off(said, |s| {
        let n = s.chars().take_while(|c| *c == '#').count();
        if n <= 6 { n } else { 0 }
    });
    if let Some(rest) = said.strip_prefix('>') {
        said = rest.trim_start();
    }
    said = off(said, |s| usize::from(s.starts_with(['-', '*', '+'])));
    said =
        off(
            said,
            |s| if s.starts_with("[ ]") || s.starts_with("[x]") || s.starts_with("[X]") { 3 } else { 0 },
        );
    said = off(said, |s| {
        let digits = s.chars().take_while(char::is_ascii_digit).count();
        if (1..=9).contains(&digits) && s[digits..].starts_with(['.', ')']) { digits + 1 } else { 0 }
    });
    // A link, or a picture, is its words: `[words](to)` and `![words](to)`.
    let mut out = String::new();
    let mut rest = said;
    while let Some(open) = rest.find('[') {
        let Some(mid) = rest[open..].find("](").map(|n| open + n) else { break };
        let Some(close) = rest[mid + 2..].find(')').map(|n| mid + 2 + n) else { break };
        let bang = open > 0 && rest.as_bytes()[open - 1] == b'!';
        out.push_str(&rest[..if bang { open - 1 } else { open }]);
        out.push_str(&rest[open + 1..mid]);
        rest = &rest[close + 1..];
    }
    out.push_str(rest);
    let out: String = out.chars().filter(|c| *c != '*' && *c != '`').collect();
    out.split_whitespace().take(WORDS).collect::<Vec<_>>().join(" ")
}

/// The value the first line `key: value` of a block says for `key`.
fn value_of<'a>(text: &'a str, key: &str) -> &'a str {
    text.split('\n')
        .filter_map(keyed)
        .find(|(said, _)| *said == key)
        .map(|(_, value)| value)
        .unwrap_or_default()
}

/// How many backticks a line begins with, where they are three or more.
fn marks_of(said: &str) -> usize {
    let n = said.chars().take_while(|c| *c == '`').count();
    if n >= 3 { n } else { 0 }
}

/// Whether a line, trimmed, is a block's closing marks for one opened by `opened`: as many backticks or more, and
/// nothing else.
fn closes(said: &str, opened: usize) -> bool {
    let n = marks_of(said);
    n >= opened && n == said.len()
}

/// What a block of a kind is known by: a button's text, a component's or a form's name, a gallery's first caption,
/// else its first line of words.
pub fn first_words(kind: &str, text: &str) -> String {
    match kind {
        "button" => return words_of(value_of(text, "text")),
        "component" | "form" => return words_of(value_of(text, "name")),
        "gallery" => {
            let line =
                text.split('\n').map(str::trim).find(|line| line.starts_with("![")).unwrap_or_default();
            return line.find(']').map(|end| words_of(&line[2..end])).unwrap_or_default();
        }
        _ => {}
    }
    let mut fence = 0;
    let mut head = true;
    for line in text.split('\n') {
        let said = line.trim();
        if fence > 0 {
            if closes(said, fence) {
                fence = 0;
            }
            continue;
        }
        let marks = marks_of(said);
        if marks > 0 {
            fence = marks;
            head = false;
            continue;
        }
        if said.is_empty() || said == "---" || (head && style_key(said)) {
            continue;
        }
        head = false;
        let words = words_of(said);
        if !words.is_empty() {
            return words;
        }
    }
    String::new()
}

/// Whether a line says one of a block's keys as the panel writes them: small letters, digits, `.` and `-`, then `:`.
fn style_key(said: &str) -> bool {
    let Some(colon) = said.find(':') else { return false };
    let key = &said[..colon];
    let key = key.trim_end_matches([' ', '\t']);
    key.chars().next().is_some_and(|c| c.is_ascii_lowercase())
        && key.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '.' || c == '-')
}

/// The keys of its style at the top of a block that holds blocks, as written: each line `key: value` saying
/// one, up to the first that says none or says one again.
pub fn head(text: &str) -> Vec<(String, String)> {
    let mut pairs: Vec<(String, String)> = Vec::new();
    for line in text.split('\n') {
        match keyed(line) {
            Some((key, value))
                if super::styled::is_style_key(key) && !pairs.iter().any(|(said, _)| said == key) =>
            {
                pairs.push((key.to_string(), value.to_string()));
            }
            _ => break,
        }
    }
    pairs
}

/// The fenced blocks of `text`, each what follows its marks in small letters and what it holds.
fn fenced(text: &str) -> Vec<(String, String)> {
    let lines: Vec<&str> = text.split('\n').collect();
    let mut found = Vec::new();
    let mut at = 0;
    while at < lines.len() {
        let said = lines[at].trim_start();
        let marks = marks_of(said);
        let info = &said[marks..];
        if marks == 0 || info.contains('`') {
            at += 1;
            continue;
        }
        // What follows the marks whole, as the client keeps a block's language: `section` and nothing after it.
        let lang = info.trim().to_lowercase();
        let end = (at + 1..lines.len()).find(|n| closes(lines[*n].trim(), marks)).unwrap_or(lines.len());
        found.push((lang, lines[at + 1..end].join("\n")));
        at = end + 1;
    }
    found
}

/// The layout blocks of a page's Markdown, in the order they stand, those inside a block after it.
pub fn laid(text: &str) -> Vec<Laid> {
    fn walk(text: &str, within: Option<usize>, found: &mut Vec<Laid>) {
        for (lang, inside) in fenced(text) {
            if lang == super::tabs::TABS {
                walk(&inside, within, found);
            }
            if !LANGUAGES.contains(&lang.as_str()) {
                continue;
            }
            let (id, rest, wrong) = match named(&inside) {
                Ok((id, rest)) => (id, rest, None),
                Err(wrong) => (None, inside.clone(), Some(wrong)),
            };
            let again = id.as_ref().is_some_and(|id| found.iter().any(|one| one.id.as_ref() == Some(id)));
            let keys = match HOLDING.contains(&lang.as_str()) {
                true => super::styled::read(&lang, &head(&rest), None),
                false => Vec::new(),
            };
            found.push(Laid {
                id,
                words: first_words(&lang, &rest),
                kind: lang.clone(),
                within,
                again,
                wrong,
                keys,
            });
            let at = found.len() - 1;
            if HOLDING.contains(&lang.as_str()) {
                walk(&rest, Some(at), found);
            }
        }
    }
    let mut found = Vec::new();
    walk(text, None, &mut found);
    found
}
