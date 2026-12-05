//! The `tls` gate: every HTTP client is built where TLS's provider is installed first (`link::tls`, card 963).
//!
//! The client is built with no provider of its own, and one built before a provider is installed stops the process,
//! on whatever path first builds it, which a test may never take. So no Rust outside `crates/link/src/tls.rs` names
//! how a client is made; it asks `link::tls::client()` or `link::tls::builder()`.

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
    if problems.is_empty() { Ok(String::new()) } else { Err(problems) }
}
