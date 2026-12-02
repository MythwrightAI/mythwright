//! Who is on a card, as the card itself says, and what each of them is to
//! do there: settings for that one card, each over what its board or the
//! agent itself says, and each left unsaid where that is to be taken.
//!
//! A card keeps them in a list, a line a member (`members` of a card,
//! written only through its Members), each line the member's actor and the
//! settings it says, `agent:helper role=reviewer follows=off may=read
//! model=deep turns=3 cost=1.5`, `user:7 notify=all`. A line that cannot
//! be read is passed over, as nothing said.
//!
//! - **Role here** (`role`): `worker`, `reviewer` (a seat of the card's
//!   review, which then seats these, `deciding::policy`), `watcher`, or
//!   `asked` (answers when asked). The worker is the card's assignee, and
//!   is not kept here: setting it sets the assignee.
//! - **Follows** (agents): whether it answers what people say on the card
//!   without being named; unsaid, a watcher does, one that answers when
//!   asked does not, and anyone else as the board says (`kernel::talked`).
//! - **May** (agents): `read`, it reads and comments only; `change`, it
//!   also moves, sets and splits the card, where it holds what that takes.
//!   Never more than it holds: unsaid, it is what it holds.
//! - **Model** (agents): what its turns on this card run on; unsaid, its own.
//! - **Spend** (agents): at most so many turns (`turns`), or so much cost
//!   (`cost`), on this card: past either it stops here and says so.
//! - **Notify** (people): `all`, every comment; `mentions`, where named
//!   (unsaid, and a watcher's `all`); `none`, nothing of this card.
//!
//! Plain values, with cases in the kernel suite's `members.rs`.

use serde::Serialize;
use serde_json::{Map, Value, json};

/// The roles a member may have on a card, as written.
pub const ROLES: [&str; 4] = ["worker", "reviewer", "watcher", "asked"];

/// What an agent may do with a card, as written.
pub const MAY: [&str; 2] = ["read", "change"];

/// What a person is told of a card, as written.
pub const NOTIFY: [&str; 3] = ["all", "mentions", "none"];

/// The settings a member has, by the names they are set by.
pub const SETTINGS: [&str; 7] = ["role", "follows", "may", "model", "turns", "cost", "notify"];

/// One member, and what the card says of them: nothing, where nothing is said.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Member {
    /// `agent:<name>` or `user:<id>`.
    pub actor: String,
    pub role: Option<String>,
    pub follows: Option<bool>,
    pub may: Option<String>,
    pub model: Option<String>,
    pub turns: Option<u64>,
    pub cost: Option<f64>,
    pub notify: Option<String>,
}

impl Member {
    /// Somebody, with nothing said of them.
    pub fn of(actor: &str) -> Member {
        Member { actor: actor.to_string(), ..Member::default() }
    }

    /// Whether they are an agent.
    pub fn is_agent(&self) -> bool {
        self.actor.starts_with("agent:")
    }

    /// Their name, where they are an agent.
    pub fn agent(&self) -> Option<&str> {
        self.actor.strip_prefix("agent:")
    }

    /// One line of a card's `members`, read: nothing where it is not one.
    pub fn read(line: &str) -> Option<Member> {
        let mut words = line.split_whitespace();
        let actor = words.next().filter(|actor| actor.contains(':'))?;
        let mut member = Member::of(actor);
        for word in words {
            let (name, value) = word.split_once('=')?;
            member = member.set(name, &Value::String(value.to_string())).ok()?;
        }
        Some(member)
    }

    /// As a card's `members` keeps it.
    pub fn kept(&self) -> String {
        let mut line = vec![self.actor.clone()];
        let mut said = |name: &str, value: Option<String>| {
            if let Some(value) = value {
                line.push(format!("{name}={value}"));
            }
        };
        said("role", self.role.clone());
        said("follows", self.follows.map(|on| if on { "on" } else { "off" }.to_string()));
        said("may", self.may.clone());
        said("model", self.model.clone());
        said("turns", self.turns.map(|turns| turns.to_string()));
        said("cost", self.cost.map(|cost| cost.to_string()));
        said("notify", self.notify.clone());
        line.join(" ")
    }

    /// Whether nothing is said of them but that they are on it.
    pub fn says_nothing(&self) -> bool {
        *self == Member::of(&self.actor)
    }

