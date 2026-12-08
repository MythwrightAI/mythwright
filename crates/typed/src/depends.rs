//! A table's dependencies, as Notion has them: a row may be blocked by
//! other rows of its table, and the rows it blocks say so back.
//!
//! They are two relations of a table to itself, each the other's reverse
//! (`reverse`, as a behaviour writes it): what one row names in one, each
//! row it names names it back in the other, and the daemon keeps the two in
//! step, in the write that changes either (`studio::depended`). The one that
//! says what a row waits on (`depends`) is the dependency: a row it names
//! that is not done blocks it, and a ring of rows that would each wait on the
//! next is refused ([`ring`]). A board's are a card's `after` (**Waits on**)
//! and `blocking` (**Blocking**); any other table is given its own when
//! somebody turns them on ([`turned_on`]: **Blocked by** and **Blocking**).
//!
//! Whether a card that is blocked may be begun (moved to where cards are
//! worked, [`BEGUN`]) is the board's setting, said on its `depends` field
//! (`blocked_start`, [`Start`]): it is somebody's choice, kept when the
//! table is declared again, as a column's chosen label is.
//!
//! Nothing here reads a row: what a row names, whether one is done and
//! what a ring is are handed in.

use kernel::{Error, Result};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::fields::Field;

/// The column a card is begun in, as the fleet takes a card (`std/working`).
pub const BEGUN: &str = "doing";

/// What a column somebody turns dependencies on with is called by: the
/// kind `add_column` is asked for.
pub const KIND: &str = "dependencies";

/// The names and labels of the two fields dependencies are turned on with.
pub const TURNED_ON: [(&str, &str); 2] = [("blocked_by", "Blocked by"), ("blocking", "Blocking")];

/// Whether a card that is blocked may be begun, as the board says.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Start {
    /// It is moved, and says it is blocked: what saying nothing means.
    #[default]
    Allow,
    /// It is moved, and the client asks first: to the daemon, as `Allow`.
    Warn,
    /// It is not moved, and whoever asked is told what it waits on.
    Refuse,
}

impl Start {
    pub const ALL: [Start; 3] = [Start::Allow, Start::Warn, Start::Refuse];

    /// The word it is written as.
    pub const fn word(self) -> &'static str {
        match self {
            Start::Allow => "allow",
            Start::Warn => "warn",
            Start::Refuse => "refuse",
        }
    }

    /// What `said` is, as somebody wrote it; nothing written is the default.
    pub fn read(said: &str) -> Result<Start> {
        let said = said.trim();
        if said.is_empty() {
            return Ok(Start::default());
        }
        Start::ALL
            .into_iter()
            .find(|one| one.word() == said)
            .ok_or_else(|| Error::invalid(Start::wrong(said)))
    }

    /// What `blocked_start` is, said where it is something else.
    pub fn wrong(said: &str) -> String {
        format!(
            "`blocked_start` is what moving a card that waits on cards not yet done to {BEGUN} does: `allow` (it is \
             moved and says it is blocked, the usual), `warn` (the client asks first) or `refuse` (it is not moved); \
             `{}` is none of them",
            said.chars().take(40).collect::<String>()
        )
    }

    /// What a field says of it: nothing, for the default.
    pub fn of(field: &Field) -> Start {
        field.blocked_start.as_deref().and_then(|said| Start::read(said).ok()).unwrap_or_default()
    }
}

/// The column a card that a board frees is taken from where the board has
/// it, and the one it is moved to ([`Freed`]).
pub const FREED_FROM: &str = "backlog";
pub const FREED_TO: &str = "ready";

/// The column of a board with `columns` a card it frees is taken from:
/// Backlog where it has one, else its first (Draft, of a board made with
/// the usual columns); none where it has no Ready to move it to, or Ready
/// is its first.
pub fn freed_from(columns: &[String]) -> Option<&str> {
    if !columns.iter().any(|column| column == FREED_TO) {
        return None;
    }
    let from = columns.iter().find(|column| *column == FREED_FROM).or(columns.first())?;
    (from != FREED_TO).then_some(from.as_str())
}

/// What becomes of a card in Backlog (or the board's first column, where it
/// has none: [`freed_from`]) once the last card it waits on comes
/// to its own board's last column, as the board says on its `depends` field
/// (`freed`): it stays (the usual), or the factory's bot moves it to Ready,
/// within what whoever chose that may do, asked again each time.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Freed {
    /// `stays` or `ready`.
    pub to: String,
    /// Who chose it, as an actor (`user:<id>`).
    pub by: String,
}

impl Freed {
    /// The words it is written as, the usual first.
    pub const WORDS: [&'static str; 2] = ["stays", FREED_TO];

    /// What `said` is, as somebody wrote it; nothing written is `stays`.
    pub fn read(said: &str) -> Result<&'static str> {
        let said = said.trim();
        if said.is_empty() {
            return Ok(Freed::WORDS[0]);
        }
        Freed::WORDS.into_iter().find(|one| *one == said).ok_or_else(|| Error::invalid(Freed::wrong(said)))
    }

