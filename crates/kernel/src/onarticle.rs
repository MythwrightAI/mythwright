//! Words of an article commented on (card 1272): an article read beside the page that links to it (`article`) is no
//! record of its own, so what is said on its words is said on that page, as a comment on words of a part of it that is
//! not its text (`anchor::Anchor::part`): `article:` and the key the factory keeps the article by (`bookmarks::key_of`
//! of its address). The page says the address; the part names it stably and shortly, whatever the address's length,
//! and the article the factory keeps is found by it. Pure: what reads a page and what keeps an article are the daemon's.

use serde_json::Value;

/// What the part of a page names an article by, before its key.
pub const PART: &str = "article:";

/// The part of a page the words of the article at `url` are, as a comment on them says it.
pub fn part_of(url: &str) -> String {
    format!("{PART}{}", crate::bookmarks::key_of(url))
}

/// The key of the article a part of a page names, where it names one: `article:` and the key's 32 hex digits.
pub fn key_of_part(part: &str) -> Option<&str> {
    let key = part.strip_prefix(PART)?;
    (key.len() == 32 && key.bytes().all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase()))
        .then_some(key)
}

/// Each `http://` and `https://` address said in `text`, once, in the order they stand: up to the first space or
/// whatever closes a link written in Markdown or a page's own words (`)`, `]`, `>`, a quote).
pub fn addresses(text: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find("http") {
        let tail = &rest[at..];
        if !(tail.starts_with("https://") || tail.starts_with("http://")) {
            rest = &tail["http".len()..];
            continue;
        }
        let end =
            tail.find(|c: char| c.is_whitespace() || matches!(c, ')' | ']' | '>' | '<' | '"' | '\'' | '`'));
        let address = &tail[..end.unwrap_or(tail.len())];
        if !found.iter().any(|one| one == address) {
            found.push(address.to_string());
        }
        rest = &tail[address.len().max(1)..];
    }
    found
}

/// The address said in any of `texts` (a page's words) whose article the part `part` names: none where the page says
/// no such link, which is a comment on an article the page does not lead to.
pub fn linked_as<'a>(texts: impl IntoIterator<Item = &'a str>, part: &str) -> Option<String> {
    let key = key_of_part(part)?;
    texts.into_iter().flat_map(addresses).find(|url| crate::bookmarks::key_of(url) == key)
}

/// An article as the factory keeps it (its `blocks`, `article::Block` as JSON) as plain words: a line for each block,
/// a heading marked as Markdown marks one, an item of a list by its depth, a quote with `>`, code between fences; the
/// addresses of its links left out, as the words read without them.
pub fn words_of(blocks: &Value) -> String {
    let spans = |block: &Value| -> String {
        block["spans"].as_array().into_iter().flatten().filter_map(|span| span["text"].as_str()).collect()
    };
    let mut out = String::new();
    for block in blocks.as_array().into_iter().flatten() {
        let line = match block["is"].as_str() {
            Some("heading") => {
                let level = block["level"].as_u64().unwrap_or(2).clamp(1, 6) as usize;
                format!("{} {}", "#".repeat(level), spans(block))
            }
            Some("item") => {
                let depth = block["depth"].as_u64().unwrap_or(0).min(8) as usize;
                let mark = if block["ordered"].as_bool() == Some(true) { "1." } else { "-" };
                format!("{}{mark} {}", "  ".repeat(depth), spans(block))
            }
            Some("quote") => format!("> {}", spans(block)),
            Some("code") => format!("```\n{}\n```", block["text"].as_str().unwrap_or_default()),
            _ => spans(block),
        };
        if line.trim().is_empty() {
            continue;
        }
        if !out.is_empty() {
            out.push_str("\n\n");
        }
        out.push_str(&line);
    }
    out
}
