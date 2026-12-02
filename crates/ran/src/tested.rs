//! A block's hidden tests, as plain values: which tests a block names,
//! how they are joined to it, how many passed, and what of what the run
//! printed may be shown to whoever may not read them.
//!
//! **Where they are.** A block says it has hidden tests by a word of its
//! fence, `tests=<name>` after its language (```` ```python tests=rate ````),
//! which reads as plain Markdown anywhere: a block of Python. The tests
//! themselves are kept beside the page in the factory's data (`code_tests`,
//! by the page and that name), never in its words: a page's words go out
//! through many doors (the page and its record, its revisions and history,
//! what is said of a change, live writing, search, the site, and for a
//! library's document its file, its repository and every agent's worktree),
//! and a file cannot be read differently by different readers. Kept beside
//! it, they go out through one door, which asks for the right to change the
//! page ([`crate::Ran::tests`]).
//!
//! **How they run.** The tests are written after the block, in the same
//! file, and the two are run as one program, held to the runner's limits as
//! any block is: what the tests call is what the block defines.
//!
//! **How many passed.** Tests that print a line each in the way TAP does
//! (`ok - rate(2)`, `not ok - rate(2) should be 4`, and the plan `1..3`
//! where they know how many there are) are counted one by one; tests that
//! print none are one test, passed where the program ended well.
//!
//! **What a reader sees.** What the run printed, with each line that shows a
//! line of the tests (a traceback's line of source, a compiler's) said as
//! [`HIDDEN_LINE`]: the assertion's message, not its source. A program run
//! with its tests can read its own file, so a reader who writes code to
//! print it can read them: hidden keeps them out of sight and out of every
//! route, not out of reach of the code run with them.

use serde::{Deserialize, Serialize};

/// The word of a block's fence that names its hidden tests.
pub const NAMES: &str = "tests=";
/// The longest name hidden tests may have.
pub const LONGEST_NAME: usize = 64;
/// The most hidden tests a block may have, in bytes.
pub const LONGEST: usize = 64 * 1024;
/// What a line of what a run printed that showed a line of the tests says in its place.
pub const HIDDEN_LINE: &str = "(a line of the hidden tests)";
/// The most failures said, and how long each may be.
const MOST_SAID: usize = 20;
const LONGEST_SAID: usize = 300;
/// How long a line of the tests is before a line that holds it among other words shows it.
const HELD_IN: usize = 12;
/// How long a line of the tests is before a line that is only it shows it.
const ALONE: usize = 3;

/// How a block's hidden tests went.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tested {
    /// Which tests: the name the block's fence gives them.
    pub name: String,
    pub passed: u32,
    pub total: u32,
    /// What each that failed said: its message, never its source.
    pub failed: Vec<String>,
}

/// Whether `name` may name hidden tests: letters, digits, `-` and `_`.
pub fn name_ok(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= LONGEST_NAME
        && name.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_')
}

/// The hidden tests a fence's words after its language name, where they name some.
pub fn named_in(info: &str) -> Option<String> {
    info.split_whitespace()
        .skip(1)
        .find_map(|word| word.strip_prefix(NAMES))
        .filter(|name| name_ok(name))
        .map(str::to_string)
}

/// The block with its tests after it: one program.
pub fn joined(code: &str, tests: &str) -> String {
    format!("{}\n\n{}\n", code.trim_end(), tests.trim_end())
}

/// `printed` with each line that shows a line of `tests` said as [`HIDDEN_LINE`], as far in as it was.
pub fn hidden(printed: &str, tests: &str) -> String {
    let lines: Vec<&str> =
        tests.lines().map(str::trim).filter(|line| line.chars().count() >= ALONE).collect();
    if lines.is_empty() {
        return printed.to_string();
    }
    let shows = |line: &str| {
        let line = line.trim();
        lines.iter().any(|test| line == *test || (test.chars().count() >= HELD_IN && line.contains(test)))
    };
    let mut out: Vec<String> = Vec::new();
    for line in printed.split('\n') {
        if shows(line) {
            let inset = &line[..line.len() - line.trim_start().len()];
            out.push(format!("{inset}{HIDDEN_LINE}"));
        } else {
            out.push(line.to_string());
        }
    }
    out.join("\n")
}

/// What a line of TAP says: passed or failed, and its words after its number.
fn line_of(line: &str) -> Option<(bool, String)> {
    let line = line.trim();
    let (passed, rest) = match (line.strip_prefix("not ok"), line.strip_prefix("ok")) {
        (Some(rest), _) => (false, rest),
        (None, Some(rest)) => (true, rest),
        _ => return None,
    };
    // `ok` is a word of its own: `okay` is no line of a test.
    if !(rest.is_empty() || rest.starts_with(' ')) {
        return None;
    }
    let rest = rest.trim_start().trim_start_matches(|ch: char| ch.is_ascii_digit()).trim_start();
    let words = rest.strip_prefix('-').unwrap_or(rest).trim();
    Some((passed, words.to_string()))
}

/// The plan a line says (`1..3`): how many tests there are.
fn plan_of(line: &str) -> Option<u32> {
    line.trim().strip_prefix("1..").and_then(|many| many.parse().ok())
}

/// How tests named `name` went, from what the run printed (`output`, shown
/// as a reader may see it) and how it ended: `well` where it ran to its end
/// by itself with nought; `errors` its last words, for tests that print no
/// line of their own.
pub fn counted(name: &str, output: &str, errors: &str, well: bool) -> Tested {
    let (mut passed, mut failed, mut plan) = (0u32, Vec::new(), None);
    for line in output.lines() {
        match line_of(line) {
            Some((true, _)) => passed += 1,
            Some((false, words)) => failed.push(words),
            None => plan = plan.or_else(|| plan_of(line)),
        }
    }
    let said = passed as usize + failed.len();
    if said == 0 {
        let why = errors.lines().map(str::trim).rfind(|line| !line.is_empty() && *line != HIDDEN_LINE);
        let failed = match well {
            true => Vec::new(),
            false => vec![why.unwrap_or("It did not end well, and said nothing of why.").to_string()],
        };
        return Tested { name: name.into(), passed: u32::from(well), total: 1, failed: cut(failed) };
    }
    let mut total = plan.unwrap_or(said as u32).max(said as u32);
    // A program that did not end well failed a test, whatever it printed before.
    if !well && failed.is_empty() && passed >= total {
        total = passed + 1;
    }
    if !well && (passed as usize + failed.len()) < total as usize {
        let why = errors.lines().map(str::trim).rfind(|line| !line.is_empty() && *line != HIDDEN_LINE);
        failed.push(why.unwrap_or("It stopped before every test ran.").to_string());
    }
    Tested { name: name.into(), passed, total, failed: cut(failed) }
}

fn cut(failed: Vec<String>) -> Vec<String> {
    failed
        .into_iter()
        .take(MOST_SAID)
        .map(|words| match words.chars().count() > LONGEST_SAID {
            true => format!("{}…", words.chars().take(LONGEST_SAID).collect::<String>()),
            false => words,
        })
        .collect()
}
