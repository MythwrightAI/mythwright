//! Agents talked with in what is said on a card: who the newest comment
//! asks, and who follows the card's comments after it. A function of what
//! was said there, in order, and nothing kept beside it, so that a daemon
//! started again comes to the same answer for the same comment.
//!
//! The rules, each a case in the kernel suite's `talked.rs`:
//!
//! - **Named, it answers.** A person's comment that names agents asks each
//!   of them, and hands the card's conversation to them: from then they
//!   follow it, and whoever followed it before does not.
//! - **It follows.** A person's comment that names no agent asks whoever
//!   follows the card, where following is on (`follows`) and the card is
//!   not in its finished column (`done`).
//! - **Told to stop.** A person's comment that names agents and says only
//!   a word of stopping beside their names (`@helper stop`) asks nobody,
//!   and those named follow the card no more.
//! - **Agents hand on, never in a ring.** An agent's comment that names
//!   other agents hands the conversation to them, and asks each that has
//!   been neither asked nor heard from since the last person's comment: so
//!   between two comments by people each agent is asked once at most by
//!   what agents say, and two agents that name each other stop there. An
//!   agent's comment that names nobody asks nobody; nor does anything the
//!   factory or a behaviour's step says.
//! - **Each thread its own.** A comment answers what was said on the card
//!   itself or a comment there (a reply, in that comment's thread). The
//!   card's conversation is every comment but those of a thread a person
//!   has replied in, from that reply on ([`card`]). A thread's is the
//!   card's as far as its first comment, then the thread ([`heard`]): so
//!   whoever followed the card then follows the thread, and who is named,
//!   handed it, told to stop or asked by agents there goes for that thread
//!   alone. What answers a comment is said in its thread.
//! - **A worker asks its card's lead.** What a behaviour's step says on a
//!   card for an agent that worked it, naming whom it asks (a fleet's
//!   worker's question or report, naming the card's lead), begins
//!   something new for them: it asks each it names but the worker, as a
//!   person's comment would, however lately they were asked or heard
//!   from, and hands them the conversation as an agent's comment does.
//!   What agents say after it is held to once each until the next
//!   person's comment, as after a person's.

/// Who said something, as far as asking agents goes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Speaker {
    /// A person, or a key somebody made.
    Person,
    /// An agent, by its name.
    Agent(String),
    /// The factory, its bot, or a behaviour's step: it asks nobody.
    Factory,
    /// A behaviour's step saying something for the agent of this name,
    /// naming whom it asks: a fleet's worker asking its card's lead.
    Asking(String),
}

impl Speaker {
    /// Who an actor is (`user:<id>`, `key:<id>`, `agent:<name>`), and
    /// whether it was said through a behaviour's step.
    pub fn of(actor: &str, through: bool) -> Speaker {
        match actor.split_once(':') {
            _ if through => Speaker::Factory,
            Some(("agent", name)) => Speaker::Agent(name.to_string()),
            Some(("user" | "key", _)) => Speaker::Person,
            _ => Speaker::Factory,
        }
    }
}

/// One comment, as the rules read it.
#[derive(Clone, Debug)]
pub struct Said {
    pub by: Speaker,
    /// The agents it names, of those that can be asked, in order.
    pub named: Vec<String>,
    /// Whether, beside the names, it says only to stop.
    pub stop: bool,
}

/// What the newest comment comes to.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Talk {
    /// The agents it asks, in order.
    pub asked: Vec<String>,
    /// The agents that follow the card's comments after it.
    pub following: Vec<String>,
    /// The agents it told to stop.
    pub stopped: Vec<String>,
}

/// The words that tell an agent named beside them to stop following,
/// whatever their capitals and stops.
pub const STOPS: &[&str] = &["stop", "please stop", "stop following", "stop following this card", "unfollow"];

/// Whether `body`, with the names in it taken out, says only to stop.
pub fn says_stop(body: &str) -> bool {
    let words: Vec<String> = body
        .split_whitespace()
        .filter(|word| !word.starts_with('@'))
        .map(|word| word.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_lowercase())
        .filter(|word| !word.is_empty())
        .collect();
    STOPS.contains(&words.join(" ").as_str())
}

