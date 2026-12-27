//! The second try a nightly's check gives a test that failed (decision 0020).
//!
//! A night runs some twenty thousand tests, so one that fails once in a few
//! thousand runs would keep most nights from passing. `check --nightly` runs
//! the tests that failed once more, by name; one that then passes does not
//! hold the night, and is said at the end, since it needs a card. A version
//! is given no second try.
//!
//! This reads what a test program printed. A program that does not account
//! for every failure (it was ended, or it stopped half way) names nothing
//! that could be run again, and what it came to stands.

use crate::clock::Line;

/// Before each test `check --nightly` names at its end as passed the second
/// time, on a line of its own. `gate.yml` finds the lines by these words.
pub const SAID: &str = "failed first, passed when run once again, needs a card: ";

/// The tests that passed the second time, each with its crate, and what was
/// printed as they failed the first.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Passed {
    pub tests: Vec<String>,
    pub said: Vec<String>,
}

/// How many tests passed and how many failed, as the program's last line of
/// its result says.
fn counted(lines: &[Line]) -> Option<(usize, usize)> {
    let result = lines.iter().rev().find_map(|(_, line)| line.strip_prefix("test result: "))?;
    let count = |what: &str| {
        let before = &result[..result.find(what)?];
        before.trim_end().rsplit(' ').next()?.parse().ok()
    };
    Some((count("passed;")?, count("failed;")?))
}

/// The tests a program that ended badly says failed, from the list it ends
/// with; nothing where that list is not there, or is not as long as the
/// result says it should be.
pub fn failed(lines: &[Line]) -> Option<Vec<String>> {
    let (_, count) = counted(lines)?;
    let list = lines.iter().rposition(|(_, line)| line == "failures:")? + 1;
    let names: Vec<String> = lines[list..]
        .iter()
        .map(|(_, line)| line.trim())
        .take_while(|line| !line.is_empty())
        .map(str::to_string)
        .collect();
    (count > 0 && names.len() == count).then_some(names)
}

/// Of the tests that were run once more, those that passed and those that
/// failed twice: `ok` is whether the program ended well the second time, and
/// `lines` what it printed. Where it does not account for every one of them,
/// none is taken to have passed.
pub fn tried(tests: &[String], ok: bool, lines: &[Line]) -> (Vec<String>, Vec<String>) {
    let still = if ok { Some(Vec::new()) } else { failed(lines) };
    let passed = counted(lines).map_or(0, |(passed, _)| passed);
    match still {
        Some(still) if passed + still.len() == tests.len() => {
            tests.iter().cloned().partition(|test| !still.contains(test))
        }
        _ => (Vec::new(), tests.to_vec()),
    }
}
