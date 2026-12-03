//! What a council was asked about (`council.about`, asked by
//! `std/council-session`): the branch, the commit or the card named in
//! what somebody asked it, so that the sessions asked about one thing are
//! counted as rounds of that thing, each against the one before, in the
//! council's table of its sessions. A function of plain words, with its
//! cases in the suite's `councilled.rs`.
//!
//! A branch is the word after `branch`; a commit the word after `commit`,
//! or a word of seven to forty letters of hexadecimal with a digit and a
//! letter in it; a card the project's name, a dash and a number
//! (`shop-12`). The first of those found, in that order, is what it is
//! about: `review the branch shop-12` is about the branch, whose name is
//! the card's too.

use behaviour::ActionSpec;
use behaviour::ValueType as T;
use conductor::{ActionResult, Registry};
use kernel::{BoxFut, Fields};
use serde_json::{Value, json};

/// What something asked names: what kind of thing (`branch`, `commit`,
/// `card`), and what it is called.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct About {
    pub kind: &'static str,
    pub named: String,
}

impl About {
    /// As a cell of the council's sessions says it: `branch shop-12`.
    pub fn said(&self) -> String {
        format!("{} {}", self.kind, self.named)
    }
}

/// The words of `asked`, each without the marks around it (`` `shop-12`. ``
/// is `shop-12`).
fn words(asked: &str) -> Vec<&str> {
    let marks: &[char] =
        &['`', '\'', '"', '(', ')', '[', ']', '{', '}', '<', '>', ',', '.', ';', ':', '!', '?', '*'];
    asked.split_whitespace().map(|word| word.trim_matches(marks)).filter(|word| !word.is_empty()).collect()
}

/// Whether a word is a commit by its look alone: hexadecimal, seven to
/// forty long, with a digit and a letter in it, which a word of English
/// or a number never has together.
fn hexadecimal(word: &str, alone: bool) -> bool {
    let hex = (7..=40).contains(&word.len()) && word.chars().all(|letter| letter.is_ascii_hexdigit());
    hex && (!alone
        || (word.chars().any(|letter| letter.is_ascii_digit())
            && word.chars().any(|letter| letter.is_ascii_alphabetic())))
}

/// What `asked` is about: a branch, a commit or a card of `project`,
/// as the module says; nothing where it names none.
pub fn about(asked: &str, project: Option<&str>) -> Option<About> {
    let words = words(asked);
    let after = |marker: &str| {
        words.windows(2).find(|pair| pair[0].eq_ignore_ascii_case(marker)).map(|pair| pair[1].to_string())
    };
    if let Some(named) = after("branch") {
        return Some(About { kind: "branch", named });
    }
    let commit = after("commit")
        .filter(|word| hexadecimal(word, false))
        .or_else(|| words.iter().find(|word| hexadecimal(word, true)).map(|word| word.to_string()));
    if let Some(named) = commit {
        return Some(About { kind: "commit", named: named.to_ascii_lowercase() });
    }
    let project = project.filter(|project| !project.is_empty())?;
    let card = words.iter().find(|word| {
        word.len() > project.len() + 1
            && word[..project.len()].eq_ignore_ascii_case(project)
            && word[project.len()..]
                .strip_prefix('-')
                .is_some_and(|number| number.bytes().all(|b| b.is_ascii_digit()))
    })?;
    Some(About { kind: "card", named: card.to_ascii_lowercase() })
}

/// Adds `council.about` to what a behaviour can do.
pub(crate) fn register(registry: &mut Registry) {
    let spec = ActionSpec::new(
        "council.about",
        "What a council was asked about: the branch, the commit or the card named in what was asked, by which the \
         sessions asked about one thing are counted as its rounds.",
    )
    .deciding()
    .required("asked", T::String, "what was asked, as it was said")
    .arg("project", T::String, "the project whose cards are named `<project>-<number>`; no card is found without it")
    .output("about", "what it names, as `branch shop-12`, `commit 1a2b3c4` or `card shop-12`; empty where it names none")
    .output("kind", "`branch`, `commit` or `card`; empty where it names none")
    .output("named", "what it names, as it was written; empty where it names none")
    .idempotent();
    registry.add_fn(spec, |_, args: Fields| -> BoxFut<'static, ActionResult> {
        Box::pin(async move {
            let text = |key: &str| args.get(key).and_then(Value::as_str).unwrap_or_default().to_string();
            let found = about(&text("asked"), Some(&text("project")));
            Ok(match found {
                Some(found) => json!({ "about": found.said(), "kind": found.kind, "named": found.named }),
                None => json!({ "about": "", "kind": "", "named": "" }),
            })
        })
    });
}
