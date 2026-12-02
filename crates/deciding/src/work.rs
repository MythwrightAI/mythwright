//! What becomes of a piece of work where items are worked: what a text
//! that gives items to agents asks, and does as it is told.
//!
//! An item waits in a column until its turn comes, is worked in a round
//! while it is in the column where things are in hand, and is handed on.
//! What a turn comes to, and what a round that ended comes to, were
//! worked out in the text that asks, in the holes of its strings, from
//! the item's row and from whatever some handler had written there since
//! it heard of the item's last move. So an answer rested on which handler
//! had run first, and nothing tested it but playing the whole. Each is a
//! function here, of what the row says and nothing else, with a table of
//! cases that reaches every word it can answer.
//!
//! What the row says, and these read:
//!
//! - `status`, the column the item is in;
//! - `taken`, the column it was taken from to be worked, which is whose
//!   it is while it is in hand;
//! - `moved`, how it came to be where it is, written with the move
//!   itself ([`studio::models::Moved`]);
//! - `again`, what the text that works it keeps of its rounds: `[heard,
//!   n]`, a round has been told of the item's move `n`; `[asked]` and
//!   `[left, why]`, its round is over and it waits for a person;
//!   `[answer, words]`, what it asked was answered; `[unkept, why,
//!   tries]`, what was done could not be kept and it is given again;
//!   `[again, words, tries]`, something done with it where it is sent
//!   it back to whoever works it, with those words. A
//!   row written before the row said how the item came says `[back,
//!   words]` or `[said, words]` there, and is read as it was meant.
//!
//! Where items are not worked but something is started for each that
//! comes to a column, what an item said to be due is owed is [`coming`]:
//! by its row it is there now, and by the count of its moves this coming
//! of it is not one that was begun for already.
//!
//! Nothing here knows what an item is, or where it is kept: each is
//! handed the words of a row and answers with a word.

use serde_json::Value;
use studio::models::Moved;

use crate::turn::ASKED_NOTHING;

mod actions;
mod away;
pub use crate::turn::{WORKED_WORDS, Worked, WorkedCame, worked};
pub use actions::{dued, ended_said, register, turned};
use away::said_of;
pub use away::{AWAY_WORDS, Away, AwayCame, HOW_WORDS, away, awayed, moved_since};

/// What a turn that came for an item is asked of.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Turn {
    /// Whether the item was found at all.
    pub found: bool,
    /// The column it is in.
    pub status: String,
    /// The column whose items are worked by whoever asks.
    pub here: String,
    /// The column an item is in while it is in hand.
    pub doing: String,
    /// The column it was taken from, as its row says.
    pub taken: String,
    /// What its row keeps of its rounds.
    pub again: Vec<String>,
    /// How it came to be where it is, as its row says.
    pub moved: Vec<String>,
    /// How often at most it is given again; none said is twice.
    pub most: i64,
    /// Where it goes on to when it is worked, and where when none is said.
    pub to: String,
    pub else_to: String,
    /// Where in the journal the turn came: which turn this is.
    pub at: u64,
}

/// A round that is to begin, and what it is told.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Round {
    /// It is taken from the column now: its row is to say whose it is.
    pub mine: bool,
    /// It was worked before and is given again.
    pub back: bool,
    /// It was in hand when whoever had it was stopped, and is taken up
    /// again where it was left: nobody sent it back.
    pub resumed: bool,
    /// What was said is the answer to what was asked on it.
    pub answer: bool,
    /// It is given again because what was done could not be kept.
    pub unkept: bool,
    /// What was said as it was put where it is, or the answer, or why
    /// what was done could not be kept.
    pub note: String,
    /// How often it has been given again for that.
    pub tries: i64,
    pub most: i64,
    pub to: String,
    /// What its row is to keep of its rounds from here.
    pub again: Vec<String>,
    /// The word this round is asked by, and no other round: asked for
    /// again after a restart, it is given the turn it had.
    pub asking: String,
    /// Which of the item's moves the round is told of, by the move's
    /// count: what the round holds the item's row against, to know that
    /// the item is still as it has it ([`held`]).
    pub heard: i64,
}

/// What a turn comes to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TurnCame {
    /// The item is gone, or is somewhere it is not worked from: the turn
    /// is given back.
    Gone,
    /// It is in hand and owed no round: its round is over and it waits
    /// for a person, or nothing has been said of it since the round that
    /// had it. The turn is given back.
    Over,
    Round(Round),
}

