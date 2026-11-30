//! A board's rules: what the factory's bot does with the cards of a
//! column, as a row of the project's `stages` says it, and who it gives
//! each card it takes to.
//!
//! People see a stage as a rule of the bot's: when a worker is free, the
//! bot moves the next card to where cards are in hand and gives it to a
//! worker. Three cells of the row say how that rule goes, each with its
//! default, and the card's own assignee says the rest:
//!
//! - `driven`: who moves the cards of the column on. `bot` (the default),
//!   the factory's bot; `person`, whoever moves a card by hand, after which
//!   the bot gives it to an agent as it would one it took; or an agent by
//!   its name, which moves them itself the same way.
//! - `paused`: the bot takes no card from the column while it is so.
//! - `gives`: who a card it takes is given to. `role` (the default), the
//!   first free agent of the row's role, as the row's `picks` orders them;
//!   `labels`, the agent or role the first line of `gives_to` that the
//!   card's labels or kind fit names, else as `role`; `members`, an agent
//!   brought onto the card (its Members) of no other role there, else as
//!   `role`; `least`, the agent of the role given least so far; `person`,
//!   nobody: a card is taken only once a person has given it to an agent.
//!
//! A card already given to an agent goes to that agent; one given to a
//! person is theirs, and the bot does not take it. What is decided is
//! [`takes`] (whether a card is taken now) and [`chosen`] (who it is
//! given to), each a function of plain values with a table of cases; what
//! a rule is said as is [`said`].

use serde_json::{Value, json};

mod said;

pub use said::{BoardRules, CardAt, ColumnSaid, RoleHas, RuleSaid, Ruled, called, said};

/// Who moves a rule's cards on, as `driven` says it, the first the usual.
pub const DRIVEN_WORDS: &[&str] = &["bot", "person"];

/// Who a card a rule takes is given to, as `gives` says it, the first the
/// usual.
pub const GIVES_WORDS: &[&str] = &["role", "labels", "members", "least", "person"];

/// Who moves a rule's cards on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Driver {
    /// The factory's bot.
    Bot,
    /// Whoever moves a card by hand.
    Person,
    /// An agent, by its name, which moves them by hand as a person does.
    Agent(String),
}

impl Driver {
    /// Who `driven` says: nothing and `bot` are the bot, `person` a
    /// person, and any other word an agent by its name (`agent:<name>` as
    /// a record names one, or the name alone).
    pub fn of(driven: &str) -> Driver {
        match driven.trim() {
            "" | "bot" => Driver::Bot,
            "person" => Driver::Person,
            named => Driver::Agent(named.strip_prefix("agent:").unwrap_or(named).to_string()),
        }
    }

    pub fn word(&self) -> String {
        match self {
            Driver::Bot => "bot".into(),
            Driver::Person => "person".into(),
            Driver::Agent(name) => format!("agent:{name}"),
        }
    }
}

/// Whether `assignee`, as a card says who it is given to, names a person
/// (`user:<id>`): an agent is `agent:<name>`, and nobody is nothing.
pub fn a_person(assignee: &str) -> bool {
    !assignee.is_empty() && !assignee.starts_with("agent:")
}

/// The agent `assignee` names, where it names one.
pub fn an_agent(assignee: &str) -> Option<&str> {
    assignee.strip_prefix("agent:").filter(|name| !name.is_empty())
}

/// What [`takes`] is asked: what the row says of who moves its cards and
/// who they are given to, and who the card is given to now.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Taking {
    pub driven: String,
    pub paused: bool,
    pub gives: String,
    pub assignee: String,
}

/// Whether the bot takes a card from a rule's column now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Takes {
    /// It does: the card's turn is asked for.
    Take,
    /// The rule is paused.
    Paused,
    /// Its cards are moved on by hand, by a person or the agent named.
    ByHand(Driver),
    /// The card is given to a person, whose it is to move.
    Held(String),
    /// Who works a card is a person's to say, and nobody has said.
    Unpicked,
}

impl Takes {
    pub fn word(&self) -> &'static str {
        match self {
            Takes::Take => "take",
            Takes::Paused => "paused",
            Takes::ByHand(_) => "by_hand",
            Takes::Held(_) => "held",
            Takes::Unpicked => "unpicked",
        }
    }

    /// Why a card that is not taken waits, in a sentence that says what
    /// lets it go, for the card's own line of what it waits for. `column`
    /// is the rule's, as people read it; `bot` the bot's name.
    pub fn why(&self, column: &str, bot: &str) -> String {
        let here = called(column);
        match self {
            Takes::Take => String::new(),
            Takes::Paused => {
                format!("the rule for {here} is paused: {bot} takes no card from here until it is resumed")
            }
            Takes::ByHand(Driver::Agent(name)) => {
                format!("the rule for {here} is {name}'s: a card is taken from here when {name} moves it on")
            }
            Takes::ByHand(_) => {
                format!(
                    "the rule for {here} is a person's: a card is taken from here when somebody moves it on"
                )
            }
            Takes::Held(_) => format!("it is given to a person, so {bot} leaves it here for them"),
            Takes::Unpicked => format!(
                "the rule for {here} leaves who works a card to a person: {bot} takes it once it is given to an agent"
            ),
        }
    }
}