/// What the last of `said` comes to, read from the first: `follows` is
/// whether an agent named follows the comments after (the board's
/// setting), and `done` whether the card is in its finished column now.
pub fn talk(said: &[Said], follows: bool, done: bool) -> Talk {
    let mut following: Vec<String> = Vec::new();
    // Asked or heard from since the last person's comment.
    let mut since: Vec<String> = Vec::new();
    let mut came = Talk::default();
    for (at, one) in said.iter().enumerate() {
        let last = at + 1 == said.len();
        let mut asked = Vec::new();
        let mut stopped = Vec::new();
        match &one.by {
            Speaker::Person => {
                since.clear();
                if one.named.is_empty() {
                    if follows && !(last && done) {
                        asked = following.clone();
                    }
                } else if one.stop {
                    following.retain(|name| !one.named.contains(name));
                    stopped = one.named.clone();
                } else {
                    asked = one.named.clone();
                    following = if follows { one.named.clone() } else { Vec::new() };
                }
                since.extend(asked.iter().cloned());
            }
            Speaker::Agent(name) => {
                if !since.contains(name) {
                    since.push(name.clone());
                }
                let others: Vec<String> = one.named.iter().filter(|other| *other != name).cloned().collect();
                if !others.is_empty() {
                    asked = others.iter().filter(|other| !since.contains(other)).cloned().collect();
                    since.extend(asked.iter().cloned());
                    if follows {
                        following.retain(|one| one != name && !others.contains(one));
                        following.extend(others);
                    }
                }
            }
            Speaker::Asking(name) => {
                since.clear();
                since.push(name.clone());
                let others: Vec<String> = one.named.iter().filter(|other| *other != name).cloned().collect();
                asked = others.clone();
                since.extend(others.iter().cloned());
                if follows && !others.is_empty() {
                    following.retain(|one| one != name && !others.contains(one));
                    following.extend(others);
                }
            }
            Speaker::Factory => {}
        }
        if last {
            came = Talk { asked, following: following.clone(), stopped };
        }
    }
    came
}

/// One comment of a card as threads go: the number it was said at, the
/// comment its thread begins with (its own number, where it answers
/// nothing on the card), and whether a person said it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Placed {
    pub seq: u64,
    pub top: u64,
    pub person: bool,
}

/// Whether each of `placed` is talk of its thread alone: a reply said
/// once a person has replied in that thread, that reply included.
fn apart(placed: &[Placed]) -> Vec<bool> {
    placed
        .iter()
        .map(|one| {
            one.top != one.seq
                && placed
                    .iter()
                    .any(|by| by.person && by.top == one.top && by.top != by.seq && by.seq <= one.seq)
        })
        .collect()
}

/// Which of `placed` (oldest first) are the card's own conversation, in
/// order: what a comment that answers nothing is read with, and who follows
/// the card is read from.
pub fn card(placed: &[Placed]) -> Vec<usize> {
    apart(placed).iter().enumerate().filter(|(_, apart)| !**apart).map(|(at, _)| at).collect()
}

/// Which of `placed` (oldest first) the conversation of the last of them is,
/// in order: the card's, where it is part of that; otherwise the card's as
/// far as the comment its thread begins with, and then that thread.
pub fn heard(placed: &[Placed]) -> Vec<usize> {
    let Some(last) = placed.last() else { return Vec::new() };
    let apart = apart(placed);
    if !apart[placed.len() - 1] {
        return card(placed);
    }
    let top = last.top;
    (0..placed.len()).filter(|at| (!apart[*at] && placed[*at].seq <= top) || placed[*at].top == top).collect()
}

/// The comment each of `said` (its number and the one it answers, where
/// it answers one) begins the thread of: itself, where it answers nothing
/// or what it answers is not among them.
pub fn tops(said: &[(u64, Option<u64>)]) -> Vec<u64> {
    let answers: Vec<(u64, Option<u64>)> =
        said.iter().filter(|(_, parent)| parent.is_some()).copied().collect();
    said.iter()
        .map(|(seq, parent)| match parent {
            None => *seq,
            Some(_) => {
                let chain = crate::topics::chain(&answers, *seq);
                let first = chain.first().copied().unwrap_or(*seq);
                answers
                    .iter()
                    .find(|(one, _)| *one == first)
                    .and_then(|(_, above)| *above)
                    .filter(|above| said.iter().any(|(one, _)| one == above))
                    .unwrap_or(first)
            }
        })
        .collect()
}
