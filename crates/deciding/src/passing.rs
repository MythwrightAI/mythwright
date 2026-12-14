//! Which stages a card goes through, by what it is (card 1145): a stage
//! a card is not for passes it through its column, untouched.
//!
//! A row of `stages` may say which cards it is for, in the words a rule's
//! `gives_to` fits a card by (`kind:<kind>`, `label:<label>`, or a label
//! alone), in two cells, each nothing by default so that every card is the
//! stage's as it always was:
//!
//! - `only`: the stage is for cards that fit one of its lines, and passes
//!   any other through;
//! - `skip`: it passes through cards that fit one of its lines.
//!
//! And a card may say it for itself, over what the rows say: `skips`, the
//! stages it passes through, and `through`, the stages it goes through
//! whatever their rows say, each by the stage's title or its column. What
//! the card says of a stage stands over the row, and `through` over
//! `skips`.
//!
//! A card passed through goes where the stage hands on what it is done
//! with (its `pass`, or for a stage that works cards where that says none,
//! `review`), else to the board's next column. One that came here passing
//! through the column it would go to is not sent back there: it is the
//! stage's, so that two stages that each pass it to the other do not hand
//! it to and fro. [`passes`] is the function, with a table of cases.

use serde_json::{Value, json};

use crate::rules::Fits;

/// What [`passes`] is asked: the stage, what its row says of the cards it
/// is for, and the card.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Passing {
    /// The stage's title and its column.
    pub title: String,
    pub column: String,
    /// The lines of its row's `only` and `skip`.
    pub only: Vec<String>,
    pub skip: Vec<String>,
    /// The card's labels, the words its kind is known by (the word it ships
    /// as, what the board calls it, its row's id), and the stages it says
    /// it skips and goes through, each by title or column.
    pub labels: Vec<String>,
    pub kinds: Vec<String>,
    pub skips: Vec<String>,
    pub through: Vec<String>,
    /// Where the stage hands on what it is done with; the board's columns,
    /// left to right; and the column the card came from where it came here
    /// passing through it.
    pub pass: String,
    pub columns: Vec<String>,
    pub came: String,
}

/// What a card comes to at a stage.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Passes {
    /// It passes through, to `to`.
    pub passes: bool,
    pub to: String,
    /// Why, as a sentence ends: `the stage skips cards of kind Bug`.
    pub why: String,
    /// Whose say it was: the row's, or the card's (`row`, `card`); nothing
    /// where it is the stage's.
    pub by: &'static str,
    /// Where it would have passed and does not, why, to be said where the
    /// stage reports.
    pub said: String,
}

/// Every word [`Passes::by`] can say.
pub const BY: &[&str] = &["row", "card", ""];

/// The words a card's history says it passed through a stage in, the
/// note of its move: `it passed through Design: the stage skips cards of
/// kind Bug`. What tells a move that passed it from any other.
pub const PASSED: &str = "it passed through ";

/// The lines of a row's cell read as what a card fits, empty lines passed
/// over; one that is not so is refused with a sentence that says how one
/// is written.
fn read(cell: &str, lines: &[String]) -> Result<Vec<Fits>, String> {
    lines
        .iter()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty())
        .map(|line| {
            // A label is no line of `gives_to`'s whom: `=` has no place here.
            Fits::of(line).filter(|_| !line.contains('=')).ok_or_else(|| {
                format!(
                    "`{line}` is no line of `{cell}`: each is what a card fits, as `kind:bug`, `label:docs` or a \
                     label alone"
                )
            })
        })
        .collect()
}

/// What is wrong with a row's `only` and `skip`, in a sentence for whoever
/// arranged it; nothing where both read. `called` is the stage as a
/// sentence names it.
pub fn wrong(called: &str, only: &[String], skip: &[String]) -> Option<String> {
    let why = read("only", only).and_then(|_| read("skip", skip)).err()?;
    Some(format!(
        "The stage {called} says which cards it is for in words it cannot read: {why}. Until that is put right, \
         every card is the stage's."
    ))
}

