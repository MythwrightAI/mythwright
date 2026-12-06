//! How often a form may be sent (card 926, F4): counted, and the send kept, in the write that keeps the row the send
//! adds (`windowed::sent`), under the turn every new row of the table takes, so two sends at once are counted one
//! after the other and never both let past a limit of one.
//!
//! The write's own `Also` can only fail as the database fails (`studio::whole::Also`), and `send` tells every other
//! refusal of the add path as `not_here`. So the `Also` says what it counted in a cell it shares with `send`, and
//! fails with a sentinel where the form is over its limit: `send` reads the cell, and only the limit's refusal leaves
//! as anything but `not_here`. Nothing is added to the shared add path.

use std::sync::{Arc, Mutex, PoisonError};

use journal::Writing;
use typed::forms::Limit;

/// Why a send was not taken, past who may send it and what they answered.
#[derive(Debug)]
pub enum Unsent {
    /// Any refusal but the limit: the one sentence every miss is told in, or the answers' own.
    Refused(kernel::Error),
    /// The form was sent as many times as its limit takes.
    Over(Over),
}

impl From<kernel::Error> for Unsent {
    fn from(error: kernel::Error) -> Unsent {
        Unsent::Refused(error)
    }
}

/// The limit's refusal: its sentence, and when the next send is taken, where one ever is. The moment, and not a time
/// of day, so that the daemon reads no time zone: whoever shows it says it in the reader's own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Over {
    pub message: String,
    pub next_at: Option<i64>,
}

/// What the write counted, read by `send` once it is done.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Counted {
    /// Over the limit: nothing was written.
    pub over: Option<Over>,
    /// The sends the sender has left, for a limit of each person's.
    pub left: Option<i64>,
}

/// Where the `Also` puts what it counted.
pub type Cell = Arc<Mutex<Counted>>;

/// The words a span is said in.
fn span_said(per: &str) -> &str {
    match per {
        "hour" => "an hour",
        "day" => "a day",
        "week" => "a week",
        _ => "in all",
    }
}

/// The sentence of a limit reached: of each person's, said to them; of the whole form, that it takes no more.
pub fn over_said(limit: &Limit) -> String {
    match limit.each {
        true => format!(
            "You have sent this form as many times as it takes: {} {}",
            limit.count,
            span_said(&limit.per)
        ),
        false => "This form takes no more sends".into(),
    }
}

/// In the write that keeps the row: counts the form's sends in its limit's span, by `actor` alone where the limit is
/// each person's; over it, says so in `cell` and refuses the whole write; otherwise keeps the send at `at`, whether
/// the form has a limit or not, so a limit said later counts the sends made before it. `at` is the moment the send
/// says it was sent, so what the sender is told and what is counted are one time.
///
/// A person is counted by their actor (`user:<id>`), which every session of theirs has: several sessions of one
/// person, in several browsers or a terminal, count as one person.
pub fn count(
    writing: &mut Writing<'_>,
    of: windowed::sent::Of<'_>,
    (actor, limit, at): (&str, Option<&Limit>, i64),
    cell: &Cell,
) -> rusqlite::Result<()> {
    let connection = writing.transaction();
    let mut counted = Counted::default();
    if let Some(limit) = limit {
        let span = limit.span_ms().flatten();
        let since = span.map_or(i64::MIN, |span| at - span);
        let (sent, first) = windowed::sent::counted(connection, of, limit.each.then_some(actor), since)?;
        let count = i64::from(limit.count);
        if sent >= count {
            counted.over = Some(Over {
                message: over_said(limit),
                next_at: span.zip(first).map(|(span, first)| first + span),
            });
            *cell.lock().unwrap_or_else(PoisonError::into_inner) = counted;
            return Err(rusqlite::Error::QueryReturnedNoRows);
        }
        if limit.each {
            counted.left = Some(count - sent - 1);
        }
    }
    windowed::sent::sent(connection, of, actor, at)?;
    *cell.lock().unwrap_or_else(PoisonError::into_inner) = counted;
    Ok(())
}

/// The sends `actor` has left of a limit of each person's, as of `now`, read outside any write: for what the form
/// says to whoever reads it.
pub async fn left(
    journal: &journal::Journal,
    of: (String, String, String),
    (actor, limit): (String, &Limit),
    now: i64,
) -> kernel::Result<Option<i64>> {
    if !limit.each {
        return Ok(None);
    }
    let span = limit.span_ms().flatten();
    let since = span.map_or(i64::MIN, |span| now - span);
    let count = i64::from(limit.count);
    let (sent, _) = journal
        .db()
        .call(move |connection| {
            windowed::sent::counted(connection, (&of.0, &of.1, &of.2), Some(&actor), since)
        })
        .await?;
    Ok(Some((count - sent).max(0)))
}
