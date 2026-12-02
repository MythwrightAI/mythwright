//! What an agent's queue does, as its slot says (card 721): what becomes
//! of the turns waiting for it when it is stopped ([`OnStop`]), and in
//! what order it takes them ([`Order`]). Each is a word a person changes
//! while the daemon runs; what ships is what was always done.
//!
//! Plain values and functions, with their cases in this crate's suite
//! (`queues.rs`); what does it is the agents' (`agents::stopping`).

/// What stopping an agent does to the turns waiting for it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OnStop {
    /// Each is failed, saying its agent was stopped: what was always done.
    #[default]
    Fail,
    /// Each waits, and is taken when the agent is added back.
    Keep,
    /// Each goes to another agent of the same role in the same project
    /// that is at work, and is kept where there is none.
    HandOn,
}

impl OnStop {
    pub const WORDS: &[&str] = &["fail", "keep", "hand_on"];

    /// The word said for it, or why it is none.
    pub fn of(word: &str) -> Result<OnStop, String> {
        match word.trim() {
            "fail" => Ok(OnStop::Fail),
            "keep" => Ok(OnStop::Keep),
            "hand_on" | "hand-on" => Ok(OnStop::HandOn),
            other => Err(format!(
                "`{other}` is not what stopping an agent may do with what waits for it: say `fail` (each is \
                 failed), `keep` (each waits for the agent to be added back) or `hand_on` (each goes to another \
                 agent of its role)"
            )),
        }
    }

    /// What it is kept as, a word of [`Self::WORDS`]; an unknown word
    /// kept by somebody's hand is what ships.
    pub fn kept(word: &str) -> OnStop {
        OnStop::of(word).unwrap_or_default()
    }

    pub fn word(self) -> &'static str {
        match self {
            OnStop::Fail => "fail",
            OnStop::Keep => "keep",
            OnStop::HandOn => "hand_on",
        }
    }
}

/// The order an agent takes the turns waiting for it in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Order {
    /// The oldest first: what was always done.
    #[default]
    Oldest,
    /// What a message asked for (said in a channel, a topic or on a card)
    /// before card and task work, each the oldest first.
    PeopleFirst,
    /// Card and task work before what a message asked for.
    CardsFirst,
}

impl Order {
    pub const WORDS: &[&str] = &["oldest", "people_first", "cards_first"];

    pub fn of(word: &str) -> Result<Order, String> {
        match word.trim() {
            "oldest" => Ok(Order::Oldest),
            "people_first" | "people-first" => Ok(Order::PeopleFirst),
            "cards_first" | "cards-first" => Ok(Order::CardsFirst),
            other => Err(format!(
                "`{other}` is not an order an agent takes its work in: say `oldest` (as it was asked), \
                 `people_first` (what a message asked for first) or `cards_first` (card and task work first)"
            )),
        }
    }

    pub fn kept(word: &str) -> Order {
        Order::of(word).unwrap_or_default()
    }

    pub fn word(self) -> &'static str {
        match self {
            Order::Oldest => "oldest",
            Order::PeopleFirst => "people_first",
            Order::CardsFirst => "cards_first",
        }
    }

    /// Where a turn waiting comes among the others, before which turn of
    /// all it is: the smaller first. `kind` and `asking` are the turn's.
    pub fn rank(self, kind: &str, asking: Option<&str>) -> u8 {
        let person = asked_by_a_message(kind, asking);
        match self {
            Order::Oldest => 0,
            Order::PeopleFirst => u8::from(!person),
            Order::CardsFirst => u8::from(person),
        }
    }
}

/// Whether a turn is what a message asked for: one said in a channel, a
/// topic or on a card (`message`), asked in no asker's word. Card and task
/// work is asked for by a step (`task`, `consult`), in its asker's word.
pub fn asked_by_a_message(kind: &str, asking: Option<&str>) -> bool {
    kind == "message" && asking.is_none_or(str::is_empty)
}

/// What the daemon holds of each agent's queue as its slot says, so that
/// its worker asks no database what it may take next: the order of those
/// that say one, and which are stopped.
#[derive(Default)]
pub struct Held {
    orders: std::sync::RwLock<std::collections::HashMap<String, Order>>,
    stopped: std::sync::RwLock<std::collections::HashSet<String>>,
}

impl Held {
    /// What `slot`'s row says now.
    pub fn is(&self, slot: &str, order: Order, active: bool) {
        let mut orders = self.orders.write().expect("queues lock");
        match order {
            Order::Oldest => orders.remove(slot),
            order => orders.insert(slot.to_string(), order),
        };
        let mut stopped = self.stopped.write().expect("queues lock");
        match active {
            true => stopped.remove(slot),
            false => stopped.insert(slot.to_string()),
        };
    }

    pub fn order(&self, slot: &str) -> Order {
        self.orders.read().expect("queues lock").get(slot).copied().unwrap_or_default()
    }

    pub fn stopped(&self, slot: &str) -> bool {
        self.stopped.read().expect("queues lock").contains(slot)
    }
}