impl TurnCame {
    pub fn word(&self) -> &'static str {
        match self {
            TurnCame::Gone => "gone",
            TurnCame::Over => "over",
            TurnCame::Round(_) => "round",
        }
    }
}

/// Every word [`turn`] can answer.
pub const TURN_WORDS: &[&str] = &["gone", "over", "round"];

/// What a turn that came for an item comes to, by its row.
///
/// In its column it is taken up: the first time, or again where it was
/// worked from here before, told what was said as it was put there. In
/// hand, a round is owed it where it was answered, where what was done
/// could not be kept, and where it was sent back and no round has been
/// told of that move: its row says it was moved there from somewhere
/// else, by the move's own count, whoever has heard of the move. Anything
/// else in hand is owed nothing, and a turn that comes for it is one
/// nobody meant (an item can be said to be due twice).
pub fn turn(asked: &Turn) -> Result<TurnCame, String> {
    if asked.here.is_empty() {
        return Err("`here` is the column whose items are worked, and none is said".into());
    }
    if asked.doing.is_empty() {
        return Err("`doing` is the column an item is in while it is in hand, and none is said".into());
    }
    if asked.most < 0 {
        return Err(format!(
            "`most` is how often at most an item is given again, and is not less than none; it is {}",
            asked.most
        ));
    }
    if !asked.found {
        return Ok(TurnCame::Gone);
    }
    if asked.status.is_empty() {
        return Err("the item was found, and its `status` says no column".into());
    }
    let word = asked.again.first().map(String::as_str).unwrap_or_default();
    let second = asked.again.get(1).map(String::as_str).unwrap_or_default();
    let tries = asked.again.get(2).and_then(|tries| tries.parse::<i64>().ok()).unwrap_or(0);
    let moved = Moved::read(&asked.moved);
    let count = moved.as_ref().map_or(0, |moved| moved.count);
    let round = |mine: bool, back: bool, note: &str| Round {
        mine,
        back,
        resumed: false,
        answer: false,
        unkept: false,
        note: note.to_string(),
        tries: 0,
        most: if asked.most > 0 { asked.most } else { 2 },
        to: if asked.to.is_empty() { asked.else_to.clone() } else { asked.to.clone() },
        again: vec!["heard".to_string(), count.to_string()],
        asking: asked.at.to_string(),
        heard: count as i64,
    };
    let in_column = asked.status == asked.here;
    if !in_column && asked.status != asked.doing {
        return Ok(TurnCame::Gone);
    }
    // Taken from the column now, where its row does not say it was.
    let mine = in_column && asked.taken != asked.here;
    if in_column {
        // In its column it is taken up, the first time or again, and told
        // what was said as it was put there: by the move's own word,
        // whatever its row kept of an earlier round. A row no move has
        // written since the row came to say so is read as the handler
        // that heard it put there left it.
        return Ok(TurnCame::Round(match (&moved, word) {
            // Taken out of its agent's hands by being moved away while it
            // was worked (`away`): taken up where it was left, and not
            // given again as one sent back.
            (_, "away") if !mine => Round { resumed: true, ..round(false, false, said_of(&moved)) },
            (Some(moved), _) => round(mine, !mine, &moved.said),
            (None, "back") => round(mine, true, second),
            (None, "said") => round(mine, false, second),
            (None, _) => round(mine, !mine, ""),
        }));
    }
    Ok(match word {
        "asked" | "left" => TurnCame::Over,
        "answer" => TurnCame::Round(Round { answer: true, ..round(false, true, second) }),
        "unkept" => TurnCame::Round(Round { unkept: true, tries, ..round(false, true, second) }),
        "again" => TurnCame::Round(Round { tries, ..round(false, true, second) }),
        // Left in hand by whoever had it before, and taken up again: it
        // is not one sent back, and is told nothing was said.
        "resumed" => TurnCame::Round(Round { resumed: true, ..round(false, false, "") }),
        // Taken out of its agent's hands and put back in hand: by a
        // stage that sent it back there, it is sent back; by somebody,
        // it is taken up where it was left.
        "away" => match &moved {
            Some(moved) if moved.by == "blueprint" => TurnCame::Round(round(false, true, &moved.said)),
            _ => TurnCame::Round(Round { resumed: true, ..round(false, false, said_of(&moved)) }),
        },
        // A row from before the row said how the item came: what a
        // handler wrote of its being sent back.
        "back" => TurnCame::Round(round(false, true, second)),
        // Given to another agent by somebody while it was worked, its
        // round stopped for it (`given`); or moved into hand by somebody
        // where its column's cards are moved on by hand, and so taken
        // (`hand`): either way it comes to its agent as new, told what was
        // said, and not as sent back.
        "given" | "hand" => TurnCame::Round(round(false, false, second)),
        _ => {
            // Whether a round has been told of the move its row now says.
            let heard = word == "heard" && second.parse() == Ok(count);
            match &moved {
                Some(moved) if asked.taken == asked.here && moved.from != asked.here && !heard => {
                    TurnCame::Round(round(false, true, &moved.said))
                }
                _ => TurnCame::Over,
            }
        }
    })
}