    /// The same with one setting set to `value`, or unsaid where `value` is
    /// nothing; refused, in a sentence, where it is not one of its values
    /// or is not one for whoever this is.
    pub fn set(mut self, name: &str, value: &Value) -> Result<Member, String> {
        let words = match value {
            Value::Null => None,
            Value::String(text) if text.trim().is_empty() => None,
            Value::String(text) => Some(text.trim().to_string()),
            Value::Bool(on) => Some(if *on { "on" } else { "off" }.to_string()),
            Value::Number(number) => Some(number.to_string()),
            _ => return Err(format!("`{name}` is set to a word or a number")),
        };
        let agents_only = ["follows", "may", "model", "turns", "cost"];
        if words.is_some() && agents_only.contains(&name) && !self.is_agent() {
            return Err(format!("`{name}` is said of an agent on a card, and {} is no agent", self.actor));
        }
        if words.is_some() && name == "notify" && self.is_agent() {
            return Err(format!(
                "`notify` is said of a person on a card: an agent is not told, it is asked ({} follows or not)",
                self.actor
            ));
        }
        let one_of = |all: &[&str], what: &str| -> Result<Option<String>, String> {
            match &words {
                Some(word) if !all.contains(&word.as_str()) => {
                    Err(format!("`{word}` is not {what}; there are: {}", all.join(", ")))
                }
                other => Ok(other.clone()),
            }
        };
        match name {
            "role" => self.role = one_of(&ROLES, "a role on a card")?,
            "may" => self.may = one_of(&MAY, "what an agent may do with a card")?,
            "notify" => self.notify = one_of(&NOTIFY, "what a person is told of a card")?,
            "follows" => {
                self.follows = match words.as_deref() {
                    None => None,
                    Some("on" | "true" | "yes") => Some(true),
                    Some("off" | "false" | "no") => Some(false),
                    Some(other) => return Err(format!("`follows` is on or off, and is `{other}`")),
                }
            }
            "model" => {
                self.model = match words {
                    Some(model) if model.contains(char::is_whitespace) => {
                        return Err(format!("`{model}` is no model: a model's name has no space in it"));
                    }
                    other => other,
                }
            }
            "turns" => {
                self.turns = match words.as_deref().map(str::parse::<f64>) {
                    None => None,
                    Some(Ok(turns)) if turns >= 1.0 && turns.fract() == 0.0 => Some(turns as u64),
                    Some(_) => {
                        return Err("`turns` is how many turns at most, a whole number, 1 or more".into());
                    }
                }
            }
            "cost" => {
                self.cost = match words.as_deref().map(str::parse::<f64>) {
                    None => None,
                    Some(Ok(cost)) if cost > 0.0 && cost.is_finite() => Some(cost),
                    Some(_) => return Err("`cost` is how much at most, in dollars, more than none".into()),
                }
            }
            other => {
                return Err(format!(
                    "`{other}` is not something said of somebody on a card; there are: {}",
                    SETTINGS.join(", ")
                ));
            }
        }
        Ok(self)
    }

    /// Each setting by its name, nothing for one unsaid.
    pub fn settings(&self) -> Map<String, Value> {
        let mut all = Map::new();
        all.insert("role".into(), json!(self.role));
        all.insert("follows".into(), json!(self.follows));
        all.insert("may".into(), json!(self.may));
        all.insert("model".into(), json!(self.model));
        all.insert("turns".into(), json!(self.turns));
        all.insert("cost".into(), json!(self.cost));
        all.insert("notify".into(), json!(self.notify));
        all
    }
}

/// Every member a card's `members` says, in its order; a line that is not
/// one is passed over, and one said again is the later.
pub fn read(lines: &[String]) -> Vec<Member> {
    let mut all: Vec<Member> = Vec::new();
    for member in lines.iter().filter_map(|line| Member::read(line)) {
        all.retain(|one| one.actor != member.actor);
        all.push(member);
    }
    all
}

/// The member `actor` is, of those a card says.
pub fn of<'a>(all: &'a [Member], actor: &str) -> Option<&'a Member> {
    all.iter().find(|one| one.actor == actor)
}

/// As a card's `members` keeps them.
pub fn kept(all: &[Member]) -> Vec<String> {
    all.iter().map(Member::kept).collect()
}

/// The agents that sit in the card's review, by name, in order.
pub fn reviewers(all: &[Member]) -> Vec<String> {
    all.iter()
        .filter(|one| one.role.as_deref() == Some("reviewer"))
        .filter_map(|one| one.agent().map(str::to_string))
        .collect()
}

/// What the card says of whether each of its agents follows, by name:
/// their own say, else their role's.
pub fn following(all: &[Member]) -> Vec<(String, bool)> {
    all.iter()
        .filter_map(|one| {
            let (follows, from) = follows(Some(one), true);
            let name = one.agent()?.to_string();
            (from != FROM_BOARD).then_some((name, follows))
        })
        .collect()
}

/// Said of a setting that it is the member's own on this card.
pub const FROM_CARD: &str = "card";
/// Said of a setting that it comes of the member's role here.
pub const FROM_ROLE: &str = "role";
/// Said of a setting that it is what the board says.
pub const FROM_BOARD: &str = "board";
/// Said of a setting that it is the agent's or the person's own.
pub const FROM_OWN: &str = "own";

/// Whether an agent follows what is said on the card, and where that
/// comes from: its own say here, its role here (a watcher does, one that
/// answers when asked does not), else the board's (`board`).
pub fn follows(member: Option<&Member>, board: bool) -> (bool, &'static str) {
    match member {
        Some(Member { follows: Some(follows), .. }) => (*follows, FROM_CARD),
        Some(one) if one.role.as_deref() == Some("watcher") => (true, FROM_ROLE),
        Some(one) if one.role.as_deref() == Some("asked") => (false, FROM_ROLE),
        _ => (board, FROM_BOARD),
    }
}

