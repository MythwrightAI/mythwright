//! The runner and the building blocks know no process.
//!
//! What a piece of work is (a card), where it is kept (a board), what is
//! done with it and by whom (a stage, a lane, a fleet) is said by
//! behaviours and by the rows of a project's tables, so that it can be
//! changed without building the program again. The runner runs steps; a
//! building block does one thing to whatever it is handed. Neither needs
//! those words to do its job, and one that does has taken some of the
//! process into the program.
//!
//! So: the code of the runner names none of them, and
//! no action is called after one or takes or gives anything called after
//! one. Comments and notes may. What is let through is listed here with
//! the reason, and is the whole of it.

use crate::gates::{GateResult, Scope};
use crate::repo::Repo;

/// The words of a process.
const WORDS: &[&str] =
    &["card", "cards", "board", "boards", "stage", "stages", "lane", "lanes", "fleet", "fleets"];

/// Where the runner is. What the runner keeps on disk
/// (`runs`) is the runner's code as much as what runs it, and so is what
/// starts one behaviour several ways (`comparisons`), which came out of
/// it and knows what the work is no more than it does; and the actions
/// it brought itself (`blocks`), which are building blocks if anything is;
/// and what a behaviour is (`behaviour`) and the host that runs one loaded
/// (`modules`), which the runner is handed as it is handed the comparisons.
const RUNNER: &[&str] = &[
    "crates/conductor/src/",
    "crates/runs/src/",
    "crates/comparisons/src/",
    "crates/blocks/src/",
    "crates/behaviour/src/",
    "crates/modules/src/",
];

/// A line of the runner that may name one: the file, what
/// the line holds, and why.
const LET_THROUGH: &[(&str, &str, &str)] = &[
    (
        "crates/conductor/src/step.rs",
        "fleet:write",
        "a scope a key holds: sending a step to another device takes it. The word is of devices, and older than \
         a fleet of agents",
    ),
    (
        "crates/conductor/src/trigger.rs",
        "TriggerScope::Fleet",
        "the word for a handler that hears what every project says (`scope: fleet`), kept from the language",
    ),
    ("crates/conductor/src/intrinsic.rs", "Some(\"fleet\") =>", "the same word, where a `wait` is given it"),
    (
        "crates/runs/src/asked.rs",
        "Some(\"fleet\") =>",
        "the same word, where a behaviour says what it hears is every project's",
    ),
    (
        "crates/conductor/src/intrinsic.rs",
        "or `fleet`, every project's",
        "the same word, in what is said of a wrong one",
    ),
    (
        "crates/behaviour/src/catalog.rs",
        "or `fleet`, every project's",
        "the same word, where a `wait` is said to take it",
    ),
    ("crates/runs/src/model.rs", "Fleet,", "the same word, where it is declared"),
    (
        "crates/modules/src/said.rs",
        "\"project\", \"fleet\", \"own\", \"target\"",
        "the same word, among the scopes a loaded behaviour's meta may say it hears in",
    ),
    (
        "crates/behaviour/src/topics.rs",
        "\"board\",",
        "one of the families of event that are the program's own to say and no behaviour's: a list of topics, not \
         of anything the runner does",
    ),
    (
        "crates/conductor/src/upgraded.rs",
        "pub const FLEET: &str = \"fleet\";",
        "what a project's own text from before was called, which a start of this program ends by that name: a \
         name in a factory's rows, not anything the runner does",
    ),
    (
        "crates/conductor/src/upgraded.rs",
        "one.behaviour == FLEET",
        "the same name, where an instance of that text is found",
    ),
];

/// An action that may be called after one: its name up to the dot, and why.
const NAMED_FOR: &[(&str, &str)] = &[(
    "board",
    "a board is a table the program keeps a model of (`studio::board`): a record with a status, moved between \
     columns. These are that table's own actions and were in the contract before this rule; what a card does \
     beyond being moved is behaviours",
)];

