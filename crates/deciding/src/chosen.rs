//! What an agent chose, read from the end of its reply: the last
//! `DECISION: <option>` line, and the reply without any choice lines. It came out of
//! the agents' `turns.rs` when that file was at its ceiling, and out of
//! that crate when it was at its own (card 721).

/// The word the line an agent chooses on begins with, as it is told it
/// (`decision/*.md`'s `${decision}`) and as it is read back here.
pub const DECISION: &str = "DECISION";

/// The option an agent chose, from the last `DECISION: <option>` line of its
/// reply.
pub fn decision(reply: &str, options: &[String]) -> Option<String> {
    reply.lines().rev().find_map(|line| {
        let line = line.trim().trim_matches(['*', '`', '_']);
        let (label, choice) = line.split_once(':')?;
        if !label.trim().eq_ignore_ascii_case(DECISION) {
            return None;
        }
        let choice = choice.trim().trim_matches(['*', '`', '.', '"', '\'']).to_lowercase();
        options.iter().find(|option| option.to_lowercase() == choice).cloned()
    })
}

/// What an agent said, without the lines it chose on: for work, where the
/// choice is the behaviour's to read and the rest is what is shown.
pub fn without_decision(reply: &str, options: &[String]) -> String {
    let mut removed = false;
    let kept: Vec<_> = reply
        .lines()
        .filter(|line| {
            let choice = decision(line, options).is_some();
            removed |= choice;
            !choice
        })
        .collect();
    if removed { kept.join("\n").trim().to_string() } else { reply.to_string() }
}
