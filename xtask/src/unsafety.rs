//! No code here is `unsafe`, but where it is listed with its reason.
//!
//! The workspace denies `unsafe_code`, and nothing else holds that: an
//! `#[expect(unsafe_code)]` or an `#[allow(unsafe_code)]` beside an
//! `unsafe` block passes the compiler, clippy and every other gate. So
//! this gate reads every Rust file for `unsafe` written as code and for a
//! lint attribute that lets `unsafe_code` through, and every member's
//! manifest for lints of its own that could, and fails on any of them but
//! what is listed here, each place by exactly how many times it says them,
//! so that a second one in a listed file fails as well.
//!
//! What it reads is Rust's tokens and not its lines ([`tokens`]):
//! comments (line, block, nested) and literals (strings, raw strings, byte
//! and C strings, characters) are dropped, and what is left is read for
//! the keyword `unsafe` and the name `unsafe_code`, however rustfmt or a
//! person has laid them out across lines, and wherever a `//` stands in a
//! string. A word in a string or a comment (`'unsafe-inline'` of a page's
//! policy) is not code, and a raw identifier (`r#unsafe`) is a name.

use crate::gates::{GateResult, Scope};
use crate::repo::Repo;

/// A file that may say `unsafe` or `unsafe_code`, exactly how many times
/// in all, and why.
const LET_THROUGH: &[(&str, usize, &str)] = &[(
    "crates/modules/src/ahead.rs",
    2,
    "the JavaScript engine loaded as the build compiled it (`Module::deserialize`, one `unsafe` block and \
     the `#[expect(unsafe_code)]` on it): compiled at every start instead, it was nearly two seconds of \
     every daemon's start and of every test's that starts one. The bytes are what `precompile_module` of \
     the one locked wasmtime made from the very file the program runs, embedded in the program with \
     `include_bytes!` (docs/build-times.md, *The JavaScript engine is compiled as the program is built*)",
)];

pub fn unsafety(repo: &Repo, _: &Scope) -> GateResult {
    let mut problems = Vec::new();
    let mut scanned = 0;
    for file in repo.files() {
        if file.ends_with("/Cargo.toml") && repo.read(&file).is_some_and(|text| text.contains("unsafe_code"))
        {
            problems.push(format!(
                "{file}: says what `unsafe_code` is to a crate of its own; the workspace denies it, in the root \
                 manifest alone"
            ));
            continue;
        }
        if !file.ends_with(".rs") {
            continue;
        }
        let Some(text) = repo.read(&file) else { continue };
        scanned += 1;
        let places = tokens(&text);
        let listed = LET_THROUGH.iter().find(|(listed, ..)| *listed == file);
        match listed {
            Some((_, exactly, _)) if places.len() == *exactly => {}
            Some((_, exactly, _)) => problems.push(format!(
                "{file}: says `unsafe` or `unsafe_code` {} times, at lines {places:?}, where exactly {exactly} \
                 are let through (xtask/src/unsafety.rs); a new one is its own exception, with its reason, or \
                 is written another way, and one gone is taken off the list",
                places.len()
            )),
            None => {
                for at in places {
                    problems.push(format!(
                        "{file}:{at}: `unsafe`, which the workspace denies; write it another way, or list it with \
                         its reason in xtask/src/unsafety.rs, where the one exception there is says why"
                    ));
                }
            }
        }
    }
    if problems.is_empty() {
        Ok(format!("{scanned} Rust files; `unsafe` only where {} place is listed", LET_THROUGH.len()))
    } else {
        Err(problems)
    }
}

