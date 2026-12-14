//! Where a card has been, read from its history: each column it came to,
//! in order, a stay each time it came. A stay says how the card came
//! there (added, moved on, sent back, given more rounds) and by whom,
//! who held it there (the agents that worked it, looked it over, asked
//! about it), how it left (passed, sent back, left for a person, asked,
//! or simply moved), the line of its history that says so, and which
//! round of its cost it was part of, as `crate::spent` lays rounds out,
//! with the turns of that round taken there, each as its cost lays one
//! out, and those taken answering what was said on it while it was there
//! ([`answered`]). The last stay is where it is now, and has not ended.
//!
//! A history that does not say the card was added begins at the first
//! move it says, from where that move says it was; one that says nothing
//! of its moves is one stay, in the column it is in now, since nobody
//! knows when.

use serde::Serialize;
use serde_json::Value;

use crate::spent::{Does, Round, Said, Turn, decided, turn_json};

/// One stay of a card in a column.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Visit {
    pub column: String,
    /// When it came, and when it left (nothing where it is still there),
    /// in milliseconds since 1970.
    pub since: i64,
    pub until: Option<i64>,
    /// How it came: `added`, `on` (moved on), `back` (to a column before
    /// the one it was in), `given` (moved with more rounds given it), or
    /// `unread` where its history does not say.
    pub came: &'static str,
    /// Who brought it, the line of its history that says so, and what was
    /// said as it was moved.
    pub by: String,
    pub seq: u64,
    pub note: String,
    /// Who held it there, in the order they first did something with it:
    /// the agents that worked it, looked it over, approved it or asked.
    pub who: Vec<String>,
    /// How it left: `passed`, `back`, `left` (for a person), `asked`
    /// (something was asked there and it went on), `moved`; nothing where
    /// it is still there. Where it is now, `asks` while what was asked
    /// there waits on an answer, and `left` once it was left for a person.
    pub went: &'static str,
    /// What that was said with (why it was sent back, what approving it
    /// said, why it was left, what was asked), and the line that says it.
    pub words: String,
    pub decided: u64,
    /// The questions asked there, by their lines.
    pub asked: Vec<u64>,
    /// The round of its cost it was part of, from 1; nothing (0) for a
    /// stay where nobody did anything with it.
    pub round: usize,
    /// It is where the card is now.
    pub now: bool,
    /// The agents' turns taken there, each as the card's cost lays a turn
    /// out (`crate::spent::turn_json`): those of its round placed as their
    /// agents are placed in `who`, then those answering what was said on
    /// the card while it was there.
    pub turns: Vec<Value>,
}

fn text(data: &Value, key: &str) -> String {
    match data.get(key) {
        Some(Value::String(said)) => said.trim().to_string(),
        Some(Value::Null) | None => String::new(),
        Some(other) => other.to_string(),
    }
}

impl Visit {
    fn held(&mut self, name: String) {
        if !name.is_empty() && !self.who.contains(&name) {
            self.who.push(name);
        }
    }
}

