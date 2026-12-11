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
//!   factory says (a behaviour's step: below).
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
//! - **The conductor names, once.** What a behaviour's step says on a
//!   card with nobody asking at that moment (a gate sending a card back,
//!   a rule, a schedule), run by a person's, a key's or a conductor's
//!   leave, is the conductor's own act (decision 0024): the agents it
//!   names are asked and handed the conversation as a person's naming
//!   asks and hands it, on that leave (`agents::carded`). So that nothing
//!   goes back and forth between an agent and what its acts set off, it
//!   asks each agent once at most between two comments by people, and it
//!   begins nothing new for what agents say after it: they are held to
//!   once each as before it. What a step says for an agent that names
//!   nobody, or run as an agent or as the factory itself, asks nobody.
//! - **A card's own say.** Where a card's members say of an agent whether
//!   it follows (`kernel::members`), that is so of it whatever its board
//!   says: one set to follow follows from the first comment on, answers
//!   what people say without being named, and is not handed off by another
//!   being named; one set not to follow answers only where it is named.
//!   Words of stopping stop it all the same: it is told to stop
//!   (`stopped`), and whoever reads the card sets it not to follow there
//!   (`agents::carded`), so a person can always stop an agent by words.

/// Who said something, as far as asking agents goes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Speaker {
    /// A person, or a key somebody made.
    Person,
    /// An agent, by its name.
    Agent(String),
    /// The factory, its bot, or a behaviour's step run as an agent or as
    /// the factory itself: it asks nobody.
    Factory,
    /// A behaviour's step saying something for the agent of this name,
    /// naming whom it asks: a fleet's worker asking its card's lead.
    Asking(String),
    /// A behaviour's step run on a person's, a key's or a conductor's
    /// leave, saying something nobody asked for at that moment: the
    /// conductor's own (decision 0024), which asks each agent it names
    /// once between two comments by people.
    Conductor,
}

impl Speaker {
    /// Who an actor is (`user:<id>`, `key:<id>`, `agent:<name>`,
    /// `conductor:<place>`), and whether it was said through a behaviour's
    /// step: such a step's is the conductor's where it runs on the leave of
    /// a person, a key or a conductor, and the factory's otherwise.
    pub fn of(actor: &str, through: bool) -> Speaker {
        match (actor.split_once(':'), through) {
            (Some(("user" | "key" | "conductor", _)), true) => Speaker::Conductor,
            (_, true) => Speaker::Factory,
            (Some(("agent", name)), false) => Speaker::Agent(name.to_string()),
            (Some(("user" | "key", _)), false) => Speaker::Person,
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

/// Whether agents follow a card's comments: as its board says, and as
/// the card says of each agent it says it of (`own`, by name).
#[derive(Clone, Debug, Default)]
pub struct Follows {
    pub board: bool,
    pub own: Vec<(String, bool)>,
}

impl Follows {
    /// As the board says, of every agent.
    pub fn board(board: bool) -> Follows {
        Follows { board, own: Vec::new() }
    }

    /// Whether `name` follows where it is handed the conversation.
    pub fn of(&self, name: &str) -> bool {
        self.own.iter().find(|(one, _)| one == name).map_or(self.board, |(_, follows)| *follows)
    }

    /// Those the card says follow, whatever is said on it.
    fn always(&self) -> Vec<String> {
        self.own.iter().filter(|(_, follows)| *follows).map(|(name, _)| name.clone()).collect()
    }
}

/// What the last of `said` comes to, read from the first: `follows` is
/// whether an agent named follows the comments after (the board's
/// setting), and `done` whether the card is in its finished column now.
pub fn talk(said: &[Said], follows: bool, done: bool) -> Talk {
    talk_as(said, &Follows::board(follows), done)
}

/// The same, with what the card says of each of its agents over what its
/// board says ([`Follows`]).
pub fn talk_as(said: &[Said], follows: &Follows, done: bool) -> Talk {
    let always = follows.always();
    let held = |name: &String| always.contains(name);
    // Hands the conversation to `others`, from `name` where somebody hands it on.
    let handed = |following: &mut Vec<String>, name: Option<&String>, others: &[String]| {
        following.retain(|one| held(one) || (Some(one) != name && !others.contains(one)));
        for other in others.iter().filter(|other| follows.of(other)) {
            if !following.contains(other) {
                following.push(other.clone());
            }
        }
    };
    let mut following: Vec<String> = always.clone();
    // Asked or heard from since the last person's comment.
    let mut since: Vec<String> = Vec::new();
    // Asked by the conductor since the last person's comment.
    let mut conducted: Vec<String> = Vec::new();
    let mut came = Talk::default();
    for (at, one) in said.iter().enumerate() {
        let last = at + 1 == said.len();
        let mut asked = Vec::new();
        let mut stopped = Vec::new();
        match &one.by {
            Speaker::Person => {
                since.clear();
                conducted.clear();
                if one.named.is_empty() {
                    if !(last && done) {
                        asked = following.clone();
                    }
                } else if one.stop {
                    // One its card sets to follow follows on until its card says otherwise, which the stop has set.
                    following.retain(|name| held(name) || !one.named.contains(name));
                    stopped = one.named.clone();
                } else {
                    asked = one.named.clone();
                    following.retain(held);
                    handed(&mut following, None, &one.named);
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
                    handed(&mut following, Some(name), &others);
                }
            }
            Speaker::Asking(name) => {
                since.clear();
                since.push(name.clone());
                let others: Vec<String> = one.named.iter().filter(|other| *other != name).cloned().collect();
                asked = others.clone();
                since.extend(others.iter().cloned());
                if !others.is_empty() {
                    handed(&mut following, Some(name), &others);
                }
            }
            Speaker::Conductor if one.stop => {
                following.retain(|name| held(name) || !one.named.contains(name));
            }
            Speaker::Conductor => {
                asked = one.named.iter().filter(|name| !conducted.contains(name)).cloned().collect();
                conducted.extend(asked.iter().cloned());
                for name in &asked {
                    if !since.contains(name) {
                        since.push(name.clone());
                    }
                }
                if !asked.is_empty() {
                    following.retain(held);
                    handed(&mut following, None, &asked);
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

/// What the line of a comment keeps of each change made to it since it was
/// said, that its words are gone with it, and whom it asked as it was said.
pub const CHANGES: &str = "changes";
pub const GONE: &str = "deleted";
pub const AS_SAID: &str = "as_said";

/// Whether words of the comment `data` is of were removed from it: such a
/// one is not found again by what it said.
pub fn removed(data: &serde_json::Value) -> bool {
    let changes = data.get(CHANGES).and_then(serde_json::Value::as_array);
    changes.into_iter().flatten().any(|change| change["kind"] != "edited")
}