/// Every word [`takes`] can answer.
pub const TAKES_WORDS: &[&str] = &["take", "paused", "by_hand", "held", "unpicked"];

/// Whether the bot takes a card from a rule's column now, by the row and
/// the card: not while the rule is paused, not where its cards are moved
/// on by hand, not one given to a person, and not one given to nobody
/// where the rule leaves that to a person.
pub fn takes(asked: &Taking) -> Result<Takes, String> {
    let gives = gives_word(&asked.gives)?;
    if asked.paused {
        return Ok(Takes::Paused);
    }
    let driver = Driver::of(&asked.driven);
    if driver != Driver::Bot {
        return Ok(Takes::ByHand(driver));
    }
    if a_person(&asked.assignee) {
        return Ok(Takes::Held(asked.assignee.clone()));
    }
    if gives == "person" && asked.assignee.is_empty() {
        return Ok(Takes::Unpicked);
    }
    Ok(Takes::Take)
}

/// The word `gives` says, the usual where it says nothing; refused where
/// it is none of [`GIVES_WORDS`].
pub fn gives_word(gives: &str) -> Result<&str, String> {
    match gives.trim() {
        "" => Ok(GIVES_WORDS[0]),
        said if GIVES_WORDS.contains(&said) => Ok(GIVES_WORDS.iter().find(|one| **one == said).unwrap()),
        said => Err(format!(
            "`gives` says who a card the rule takes is given to: {}; it says `{said}`",
            GIVES_WORDS.iter().map(|one| format!("`{one}`")).collect::<Vec<_>>().join(", ")
        )),
    }
}

/// A line of `gives_to`: cards that fit it are given to whom it names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GivesTo {
    /// What a card fits it by: a label it holds, or its kind.
    pub fits: Fits,
    /// Whom: an agent by its name, or the first free agent of a role.
    pub to: Whom,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fits {
    Label(String),
    Kind(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Whom {
    Agent(String),
    Role(String),
}

/// The lines of `gives_to`, each `<label>=<agent>`: the label may be
/// written `label:<label>`, or be a card's kind, `kind:<kind>`; whom it
/// names may be written `agent:<name>`, or be a role, `role:<role>`. An
/// empty line is passed over; one that is not so is refused with a
/// sentence that says how it is written.
pub fn gives_to(lines: &[String]) -> Result<Vec<GivesTo>, String> {
    let mut read = Vec::new();
    for line in lines.iter().map(|line| line.trim()).filter(|line| !line.is_empty()) {
        let wrong = || {
            format!(
                "`{line}` is no line of `gives_to`: each is what a card fits and whom it is given to, as \
                 `ui=shop-worker-2`, `kind:bug=role:fixer` or `label:docs=agent:shop-writer-1`"
            )
        };
        let (fits, to) = line.split_once('=').ok_or_else(wrong)?;
        let (fits, to) = (fits.trim(), to.trim());
        let fits = match fits.split_once(':') {
            Some(("kind", kind)) if !kind.trim().is_empty() => Fits::Kind(kind.trim().into()),
            Some(("label", label)) if !label.trim().is_empty() => Fits::Label(label.trim().into()),
            None if !fits.is_empty() => Fits::Label(fits.into()),
            _ => return Err(wrong()),
        };
        let to = match to.split_once(':') {
            Some(("role", role)) if !role.trim().is_empty() => Whom::Role(role.trim().into()),
            Some(("agent", name)) if !name.trim().is_empty() => Whom::Agent(name.trim().into()),
            None if !to.is_empty() => Whom::Agent(to.into()),
            _ => return Err(wrong()),
        };
        read.push(GivesTo { fits, to });
    }
    Ok(read)
}

/// What [`chosen`] is asked: what the rule says of who gets a card, and
/// what the card says that it may go by.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Choosing {
    pub gives: String,
    pub gives_to: Vec<String>,
    /// The row's role, and how it orders those of it who are equally free.
    pub role: String,
    pub picks: String,
    /// The card's labels, its kind, its Members (`kernel::members` lines)
    /// and whom it is given to now.
    pub labels: Vec<String>,
    pub kind: String,
    pub members: Vec<String>,
    pub assignee: String,
    /// The agent the card's conversation where it is worked was last held
    /// with, where it was: every round of a card is the same agent's.
    pub holder: String,
}

/// Who a card is given to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Chosen {
    /// The agent it is given to already: nothing is written.
    Had(String),
    /// The agent its conversation was held with.
    Held(String),
    /// The agent a line of `gives_to` names.
    Named(String),
    /// Whichever of these, its Members, is free first; where none of
    /// them can take it, as `Role` with the row's role.
    Among(Vec<String>),
    /// The first free agent of the role, in the order `picks` says.
    Role { role: String, picks: String },
}

