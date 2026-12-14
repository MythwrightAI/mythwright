//! Walls of prose in what people read first.
//!
//! The public guides (`docs/*.md` that say `<!-- public -->` at their head,
//! or `public: true` in their front matter) and `docs/README.md` are read
//! by people new to the program. A paragraph or a list item of
//! [`LIMIT`] words or more, with no break, is a wall: it is read as a block
//! and skimmed past. This says where each is, and holds a file to the walls
//! it had when the rule began (its room), so that the count only goes down.
//!
//! What counts: a paragraph's lines, or a list item's with the lines that
//! go on from it, up to a blank line, a heading, a table, a block of code,
//! a comment or the next item. A span of code counts as one word, and a
//! link as its words. Blocks of code, tables, headings, comments and front
//! matter are no prose.

/// Words in one unbroken block at which it is a wall.
pub const LIMIT: usize = 150;

/// Whether a guide says at its head that it is public, as `manual::guides` reads it.
pub fn public(text: &str) -> bool {
    text.starts_with("<!-- public -->\n")
        || text
            .strip_prefix("---\n")
            .and_then(|after| after.split_once("\n---\n"))
            .is_some_and(|(head, _)| head.lines().any(|line| line.replace(' ', "") == "public:true"))
}

/// The words of a line of prose: a span of code is one, a link its text.
fn words(line: &str) -> usize {
    let mut plain = String::new();
    let mut rest = line;
    while let Some(start) = rest.find('`') {
        plain.push_str(&rest[..start]);
        match rest[start + 1..].find('`') {
            Some(end) => {
                plain.push_str(" code ");
                rest = &rest[start + 1 + end + 1..];
            }
            None => {
                rest = &rest[start..];
                break;
            }
        }
    }
    plain.push_str(rest);
    // A link's address is no words: `[text](address)` reads as `text`.
    let mut read = String::new();
    let mut chars = plain.chars().peekable();
    while let Some(letter) = chars.next() {
        if letter == ']' && chars.peek() == Some(&'(') {
            for skipped in chars.by_ref() {
                if skipped == ')' {
                    break;
                }
            }
            read.push(' ');
            continue;
        }
        read.push(letter);
    }
    read.split_whitespace().count()
}

/// Whether a trimmed line begins an item of a list (`- `, `* `, `+ `, `1. `, `1) `).
fn item(line: &str) -> Option<&str> {
    for mark in ["- ", "* ", "+ "] {
        if let Some(rest) = line.strip_prefix(mark) {
            return Some(rest);
        }
    }
    let digits = line.len() - line.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    if digits == 0 {
        return None;
    }
    let after = &line[digits..];
    after.strip_prefix(". ").or_else(|| after.strip_prefix(") "))
}

/// Each wall of `text`: the line it begins on, counted from one, and its words.
pub fn walls(text: &str) -> Vec<(usize, usize)> {
    let lines: Vec<&str> = text.lines().collect();
    let mut first = 0;
    if text.starts_with("---\n")
        && let Some(close) = lines.iter().skip(1).position(|line| *line == "---")
    {
        first = close + 2;
    }
    let mut found = Vec::new();
    let mut block: Option<(usize, usize)> = None;
    let mut fenced = false;
    let mut comment = false;
    let mut end = |block: &mut Option<(usize, usize)>| {
        if let Some((line, count)) = block.take()
            && count >= LIMIT
        {
            found.push((line, count));
        }
    };
    for (index, line) in lines.iter().enumerate().skip(first) {
        let trimmed = line.trim();
        if comment {
            comment = !trimmed.contains("-->");
            continue;
        }
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            end(&mut block);
            fenced = !fenced;
            continue;
        }
        if fenced {
            continue;
        }
        if trimmed.starts_with("<!--") {
            end(&mut block);
            comment = !trimmed.contains("-->");
            continue;
        }
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with('|') {
            end(&mut block);
            continue;
        }
        if let Some(rest) = item(trimmed) {
            end(&mut block);
            block = Some((index + 1, words(rest)));
            continue;
        }
        let (_, count) = block.get_or_insert((index + 1, 0));
        *count += words(trimmed);
    }
    end(&mut block);
    found
}

/// What the rule says of `files` (each a path and its text, those it holds
/// already chosen) when each may keep the walls `room` gives it, and none
/// otherwise: what it held, or each file that has more walls than its room,
/// and each that has fewer, whose room is to be lowered.
pub fn judged(files: &[(String, String)], room: &[(&str, usize)]) -> Result<String, Vec<String>> {
    let mut problems = Vec::new();
    let mut kept = 0;
    for (path, text) in files {
        let found = walls(text);
        let allowed = room.iter().find(|(file, _)| file == path).map_or(0, |(_, most)| *most);
        kept += found.len().min(allowed);
        if found.len() > allowed {
            let at: Vec<String> =
                found.iter().map(|(line, count)| format!("line {line} ({count} words)")).collect();
            problems.push(format!(
                "{path}: {} unbroken blocks of {LIMIT} words or more, and its room is {allowed}: {}. \
                 Break the new one into shorter paragraphs, a list or a table",
                found.len(),
                at.join(", ")
            ));
        } else if found.len() < allowed {
            problems.push(format!(
                "{path}: {} unbroken blocks of {LIMIT} words or more, and its room is {allowed}; \
                 lower its room in `xtask/src/gates.rs` (`PROSE_ROOM`) to {}, so that it can only go down",
                found.len(),
                found.len()
            ));
        }
    }
    if problems.is_empty() {
        Ok(format!("{} files, {kept} walls kept from before", files.len()))
    } else {
        Err(problems)
    }
}