/// The lines on which Rust `text` says the keyword `unsafe` or the name
/// `unsafe_code`, once for each time. Comments and literals are passed
/// over as Rust reads them; a raw identifier is passed over as a name.
fn tokens(text: &str) -> Vec<usize> {
    let text: Vec<char> = text.chars().collect();
    let at = |index: usize| text.get(index).copied().unwrap_or('\0');
    let mut found = Vec::new();
    let (mut index, mut line) = (0, 1);
    // Moves on to `to`, counting the lines passed.
    let pass = |from: usize, to: usize, line: &mut usize| {
        *line += text[from..to.min(text.len())].iter().filter(|c| **c == '\n').count();
        to
    };
    while index < text.len() {
        let here = text[index];
        let next = at(index + 1);
        if here == '/' && next == '/' {
            let end = (index..text.len()).find(|&i| text[i] == '\n').unwrap_or(text.len());
            index = pass(index, end, &mut line);
        } else if here == '/' && next == '*' {
            index = pass(index, block_comment_end(&text, index), &mut line);
        } else if here == '"' {
            index = pass(index, string_end(&text, index + 1), &mut line);
        } else if here == '\'' {
            index = pass(index, quote_end(&text, index), &mut line);
        } else if here == '_' || here.is_alphabetic() {
            let end = (index..text.len()).find(|&i| !word_char(text[i])).unwrap_or(text.len());
            let word: String = text[index..end].iter().collect();
            let hashes = (end..text.len()).take_while(|&i| text[i] == '#').count();
            index = match word.as_str() {
                // A raw string, whose end is its quote and as many `#`.
                "r" | "br" | "cr" if at(end + hashes) == '"' => {
                    let closing = raw_string_end(&text, end + hashes + 1, hashes);
                    pass(index, closing, &mut line)
                }
                // A raw identifier: a name, whatever word it spells.
                "r" if hashes == 1 && (at(end + 1) == '_' || at(end + 1).is_alphabetic()) => {
                    (end + 1..text.len()).find(|&i| !word_char(text[i])).unwrap_or(text.len())
                }
                "b" | "c" if at(end) == '"' => pass(index, string_end(&text, end + 1), &mut line),
                "b" if at(end) == '\'' => pass(index, quote_end(&text, end), &mut line),
                "unsafe" | "unsafe_code" => {
                    found.push(line);
                    end
                }
                _ => end,
            };
        } else {
            if here == '\n' {
                line += 1;
            }
            index += 1;
        }
    }
    found
}

fn word_char(c: char) -> bool {
    c == '_' || c.is_alphanumeric()
}

/// Past the end of a block comment begun at `from`, comments in it nested.
fn block_comment_end(text: &[char], from: usize) -> usize {
    let (mut depth, mut index) = (0, from);
    while index < text.len() {
        match (text[index], text.get(index + 1)) {
            ('/', Some('*')) => {
                depth += 1;
                index += 2;
            }
            ('*', Some('/')) => {
                depth -= 1;
                index += 2;
                if depth == 0 {
                    return index;
                }
            }
            _ => index += 1,
        }
    }
    index
}

/// Past the closing quote of a string whose text begins at `from`.
fn string_end(text: &[char], from: usize) -> usize {
    let mut index = from;
    while index < text.len() {
        match text[index] {
            '\\' => index += 2,
            '"' => return index + 1,
            _ => index += 1,
        }
    }
    index
}

/// Past the closing quote and `hashes` of a raw string whose text begins at `from`.
fn raw_string_end(text: &[char], from: usize, hashes: usize) -> usize {
    (from..text.len())
        .find(|&i| text[i] == '"' && (1..=hashes).all(|h| text.get(i + h) == Some(&'#')))
        .map_or(text.len(), |i| i + 1 + hashes)
}

/// Past a character literal begun at the quote at `from`, or just past the
/// quote of a lifetime or a label (`'a`), which says nothing more.
fn quote_end(text: &[char], from: usize) -> usize {
    match (text.get(from + 1), text.get(from + 2)) {
        // An escape (`'\''`, `'\u{1F600}'`): to the quote after it.
        (Some('\\'), _) => (from + 3..text.len()).find(|&i| text[i] == '\'').map_or(text.len(), |i| i + 1),
        (Some(_), Some('\'')) => from + 3,
        _ => from + 1,
    }
}
