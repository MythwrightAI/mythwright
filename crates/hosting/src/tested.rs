//! How many tests passed and failed, read from what a test command printed
//! in a form the common runners print it in (`mw measure --kind test`,
//! [`crate::measured`]). Nothing is asked of the runner: its output is read
//! a line at a time as it is passed through, and a line that says nothing
//! of a count is passed over.
//!
//! What each says, and how it is read:
//!
//! - Rust's `cargo test`: `test result: ok. 12 passed; 0 failed; …`, a line
//!   for each test program, summed.
//! - Go's `go test -v`: a `--- PASS: TestX` or `--- FAIL: TestX` line for
//!   each test at the left edge, counted (a subtest's is indented, and is
//!   not counted again).
//! - pytest: its last line, `=== 3 passed, 1 failed in 0.12s ===`.
//! - Node's own runner: `# pass 5` and `# fail 1` (`ℹ pass 5` in its
//!   newer words), the last of each.
//! - Jest: `Tests:       1 failed, 4 passed, 5 total`; Vitest: `Tests  1
//!   failed | 3 passed (4)`, the last.
//!
//! Where two forms are seen, one is taken in this order: cargo, Jest or
//! Vitest, pytest, Node, Go. A cargo run that runs a Go test from inside
//! is counted as cargo counts it.

use serde::Serialize;

/// How many passed and failed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Tested {
    pub passed: u64,
    pub failed: u64,
}

/// What has been read so far, a form at a time.
#[derive(Clone, Debug, Default)]
pub struct Tally {
    cargo: Option<Tested>,
    go: Option<Tested>,
    pytest: Option<Tested>,
    node: (Option<u64>, Option<u64>),
    jest: Option<Tested>,
}

/// What `output` says passed and failed, where it says so in a form of the list above.
pub fn counted(output: &str) -> Option<Tested> {
    let mut tally = Tally::default();
    for line in output.lines() {
        tally.line(line);
    }
    tally.done()
}

/// The number written just before `word` in `text` (`12 passed`), where it is.
fn before(text: &str, word: &str) -> Option<u64> {
    let at = text.find(word)?;
    let figures: String = text[..at].trim_end().chars().rev().take_while(char::is_ascii_digit).collect();
    figures.chars().rev().collect::<String>().parse().ok()
}

/// The number written just after `word` in `text` (`# pass 5`), where it is.
fn after(text: &str, word: &str) -> Option<u64> {
    let rest = text.strip_prefix(word)?.trim_start();
    let figures: String = rest.chars().take_while(char::is_ascii_digit).collect();
    figures.parse().ok()
}

/// The line as it reads, without the colours a terminal is told (`ESC [ … m`).
fn plain(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' && chars.peek() == Some(&'[') {
            chars.next();
            for c in chars.by_ref() {
                if c.is_ascii_alphabetic() {
                    break;
                }
            }
            continue;
        }
        out.push(c);
    }
    out
}

impl Tally {
    /// Reads one line of what was printed.
    pub fn line(&mut self, line: &str) {
        let line = plain(line);
        let text = line.trim_end();
        let trimmed = text.trim_start();
        if let Some(rest) = trimmed.strip_prefix("test result: ") {
            let one = Tested {
                passed: before(rest, " passed").unwrap_or(0),
                failed: before(rest, " failed").unwrap_or(0),
            };
            let sum = self.cargo.unwrap_or_default();
            self.cargo = Some(Tested { passed: sum.passed + one.passed, failed: sum.failed + one.failed });
            return;
        }
        // Go: only a test at the left edge, so that a subtest is not counted beside its test.
        if text.starts_with("--- PASS: ") || text.starts_with("--- FAIL: ") {
            let mut sum = self.go.unwrap_or_default();
            if text.starts_with("--- PASS: ") {
                sum.passed += 1
            } else {
                sum.failed += 1
            }
            self.go = Some(sum);
            return;
        }
        // Jest's and Vitest's summary line.
        if let Some(rest) = trimmed.strip_prefix("Tests:").or_else(|| trimmed.strip_prefix("Tests ")) {
            let (passed, failed) = (before(rest, " passed"), before(rest, " failed"));
            if passed.is_some() || failed.is_some() {
                self.jest = Some(Tested { passed: passed.unwrap_or(0), failed: failed.unwrap_or(0) });
            }
            return;
        }
        // Node's own runner, in its two ways of saying it.
        for mark in ["# ", "ℹ "] {
            if let Some(passed) = after(trimmed, &format!("{mark}pass")) {
                self.node.0 = Some(passed);
            }
            if let Some(failed) = after(trimmed, &format!("{mark}fail")) {
                self.node.1 = Some(failed);
            }
        }
        // pytest's last line: framed by `=`, saying how long it took.
        let framed = trimmed.trim_matches('=').trim();
        if trimmed.starts_with('=') && framed.contains(" in ") {
            let (passed, failed) = (before(framed, " passed"), before(framed, " failed"));
            if passed.is_some() || failed.is_some() {
                self.pytest = Some(Tested { passed: passed.unwrap_or(0), failed: failed.unwrap_or(0) });
            }
        }
    }

    /// What was read, by the first form seen in the order above.
    pub fn done(&self) -> Option<Tested> {
        let node = match self.node {
            (None, None) => None,
            (passed, failed) => Some(Tested { passed: passed.unwrap_or(0), failed: failed.unwrap_or(0) }),
        };
        self.cargo.or(self.jest).or(self.pytest).or(node).or(self.go)
    }
}
