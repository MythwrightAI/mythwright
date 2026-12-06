//! The `tls` gate: every HTTP client is built where TLS's provider is installed first (`link::tls`, card 963).
//!
//! The client is built with no provider of its own, and one built before a provider is installed stops the process,
//! on whatever path first builds it, which a test may never take. So no Rust outside `crates/link/src/tls.rs` names
//! how a client is made; it asks `link::tls::client()` or `link::tls::builder()`.
//!
//! And the cryptography is the owner's choice (2026-12-05): rustls 0.23.48 or later on `aws-lc-rs`, preferring the
//! post-quantum key exchange; `ring`, which has none and which that rustls deprecates as a provider, is built by
//! nothing (it may stay written in the lockfile, where a weakly said feature leaves it, built by nothing).

use crate::gates::{GateResult, Scope};
use crate::repo::Repo;

/// The one file that builds clients.
const BUILDS: &str = "crates/link/src/tls.rs";
/// What building a client is written as, anywhere.
const MADE: [&str; 4] = ["Client::new(", "Client::builder(", "ClientBuilder::new(", "reqwest::get("];

pub fn tls(repo: &Repo, _: &Scope) -> GateResult {
    let mut problems = Vec::new();
    for file in repo.files() {
        if !file.ends_with(".rs") || file == BUILDS || file.starts_with("xtask/") {
            continue;
        }
        let Some(text) = repo.read(&file) else { continue };
        for (index, line) in text.lines().enumerate() {
            let code = line.split("//").next().unwrap_or_default();
            if code.contains("reqwest") && MADE.iter().any(|made| code.contains(made)) {
                problems.push(format!(
                    "{file}:{}: an HTTP client built here stops the process unless TLS's provider was installed \
                     first; build it with `link::tls::client()` or `link::tls::builder()`",
                    index + 1
                ));
            }
        }
    }
    problems.extend(chosen(repo));
    if problems.is_empty() { Ok(String::new()) } else { Err(problems) }
}

/// The least rustls that is had: the first to deprecate `ring` as a provider and prefer the post-quantum exchange.
const LEAST: (u64, u64, u64) = (0, 23, 48);

/// What is wrong with the cryptography the workspace takes in, against what was chosen.
fn chosen(repo: &Repo) -> Vec<String> {
    let mut problems = Vec::new();
    let lock = repo.read("Cargo.lock").unwrap_or_default();
    let packages: Vec<(&str, &str)> = lock
        .split("[[package]]")
        .filter_map(|block| {
            let field = |key: &str| {
                block.lines().find_map(|line| {
                    line.strip_prefix(&format!("{key} = \"")).and_then(|rest| rest.strip_suffix('"'))
                })
            };
            Some((field("name")?, field("version")?))
        })
        .collect();
    // `ring` may be written in the lockfile and built by nothing: a feature said weakly (`quinn?/…` of reqwest) has
    // cargo lock what it would take in were it ever on (rust-lang/cargo#10801). What is refused is `ring` built.
    if packages.iter().any(|(name, _)| *name == "ring") {
        // Asked offline, as everything here is; a hosted machine whose cache lacks a package of some target is
        // let fetch it (the CI variable it sets), where the network is its to use. A tree that could not be read
        // is said as that, never as `ring` built (pull request #18, 2026-12-06).
        let asked = |offline: bool| {
            let mut args =
                vec!["tree", "--locked", "--target", "all", "-e", "normal,build,dev", "-i", "ring"];
            if offline {
                args.insert(1, "--offline");
            }
            std::process::Command::new("cargo").args(&args).current_dir(&repo.root).output()
        };
        let unread = |out: &std::process::Output| {
            !out.status.success() && String::from_utf8_lossy(&out.stderr).contains("--offline was specified")
        };
        let mut tree = asked(true);
        if matches!(&tree, Ok(out) if unread(out)) && std::env::var_os("CI").is_some() {
            tree = asked(false);
        }
        match tree {
            Ok(tree) if tree.status.success() && String::from_utf8_lossy(&tree.stdout).trim().is_empty() => {}
            Ok(tree) if !tree.status.success() => problems.push(format!(
                "could not read what builds `ring`: `cargo tree` failed (run `cargo fetch --locked` once where it may \
                 fetch, then the check again):\n{}",
                String::from_utf8_lossy(&tree.stderr)
            )),
            Ok(tree) => problems.push(format!(
                "`ring`, which has no post-quantum key exchange, is built: TLS is rustls on `aws-lc-rs`; take out what \
                 brings it in:\n{}{}",
                String::from_utf8_lossy(&tree.stdout),
                String::from_utf8_lossy(&tree.stderr)
            )),
            Err(err) => problems.push(format!("could not ask cargo what builds `ring`: {err}")),
        }
    }
    let rustls: Vec<&str> =
        packages.iter().filter(|(name, _)| *name == "rustls").map(|(_, version)| *version).collect();
    for version in &rustls {
        let parts: Vec<u64> =
            version.split(['.', '-']).take(3).map(|part| part.parse().unwrap_or(0)).collect();
        if (
            parts.first().copied().unwrap_or(0),
            parts.get(1).copied().unwrap_or(0),
            parts.get(2).copied().unwrap_or(0),
        ) < LEAST
        {
            problems.push(format!("Cargo.lock holds rustls {version}: it is 0.23.48 or later, which prefers the post-quantum key exchange"));
        }
    }
    let manifest = repo.read("Cargo.toml").unwrap_or_default();
    let declared = manifest.lines().find(|line| line.starts_with("rustls = ")).unwrap_or_default();
    if !declared.contains("\"aws-lc-rs\"")
        || !declared.contains("\"prefer-post-quantum\"")
        || declared.contains("\"ring\"")
    {
        problems.push(format!(
            "Cargo.toml declares `{declared}`: rustls is taken with `aws-lc-rs` and `prefer-post-quantum`, and not `ring`"
        ));
    }
    problems
}
