//! Who of a channel's listening agents something said there naming no
//! agent is for, where the fleets of several projects share the channel.
//!
//! A channel a project's fleet reports in may be its own, or one the
//! fleets of other projects report in too (a workspace's, say). Each fleet
//! brings its architects in to listen there, so several listen, each of a
//! project of its own. What a person says naming one of them by `@` is for
//! that one, as anywhere; what names none is for nobody unless it is plain
//! whose it is. The rules, each a case in the kernel suite's `shared.rs`:
//!
//! - **One listens: it.** As it always was in a project's own channel.
//! - **Several listen: the one of the project it names.** A message that
//!   names the project of exactly one of them, by the project's id as a
//!   word (`statistics`, `#statistics`) or by what the project is called
//!   (`Systems design`), whatever the letters' case, is for that one.
//! - **Otherwise nobody.** Naming no project, naming two, or naming one
//!   that two of them are of (a project with two architects) asks nobody:
//!   it is not for the factory to choose whose question it is. The fleet
//!   says, where it reports, to begin with `@` and a name.

/// One agent that listens in a channel, and the project it is of: its id,
/// and what it is called.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Listening<'a> {
    pub agent: &'a str,
    pub project: &'a str,
    pub called: &'a str,
}

/// Whom of `listening` `said`, naming no agent, is for: one, or nobody.
pub fn heard_by<'a>(said: &str, listening: &[Listening<'a>]) -> Option<&'a str> {
    if let [one] = listening {
        return Some(one.agent);
    }
    let named: Vec<&Listening<'a>> =
        listening.iter().filter(|one| names(said, one.project) || names(said, one.called)).collect();
    match named.as_slice() {
        [one] => Some(one.agent),
        _ => None,
    }
}

/// Whether `said` names `word` (a project's id, or what it is called) on
/// its own: not as a piece of a longer word, whatever the case.
pub fn names(said: &str, word: &str) -> bool {
    let (said, word) = (said.to_lowercase(), word.trim().to_lowercase());
    if word.is_empty() {
        return false;
    }
    let part = |c: char| c.is_alphanumeric() || c == '-' || c == '_';
    let mut from = 0;
    while let Some(at) = said[from..].find(&word) {
        let (begins, ends) = (from + at, from + at + word.len());
        let before = said[..begins].chars().next_back();
        let after = said[ends..].chars().next();
        if !before.is_some_and(part) && !after.is_some_and(part) {
            return true;
        }
        from = begins + said[begins..].chars().next().map_or(1, char::len_utf8);
    }
    false
}
