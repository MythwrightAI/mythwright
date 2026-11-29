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

/// Who said something, as far as asking agents goes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Speaker {
    /// A person, or a key somebody made.
    Person,
    /// An agent, by its name.
    Agent(String),
    /// The factory, its bot, or a behaviour's step: it asks nobody.
    Factory,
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
            Speaker::Factory => {}
        }
        if last {
            came = Talk { asked, following: following.clone(), stopped };
        }
    }
    came
}
