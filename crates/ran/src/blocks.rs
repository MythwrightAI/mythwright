//! The blocks of code a page's Markdown holds that name their language,
//! in order: a block is known by its place among them (`block` of a run),
//! as the client counts the blocks of its editor that name one.
//!
//! A block that names no language has no runner and is not counted, so an
//! indented block of code (which names none) moves no other's place.

/// A block of code that names its language.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fenced {
    /// As the block names it, in small letters: the first word after its fence.
    pub language: String,
    /// What it holds, without its fences, its lines as they are written.
    pub code: String,
}

/// The fence a line opens, where it opens one: its letter, how many of it,
/// how far it is in, and the first word after it.
fn opens(line: &str) -> Option<(char, usize, usize, String)> {
    let inset = line.len() - line.trim_start_matches(' ').len();
    let rest = &line[inset..];
    let mark = rest.chars().next().filter(|mark| *mark == '`' || *mark == '~')?;
    let long = rest.chars().take_while(|ch| *ch == mark).count();
    if long < 3 {
        return None;
    }
    let info = &rest[long..];
    // A fence of backticks names no backtick after it: that is a line of code spans.
    if mark == '`' && info.contains('`') {
        return None;
    }
    let language = info.split_whitespace().next().unwrap_or_default().to_lowercase();
    Some((mark, long, inset, language))
}

/// Whether `line` closes a fence of `long` of `mark`.
fn closes(line: &str, mark: char, long: usize) -> bool {
    let rest = line.trim();
    rest.chars().take_while(|ch| *ch == mark).count() >= long && rest.chars().all(|ch| ch == mark)
}

/// Every block of `markdown` that names its language, in order. One left
/// open runs to the end, as a page draws it.
pub fn fenced(markdown: &str) -> Vec<Fenced> {
    let mut found = Vec::new();
    let mut open: Option<(char, usize, usize, String, Vec<&str>)> = None;
    for line in markdown.lines() {
        match &mut open {
            Some((mark, long, inset, language, lines)) => {
                if closes(line, *mark, *long) {
                    if !language.is_empty() {
                        found.push(Fenced { language: language.clone(), code: lines.join("\n") });
                    }
                    open = None;
                } else {
                    // A line is in as far as its fence was, and no further is taken off.
                    let spaces = line.len() - line.trim_start_matches(' ').len();
                    lines.push(&line[spaces.min(*inset)..]);
                }
            }
            None => {
                if let Some((mark, long, inset, language)) = opens(line) {
                    open = Some((mark, long, inset, language, Vec::new()));
                }
            }
        }
    }
    if let Some((_, _, _, language, lines)) = open
        && !language.is_empty()
    {
        found.push(Fenced { language, code: lines.join("\n") });
    }
    found
}

/// The `nth` block of `markdown` that names its language, counted from nought.
pub fn nth(markdown: &str, nth: usize) -> Option<Fenced> {
    fenced(markdown).into_iter().nth(nth)
}
