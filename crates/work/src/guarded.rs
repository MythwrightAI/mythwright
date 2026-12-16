//! A column a gate guards: which moves of a card cross it, who a row lets
//! by, and the sentence a move it refuses is given. A guard is a row of a
//! project's own (a row of `segments` that says what it `guards`), so what
//! is guarded, who passes and in what words are the row's; what is here is
//! only how a move is read against the rows, with a table of cases.
//!
//! It is safety, not policy: the move is the one write every door goes
//! through, and a check made after it could only undo what an agent's own
//! credential did, never keep it from deciding for itself that it may.

/// A row that guards a column, as it was read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Guard {
    /// The row, by its id, and what it is called.
    pub row: String,
    pub title: String,
    /// The stage whose list it is in: a hand-on from that list, gone through
    /// to its end, passes it.
    pub stage: String,
    /// The column it guards; empty guards nothing.
    pub column: String,
    /// Who else may move a card past it, each a word of [`fits`].
    pub who: Vec<String>,
    /// The reasons a card is closed for that pass it, as a closing says them.
    pub closes: Vec<String>,
    /// Why it is so, in the row's words, said with a refusal and a letting by.
    pub because: String,
    /// The sentence a refused move is given, with holes ([`refused`]); empty is [`REFUSED`].
    pub refused: String,
}

/// Who moves a card, as the move is asked.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Mover {
    /// Who it is said to be done by: `user:<id>`, `agent:<name>`, `key:<id>`, a bot's id.
    pub actor: String,
    /// The blueprint whose step it is, by its name, where a step moves it.
    pub blueprint: Option<String>,
    /// The stage whose list the step went through to its end before it
    /// handed the card on, where the program vouches that the step is one
    /// that goes through a stage's list (the round that ships), and nothing
    /// for any other: what this says passes that stage's guards.
    pub listed: Option<String>,
}

impl Mover {
    /// The word a `who` entry would name it by: its blueprint, or its actor.
    pub fn named(&self) -> String {
        match &self.blueprint {
            Some(name) => format!("blueprint:{name}"),
            None => self.actor.clone(),
        }
    }
}

/// A move of a card, as the board reads it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Crossing<'a> {
    /// The card, by its id.
    pub card: &'a str,
    /// The board's columns, in order.
    pub columns: &'a [String],
    /// Where it was: nothing for a card being added.
    pub from: Option<&'a str>,
    pub to: &'a str,
    /// Why it is closed, where the move closes it.
    pub closed_as: Option<&'a str>,
}

/// A guard a move went past because its row lets the mover by: said with
/// the move and in the card's history, with the row's reason.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Let {
    pub row: String,
    pub title: String,
    /// The entry of `who` that let it by.
    pub by: String,
    pub because: String,
}

/// The words a refused move is given where its row says none. Each hole is
/// filled: `{card}`, `{column}`, `{title}`, `{stage}`, `{row}`, `{mover}`,
/// `{cli}`, and `{because}` (the row's reason after a colon, or nothing).
pub const REFUSED: &str = "{card} goes to {column} only past {title}, which the {stage} stage runs as it hands a \
                           card on{because}: move it back to be worked, or let {mover} by in the row's `who` \
                           (`{cli} record set {row} who={mover}`).";

/// Whether moving from `from` to `to` crosses into `column` or past it:
/// from before it to it or after it, in the board's order of columns.
/// A card being added (`from` nothing) comes from before every column. A
/// column the board does not have is crossed by nothing.
pub fn crosses(columns: &[String], from: Option<&str>, to: &str, column: &str) -> bool {
    let at = |name: &str| columns.iter().position(|one| one == name);
    let (Some(guarded), Some(to)) = (at(column), at(to)) else { return false };
    let from = from.and_then(at);
    from.is_none_or(|from| from < guarded) && to >= guarded
}

/// Whether a `who` entry names `mover`: `person` any person moving a card
/// themselves, `agent` any agent with its own credential, `key` anything
/// done with a key, `blueprint` any blueprint's step, and otherwise the
/// mover's own name whole (`user:<id>`, `agent:<name>`, `key:<id>`,
/// `blueprint:<name>`, a bot's id such as `conductor:shop`).
pub fn fits(entry: &str, mover: &Mover) -> bool {
    let entry = entry.trim();
    let stepped = mover.blueprint.is_some();
    match entry {
        "" => false,
        "person" => !stepped && mover.actor.starts_with("user:"),
        "agent" => !stepped && mover.actor.starts_with("agent:"),
        "key" => !stepped && mover.actor.starts_with("key:"),
        "blueprint" => stepped,
        named => named == mover.named() || (!stepped && named == mover.actor),
    }
}

/// What a move comes to against the guards of its board: the guards it went
/// past because a row lets its mover by, or the sentence it is refused with
/// (the first guard it may not pass). A guard it does not cross, one whose
/// stage's list it went through, and one it passes by a closing its row
/// names, are passed with nothing said.
pub fn passes(
    guards: &[Guard],
    crossing: Crossing<'_>,
    mover: &Mover,
    cli: &str,
) -> Result<Vec<Let>, String> {
    let mut lets = Vec::new();
    for guard in guards {
        if guard.column.is_empty() || !crosses(crossing.columns, crossing.from, crossing.to, &guard.column) {
            continue;
        }
        if mover.listed.as_deref() == Some(guard.stage.as_str()) && !guard.stage.is_empty() {
            continue;
        }
        if crossing.closed_as.is_some_and(|closed| guard.closes.iter().any(|one| one.trim() == closed)) {
            continue;
        }
        match guard.who.iter().find(|entry| fits(entry, mover)) {
            Some(entry) => lets.push(Let {
                row: guard.row.clone(),
                title: guard.title.clone(),
                by: entry.trim().to_string(),
                because: guard.because.clone(),
            }),
            None => return Err(refused(guard, &crossing, mover, cli)),
        }
    }
    Ok(lets)
}

/// The sentence a move `guard` holds is refused with: the row's words, or
/// [`REFUSED`], with its holes filled.
pub fn refused(guard: &Guard, crossing: &Crossing<'_>, mover: &Mover, cli: &str) -> String {
    let words = if guard.refused.trim().is_empty() { REFUSED } else { guard.refused.as_str() };
    let because = match guard.because.trim() {
        "" => String::new(),
        because => format!(": {because}"),
    };
    let title = if guard.title.is_empty() { guard.row.as_str() } else { guard.title.as_str() };
    [
        ("{card}", crossing.card),
        ("{column}", guard.column.as_str()),
        ("{title}", title),
        ("{stage}", guard.stage.as_str()),
        ("{row}", guard.row.as_str()),
        ("{mover}", mover.named().as_str()),
        ("{cli}", cli),
        ("{because}", because.as_str()),
    ]
    .iter()
    .fold(words.to_string(), |said, (hole, value)| said.replace(hole, value))
}
