//! What the `/` menu of a page's editor offers beside the blocks every
//! document has: `design/blocks.json`, a file of the design library, each
//! entry its `title`, what it `says`, other words for it (`also`) and the
//! Markdown it puts in (`text`): the layout blocks of a page
//! (the classic client's `src/layouts.ts`) and anything else a project wants put in as one.
//! Data, so that what the menu offers is changed without a change of code;
//! checked as it is written, sentence for sentence with the client
//! (the classic client's `src/layoutoffered.ts`, `crates/design/tests/cases/layoutofferedcases.json`). The
//! library that ships has the client's own (`crates/design/shipped/layoutblocks.json`).

use serde_json::Value;

/// Where a project's design library says what the `/` menu offers.
pub const FILE: &str = "design/blocks.json";
/// What ships, which a library made by `design.init` is given.
pub const SHIPPED: &str = include_str!("../shipped/layoutblocks.json");
/// The most the menu is offered by one file, and the longest a title is.
pub const MOST: usize = 100;
pub const LONGEST_TITLE: usize = 60;

/// One thing the menu offers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offered {
    pub title: String,
    pub says: String,
    pub also: String,
    pub text: String,
}

/// A file of what the menu offers, read, or what is wrong with it in one sentence.
pub fn read(text: &str) -> Result<Vec<Offered>, String> {
    let raw: Value = serde_json::from_str(text).map_err(|_| "The blocks are not JSON.".to_string())?;
    let Some(list) = raw.as_object().and_then(|raw| raw.get("blocks")).and_then(Value::as_array) else {
        return Err("The blocks are a mapping with `blocks`, a list of what the `/` menu offers.".into());
    };
    if list.len() > MOST {
        return Err(format!("The `/` menu is offered {MOST} blocks at most."));
    }
    let mut offered: Vec<Offered> = Vec::new();
    for (at, one) in list.iter().enumerate() {
        let n = at + 1;
        let Some(said) = one.as_object() else {
            return Err(format!("Block {n} is a mapping of its title, says, also and text."));
        };
        let title = match said.get("title").and_then(Value::as_str) {
            Some(title) if !title.trim().is_empty() => title.to_string(),
            _ => return Err(format!("Block {n} needs a `title`: what the `/` menu calls it.")),
        };
        if title.chars().count() > LONGEST_TITLE {
            return Err(format!("Block {n}'s title is {LONGEST_TITLE} letters at most."));
        }
        let text = match said.get("text").and_then(Value::as_str) {
            Some(text) if !text.trim().is_empty() => text.to_string(),
            _ => return Err(format!("Block {n} ({title}) needs its `text`: the Markdown it puts in.")),
        };
        let words = |key: &str| match said.get(key) {
            None => Ok(String::new()),
            Some(Value::String(words)) => Ok(words.clone()),
            Some(_) => Err(format!("Block {n}'s `{key}` is text.")),
        };
        let (says, also) = (words("says")?, words("also")?);
        if offered.iter().any(|other| other.title == title) {
            return Err(format!("Two blocks are called {title}: a title is one block's."));
        }
        offered.push(Offered { title, says, also, text });
    }
    Ok(offered)
}