/// Whether `named`, a stage as a card names it, is this one: by its title
/// or its column, in any letters.
fn names(named: &[String], title: &str, column: &str) -> bool {
    named
        .iter()
        .map(|one| one.trim())
        .any(|one| !one.is_empty() && (one.eq_ignore_ascii_case(title) || one.eq_ignore_ascii_case(column)))
}

/// What a stage as a sentence names it: what its row is called, its first
/// letter made a capital, or its column.
fn called(asked: &Passing) -> String {
    crate::rules::called(if asked.title.is_empty() { &asked.column } else { &asked.title })
}

/// Whether a card passes through a stage's column, where to and why; or
/// is the stage's, as it is where neither the row nor the card says
/// anything. Refused where the row's lines do not read.
pub fn passes(asked: &Passing) -> Result<Passes, String> {
    let (only, skip) = (read("only", &asked.only)?, read("skip", &asked.skip)?);
    let stays = Passes::default();
    if names(&asked.through, &asked.title, &asked.column) {
        return Ok(stays);
    }
    let fits = |line: &&Fits| line.fit(&asked.labels, &asked.kinds);
    let (why, by) = if names(&asked.skips, &asked.title, &asked.column) {
        (format!("the card says it skips {}", called(asked)), "card")
    } else if let Some(line) = skip.iter().find(fits) {
        (format!("the stage skips {}", line.cards()), "row")
    } else if !only.is_empty() && !only.iter().any(|line| line.fit(&asked.labels, &asked.kinds)) {
        let each: Vec<String> = only.iter().map(Fits::cards).collect();
        (format!("the stage is only for {}", each.join(" or ")), "row")
    } else {
        return Ok(stays);
    };
    let next = || {
        let at = asked.columns.iter().position(|one| *one == asked.column)?;
        asked.columns.get(at + 1).cloned()
    };
    let to = match asked.pass.trim() {
        "" => next(),
        pass => Some(pass.to_string()),
    };
    let here = called(asked);
    match to {
        None => Ok(Passes {
            said: format!(
                "{} is not for this card ({why}), and has nowhere to pass it to: say the stage's `pass`. It is the \
                 stage's meanwhile.",
                here
            ),
            ..stays
        }),
        Some(to) if to == asked.column || (!asked.came.is_empty() && to == asked.came) => Ok(Passes {
            said: format!(
                "{here} is not for this card ({why}), and would pass it back to {}, where it came from passing \
                 through: it is the stage's, so that it is not handed to and fro.",
                crate::rules::called(&to)
            ),
            ..stays
        }),
        Some(to) => Ok(Passes { passes: true, to, why, by, said: String::new() }),
    }
}

/// What a rule's sentence says beside what it does of the cards it is not
/// for, where its row says which it is for: `Cards of kind Bug pass
/// through to Ready.` Nothing where it says nothing, or where what it
/// says does not read (that is said apart, [`wrong`]). `to` is where they
/// go, nothing where there is nowhere.
pub fn sentence(only: &[String], skip: &[String], to: &str) -> Option<String> {
    let (only, skip) = (read("only", only).ok()?, read("skip", skip).ok()?);
    let to = match to.is_empty() {
        true => String::new(),
        false => format!(" to {}", crate::rules::called(to)),
    };
    let list = |lines: &[Fits]| lines.iter().map(Fits::cards).collect::<Vec<_>>().join(" and ");
    let either = |lines: &[Fits]| lines.iter().map(Fits::cards).collect::<Vec<_>>().join(" or ");
    match (only.is_empty(), skip.is_empty()) {
        (true, true) => None,
        (true, false) => Some(format!("{} pass through{to}.", crate::rules::called(&list(&skip)))),
        (false, true) => {
            Some(format!("It is only for {}; any other card passes through{to}.", either(&only)))
        }
        (false, false) => Some(format!(
            "It is only for {}, and not for {}; any other card passes through{to}.",
            either(&only),
            list(&skip)
        )),
    }
}

/// What `item.passes` answers, as a value.
pub fn said(came: &Passes) -> Value {
    json!({ "passes": came.passes, "to": came.to, "why": came.why, "by": came.by, "said": came.said })
}
