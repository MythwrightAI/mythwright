//! No code here is `unsafe`, but in the one crate listed with its reason.
//!
//! This keeps `unsafe` from coming in unnoticed: by accident, or by
//! somebody or an agent that did not know the rule. It is not a wall
//! against one who sets out to hide it, who could change this file as
//! well: that is what review is for. So the checks are plain ones:
//!
//! - the workspace's lints forbid `unsafe_code`, which an attribute in a
//!   crate cannot lower (rustc refuses that, E0453);
//! - every `Cargo.toml` below the top of the repository is read as a
//!   crate's, its header `[package]` and nothing else on the line, so that
//!   none is passed over as no crate's;
//! - every manifest, the workspace's and the listed crate's among them,
//!   says each of its texts on one line, which is how this reads them: a
//!   text of several lines could hold a table that is none;
//! - every crate but the listed one takes the workspace's lints first
//!   thing under `[lints]` and says none of its own;
//! - `.cargo/config.toml` hands the compiler no flags (`--cap-lints` lets
//!   through what is forbidden);
//! - outside the listed crate the word is on no line of Rust but a comment
//!   (`//`), unless a `-` follows it (a page's `'unsafe-inline'`): the lint
//!   passes over what another crate's macro writes, and a crate of this
//!   workspace is another crate to the next;
//! - the listed crate says the workspace's lints again, every one as it is
//!   there but `unsafe_code`, which it denies, so that its one load may be
//!   expected with its reason; and its Rust is its build script, which
//!   says the word on no line but a comment, and one file of source, which
//!   says it on one, the load, each held to a size a reviewer reads whole.
//!
//! What it does not stop, each left to review or beyond what it reads:
//!
//! - a change to this file, the list of what it lets through among it;
//! - `unsafe` in a dependency, in its build script or in a macro it
//!   exports, which the lint passes over where the macro is used; and in a
//!   crate reached by a path outside the repository, from git, or through
//!   `[patch]`;
//! - flags handed to the compiler from outside the repository: the
//!   environment's `RUSTFLAGS`, a cargo `config.toml` above it or in the
//!   home, `cargo rustc -- --cap-lints allow`;
//! - Rust that is not a file of the repository's ending in `.rs`: one git
//!   ignores, one of another name brought in with `include!`, or what a
//!   build script writes; the lint stands behind these where it applies;
//! - a line made to look like a comment to a reading of lines (one begun
//!   with `//` inside a text or a block comment opened on a line before),
//!   or the word put together by a macro from pieces;
//! - code that is unsound with no `unsafe` of its own, through a safe
//!   function of a dependency that is not.

use crate::gates::{GateResult, Scope};
use crate::repo::Repo;

/// The crate that may be `unsafe`, and why.
const LET_THROUGH: (&str, &str) = (
    "crates/precompiled",
    "the JavaScript engine loaded as the build compiled it (`Module::deserialize`, one `unsafe` block and \
     the `#[expect(unsafe_code)]` on it): compiled at every start instead, it was nearly two seconds of \
     every daemon's start and of every test's that starts one. The bytes are what `precompile_module` of \
     the one locked wasmtime made from the very file the program runs, embedded in the program with \
     `include_bytes!` (docs/build-times.md, *The JavaScript engine is compiled as the program is built*)",
);
/// Its two Rust files: the most lines each may have, and on how many of
/// them each says the word outside a comment (the build script on none,
/// the source on one, the load).
const ITS_FILES: &[(&str, usize, usize)] = &[("build.rs", 80, 0), ("src/lib.rs", 60, 1)];

/// What a `Cargo.toml` that is no crate of the workspace is to do instead.
const NO_CRATE: &str = "one that is a fixture or a template, and no crate of this workspace, is kept under \
                        another name (`Cargo.toml.in`, say) and given its name where it is put to use, or \
                        written by the test that uses it";

/// This gate and its test, which say the word.
const OWN: &[&str] = &["xtask/src/unsafety.rs", "xtask/tests/suite/unsafety.rs"];

/// What the gate is called, said here so that nothing else says the word.
pub const NAME: &str = "unsafe";