    /// What `freed` is, said where it is something else.
    pub fn wrong(said: &str) -> String {
        format!(
            "`freed` is what becomes of a card in {FREED_FROM} once the last card it waits on is done: `stays` \
             (nothing moves it, the usual) or `{FREED_TO}` (the factory's bot moves it there); `{}` is neither",
            said.chars().take(40).collect::<String>()
        )
    }

    /// The choice a field says that moves a card, where it says one.
    pub fn moving(field: &Field) -> Option<&Freed> {
        field.freed.as_ref().filter(|freed| freed.to == FREED_TO)
    }
}

/// A table's dependencies, by its fields' names: the one that says what a
/// row waits on, and its reverse.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pair {
    pub by: String,
    pub blocking: String,
}

/// The table's dependencies, where it has them.
pub fn pair(fields: &[Field]) -> Option<Pair> {
    let by = fields.iter().find(|field| field.depends)?;
    Some(Pair { by: by.name.clone(), blocking: by.reverse.clone()? })
}

/// The fields of a table that have a reverse, each with it: what a write of
/// a row keeps in step.
pub fn reversed(fields: &[Field]) -> Vec<(String, String)> {
    fields.iter().filter_map(|field| Some((field.name.clone(), field.reverse.clone()?))).collect()
}

/// What a field `name` of `kind` says of its reverse and whether it is a
/// dependency, as a behaviour writes it (`reverse: blocking`, `depends:
/// true`); whether the reverse is there is asked of the table whole
/// ([`check`]).
pub fn declared(name: &str, kind: &str, about: &Map<String, Value>) -> Result<(Option<String>, bool)> {
    let reverse = match about.get("reverse") {
        None | Some(Value::Null) => None,
        Some(Value::String(said)) if !said.trim().is_empty() => Some(kernel::text::slug(said)),
        Some(_) => {
            return Err(Error::invalid(format!(
                "the field `{name}` says `reverse`, which is the field of the same table that names each row back, \
                 as in `reverse: blocking`"
            )));
        }
    };
    let depends = about.get("depends").and_then(Value::as_bool).unwrap_or(false);
    if (reverse.is_some() || depends) && kind != "records" {
        return Err(Error::invalid(format!(
            "the field `{name}` is a `{kind}` and says `reverse` or `depends`, which are for rows of its own table \
             named back, a `records`"
        )));
    }
    if depends && reverse.is_none() {
        return Err(Error::invalid(format!(
            "the field `{name}` says `depends` and no `reverse`: a dependency is said back by the rows it names, in \
             the field `reverse` names, as in `reverse: blocking`"
        )));
    }
    Ok((reverse, depends))
}

/// Says what is wrong with the reverses of `table`'s `fields`, if
/// anything: each names records of the table itself, its reverse is a
/// field of the table that names it back, and one of a pair at most is
/// the dependency, of the one pair a table may have.
pub fn check(table: &str, fields: &[Field]) -> Result<()> {
    for field in fields {
        let Some(reverse) = &field.reverse else { continue };
        if field.points_at() != Some(table) {
            return Err(Error::invalid(format!(
                "the field `{}` says `reverse: {reverse}`, and names records of `{}`, not of `{table}`: a field is \
                 named back by rows of its own table alone",
                field.name,
                field.of.first().map_or("nothing", String::as_str)
            )));
        }
        let back = fields.iter().find(|other| &other.name == reverse);
        if back.is_none_or(|back| {
            back.reverse.as_deref() != Some(field.name.as_str()) || back.name == field.name
        }) {
            return Err(Error::invalid(format!(
                "the field `{}` says `reverse: {reverse}`, and `{table}` has no other field `{reverse}` that says \
                 `reverse: {}` back: declare the two together",
                field.name, field.name
            )));
        }
        if back.is_some_and(|back| back.depends && field.depends) {
            return Err(Error::invalid(format!(
                "`{}` and `{reverse}` both say `depends`: one says what a row waits on, and the other what waits on it",
                field.name
            )));
        }
    }
    if fields.iter().filter(|field| field.depends).count() > 1 {
        return Err(Error::invalid(format!(
            "`{table}` says `depends` of more than one field: a table has one set of dependencies"
        )));
    }
    Ok(())
}

/// The two fields dependencies are turned on with, named so that neither
/// is a name `taken` holds already: what a row waits on, and its reverse.
pub fn turned_on(table: &str, taken: &[&str]) -> [Field; 2] {
    let free = |name: &str| kernel::added::free(name, taken);
    let (by, blocking) = (free(TURNED_ON[0].0), free(TURNED_ON[1].0));
    let field = |name: &str, label: &str, reverse: &str, depends: bool| Field {
        added: true,
        reverse: Some(reverse.to_string()),
        depends,
        label_chosen: Some(label.to_string()),
        ..Field::plain(name.to_string(), "records".into(), vec![table.to_string()])
    };
    [field(&by, TURNED_ON[0].1, &blocking, true), field(&blocking, TURNED_ON[1].1, &by, false)]
}

