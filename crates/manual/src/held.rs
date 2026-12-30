//! What this program does by itself on this machine, asking no daemon: the
//! commands that start something or write files here, and those that do not.
//!
//! What a command asks of the daemon is checked there, by what the agent that
//! asks may do. These ask nothing, so an agent held to its slot's commands is
//! held here to run none of the first list ([`held`]), which takes `full`.
//! Every such command is in one of the two: the command line's suite reads it
//! from what `main` does (`documented.rs`).

use crate::args::Args;

/// Those an agent held to its commands does not run: each as it is typed, its
/// words and the flag without which it asks the daemon after all.
pub const HELD: &[&str] = &[
    "serve",
    "up",
    "site",
    "store",
    "docs",
    "repack",
    "apart",
    "profile reset",
    "issuer keypair",
    "issuer sign",
    "issuers keypair",
    "issuers sign",
    "agent join --app",
    "agent place --app",
    "desktop",
    "install",
    "mcp",
    "open",
    "resource --open",
    "resources --open",
];

/// Those that are anybody's, and why.
pub const FREE: &[(&str, &str)] = &[
    ("help", "prints"),
    ("version", "prints"),
    ("profiles", "prints the factories of this device"),
    ("env", "is `profiles`"),
    ("environments", "is `profiles`"),
    ("credential", "answers git with the key its own environment holds, which only a step is handed"),
    ("measure", "asks by itself, of the command it is given"),
];

/// The command of [`HELD`] that `args` are, where they are one: what an agent
/// is told it may not run. Its help is everybody's, but for the two that
/// print none and start with that flag as without it.
pub fn held(args: &Args) -> Option<&'static str> {
    let starts = matches!(args.word(0), Some("serve" | "up"));
    let found = HELD.iter().copied().find(|one| {
        let mut nth = 0;
        one.split(' ').all(|part| match part.strip_prefix("--") {
            Some(flag) => args.has(flag),
            None => {
                nth += 1;
                args.word(nth - 1) == Some(part)
            }
        })
    })?;
    // `open --link` prints a link and opens nothing.
    let prints = !starts && (args.has("help") || (found == "open" && args.has("link")));
    (!prints).then_some(found)
}