/// What a round that ended is asked of, by whoever asked for the round.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ended {
    /// The round said what was done could not be kept, and that the item
    /// is to be given again.
    pub again: bool,
    /// What it said of why.
    pub why: String,
    /// The round failed.
    pub failed: bool,
    /// The item could not be taken, and no round was begun.
    pub untaken: bool,
    /// How often it had been given again for that before this round.
    pub tries: i64,
    /// The round ended before it had got as far as asking anybody, and
    /// so before it gave its place back.
    pub unreached: bool,
    /// Its agent asked something in place of working: who, and what.
    pub asked: bool,
    pub asker: String,
    pub question: String,
    /// It is given again because something done with it sent it back,
    /// and not because what was done could not be kept.
    pub back: bool,
    /// The round left the item for a person, and why; and why it
    /// failed, where it did, which leaves the item too.
    pub left: bool,
    pub leaves: String,
    pub reason: String,
    /// Somebody moved the item away from the round while it was at it
    /// ([`held`] says it is no longer the round's): a round that was
    /// stopped for that has not failed, and leaves nothing.
    pub gone: bool,
    /// Somebody gave the item to another agent while the round was at it,
    /// and the round was stopped for that: it has not failed, leaves
    /// nothing, and the item's turn is asked for again, for that agent.
    pub regiven: bool,
}

/// What a round that ended comes to, for whoever asked for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EndedCame {
    /// It is given again: what its row is to keep, and its turn is asked
    /// for once more.
    Again(Vec<String>),
    /// The round did not get as far as giving its place back, or was
    /// never begun: the place is given back here.
    Freed,
    /// Nothing more: the round did what there was to do.
    Done,
    /// It was given to another agent while the round was at it: the place
    /// is given back here and its turn asked for again.
    Given,
}

impl EndedCame {
    pub fn word(&self) -> &'static str {
        match self {
            EndedCame::Again(_) => "again",
            EndedCame::Freed => "freed",
            EndedCame::Done => "done",
            EndedCame::Given => "given",
        }
    }
}

/// What a round's agent asked in place of working, where it did and the
/// round says who: the asker, and the question. It is for whoever asked
/// for the round to say, and not the round: a round keeps nothing and is
/// begun again where the daemon stopped before it was over, and one that
/// said its own question said it a second time then. Said after somebody
/// had answered, the question was back on the item for good.
pub fn asks(asked: &Ended) -> Option<(String, String)> {
    if !asked.asked || asked.asker.is_empty() || asked.failed || asked.regiven {
        return None;
    }
    let question = if asked.question.is_empty() { ASKED_NOTHING } else { &asked.question };
    Some((asked.asker.clone(), question.to_string()))
}

/// Why a round left its item for a person, where it did: it said so, or
/// it failed, which leaves the item where it is. Like what its agent
/// asked, it is for whoever asked for the round to say, once.
pub fn left(asked: &Ended) -> Option<String> {
    if asked.gone || asked.regiven {
        return None;
    }
    match (asked.failed && !asked.untaken, asked.left) {
        (true, _) if asked.reason.is_empty() => Some("its round failed".to_string()),
        (true, _) => Some(asked.reason.clone()),
        (false, true) => Some(asked.leaves.clone()),
        (false, false) => None,
    }
}

/// Every word [`ended`] can answer.
pub const ENDED_WORDS: &[&str] = &["again", "freed", "done", "given"];

pub fn ended(asked: &Ended) -> Result<EndedCame, String> {
    if asked.tries < 0 {
        return Err(format!(
            "`tries` is how often an item has been given again, and is not less than none; it is {}",
            asked.tries
        ));
    }
    Ok(if asked.regiven {
        EndedCame::Given
    } else if asked.failed || asked.untaken || asked.unreached {
        EndedCame::Freed
    } else if asked.again {
        let word = if asked.back { "again" } else { "unkept" };
        EndedCame::Again(vec![word.into(), asked.why.clone(), (asked.tries + 1).to_string()])
    } else {
        EndedCame::Done
    })
}