impl Chosen {
    pub fn word(&self) -> &'static str {
        match self {
            Chosen::Had(_) => "had",
            Chosen::Held(_) => "held",
            Chosen::Named(_) => "named",
            Chosen::Among(_) => "among",
            Chosen::Role { .. } => "role",
        }
    }

    /// What the step is given of it: the word, and whom.
    pub fn value(&self) -> Value {
        match self {
            Chosen::Had(name) | Chosen::Held(name) | Chosen::Named(name) => {
                json!({ "came": self.word(), "agent": name })
            }
            Chosen::Among(names) => json!({ "came": self.word(), "among": names }),
            Chosen::Role { role, picks } => json!({ "came": self.word(), "role": role, "picks": picks }),
        }
    }
}

/// Every word [`chosen`] can answer.
pub const CHOSEN_WORDS: &[&str] = &["had", "held", "named", "among", "role"];

/// Who a card a rule takes is given to: the agent it is given to already,
/// else the agent its conversation was held with, else as the rule's
/// `gives` says. A rule that leaves it to a person gives a card nobody
/// gave (one a person moved on by hand) as `role` does.
pub fn chosen(asked: &Choosing) -> Result<Chosen, String> {
    let gives = gives_word(&asked.gives)?;
    let lines = gives_to(&asked.gives_to)?;
    if let Some(agent) = an_agent(&asked.assignee) {
        return Ok(Chosen::Had(agent.to_string()));
    }
    if !asked.holder.is_empty() {
        return Ok(Chosen::Held(asked.holder.clone()));
    }
    let usual = |picks: &str| Chosen::Role { role: asked.role.clone(), picks: picks.to_string() };
    let picks = if asked.picks.is_empty() { "first" } else { asked.picks.as_str() };
    Ok(match gives {
        "least" => usual("least"),
        "labels" => {
            let fits = |line: &&GivesTo| match &line.fits {
                Fits::Label(label) => asked.labels.iter().any(|one| one == label),
                Fits::Kind(kind) => asked.kind == *kind,
            };
            match lines.iter().find(fits).map(|line| &line.to) {
                Some(Whom::Agent(name)) => Chosen::Named(name.clone()),
                Some(Whom::Role(role)) => Chosen::Role { role: role.clone(), picks: picks.to_string() },
                None => usual(picks),
            }
        }
        "members" => {
            let members = kernel::members::read(&asked.members);
            let mine = |member: &&kernel::members::Member| {
                member.role.as_deref().is_none_or(|role| role.is_empty() || role == "worker")
            };
            let names: Vec<String> =
                members.iter().filter(mine).filter_map(|member| member.agent()).map(str::to_string).collect();
            match names.is_empty() {
                true => usual(picks),
                false => Chosen::Among(names),
            }
        }
        _ => usual(picks),
    })
}

/// The words a card's history says the bot gave it to an agent in, for
/// the rule of `column`: `assigned it to shop-worker-1 · by the rule for
/// Ready`.
pub fn assigned_words(agent: &str, column: &str) -> String {
    format!("assigned it to {agent} · by the rule for {}", called(column))
}

/// What `rules.takes` answers for what it is handed: the word, and why a
/// card that is not taken waits (`why`), said with the bot's name (`bot`)
/// and the rule's column (`column`).
pub fn takes_said(args: &kernel::Fields) -> conductor::ActionResult {
    let text = |key: &str| args.get(key).and_then(Value::as_str).unwrap_or_default().to_string();
    let asked = Taking {
        driven: text("driven"),
        paused: args.get("paused").and_then(Value::as_bool).unwrap_or(false),
        gives: text("gives"),
        assignee: text("assignee"),
    };
    let came = takes(&asked).map_err(conductor::ActionError::new)?;
    Ok(json!({ "came": came.word(), "why": came.why(&text("column"), &text("bot")) }))
}