/// What a person is told of what is said on the card, and where that
/// comes from: their own say here, a watcher's every comment, else where
/// they are named.
pub fn notify(member: Option<&Member>) -> (&'static str, &'static str) {
    let word = |said: &str| NOTIFY.iter().copied().find(|one| *one == said).unwrap_or("mentions");
    match member {
        Some(Member { notify: Some(notify), .. }) => (word(notify), FROM_CARD),
        Some(one) if one.role.as_deref() == Some("watcher") => ("all", FROM_ROLE),
        _ => ("mentions", FROM_OWN),
    }
}

/// Whether an agent that holds what changing the card takes (`holds`)
/// may change it here, and where that comes from: never more than it holds.
pub fn may_change(member: Option<&Member>, holds: bool) -> (bool, &'static str) {
    match member.and_then(|one| one.may.as_deref()) {
        Some("read") => (false, FROM_CARD),
        Some(_) => (holds, FROM_CARD),
        None => (holds, FROM_OWN),
    }
}

/// Why an agent stops on the card, where it does: it has had as many
/// turns here as it may (`turns`), or cost as much (`cost`), of what its
/// turns here came to so far.
pub fn spent(member: Option<&Member>, turns: u64, cost: f64) -> Option<String> {
    let member = member?;
    let name = member.agent().unwrap_or(&member.actor);
    if let Some(most) = member.turns.filter(|most| turns >= *most) {
        let turns = if most == 1 { "1 turn".to_string() } else { format!("{most} turns") };
        return Some(format!(
            "{name} has had {turns} on this card, as many as its Members allow: it stops here until somebody raises its spend limit"
        ));
    }
    if let Some(most) = member.cost.filter(|most| cost >= *most) {
        return Some(format!(
            "{name}'s turns on this card have cost ${cost:.2}, and its Members allow ${most:.2}: it stops here until somebody raises its spend limit"
        ));
    }
    None
}

/// What a role is called in a sentence.
pub fn role_said(role: &str) -> &str {
    match role {
        "asked" => "one who answers when asked",
        "worker" => "its worker",
        "reviewer" => "a reviewer",
        "watcher" => "a watcher",
        other => other,
    }
}

/// What a change of who is on a card, or of what one of them is to do
/// there, says in its history: `brought helper onto it as a reviewer`,
/// `set helper to answer only when named`, `took helper off it`. `name` is
/// what they are called.
pub fn said(was: Option<&Member>, now: Option<&Member>, name: &str) -> String {
    let none = Member::default();
    match (was, now) {
        (None, None) => String::new(),
        (Some(_), None) => format!("took {name} off it"),
        (None, Some(now)) => {
            let clauses = clauses(&Member::of(&now.actor), now, name);
            match clauses.is_empty() {
                true => format!("brought {name} onto it"),
                false => format!("brought {name} onto it, and {}", crate::became::joined(&clauses)),
            }
        }
        (Some(was), Some(now)) => {
            let clauses = clauses(was, now, name);
            match clauses.is_empty() {
                true => format!("left {name} on it as {}", if *now == none { "they were" } else { "it was" }),
                false => crate::became::joined(&clauses),
            }
        }
    }
}

/// Each setting changed, in words.
fn clauses(was: &Member, now: &Member, name: &str) -> Vec<String> {
    let mut said = Vec::new();
    if was.role != now.role {
        said.push(match &now.role {
            Some(role) => format!("made {name} {} here", role_said(role)),
            None => format!("gave {name} no role of its own here"),
        });
    }
    if was.follows != now.follows {
        said.push(match now.follows {
            Some(true) => format!("set {name} to answer what is said here without being named"),
            Some(false) => format!("set {name} to answer here only when named"),
            None => format!("left whether {name} follows what is said here to the board"),
        });
    }
    if was.may != now.may {
        said.push(match now.may.as_deref() {
            Some("read") => format!("let {name} only read and comment here"),
            Some(_) => format!("let {name} move, set and split it, as far as it holds"),
            None => format!("left what {name} may do here to what it holds"),
        });
    }
    if was.model != now.model {
        said.push(match &now.model {
            Some(model) => format!("set {name} to run on {model} here"),
            None => format!("set {name} to run on its own model here"),
        });
    }
    if was.turns != now.turns || was.cost != now.cost {
        let mut most = Vec::new();
        if let Some(turns) = now.turns {
            most.push(if turns == 1 { "1 turn".to_string() } else { format!("{turns} turns") });
        }
        if let Some(cost) = now.cost {
            most.push(format!("${cost:.2}"));
        }
        said.push(match most.is_empty() {
            true => format!("took away {name}'s spend limit here"),
            false => format!("limited {name} to {} here", most.join(" or ")),
        });
    }
    if was.notify != now.notify {
        said.push(match now.notify.as_deref() {
            Some("all") => format!("set {name} to be told of every comment here"),
            Some("none") => format!("set {name} to be told nothing of it"),
            Some(_) => format!("set {name} to be told of it only when named"),
            None => format!("left what {name} is told of it as they are told"),
        });
    }
    said
}