/// The words of `text` as a reader of code takes them: at anything that is
/// not a letter or a digit, and where a small letter is followed by a
/// capital, as in `CardId`.
fn words(text: &str) -> Vec<String> {
    let mut words = vec![String::new()];
    let mut before = ' ';
    for letter in text.chars() {
        let breaks = !letter.is_alphanumeric() || (before.is_lowercase() && letter.is_uppercase());
        if breaks && !words.last().is_some_and(String::is_empty) {
            words.push(String::new());
        }
        if letter.is_alphanumeric() {
            words.last_mut().expect("there is always a word being read").push(letter.to_ascii_lowercase());
        }
        before = letter;
    }
    words.retain(|word| !word.is_empty());
    words
}

/// The first of the words that `text` names, if it names one.
fn names(text: &str) -> Option<String> {
    words(text).into_iter().find(|word| WORDS.contains(&word.as_str()))
}

/// The code of a line: nothing where the whole line is a comment, and
/// otherwise what stands before a comment at its end.
fn code(line: &str) -> &str {
    let line = line.trim_start();
    if line.starts_with("//") {
        return "";
    }
    line.split(" // ").next().unwrap_or(line)
}

pub fn general(repo: &Repo, _: &Scope) -> GateResult {
    let mut problems = Vec::new();
    let (mut lines, mut actions) = (0, 0);
    for file in repo.files() {
        if !file.ends_with(".rs") || !RUNNER.iter().any(|at| file.starts_with(at)) {
            continue;
        }
        let Some(text) = repo.read(&file) else { continue };
        for (index, line) in text.lines().enumerate() {
            lines += 1;
            let Some(word) = names(code(line)) else { continue };
            if LET_THROUGH.iter().any(|(at, holds, _)| *at == file && line.contains(holds)) {
                continue;
            }
            problems.push(format!(
                "{file}:{}: the runner names a {word} in its code: `{}`. What it does there is a behaviour's to say, \
                 or a block's that is handed what it works on",
                index + 1,
                line.trim()
            ));
        }
    }
    // Every action, as the crate that adds it says it: its name, and the
    // names of what it takes, read from where it is described.
    for file in repo.files() {
        if !file.starts_with("crates/") || !file.contains("/src/") || !file.ends_with(".rs") {
            continue;
        }
        let Some(text) = repo.read(&file) else { continue };
        for (at, _) in text.match_indices("ActionSpec::new(") {
            let rest = &text[at + "ActionSpec::new(".len()..];
            let Some(name) = rest.trim_start().strip_prefix('"').and_then(|rest| rest.split('"').next())
            else {
                continue;
            };
            actions += 1;
            let family = name.split('.').next().unwrap_or_default();
            if let Some(word) = names(name)
                && !NAMED_FOR.iter().any(|(named, _)| *named == family)
            {
                problems.push(format!(
                    "the action `{name}` is called after a {word}: a block is named for what it does to whatever \
                     it is handed, so that something else can be handed it"
                ));
            }
            // What it takes, up to where its description ends.
            let described = &rest[..rest.find(';').unwrap_or(rest.len())];
            for word in [".arg(", ".required("] {
                for (at, _) in described.match_indices(word) {
                    let takes = described[at + word.len()..].trim_start();
                    let Some(arg) = takes.strip_prefix('"').and_then(|rest| rest.split('"').next()) else {
                        continue;
                    };
                    if let Some(word) = names(arg)
                        && !NAMED_FOR.iter().any(|(named, _)| *named == family)
                    {
                        problems.push(format!(
                            "`{arg}` of the action `{name}` is called after a {word}: call it for what it is to \
                             the block (an `item`, a `column`, a `name`), and let the behaviour say that it is a \
                             {word}"
                        ));
                    }
                }
            }
        }
    }
    if problems.is_empty() {
        Ok(format!(
            "{lines} lines of the runner and {actions} actions name no card, board, stage, lane or \
             fleet, but for {} places and the actions of `{}`, each let through with its reason",
            LET_THROUGH.len(),
            NAMED_FOR[0].0
        ))
    } else {
        Err(problems)
    }
}
