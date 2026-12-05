//! What every row of every table has that nobody writes: when it was
//! made and by whom, and when it was last edited and by whom, as Notion
//! gives every database its Created time, Created by, Last edited time and
//! Last edited by. Each is a column of the row the factory keeps in the
//! write of what made or last changed it (`windowed::Record`), so a table
//! read a window at a time is sorted and held to them in the database as
//! by any field; a view shows each where it says so (`stamps`), as it
//! shows a field.

/// One of them: what it is called wherever a view or a reading names it,
/// the kind of thing it holds (`time`, a moment in milliseconds, or
/// `actor`, somebody as an event names them), and how it is headed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stamp {
    pub name: &'static str,
    pub kind: &'static str,
    pub heading: &'static str,
}

/// The four, in the order they are offered.
pub const STAMPED: &[Stamp] = &[
    Stamp { name: "created", kind: "time", heading: "Created" },
    Stamp { name: "created_by", kind: "actor", heading: "Created by" },
    Stamp { name: "edited", kind: "time", heading: "Last edited" },
    Stamp { name: "edited_by", kind: "actor", heading: "Last edited by" },
];

/// Those a new view shows, where whoever makes it says nothing else.
pub const AT_FIRST: &[&str] = &["created", "edited"];

/// The one of them called `name`, where one is.
pub fn of(name: &str) -> Option<&'static Stamp> {
    STAMPED.iter().find(|stamp| stamp.name == name)
}

/// What a view held to somebody in one of them says for whoever reads it.
pub const ME: &str = "me";

/// What a view held to a time of one of them says, each with how far back
/// it reaches: a row is shown where it was made or last edited since. The
/// last 90 days are what a board's insights are read over beside the week
/// and the month (card 946).
pub const SINCE: &[(&str, i64)] = &[
    ("hour", 3_600_000),
    ("day", 86_400_000),
    ("week", 7 * 86_400_000),
    ("month", 30 * 86_400_000),
    ("quarter", 90 * 86_400_000),
];

/// How far back what a view is held to in a time reaches: the furthest of
/// the words it says, or nothing where it says none of them.
pub fn reach(words: &[String]) -> Option<i64> {
    words.iter().filter_map(|word| SINCE.iter().find(|(one, _)| one == word).map(|(_, back)| *back)).max()
}

/// Why a record's `stamp` is not written by whoever writes the record.
pub fn refused(stamp: &Stamp, table: &str) -> String {
    let (what, then) = match stamp.name {
        "created" => ("when a record of", " was made"),
        "created_by" => ("who made a record of", ""),
        "edited" => ("when a record of", " was last edited"),
        _ => ("who last edited a record of", ""),
    };
    format!(
        "`{}` is {what} `{table}`{then}, which the factory keeps as the record is written and nobody gives a value: leave it out",
        stamp.name
    )
}
