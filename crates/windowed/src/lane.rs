//! One column of a table laid out in columns (a board's), read a window at
//! a time, in the order the column shows its rows.
//!
//! A column of eight hundred rows is not read whole to show a screen of
//! it: the first `first` of it come with the board, and the rest a window
//! at a time as the reader asks for more. Which rows come first is the
//! column's order ([`Lane`]): as placed, newest first, by priority or by
//! the day due, as the client orders a column (the classic client's `src/lanes.ts`, `SORTS`).
//! A long column as placed is shown from where rows arrive, its foot,
//! newest first ([`Lane::shown`]): what was put there last is what is
//! looked for, and more is read on at its foot from there.
//!
//! A row's place is a [`Place`] of the reading (`crate::window`), handed
//! out as a cursor marked with the column and its order, so that a cursor
//! of one column or order is no cursor of another, and a row moved
//! meanwhile is read where it now stands. Rows the reader has in hand
//! already are theirs to leave out.

use std::cmp::Ordering;

use kernel::{Error, Result};

use crate::window::{Key, Order, Place, Sort, cursor, mark, place_of};

/// How many rows of a column come with the board where nobody says.
pub const FIRST: usize = 50;

/// The orders a column shows its rows in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lane {
    /// Top to bottom as they were placed.
    Placed,
    /// As placed, from the foot: where a row put in the column goes, so the
    /// last put there first.
    Arrived,
    /// The last made first.
    Newest,
    /// The board's priority words, highest first; a row that says none is
    /// `normal`, and one that says a word the board does not offer is last.
    Priority,
    /// The day due, soonest first; a row with none last.
    Due,
}

impl Lane {
    /// An order as the client says it (`SORTS`, and `arrived`).
    pub fn of(said: &str) -> Result<Lane> {
        Ok(match said {
            "placed" | "" => Lane::Placed,
            "arrived" => Lane::Arrived,
            "newest" => Lane::Newest,
            "priority" => Lane::Priority,
            "due" => Lane::Due,
            other => {
                return Err(Error::invalid(format!(
                    "`{other}` is no order of a column: say placed, newest, priority or due"
                )));
            }
        })
    }

    pub fn word(self) -> &'static str {
        match self {
            Lane::Placed => "placed",
            Lane::Arrived => "arrived",
            Lane::Newest => "newest",
            Lane::Priority => "priority",
            Lane::Due => "due",
        }
    }

    /// The order a column of `total` rows asked to be shown `self` is shown
    /// in, where it comes `first` rows at a time: as placed and longer than
    /// that, from where rows arrive.
    pub fn shown(self, total: usize, first: usize) -> Lane {
        if self == Lane::Placed && total > first { Lane::Arrived } else { self }
    }
}

/// What a row is ordered by in a column.
#[derive(Clone, Debug, PartialEq)]
pub struct Laid<'a> {
    pub number: i64,
    pub position: f64,
    pub created: i64,
    pub priority: Option<&'a str>,
    pub due: Option<&'a str>,
}

/// Where a day due stands: the day as a number (`2026-11-30` is 20261130),
/// and a row that says none, or no day, after every day.
fn day(due: Option<&str>) -> usize {
    let Some(due) = due.map(str::trim).filter(|due| !due.is_empty()) else { return usize::MAX };
    let digits: String = due.chars().filter(char::is_ascii_digit).collect();
    match digits.parse::<usize>() {
        Ok(day) if digits.len() == 8 && due.len() == 10 => day,
        _ => usize::MAX - 1,
    }
}

/// Where a row stands in `lane`, the board offering `priorities`, highest first.
pub fn place(lane: Lane, row: &Laid<'_>, priorities: &[String]) -> Place {
    let (stretch, key) = match lane {
        Lane::Placed | Lane::Arrived => (0, Key::Number(row.position)),
        Lane::Newest => (0, Key::Number(row.created as f64)),
        Lane::Priority => {
            let said = row.priority.map(str::trim).filter(|said| !said.is_empty()).unwrap_or("normal");
            (
                priorities.iter().position(|one| one == said).unwrap_or(priorities.len()),
                Key::Number(row.position),
            )
        }
        Lane::Due => (day(row.due), Key::Number(row.position)),
    };
    Place::new(stretch, key, row.number)
}

/// The order of `lane`: within a stretch, by its key and then its number,
/// turned round for the two that put the last first.
pub fn order(lane: Lane) -> Order {
    Order {
        column: None,
        down: matches!(lane, Lane::Arrived | Lane::Newest),
        stretches: Vec::new(),
        then: Vec::new(),
    }
}

/// The mark of a reading of `column` in `lane`: what its cursors carry.
pub fn marked(column: &str, lane: Lane) -> String {
    mark(column, &[], &[Sort { field: lane.word().to_string(), down: false }], &[])
}

/// A window of a column.
#[derive(Clone, Debug, PartialEq)]
pub struct Window {
    /// The rows, each by where it was among those handed in, in order.
    pub rows: Vec<usize>,
    /// Where to read on from, where there is more after: a cursor.
    pub after: Option<String>,
}

/// At most `limit` of `rows` (a column's) in `lane`, after the place
/// `after` hands back where it says one.
pub fn window(
    column: &str,
    lane: Lane,
    rows: &[Laid<'_>],
    priorities: &[String],
    after: Option<&str>,
    limit: usize,
) -> Result<Window> {
    let mark = marked(column, lane);
    let from = after.map(|after| place_of(after, &mark)).transpose()?;
    let order = order(lane);
    let placed = in_order(lane, rows, priorities);
    let start =
        from.map_or(0, |from| placed.partition_point(|(_, one)| order.cmp(one, &from) != Ordering::Greater));
    Ok(taken(&placed, start, limit, &mark))
}

/// At most `limit` of `rows` (a column's) in `lane` from the `at`th on:
/// a page of a column read by its number, which a reader paging through it
/// asks for directly rather than walking every page before it.
pub fn window_at(
    column: &str,
    lane: Lane,
    rows: &[Laid<'_>],
    priorities: &[String],
    at: usize,
    limit: usize,
) -> Window {
    let placed = in_order(lane, rows, priorities);
    taken(&placed, at.min(placed.len()), limit, &marked(column, lane))
}

/// Each row by where it was among those handed in, with its place, in the column's order.
fn in_order(lane: Lane, rows: &[Laid<'_>], priorities: &[String]) -> Vec<(usize, Place)> {
    let order = order(lane);
    let mut placed: Vec<(usize, Place)> =
        rows.iter().enumerate().map(|(at, row)| (at, place(lane, row, priorities))).collect();
    placed.sort_by(|(_, one), (_, two)| order.cmp(one, two));
    placed
}

/// At most `limit` of the rows in order from `start`, and where to read on from where there are more.
fn taken(placed: &[(usize, Place)], start: usize, limit: usize, mark: &str) -> Window {
    let end = (start + limit).min(placed.len());
    let taken = &placed[start..end];
    let after = (end < placed.len()).then(|| taken.last().map(|(_, place)| cursor(mark, place))).flatten();
    Window { rows: taken.iter().map(|(at, _)| *at).collect(), after }
}
