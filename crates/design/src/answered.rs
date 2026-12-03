//! What a designer's answer holds: its files, each a block of code marked
//! `json` and a path of the design, and the words it said beside them.
//!
//! Read here and not in the blueprint (`std/design`), which once read them
//! itself: a blueprint's `next` is asked again after every step and reads
//! each turn's answer again each time, and an answer as long as a whole
//! site's screens ran it out of fuel (2 December 2026, the storefront).

use std::sync::OnceLock;

use regex_lite::Regex;
use serde_json::{Value, json};

/// The files of `reply`, in the order they come, each `(path, text)`; a
/// path said twice is the later one, where it was said last.
pub fn files_in(reply: &str) -> Vec<(String, String)> {
    static BLOCK: OnceLock<Regex> = OnceLock::new();
    let block = BLOCK.get_or_init(|| {
        Regex::new(r"(?s)```json[ \t]+(design/[^\s`]+)[^\n]*\n(.*?)```")
            .expect("the pattern of a file in an answer")
    });
    let mut found: Vec<(String, String)> = Vec::new();
    for one in block.captures_iter(reply) {
        let path = one[1].to_string();
        let text = one[2].trim_end().to_string();
        found.retain(|(was, _)| *was != path);
        found.push((path, text));
    }
    found
}

/// What `reply` said beside its blocks of code, at most 2,000 characters.
pub fn words_of(reply: &str) -> String {
    static CODE: OnceLock<Regex> = OnceLock::new();
    static GAPS: OnceLock<Regex> = OnceLock::new();
    let code = CODE.get_or_init(|| Regex::new(r"(?s)```.*?```").expect("the pattern of a block of code"));
    let gaps = GAPS.get_or_init(|| Regex::new(r"\n{3,}").expect("the pattern of empty lines"));
    let said = code.replace_all(reply, "");
    let said = gaps.replace_all(&said, "\n\n");
    let said = said.trim();
    if said.chars().count() > 2000 {
        said.chars().take(1999).chain(['…']).collect()
    } else {
        said.to_string()
    }
}

/// One file a designer made, as its card holds it until it lands: what it
/// was when the designer was asked (`before`, nothing for a new one) and
/// what the designer made of it (`after`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Held {
    pub path: String,
    pub before: Option<String>,
    pub after: String,
}

/// The files a card holds, from the text it keeps them as (`files`, JSON);
/// none where it keeps none, or what is not that.
pub fn held_in(text: &str) -> Vec<Held> {
    let Ok(Value::Array(all)) = serde_json::from_str::<Value>(text) else { return Vec::new() };
    all.iter()
        .filter_map(|file| {
            Some(Held {
                path: file.get("path")?.as_str()?.to_string(),
                before: file.get("before").and_then(Value::as_str).map(str::to_string),
                after: file.get("after")?.as_str()?.to_string(),
            })
        })
        .collect()
}

/// The text a card keeps its files as.
pub fn held_text(files: &[Held]) -> String {
    let all: Vec<Value> = files
        .iter()
        .map(|file| json!({ "path": file.path, "before": file.before, "after": file.after }))
        .collect();
    Value::Array(all).to_string()
}

/// `checked` (each with what it is now as its `before`) as they are held,
/// each `before` what it was when the designer was first asked, where an
/// answer `earlier` held it: changes asked for land over what a person did
/// since the first asking, not since the last.
pub fn held_over(checked: Vec<Held>, earlier: &[Held]) -> Vec<Held> {
    checked
        .into_iter()
        .map(|file| match earlier.iter().find(|was| was.path == file.path) {
            Some(was) => Held { before: was.before.clone(), ..file },
            None => file,
        })
        .collect()
}

/// The files of `earlier` as the designer is shown them again, to be
/// changed: each in a block of code marked `json` and its path.
pub fn shown_again(earlier: &[Held]) -> String {
    let blocks: Vec<String> =
        earlier.iter().map(|file| format!("```json {}\n{}\n```", file.path, file.after)).collect();
    blocks.join("\n\n")
}
