//! What a behaviour's step did to a record, and who a row it wrote is
//! credited to.
//!
//! A step's change is said as the behaviour's, never as whoever applied
//! it ([`Through`], [`told`]). A row a step writes for a pipeline, or into
//! a table people do not write (`by_hand: false`), is the factory's own
//! doing besides: its event says what it was written for (`credit`), and
//! the row is stamped as made and last edited by the factory for that
//! (`kernel::worded::credited`, `system:Build times`), which the client
//! says as the factory's bot (`conductor · Build times`). Whoever applied
//! the pipeline is kept where it was set up, in the pipeline's own
//! history, and is not said to have written a row they never wrote. An
//! agent that decided a step's change is credited with it, as its history
//! says (`kernel::worded::as_called`), and no row is credited to a person
//! the factory acted for.
//!
//! A table a pipeline fills keeps of each row's history what the pipeline
//! did and what people do on a row besides ([`HISTORY`]): its rows are
//! read and talked about, never written, by hand.

use kernel::{Principal, Source};
use serde_json::{Value, json};

use crate::Collection;

/// A change a behaviour's step made, and not a person or an agent asking
/// for it: which behaviour, and where in which run. Whose authority it was
/// made with is still whoever applied the behaviour; this is what did it,
/// so that a card's history does not say a person moved a card they never
/// touched.
#[derive(Clone, Debug, Default)]
pub struct Through {
    pub behaviour: String,
    pub source: Source,
    /// The agent whose work it was done from (`agent:<name>`), where the
    /// behaviour was handed that and knew it from what is written: the
    /// architect whose plan a card was added from. It is said, and gives
    /// nobody anything.
    pub wrote: Option<String>,
    /// The agent whose decision it was (`agent:<name>`), where the
    /// behaviour did what an agent decided: a rung of a project's chain.
    /// It is said, and gives nobody anything.
    pub decided: Option<String>,
    /// How many times the card had been moved when the step that moves it
    /// looked at it: where it has been moved since, it is left where it
    /// is and nothing is said. So a step that is kept, done again after a
    /// stop, does not take back a card another stage has taken since.
    pub had: Option<u64>,
    /// Which of the things done under its step's name in its run did it
    /// (`runner::ActionCx::doing`): said with what a step adds or says
    /// on a record, which the step looks for by it where it is done
    /// again after a stop (`studio::left`). Nothing for no step's doing.
    pub doing: Option<String>,
    /// It sends a card back for something other than a verdict on its
    /// work, which whatever counts how often a card was sent back leaves
    /// out: said with the move.
    pub uncounted: bool,
    /// What the step wrote a row for, where it says: the pipeline it
    /// fills a table for (`Build times`). It is said, and gives nobody
    /// anything.
    pub credit: Option<String>,
    /// The stage whose list the step went through to its end before it moves
    /// the card on, as the step says it: taken only of a blueprint the board
    /// was told goes through a stage's list (`studio`'s `lists_gone_through_by`),
    /// and then it passes that stage's guards. Nothing for any other move.
    pub listed: Option<String>,
    /// The commit the card's work is at as the step that went through its
    /// stage's list hands it on, said with the move for whatever checks
    /// what passed is what went on (`std/ready`). Nothing for any other move.
    pub commit: Option<String>,
}

/// Where an event about a record comes from, and what it says did it.
pub fn told(by: &Principal, through: Option<&Through>, mut data: Value) -> (Source, Value) {
    match through {
        Some(through) => {
            data["through"] = json!(through.behaviour);
            if let Some(wrote) = &through.wrote {
                data["wrote"] = json!(wrote);
            }
            if let Some(decided) = &through.decided {
                data["decided"] = json!(decided);
            }
            (through.source.clone(), data)
        }
        None => (Source::actor(by.actor()), data),
    }
}

/// The same, of a change to a card, which says who made it (`by`): the
/// key, where somebody made it with a key they were given (`said`) and no
/// behaviour's step did; whoever a step acts for, where one did.
pub fn told_as(
    by: &Principal,
    through: Option<&Through>,
    said: Option<&str>,
    mut data: Value,
) -> (Source, Value) {
    match (through, said) {
        (None, Some(said)) => {
            data["by"] = json!(said);
            (Source::actor(said), data)
        }
        _ => {
            data["by"] = json!(by.actor());
            told(by, through, data)
        }
    }
}

/// What a row of `table` a step wrote is credited to beside the factory:
/// what the step said it wrote it for, else, of a table people do not
/// write, the behaviour by its name. Nothing for a row nobody's step
/// wrote, one an agent decided, or one a behaviour wrote into a table
/// people write, which goes on being whoever's authority it was written
/// with.
pub fn credit(table: &Collection, through: Option<&Through>) -> Option<String> {
    let through = through.filter(|through| through.decided.is_none())?;
    let named = through.credit.as_deref().map(str::trim).filter(|credit| !credit.is_empty());
    let kept = (!table.shown.written_by_hand())
        .then_some(through.behaviour.as_str())
        .filter(|name| !name.is_empty());
    named.or(kept).map(str::to_string)
}

/// [`told`] of a row of `table`, with what it is credited to where it is
/// the factory's own doing ([`credit`]), and held to whoever may read the
/// table.
pub fn said_of(
    table: &Collection,
    by: &Principal,
    through: Option<&Through>,
    data: Value,
) -> (Source, Value) {
    let (source, mut data) = told(by, through, data);
    if let Some(credit) = credit(table, through) {
        data[kernel::worded::CREDIT] = json!(credit);
    }
    (source.taking(table.reads.as_deref()), data)
}

/// What a table a pipeline fills (`std/fill`, smart connect) keeps of each
/// row's history, in these words: what the pipeline wrote, and what
/// people do on a row besides: something said on it, a file attached to
/// it or taken away. A table of a project's own made from the side panel
/// keeps the same. One such a pipeline made before kept only the first
/// three, and one made from the side panel none, and each is given what
/// it lacks as the daemon starts (`setup::grown`).
pub const HISTORY: [(&str, &str); 7] = [
    ("record.created", "{actor} added it"),
    ("record.updated", "{actor} {changes}"),
    ("record.removed", "{actor} removed it"),
    ("record.commented", "{actor} said: {body}"),
    ("record.attached", "{actor} attached {name}"),
    ("record.attached.restored", "{actor} gave {name} back from the Trash"),
    ("record.detached", "{actor} took away {name}[, moving it to {into}]"),
];

/// [`HISTORY`], as `collection.ensure` takes a table's `history`.
pub fn history() -> Value {
    Value::Object(HISTORY.iter().map(|(topic, said)| (topic.to_string(), json!(said))).collect())
}

/// The behaviours whose tables keep [`HISTORY`]: what fills one from what
/// is said (`std/fill`), smart connect (`std/connect`), and a table of a
/// project's own made from the side panel (`std/table`).
pub const KEEPING: [&str; 3] = ["std/fill", "std/connect", "std/table"];