/// What a row's list of ids came to: those it names now that it did not,
/// and those it named and does not, each once, in the order given.
pub fn changed(before: &[String], after: &[String]) -> (Vec<String>, Vec<String>) {
    let mut added: Vec<String> = Vec::new();
    for id in after.iter().filter(|id| !before.contains(id)) {
        if !added.contains(id) {
            added.push(id.clone());
        }
    }
    let mut taken: Vec<String> = Vec::new();
    for id in before.iter().filter(|id| !after.contains(id)) {
        if !taken.contains(id) {
            taken.push(id.clone());
        }
    }
    (added, taken)
}

/// `list` with `id` in it or not, as `named` says: added at the end, or
/// taken out wherever it is; the same list where it is so already.
pub fn kept(list: &[String], id: &str, named: bool) -> Vec<String> {
    let mut list: Vec<String> = list.to_vec();
    match named {
        true if !list.iter().any(|one| one == id) => list.push(id.to_string()),
        false => list.retain(|one| one != id),
        true => {}
    }
    list
}

/// The ring of rows that would each wait on the next, from `from` back to
/// it, where following what each waits on (`next`) from `from` comes back
/// to `from`: `[a, b, c, a]`. Nothing where it does not. Each row is
/// followed once, so a table read by `next` as it is now is walked once
/// however its rows are tied.
pub fn ring(from: &str, mut next: impl FnMut(&str) -> Vec<String>) -> Option<Vec<String>> {
    let mut seen: Vec<String> = Vec::new();
    // Each row walked, with the path to it from `from`.
    let mut ahead: Vec<Vec<String>> = vec![vec![from.to_string()]];
    while let Some(path) = ahead.pop() {
        let at = path.last().cloned().unwrap_or_default();
        for one in next(&at) {
            let mut further = path.clone();
            further.push(one.clone());
            if one == from {
                return Some(further);
            }
            if !seen.contains(&one) {
                seen.push(one);
                ahead.push(further);
            }
        }
    }
    None
}

/// Why a change that would close `ring` is refused, `called` being what
/// each row is called.
pub fn ring_said(ring: &[String], called: impl Fn(&str) -> String) -> String {
    let first = ring.first().map(String::as_str).unwrap_or_default();
    let around: Vec<String> = ring.iter().map(|id| called(id)).collect();
    format!(
        "{first} cannot wait on what waits on it: {} ({}), and they would each wait on the next for ever. Leave one \
         of them out of what it waits on instead",
        around.join(" waits on "),
        ring.join(" → ")
    )
}

/// Why a card that waits on `blockers` (each its id and what it is called)
/// is not begun, where the board refuses it.
pub fn refused(card: &str, blockers: &[(String, String)]) -> String {
    let named: Vec<String> = blockers.iter().map(said).collect();
    format!(
        "{card} waits on {}, not done yet, and this board does not begin a card that is blocked: finish {} first, \
         or take {} out of what {card} waits on",
        named.join(", "),
        if blockers.len() == 1 { "it" } else { "them" },
        if blockers.len() == 1 { "it" } else { "them" },
    )
}

/// A blocker as it is said: `id (title)`, or its words alone where it has no id to say (a card of another
/// board, which whoever reads this may not read: card 1119).
fn said((id, title): &(String, String)) -> String {
    if id.is_empty() { title.clone() } else { format!("{id} ({title})") }
}

/// What an allowed move of a blocked card says it waits on, in its history.
pub fn waits_said(blockers: &[(String, String)]) -> String {
    blockers.iter().map(said).collect::<Vec<_>>().join(", ")
}

/// What a card of another board is said as where whoever reads it may not
/// read that board: nothing of it, not its id, its project or its title
/// (card 1119). A history is one text for every reader, so it says every
/// card of another board so.
pub const ELSEWHERE: &str = "a card of another board";

/// What an event of a change carries a card of another board as, in its
/// `was` and `now`, followed by a number: the same card the same in both,
/// so that what came and went is still told apart.
const CARRIED: &str = "elsewhere:";

/// Whether `id` is a card of the board of `project`: its own id, which
/// names its project, and never one of another board's.
pub fn ours(project: &str, id: &str) -> bool {
    windowed::is_record_id(project, crate::BOARD, id)
}

/// Whether `id` is what an event carries a card of another board as.
pub fn carried_elsewhere(id: &str) -> bool {
    id.starts_with(CARRIED)
}

/// `was` and `now` of an event of a change of a card of `project`'s board,
/// with every card of another board that `fields` name said only as
/// `elsewhere:<n>`: whoever hears it may not read that board (card 1119).
pub fn unnamed(project: &str, fields: &[&str], was: &mut Map<String, Value>, now: &mut Map<String, Value>) {
    let mut numbered: Vec<String> = Vec::new();
    for held in [was, now] {
        for field in fields {
            let Some(Value::Array(ids)) = held.get_mut(*field) else { continue };
            for id in ids.iter_mut() {
                let Some(theirs) = id.as_str().filter(|one| !ours(project, one)).map(str::to_string) else {
                    continue;
                };
                let at = numbered.iter().position(|one| *one == theirs).unwrap_or_else(|| {
                    numbered.push(theirs);
                    numbered.len() - 1
                });
                *id = Value::String(format!("{CARRIED}{}", at + 1));
            }
        }
    }
}