/// What an item that was said to be due is asked of, where items are
/// worked.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Due {
    /// Whether the item was found at all.
    pub found: bool,
    /// The column it is in.
    pub status: String,
    /// The column whose items are worked by whoever asks.
    pub here: String,
    /// The items it waits on, as its row says.
    pub after: Vec<String>,
    /// What it waited on is done: it is not asked again what it waits on.
    pub clear: bool,
    /// Something its column offers holds it there, and is not pressed
    /// (`crate::pressed`).
    pub held: bool,
}

/// What an item that is due comes to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DueCame {
    /// Its turn is asked for.
    Turn,
    /// It waits on others: whether they are done is asked, and it asks
    /// for no place meanwhile.
    Waits,
    /// It waits for something its column offers to be pressed, and asks
    /// for no place meanwhile.
    Held,
    /// It is gone, or has been moved on since it was said to be due.
    Nothing,
}

impl DueCame {
    pub fn word(&self) -> &'static str {
        match self {
            DueCame::Turn => "turn",
            DueCame::Waits => "waits",
            DueCame::Held => "held",
            DueCame::Nothing => "nothing",
        }
    }
}

/// Every word [`due`] can answer.
pub const DUE_WORDS: &[&str] = &["turn", "waits", "held", "nothing"];

/// What an item said to be due where it is worked comes to, by its row:
/// it may have been moved on since, or taken away.
pub fn due(asked: &Due) -> Result<DueCame, String> {
    if asked.here.is_empty() {
        return Err("`here` is the column whose items are worked, and none is said".into());
    }
    if !asked.found {
        return Ok(DueCame::Nothing);
    }
    if asked.status.is_empty() {
        return Err("the item was found, and its `status` says no column".into());
    }
    Ok(if asked.status != asked.here {
        DueCame::Nothing
    } else if asked.held {
        DueCame::Held
    } else if !asked.after.is_empty() && !asked.clear {
        DueCame::Waits
    } else {
        DueCame::Turn
    })
}

/// What an item said to be due is asked of, where something is started
/// for each item that comes to a column.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Coming {
    /// The item, and whether it was found.
    pub item: String,
    pub found: bool,
    /// The column it is in, and the column whose items whoever asks has.
    pub status: String,
    pub here: String,
    /// How its row says it came to be where it is.
    pub moved: Vec<String>,
    /// The items something was started for from here, as whoever asks
    /// keeps them: each a mapping that names the item (`card`) and which
    /// coming of it that was (`at`, the count of its moves then).
    pub kept: Vec<Value>,
    /// Something its column offers holds it there, and is not pressed
    /// (`crate::pressed`).
    pub held: bool,
}

/// What an item that came comes to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ComingCame {
    /// Something is started for it: which coming this is, to be kept.
    Begin { at: String },
    /// It is in the column, and this coming of it was taken up already.
    Had,
    /// It waits for something its column offers to be pressed: nothing
    /// is started for it meanwhile.
    Held,
    /// It is gone, or is not in the column: it was moved on since it was
    /// said to be due, or was said to be due for a move from before.
    Nothing,
}

impl ComingCame {
    pub fn word(&self) -> &'static str {
        match self {
            ComingCame::Begin { .. } => "begin",
            ComingCame::Had => "had",
            ComingCame::Held => "held",
            ComingCame::Nothing => "nothing",
        }
    }
}

/// Every word [`coming`] can answer.
pub const COMING_WORDS: &[&str] = &["begin", "had", "held", "nothing"];

/// What an item said to be due comes to where something is started for
/// each that comes, by its row and what whoever asks keeps.
///
/// An item is said to be due by whatever heard that it came, and that
/// may be long after: what hears a move is handed, when it is given
/// another column to listen for, every move there has been to that
/// column since it was last handed anything, and the items of those
/// moves have gone on. And one coming may be said twice (a look at the
/// column and the saying of the move may both find the item). So it goes
/// by the row: the item is in the column now, and its coming there,
/// which the count of its moves tells from the one before and the one
/// after, is not one something was started for already. An item never
/// moved was added where it is, and that is its coming. Where its row
/// says something of its moves that cannot be read, one coming is not
/// told from the next, and each saying begins as it always did.
pub fn coming(asked: &Coming) -> Result<ComingCame, String> {
    if asked.here.is_empty() {
        return Err("`here` is the column whose items something is started for, and none is said".into());
    }
    if asked.item.is_empty() {
        return Err("`item` is what was said to be due, and none is said".into());
    }
    if !asked.found {
        return Ok(ComingCame::Nothing);
    }
    if asked.status.is_empty() {
        return Err("the item was found, and its `status` says no column".into());
    }
    if asked.status != asked.here {
        return Ok(ComingCame::Nothing);
    }
    let at = match (Moved::read(&asked.moved), asked.moved.is_empty()) {
        (Some(moved), _) => moved.count.to_string(),
        (None, true) => "0".to_string(),
        (None, false) => return Ok(ComingCame::Begin { at: String::new() }),
    };
    let word = |entry: &Value, key: &str| entry.get(key).and_then(Value::as_str).map(str::to_string);
    let had = asked.kept.iter().any(|entry| {
        word(entry, "card").as_deref() == Some(asked.item.as_str()) && word(entry, "at").as_ref() == Some(&at)
    });
    Ok(match (had, asked.held) {
        (true, _) => ComingCame::Had,
        (false, true) => ComingCame::Held,
        (false, false) => ComingCame::Begin { at },
    })
}