pub fn unsafety(repo: &Repo, _: &Scope) -> GateResult {
    let mut problems = Vec::new();
    let (listed, why) = LET_THROUGH;
    let root = repo.read("Cargo.toml").unwrap_or_default();
    let workspace = lints(&root, "workspace.lints.");
    if !workspace.iter().any(|(name, value)| name == "rust.unsafe_code" && value == "\"forbid\"") {
        problems.push(
            "Cargo.toml: the workspace's lints say `unsafe_code = \"forbid\"` under [workspace.lints.rust], \
             which no attribute in a crate can lower"
                .to_string(),
        );
    }
    if several_lines(&root) {
        problems.push(
            "Cargo.toml: a manifest says each of its texts on one line, which is how it is read here"
                .to_string(),
        );
    }
    if repo.read(".cargo/config.toml").is_some_and(|text| text.to_lowercase().contains("rustflags")) {
        problems.push(
            ".cargo/config.toml: hands the compiler flags (`rustflags`), which can let through what the \
             workspace's lints forbid"
                .to_string(),
        );
    }
    let members = repo.members();
    for file in repo.files() {
        if let Some(dir) = file.strip_suffix("/Cargo.toml")
            && !members.iter().any(|member| member.dir == dir)
        {
            problems.push(format!(
                "{file}: no package is read in it; write its header as `[package]` and nothing else on the \
                 line ({NO_CRATE})"
            ));
        }
        let elsewhere = file.ends_with(".rs") && !OWN.contains(&file.as_str());
        if elsewhere && !file.starts_with(&format!("{listed}/")) {
            let text = repo.read(&file).unwrap_or_default();
            for (at, _) in text.lines().enumerate().filter(|(_, line)| says_it(line)) {
                problems.push(format!(
                    "{file}:{}: says `unsafe`, which only {listed} may; write it another way",
                    at + 1
                ));
            }
        }
    }
    let mut found = false;
    for member in members {
        let file = format!("{}/Cargo.toml", member.dir);
        if several_lines(&member.manifest) {
            problems.push(format!(
                "{file}: a manifest says each of its texts on one line, which is how it is read here"
            ));
        }
        let own = lints(&member.manifest, "lints.");
        let inherits =
            section(&member.manifest, "lints").first().is_some_and(|line| line == "workspace=true");
        if member.dir != listed {
            if !inherits || !own.is_empty() || member.manifest.contains("unsafe_code") {
                problems.push(format!(
                    "{file}: a crate takes the workspace's lints and says none of its own (`[lints]` with \
                     `workspace = true` and nothing else), so that it forbids `unsafe_code`; only {listed} \
                     says its own, for {why} ({NO_CRATE})"
                ));
            }
            continue;
        }
        found = true;
        let mut expected: Vec<(String, String)> = workspace
            .iter()
            .map(|(name, value)| {
                let value = if name == "rust.unsafe_code" { "\"deny\"".to_string() } else { value.clone() };
                (name.clone(), value)
            })
            .collect();
        expected.sort();
        let mut said = own.clone();
        said.sort();
        if inherits || said != expected {
            problems.push(format!(
                "{file}: says the workspace's lints again, every one as it is there but `unsafe_code`, which it \
                 denies (it says {said:?}; the workspace's, so changed, are {expected:?})"
            ));
        }
        let rust: Vec<String> = repo
            .files()
            .into_iter()
            .filter(|path| path.starts_with(&format!("{listed}/")) && path.ends_with(".rs"))
            .collect();
        let allowed: Vec<String> = ITS_FILES.iter().map(|(path, ..)| format!("{listed}/{path}")).collect();
        for path in rust.iter().filter(|path| !allowed.contains(path)) {
            problems.push(format!(
                "{path}: {listed} is its build script and one file of source, read whole by whoever reviews \
                 it; what else there is goes in another crate, which forbids `unsafe_code`"
            ));
        }
        for (path, most, says) in ITS_FILES {
            let whole = format!("{listed}/{path}");
            let text = repo.read(&whole).unwrap_or_default();
            let lines = text.lines().count();
            if lines > *most {
                problems.push(format!(
                    "{whole}: {lines} lines, where {most} are the most, so that it is read whole; what is not \
                     the one load goes in another crate"
                ));
            }
            let saying: Vec<String> = text
                .lines()
                .enumerate()
                .filter(|(_, line)| says_it(line))
                .map(|(at, _)| (at + 1).to_string())
                .collect();
            if saying.len() > *says {
                let on =
                    format!("{} {}", if saying.len() == 1 { "line" } else { "lines" }, saying.join(", "));
                let let_through = if *says == 0 { "on none" } else { "on one, the load" };
                problems.push(format!(
                    "{whole}: says `unsafe` outside a comment on {on}, where it is let through {let_through}; \
                     what else says it is written another way, or goes in another crate, which forbids it"
                ));
            } else if saying.len() < *says {
                problems.push(format!(
                    "{whole}: says `unsafe` outside a comment on no line, so nothing is let through any more: \
                     take {listed} off xtask/src/unsafety.rs and give it the workspace's lints"
                ));
            }
        }
    }
    if !found {
        problems
            .push(format!("{listed}: the crate let through is not here; take it off xtask/src/unsafety.rs"));
    }
    if problems.is_empty() {
        Ok(format!("every crate forbids it but {listed}, let through with its reason"))
    } else {
        Err(problems)
    }
}

/// Whether a manifest has a text of several lines (`"""` or `'''`), in
/// which a table could be written that is none.
fn several_lines(manifest: &str) -> bool {
    ["\"\"\"", "'''"].iter().any(|several| manifest.contains(several))
}

/// Whether a line of Rust says the word, and is no comment; one that a `-`
/// follows is a page's policy's.
fn says_it(line: &str) -> bool {
    let word = |c: char| c == '_' || c.is_alphanumeric();
    !line.trim_start().starts_with("//")
        && line.match_indices(NAME).any(|(at, found)| {
            let (before, after) = (line[..at].chars().next_back(), line[at + found.len()..].chars().next());
            !before.is_some_and(word) && !after.is_some_and(|c| word(c) || c == '-')
        })
}

/// The lines of a TOML table `[name]`, without spaces, comments or blanks.
fn section(manifest: &str, name: &str) -> Vec<String> {
    let header = format!("[{name}]");
    manifest
        .lines()
        .map(str::trim)
        .skip_while(|line| *line != header)
        .skip(1)
        .take_while(|line| !line.starts_with('['))
        .map(|line| line.split('#').next().unwrap_or_default().replace(' ', ""))
        .filter(|line| !line.is_empty())
        .collect()
}

/// The lints a manifest's tables under `prefix` say (`[lints.rust]`,
/// `[workspace.lints.clippy]`), each as `group.name` and its value as
/// written, without spaces.
fn lints(manifest: &str, prefix: &str) -> Vec<(String, String)> {
    let mut said = Vec::new();
    for line in manifest.lines().map(str::trim) {
        let Some(group) = line.strip_prefix(&format!("[{prefix}")).and_then(|rest| rest.strip_suffix(']'))
        else {
            continue;
        };
        for entry in section(manifest, &format!("{prefix}{group}")) {
            if let Some((name, value)) = entry.split_once('=') {
                said.push((format!("{group}.{name}"), value.to_string()));
            }
        }
    }
    said
}
