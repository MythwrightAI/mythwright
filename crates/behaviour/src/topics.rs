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
