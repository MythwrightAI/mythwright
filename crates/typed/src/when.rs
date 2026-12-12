//! When a file kept in sync is read again, as its contract's `[sync] when`
//! says it (card 822): once, as it is connected (`once`); each time
//! somebody asks, Sync now (`asked`); and by itself: so long after the last
//! round its timer began (`every 1h`, a minute at the least), at a time of
//! day with its zone (`at 02:00 Europe/Zagreb`, as a pipeline's row of
//! `triggers` says one, `behaviour::at`), or as the file changes (`watch`).
//! Whatever it says, Sync now reads it again too, but for `once`.
//!
//! Plain values, with their cases in the studio suite (`contracts.rs`).

/// The least time between two rounds of a file synced on a timer.
pub const LEAST_EVERY_MS: u64 = 60_000;

/// When a file kept in sync is read again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum When {
    /// Read once, as it is connected: the table is then the person's.
    Once,
    /// Read again each time somebody asks (Sync now).
    Asked,
    /// So long after the round its timer last began, in ms.
    Every(u64),
    /// At a time of day with its zone, as written (`02:00 Europe/Zagreb`).
    At(String),
    /// As the file changes.
    Watch,
}

impl When {
    /// Whether it begins rounds by itself, without anybody asking.
    pub fn by_itself(&self) -> bool {
        matches!(self, When::Every(_) | When::At(_) | When::Watch)
    }

    /// What it is, in words, as a sentence goes on after "synced": `every
    /// 1h`, `at 02:00 in Europe/Zagreb`, `as the file changes`.
    pub fn said(&self) -> String {
        match self {
            When::Once => "once, as it was connected".into(),
            When::Asked => "each time somebody presses Sync now".into(),
            When::Every(ms) => format!("every {}", kernel::duration::format(*ms)),
            When::At(at) => {
                behaviour::at::read(at).map(|at| at.said()).unwrap_or_else(|_| format!("at {at}"))
            }
            When::Watch => "as the file changes".into(),
        }
    }
}

/// What a file's `[sync] when` says, or why it is nothing a file is read
/// by, in a sentence that says how one is written.
pub fn of_file(when: &str) -> Result<When, String> {
    let when = when.trim();
    let (word, rest) = when.split_once(char::is_whitespace).unwrap_or((when, ""));
    let rest = rest.trim();
    match (word, rest) {
        ("once", "") => Ok(When::Once),
        ("asked", "") => Ok(When::Asked),
        ("watch", "") => Ok(When::Watch),
        ("every", "") => Err(
            "`[sync] when = \"every\"` says how long after a round the next begins: `every 1h`, a minute at the least"
                .into(),
        ),
        ("every", rest) => match kernel::duration::parse(rest) {
            Ok(ms) if ms >= LEAST_EVERY_MS => Ok(When::Every(ms)),
            Ok(_) => Err(format!(
                "`[sync] when = \"every {rest}\"` is more often than once a minute, which a file is never synced"
            )),
            Err(why) => Err(format!("`[sync] when = \"every {rest}\"` says no while: {why}")),
        },
        ("at", rest) => match behaviour::at::read(rest) {
            Ok(_) => Ok(When::At(rest.to_string())),
            Err(why) => Err(format!("`[sync] when = \"{when}\"`: {why}")),
        },
        ("once" | "asked" | "watch", _) => {
            Err(format!("`[sync] when = \"{when}\"` says something after `{word}`, which takes nothing"))
        }
        ("each" | "called", _) => Err(format!(
            "not yet: a file is read once (`when = \"once\"`), each time somebody asks (`\"asked\"`, Sync now), \
             `\"every 1h\"`, `\"at 02:00 Europe/Zagreb\"` or as it changes (`\"watch\"`); `{when}` comes later"
        )),
        _ => Err(format!(
            "`[sync] when` is `{when}`, which is none of once, asked, every 1h, at 02:00 Europe/Zagreb and watch"
        )),
    }
}

/// What a retention pipeline's `[retain] when` says (card 887): so long
/// after the round its timer last began (`every 6h`, a minute at the
/// least), or at a time of day with its zone (`at 03:00 Europe/Zagreb`);
/// or why it is neither, in a sentence that says how one is written.
pub fn of_retain(when: &str) -> Result<When, String> {
    let when = when.trim();
    let (word, rest) = when.split_once(char::is_whitespace).unwrap_or((when, ""));
    let rest = rest.trim();
    match (word, rest) {
        ("every", "") | ("at", "") | ("", _) => Err(format!(
            "`[retain] when` says when a round keeps the table: `every 6h` (a minute at the least) or `at 03:00 \
             Europe/Zagreb`{}",
            if when.is_empty() { String::new() } else { format!(", and it is `{when}`") }
        )),
        ("every", rest) => match kernel::duration::parse(rest) {
            Ok(ms) if ms >= LEAST_EVERY_MS => Ok(When::Every(ms)),
            Ok(_) => Err(format!("`[retain] when = \"every {rest}\"` is more often than once a minute")),
            Err(why) => Err(format!("`[retain] when = \"every {rest}\"` says no while: {why}")),
        },
        ("at", rest) => match behaviour::at::read(rest) {
            Ok(_) => Ok(When::At(rest.to_string())),
            Err(why) => Err(format!("`[retain] when = \"{when}\"`: {why}")),
        },
        _ => Err(format!(
            "`[retain] when` is `{when}`, which is neither `every 6h` (a minute at the least) nor `at 03:00 \
             Europe/Zagreb`"
        )),
    }
}
