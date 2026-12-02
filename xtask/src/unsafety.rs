//! No code here is `unsafe`, but where it is listed with its reason.
//!
//! The workspace denies `unsafe_code`, and nothing else holds that: an
//! `#[expect(unsafe_code)]` or an `#[allow(unsafe_code)]` beside an
//! `unsafe` block passes the compiler, clippy and every other gate. So
//! this gate reads every Rust file for `unsafe` written as code and for a
//! lint attribute that lets `unsafe_code` through, and every member's
//! manifest for lints of its own that could, and fails on any of them but
//! what is listed here, each place by how many times it says `unsafe`, so
//! that a second one in a listed file fails as well.

use crate::gates::{GateResult, Scope};
use crate::repo::Repo;

/// A file that may say `unsafe`, how many times, and why.
const LET_THROUGH: &[(&str, usize, &str)] = &[(
    "crates/modules/src/ahead.rs",
    2,
    "the JavaScript engine loaded as the build compiled it (`Module::deserialize`, one `unsafe` block and \
     the `#[expect(unsafe_code)]` on it): compiled at every start instead, it was nearly two seconds of \
     every daemon's start and of every test's that starts one. The bytes are what `precompile_module` of \
     the one locked wasmtime made from the very file the program runs, embedded in the program with \
     `include_bytes!` (docs/build-times.md, *The JavaScript engine is compiled as the program is built*)",
)];

/// This file and its test, which name what it looks for.
const OWN: &[&str] = &["xtask/src/unsafety.rs", "xtask/tests/suite/unsafety.rs"];

pub fn unsafety(repo: &Repo, _: &Scope) -> GateResult {
    let mut problems = Vec::new();
    let mut scanned = 0;
    for file in repo.files() {
        if OWN.contains(&file.as_str()) {
            continue;
        }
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
        let places: Vec<usize> =
            text.lines().enumerate().filter(|(_, line)| says_unsafe(line)).map(|(at, _)| at + 1).collect();
        if places.is_empty() {
            continue;
        }
        match LET_THROUGH.iter().find(|(listed, ..)| *listed == file) {
            Some((_, most, _)) if places.len() <= *most => {}
            Some((_, most, _)) => problems.push(format!(
                "{file}: says `unsafe` at lines {places:?}, where {most} are let through (xtask/src/unsafety.rs); \
                 a new one is its own exception, with its reason, or is written another way"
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

/// Whether a line says `unsafe` as code (a block, a function, an `impl`,
/// a `trait`, an `extern` or an attribute) or lets `unsafe_code` through,
/// leaving out what follows `//`. A word in a string (`'unsafe-inline'` of
/// a page's policy) is not followed by any of those.
fn says_unsafe(line: &str) -> bool {
    let code = line.split("//").next().unwrap_or_default();
    if code.contains("(unsafe_code") || code.contains(", unsafe_code") {
        return true;
    }
    code.match_indices("unsafe").any(|(at, word)| {
        let before = code[..at].chars().next_back();
        let after = code[at + word.len()..].trim_start();
        !before.is_some_and(|c| c.is_alphanumeric() || c == '_')
            && (after.starts_with('{')
                || after.starts_with('(')
                || ["fn ", "impl", "trait ", "extern "].iter().any(|next| after.starts_with(next)))
    })
}
