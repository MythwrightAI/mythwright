//! Whether a measured build began warm or cold (card 1095): whether the
//! build that comes first found what it had built before in `target/`, or
//! built everything. Builds measured from the one and from the other are
//! not alike: what the measuring times comes after that first build either
//! way, but a cold one comes after the machine has just compiled hundreds
//! of crates, with its caches turned over and the disk's still settling.
//!
//! It is read from what cargo says of each thing it builds
//! (`--message-format=json`, a `compiler-artifact` line each, `fresh` where
//! what was built before was taken as it was), never from a flag the
//! person passes: a flag says what somebody believed. And the history's
//! line for it, so that the budget gate sets a measurement beside the last
//! one alike.

use crate::json::Json;

/// How `target/` was found by the first build of a measuring.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Warmth {
    /// Something the build needed was there from before, and taken as it was.
    Warm,
    /// Everything was built.
    Cold,
}

/// What a first build found, as cargo said it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Found {
    /// Things built before and taken as they were.
    pub fresh: usize,
    /// Things built now.
    pub built: usize,
}

impl Found {
    /// Warm where anything was found from before; cold where everything
    /// was built; nothing where cargo said of nothing it built.
    pub fn warmth(&self) -> Option<Warmth> {
        match (self.fresh, self.built) {
            (0, 0) => None,
            (0, _) => Some(Warmth::Cold),
            _ => Some(Warmth::Warm),
        }
    }
}

impl Warmth {
    /// As the history's line says it.
    pub fn word(self) -> &'static str {
        match self {
            Warmth::Warm => "warm",
            Warmth::Cold => "cold",
        }
    }

    /// A cell of the history: nothing where a line says nothing, as a
    /// line from before this was measured does.
    pub fn read(cell: &str) -> Option<Warmth> {
        match cell.trim() {
            "warm" => Some(Warmth::Warm),
            "cold" => Some(Warmth::Cold),
            _ => None,
        }
    }
}

/// What cargo printed with `--message-format=json`, one message a line:
/// how many of the things it built it found from before. A line that is
/// no message of cargo's (a build script's own words) is passed over.
pub fn found(printed: &str) -> Found {
    let mut found = Found::default();
    for line in printed.lines().filter(|line| line.starts_with('{')) {
        let Ok(message) = Json::read(line) else { continue };
        if message.get("reason").text() != Some("compiler-artifact") {
            continue;
        }
        match message.get("fresh") {
            Json::Bool(true) => found.fresh += 1,
            Json::Bool(false) => found.built += 1,
            _ => {}
        }
    }
    found
}

/// Of the warmth each line of a history says, oldest first, the line the
/// last is to be set beside: the latest before it that says the same.
/// Nothing where the last says nothing, or no line before it is alike.
pub fn alike(lines: &[Option<Warmth>]) -> Option<usize> {
    let (last, before) = lines.split_last()?;
    let last = (*last)?;
    before.iter().rposition(|one| *one == Some(last))
}

/// How much more `now` is than `was`, in percent, rounded: less is below nothing.
pub fn grown(now: f64, was: f64) -> Option<i64> {
    (was > 0.0).then(|| ((now - was) / was * 100.0).round() as i64)
}