/// How often at most, where a row may say: what it says, or the usual
/// where it says none.
pub fn most(said: i64, usual: i64) -> Result<i64, String> {
    if said < 0 || usual < 1 {
        return Err(format!(
            "how often at most is not less than none, and the usual is at least once; they are {said} and {usual}"
        ));
    }
    Ok(if said > 0 { said } else { usual })
}

/// What something started for an item is called: after what it is, and
/// the item, in words a name may be made of.
pub fn called(name: &str, item: &str) -> Result<String, String> {
    let word = kernel::text::slug(name);
    if word.is_empty() || item.is_empty() {
        return Err(format!(
            "what is started for an item is called after what it is and the item; they are `{name}` and `{item}`"
        ));
    }
    Ok(format!("{word}-{item}"))
}

/// What a round asks of the item it has, as it begins and before it
/// hands the item on.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Held {
    /// The column the item is in.
    pub status: String,
    /// The column it is taken from, and the one it is in while in hand.
    pub from: String,
    pub doing: String,
    /// How its row says it came to be where it is.
    pub moved: Vec<String>,
    /// Which of its moves the round was told of, by the move's count;
    /// nothing, where whoever asked for the round did not say.
    pub heard: Option<u64>,
}

/// Whether an item is still as a round has it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeldCame {
    /// It is in the column it is taken from: the round takes it.
    Take,
    /// It is in hand, and the round's: as the round was told of it, or as
    /// the round itself took it.
    Mine,
    /// It is neither: handed on already, or moved by somebody since the
    /// round was told of it. The round works nothing and hands nothing on.
    Gone,
}

impl HeldCame {
    pub fn word(&self) -> &'static str {
        match self {
            HeldCame::Take => "take",
            HeldCame::Mine => "mine",
            HeldCame::Gone => "gone",
        }
    }
}

/// Every word [`held`] can answer.
pub const HELD_WORDS: &[&str] = &["take", "mine", "gone"];

/// Whether an item is still as a round has it, by its row.
///
/// A round is begun again where the daemon stopped in the middle of it,
/// and takes up an item it may already have handed on; and while a round
/// is at work somebody may move its item. Going by where the item is, a
/// round begun again that found its item back in hand (somebody having
/// sent it back in that moment) handed it on a second time, and the
/// sending back was undone with nobody told. So it goes by the item's
/// moves: in hand it is the round's where the last move is the one the
/// round was told of, or the round's own taking of it straight after.
/// Anything else has moved since, and is no longer the round's.
pub fn held(asked: &Held) -> Result<HeldCame, String> {
    if asked.from.is_empty() || asked.doing.is_empty() {
        return Err(
            "`from` and `doing` are the column an item is taken from and the one it is in while in hand, \
                    and one is not said"
                .into(),
        );
    }
    if asked.status.is_empty() {
        return Err("the item's `status` says no column".into());
    }
    if asked.status == asked.from {
        return Ok(HeldCame::Take);
    }
    if asked.status != asked.doing {
        return Ok(HeldCame::Gone);
    }
    let Some(heard) = asked.heard else { return Ok(HeldCame::Mine) };
    let moved = Moved::read(&asked.moved);
    let count = moved.as_ref().map_or(0, |moved| moved.count);
    let taken_by_a_round =
        moved.as_ref().is_some_and(|moved| moved.from == asked.from && moved.by == "blueprint");
    Ok(if count == heard || (count == heard + 1 && taken_by_a_round) {
        HeldCame::Mine
    } else {
        HeldCame::Gone
    })
}