/// Where the card has been, from its history in the order it was kept:
/// `columns` are its board's, left to right, and `status` the column it is
/// in now, where its history says nothing. Whom it is given to
/// (`assignee`, an agent's name) is said to have it where it is in hand
/// and nobody did anything there yet: anywhere else being given to an
/// agent is not having it. The agents that took the turns of
/// each round of its cost (`rounds`, as `crate::spent::rounds` lays them
/// out) held it too, where its history does not name them (a council
/// that sent it back marks nothing): one that worked or planned it in the
/// round's stay where cards are in hand (else its first), one that looked
/// it over in the round's last.
pub fn been(columns: &[String], said: &[Said], status: &str, assignee: &str, rounds: &[Round]) -> Vec<Visit> {
    let at = |column: &str| columns.iter().position(|one| one == column);
    let mut stays: Vec<Visit> = Vec::new();
    for line in said {
        match line.topic.as_str() {
            "board.item.created" => {
                let column = text(&line.data, "status");
                let column = if column.is_empty() { status.to_string() } else { column };
                if let Some(stay) = stays.last_mut() {
                    // Given back from the Trash: it is there again from now.
                    stay.until = Some(line.ts);
                    stay.went = if stay.went.is_empty() { "moved" } else { stay.went };
                }
                stays.push(Visit {
                    column,
                    since: line.ts,
                    came: "added",
                    by: line.who.clone(),
                    seq: line.seq,
                    ..Visit::default()
                });
            }
            "board.item.moved" => {
                let (from, to) = (text(&line.data, "from"), text(&line.data, "to"));
                if stays.is_empty() {
                    stays.push(Visit { column: from.clone(), came: "unread", ..Visit::default() });
                }
                let back = matches!((at(&from), at(&to)), (Some(from), Some(to)) if to < from);
                let given = line.data.get("given").is_some_and(|given| !given.is_null() && *given != 0);
                let note = text(&line.data, "note");
                if let Some(stay) = stays.last_mut() {
                    stay.until = Some(line.ts);
                    if back && !matches!(stay.went, "left" | "passed") {
                        stay.went = "back";
                        stay.words = note.clone();
                        stay.decided = line.seq;
                    } else if stay.went.is_empty() {
                        stay.went = "moved";
                    }
                }
                stays.push(Visit {
                    column: to,
                    since: line.ts,
                    came: if given {
                        "given"
                    } else if back {
                        "back"
                    } else {
                        "on"
                    },
                    by: line.who.clone(),
                    seq: line.seq,
                    note,
                    ..Visit::default()
                });
            }
            // What its worker said of the work is said as the round hands the card on, after the move: it
            // is of the stay where it was in hand.
            "card.worked" => {
                let worked =
                    stays.iter().rposition(|stay| stay.column == DOING).or(stays.len().checked_sub(1));
                if let Some(at) = worked {
                    stays[at].held(text(&line.data, "agent"));
                }
            }
            topic => {
                let Some(stay) = stays.last_mut() else { continue };
                match topic {
                    "card.marked" => stay.held(text(&line.data, "by")),
                    "card.approved" => {
                        stay.held(text(&line.data, "by"));
                        stay.went = "passed";
                        stay.words = text(&line.data, "words");
                        stay.decided = line.seq;
                    }
                    "card.left" => {
                        stay.went = "left";
                        stay.words = text(&line.data, "why");
                        stay.decided = line.seq;
                    }
                    "card.asked" => {
                        stay.held(text(&line.data, "asker"));
                        stay.asked.push(line.seq);
                        if stay.went.is_empty() {
                            stay.went = "asks";
                            stay.words = text(&line.data, "question");
                            stay.decided = line.seq;
                        }
                    }
                    "card.answered" if stay.went == "asks" => stay.went = "",
                    _ => {}
                }
            }
        }
    }
    if stays.is_empty() {
        stays.push(Visit { column: status.to_string(), came: "unread", ..Visit::default() });
    }
    // A stay that asked something and went on asked, and its words stay
    // the question's; where it is still there, it waits on the answer.
    let decisions = decided(columns, said);
    let last = stays.len() - 1;
    for (index, stay) in stays.iter_mut().enumerate() {
        if index == last {
            stay.now = true;
            stay.until = None;
            if stay.who.is_empty()
                && stay.column == DOING
                && let Some(agent) = assignee.strip_prefix("agent:").filter(|name| !name.is_empty())
            {
                stay.who.push(agent.to_string());
            }
        } else if stay.went == "asks" || (stay.went == "moved" && !stay.asked.is_empty()) {
            stay.went = "asked";
        }
        let round = 1 + decisions.iter().take_while(|decision| decision.seq <= stay.seq).count();
        // Where it is now, a round under way whose turns somebody took is the stay's too.
        let under_way = stay.now && rounds.iter().any(|one| one.n == round && !one.turns.is_empty());
        if !stay.who.is_empty() || stay.decided > 0 || under_way {
            stay.round = round;
        }
    }
    for round in rounds {
        let of: Vec<usize> = (0..stays.len()).filter(|at| stays[*at].round == round.n).collect();
        let (Some(first), Some(end)) = (of.first().copied(), of.last().copied()) else { continue };
        let worked = of.iter().copied().find(|at| stays[*at].column == DOING).unwrap_or(first);
        for turn in &round.turns {
            let at = match turn.does {
                Does::Works | Does::Plans | Does::Contends => worked,
                Does::Looks | Does::Judges | Does::Answers => end,
            };
            stays[at].held(turn.agent.clone());
            stays[at].turns.push(turn_json(turn));
        }
    }
    stays
}

/// The turns taken answering what was said on the card (`answering`, of
/// no round), each put with the stay it was asked in: the last whose
/// beginning is not after it, so one asked as the card moved is of where
/// it came. One asked before any stay began is of the first.
pub fn answered(stays: &mut [Visit], answering: &[Turn]) {
    for turn in answering {
        let at = stays.iter().rposition(|stay| stay.since <= turn.asked).unwrap_or(0);
        if let Some(stay) = stays.get_mut(at) {
            stay.turns.push(turn_json(turn));
        }
    }
}

/// The column where cards are in hand while they are worked.
const DOING: &str = "doing";
