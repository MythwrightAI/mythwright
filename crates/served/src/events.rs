//! The events said here: the client replaced, the names the daemon
//! answers to, that it drains to stop, and that it runs a version other
//! than the one last run.

use behaviour::events::ANYONE;
use behaviour::{EventSpec, ValueType::*};

pub fn events() -> Vec<EventSpec> {
    let all = vec![
        EventSpec::new("system.named", "The daemon was told a name it is asked under, and answers to it.")
            .field("name", String, "the name"),
        EventSpec::new("system.unnamed", "A name the daemon answered to was taken back.")
            .field("name", String, "the name"),
        EventSpec::new("client.updated", "The client's files were replaced by another build.")
            .field("build", String, "the build there is now")
            .field("was", String, "the build there was"),
        EventSpec::new(
            "system.upgraded",
            "The daemon started on a version of the program other than the one this factory last ran: said once, as \
             it starts. Nothing is asked of anywhere else; what is newer than what is installed is never looked for.",
        )
        .field("version", String, "the version it runs now")
        .field("was", String, "the version it ran before"),
        EventSpec::new(
            "system.draining",
            "The daemon was asked to stop once what is in hand is done: it begins nothing new from now, and stops \
             when the turns in hand and the runs under way have ended, or at the bound.",
        )
        .field("since", Int, "when it began draining, in milliseconds")
        .field("until", Int, "the latest it stops, in milliseconds")
        .field("turns", Int, "how many turns of agents were in hand as this was said")
        .field("runs", Int, "how many runs were under way as this was said"),
    ];
    // That the client was replaced, that the daemon drains, and that a
    // new version runs, is for anyone who is signed in: every page goes by it.
    behaviour::events::heard(
        all,
        &[
            ("client", ANYONE),
            ("system.named", "fleet:read"),
            ("system.unnamed", "fleet:read"),
            ("system.draining", ANYONE),
            ("system.upgraded", ANYONE),
        ],
    )
}
