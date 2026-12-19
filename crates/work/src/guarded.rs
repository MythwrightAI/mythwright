//! A column a gate guards: which moves of a card cross it, who a row lets
//! by, and the sentence a move it refuses is given. A guard is a row of a
//! project's own (a row of `segments` that says what it `guards`), so what
//! is guarded, who passes and in what words are the row's; what is here is
//! only how a move is read against the rows, with a table of cases.
//!
//! A row may hold two things. It may be a gate, which a card passes by its
//! stage's list, a mover the row names or a closing it names ([`passes`]);
//! and it may say what a card must have written on it to come there at all
//! ([`lacks`]), which nobody is let by: not a person, an agent, a key or a
//! blueprint. A row that only says what is written refuses nothing else.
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
    /// The sentence a refused move is given, with holes ([`refused`]); empty is [`REFUSED`], or [`LACKS`] where
    /// what it is refused for is something not written.
    pub refused: String,
    /// What a card must have written on it to come into the column.
    pub requires: Vec<Required>,
    /// Whether a card refused for what is not written keeps nothing of it among its comments.
    pub unsaid: bool,
}

/// A card refused for what is not written on it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lacked {
    /// What whoever moved it is told, with what to do.
    pub told: String,
    /// What is kept among the card's comments, to be read by anybody later, with `{who}` for whoever moved it: nothing
    /// where the row keeps none, nor of a card that is not there yet.
    pub kept: Option<String>,
}

impl Guard {
    /// Whether it is a gate as well as, or in place of, saying what is written: a row that says only what a card
    /// must have names no stage whose list passes it and nobody it lets by, and holds nobody to more than that.
    pub fn gates(&self) -> bool {
        self.requires.is_empty()
            || !self.stage.is_empty()
            || self.who.iter().any(|one| !one.trim().is_empty())
    }
}

impl Guard {
    /// Whether a move crosses into its column or past it.
    fn crossed(&self, crossing: &Crossing<'_>) -> bool {
        !self.column.is_empty() && crosses(crossing.columns, crossing.from, crossing.to, &self.column)
    }

    /// Whether a move closes the card for a reason the row lets past.
    fn closed(&self, crossing: &Crossing<'_>) -> bool {
        crossing.closed_as.is_some_and(|closed| self.closes.iter().any(|one| one.trim() == closed))
    }
}

/// A field of a card that must be written, and how many characters of it at the least.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Required {
    pub field: String,
    pub least: usize,
}

impl Required {
    /// As a row says one: the field's name (`body`), or the name and the least it holds (`body:40`). Why it cannot
    /// be read, in a sentence.
    pub fn read(said: &str) -> Result<Required, String> {
        let (field, least) = match said.split_once(':') {
            None => (said.trim(), Some(1)),
            Some((field, least)) => (field.trim(), least.trim().parse().ok().filter(|least| *least > 0)),
        };
        match least {
            Some(least) if !field.is_empty() => Ok(Required { field: field.to_string(), least }),
            _ => Err(format!(
                "`requires` lists fields of a card, each by its name (`body`) or with the least number of characters \
                 it holds (`body:40`); it was given `{said}`"
            )),
        }
    }
}

/// What a card holds under one field: what the field is called, and how many characters are written in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Written {
    pub called: String,
    pub holds: usize,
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

/// The words a move is refused in for what is not written on the card, where its row says none of its own. Each hole
/// is filled: `{card}`, `{column}`, `{title}`, `{row}`, `{because}`, `{cli}`, `{missing}` (what is not written) and
/// `{write}` (what to do).
pub const LACKS: &str = "{card} does not come into {column} yet: {missing}{because}. {write}";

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
        if !guard.gates() || !guard.crossed(&crossing) {
            continue;
        }
        if mover.listed.as_deref() == Some(guard.stage.as_str()) && !guard.stage.is_empty() {
            continue;
        }
        if guard.closed(&crossing) {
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

/// Why a card may not come where it is moved for what is not written on it, of the first guard it crosses that
/// requires more than it holds: asked whoever moves it, and passed only by a closing the row names. `written` is what
/// the card holds under a field, or nothing where the board has no such field. It is said twice: as whoever moved it
/// is told, and as the card keeps it.
pub fn lacks(
    guards: &[Guard],
    crossing: &Crossing<'_>,
    cli: &str,
    written: &dyn Fn(&str) -> Option<Written>,
) -> Option<Lacked> {
    for guard in guards {
        // A send-back enters the column again. It needs the fields, without running a forward gate in reverse.
        let enters = crossing.to == guard.column && crossing.from != Some(crossing.to);
        if guard.requires.is_empty() || guard.closed(crossing) || !(enters || guard.crossed(crossing)) {
            continue;
        }
        // The first field that is short is the one the card is told how to write.
        let mut short = None;
        let mut missing = Vec::new();
        for required in &guard.requires {
            let field = &required.field;
            match written(field) {
                None => missing.push(format!(
                    "`{field}`, which its row {} requires, is no field of a card here (change the row's `requires`)",
                    guard.row
                )),
                Some(Written { called, holds: 0 }) => missing.push(format!("its {} not written", named(field, &called))),
                Some(Written { called, holds }) if holds < required.least => missing.push(format!(
                    "its {} {holds} characters long, and {} is the least",
                    named(field, &called),
                    required.least
                )),
                Some(_) => continue,
            }
            short = short.or(Some(field));
        }
        let Some(field) = short else { continue };
        let write = match crossing.from {
            Some(_) => format!(
                "Write that on the card, then move it again. From the command line: `{cli} board set {} \
                 {field}=<words>`.",
                crossing.card
            ),
            None => "Say it as the card is added, or add the card to an earlier column until it is written."
                .to_string(),
        };
        let words = if guard.refused.contains("{missing}") { guard.refused.as_str() } else { LACKS };
        let said = words.replace("{missing}", &missing.join("; ")).replace("{write}", &write);
        let kept = crossing.from.filter(|_| !guard.unsaid).map(|from| {
            let why = match guard.because.trim() {
                "" => String::new(),
                because => format!(" ({because})"),
            };
            format!(
                "{{who}} moved it to {}, and it stays in {from}: {}{why}. Write that on the card, then move it again.",
                crossing.to,
                missing.join("; ")
            )
        });
        return Some(Lacked { told: filled(&said, guard, crossing, "", cli), kept });
    }
    None
}

/// A field in a sentence, by what it is called, and whether it is one or several. The name it is written by is in the
/// command the sentence ends with.
fn named(field: &str, called: &str) -> String {
    let are = if called.ends_with('s') { "are" } else { "is" };
    match called == field {
        true => format!("`{field}` {are}"),
        false => format!("{called} {are}"),
    }
}

/// The sentence a move `guard` holds is refused with: the row's words, or
/// [`REFUSED`], with its holes filled.
pub fn refused(guard: &Guard, crossing: &Crossing<'_>, mover: &Mover, cli: &str) -> String {
    // Words that say what is missing are for a card that lacks it.
    let own = !guard.refused.trim().is_empty() && !guard.refused.contains("{missing}");
    filled(if own { &guard.refused } else { REFUSED }, guard, crossing, &mover.named(), cli)
}

fn filled(words: &str, guard: &Guard, crossing: &Crossing<'_>, mover: &str, cli: &str) -> String {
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
        ("{mover}", mover),
        ("{cli}", cli),
        ("{because}", because.as_str()),
    ]
    .iter()
    .fold(words.to_string(), |said, (hole, value)| said.replace(hole, value))
}
