//! The topics of events: which families only this program says, and
//! whether a text is a topic or a pattern of topics.

/// Topic prefixes only the system may emit under.
pub const RESERVED_TOPICS: &[&str] = &[
    "run",
    "step",
    "instance",
    "service",
    "router",
    "agent",
    "channel",
    "inbox",
    "terminal",
    "theme",
    "arranged",
    "clock",
    "board",
    "record",
    "project",
    "device",
    "gateway",
    "search",
    "metric",
    "system",
    "identity",
    "log",
    "hook",
    "poll",
    "handler",
    "collection",
    "topic",
    "package",
    "client",
    "secret",
    "caller",
    "trash",
];

/// Whether `text` is a topic: lowercase words of letters, digits, `_` and
/// `-`, joined by dots.
pub fn is_topic(text: &str) -> bool {
    !text.is_empty()
        && text.split('.').all(|word| {
            !word.is_empty()
                && word.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
        })
}

/// Why whoever is called `who` may not say `topic`. It is said alike
/// wherever it is asked, so that a behaviour can tell this refusal from any
/// other failing of an `emit` ([`is_unsaid`]).
pub fn unsaid(who: &str, topic: &str) -> String {
    format!("{who} may not say `{topic}` (needs `emit:{topic}`, or `emit`)")
}

/// Whether `why` is that somebody may not say a topic ([`unsaid`]).
pub fn is_unsaid(why: &str) -> bool {
    why.contains(" may not say `") && why.contains("(needs `emit:")
}

/// Why a second `part` beside its project's own does not say `topic`: that
/// one says it, so it is no refusal anybody has to mend, and is not taken
/// for one ([`is_unsaid`]).
pub fn beside(part: &str, topic: &str) -> String {
    format!(
        "`{topic}` is left to the `{part}` of the project's own: this one was applied by itself, or by something \
         that has another key than its name or was itself started by something, and says it only for somebody who \
         holds `emit:{topic}`"
    )
}

/// Whether `text` is a pattern of topics: words, `*` for one word and
/// `**` for any number.
pub fn is_pattern(text: &str) -> bool {
    !text.is_empty() && text.split('.').all(|word| word == "*" || word == "**" || is_topic(word))
}

/// Whether a capability `granted` holds what `needed` asks: all of them
/// (`*`), that one, or the area it is of (`records` holds `records:read`).
pub fn grants(granted: &str, needed: &str) -> bool {
    granted == "*" || granted == needed || needed.split(':').next() == Some(granted)
}
