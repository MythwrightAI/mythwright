//! Models: the records this program itself reads, field by field.
//!
//! What a collection's records are made of is whatever its behaviour
//! declares, and nearly all of it is kept, checked and handed on without
//! anything here knowing what it means. A few records are different: the
//! board moves a card by its `status`, and reads and writes the rest of a
//! card by name. Code that reads a field by its name is right only while
//! the field is there and is what the code takes it to be, and a behaviour
//! is a text that can be written, or changed, long after this was built.
//!
//! A model is that understanding written once: the fields, and beside
//! them the struct the code reads them through. The compiler holds the
//! code to the struct, a test holds the struct to the description, and a
//! collection is held to the description when its behaviour is applied:
//! one that says it is a model's (`model: card`) may write the model's
//! fields out, and must then say of each what the model says. What it
//! leaves out that a record can do without is there all the same, so that
//! a field this program learns to keep is on every such collection there
//! already is, with nothing applied again.
//!
//! There is a model only where code here reads fields by name. Anything
//! else a behaviour declares is its own, and needs none.

use kernel::{Error, Result};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Map, Value};

use crate::fields::Field;
pub use crate::topicrow::Topic;
pub use crate::tried::TRY;
pub mod contest;

/// One field as a model has it. What a choice can be is not the model's
/// to say: a board's columns are its behaviour's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Has {
    pub name: &'static str,
    /// One of `fields::KINDS`.
    pub kind: &'static str,
    pub required: bool,
    /// Kept by the program for itself: it is no line of a record's
    /// history when it changes, and no column or cell that is shown.
    pub own: bool,
}

impl Has {
    /// The field as a collection declares it, with what can be chosen
    /// where it is a choice.
    pub fn field(&self, of: Vec<String>) -> Field {
        Field {
            required: self.required,
            quiet: self.own,
            hidden: self.own,
            ..Field::plain(self.name.into(), self.kind.into(), of)
        }
    }

    /// Whether a collection can be given the field without being told
    /// anything more: a choice needs what can be chosen, a record the
    /// collection it names, and those only a behaviour says.
    fn stands_alone(&self) -> bool {
        !matches!(self.kind, "choice" | "record" | "records")
    }
}

/// How a field is spoken of when two descriptions of it differ.
fn said(kind: &str, required: bool) -> String {
    format!("a `{kind}` that {}", if required { "is needed" } else { "may be left empty" })
}

#[derive(Clone, Copy, Debug)]
pub struct Model {
    pub name: &'static str,
    pub fields: &'static [Has],
    /// The collection that is one of these whether or not its behaviour
    /// says so: the code that reads the model reads that collection, as it
    /// did before a behaviour could say.
    pub home: Option<&'static str>,
    /// What writes the fields it keeps for itself (`own`), for whoever is
    /// refused one at a door that writes any record.
    pub doors: &'static str,
    /// The fields that are set on a record only where it is to differ from
    /// what applies otherwise (a card's own settings): given where a
    /// collection leaves them out, they are no column of a view to begin
    /// with, as a collection that declares them says of them too.
    pub aside: &'static [&'static str],
    /// What a value of one of its fields may be beyond what the field's
    /// kind takes, asked of the record as a change leaves it and the
    /// field's name, at every door that writes a record
    /// ([`values_refused`]); none where the kind says all.
    pub fits: Option<Fits>,
    /// The field whose being set holds its record: no door writes or
    /// removes a record that has it, only the model's own keeper (a part's
    /// row of the topics table, card 905): [`held_by`].
    pub holds: Option<&'static str>,
}

/// What says whether a field of a record (its name), as the record holds
/// it once changed, is what its model allows: a sentence of what it may be
/// where it is not.
pub type Fits = fn(&Map<String, Value>, &str) -> std::result::Result<(), String>;

/// What a card is: the fields `Card` reads, in the order they are shown.
pub const CARD: Model = Model {
    name: "card",
    fields: &[
        Has { name: "title", kind: "text", required: true, own: false },
        Has { name: "body", kind: "text", required: false, own: false },
        Has { name: "status", kind: "choice", required: true, own: false },
        Has { name: "assignee", kind: "actor", required: false, own: false },
        Has { name: "labels", kind: "list", required: false, own: false },
        Has { name: "due", kind: "date", required: false, own: false },
        // How it came to be where it is ([`Moved`]).
        Has { name: MOVED, kind: "list", required: false, own: true },
        // What was pressed on it of what its column offers
        // (`kernel::pressed::Pressed`), written by the board alone.
        Has { name: PRESSED, kind: "list", required: false, own: true },
        // What it was last sent back with, and how many more rounds than
        // its stage allows it was given (`kernel::cards::sending`),
        // written with a move by the board alone.
        Has { name: SENT, kind: "text", required: false, own: true },
        Has { name: GIVEN, kind: "number", required: false, own: true },
        // How it is reviewed where that is not as its column says: its
        // own review policy, a field at a time, over the stage's row
        // (`deciding::policy`). Unsaid (empty, or 0) is the column's.
        Has { name: "seats", kind: "number", required: false, own: false },
        Has { name: "needed", kind: "number", required: false, own: false },
        Has { name: "picks", kind: "text", required: false, own: false },
        Has { name: "seating", kind: "text", required: false, own: false },
        Has { name: "decides", kind: "text", required: false, own: false },
        // Where what its worker asks or reports for a person goes, where
        // that is not as its column says, a field at a time, over the
        // stage's row (`deciding::asks`). Unsaid (empty) is the column's.
        Has { name: "asks_first", kind: "text", required: false, own: false },
        Has { name: "asks_wait", kind: "text", required: false, own: false },
        Has { name: "asks_then", kind: "text", required: false, own: false },
        Has { name: "asks_lead", kind: "text", required: false, own: false },
        // Where its change can be tried: a web address, and what to call it
        // (`crate::tried`).
        Has { name: TRY, kind: "text", required: false, own: false },
        // Who is on it beyond who has it, and what each is to do on it
        // (`kernel::members`), written through its Members alone.
        Has { name: MEMBERS, kind: "list", required: false, own: true },
    ],
    home: Some("board"),
    doors: "the board, as a card is moved and pressed and as its Members are set (`board members`)",
    aside: &ASIDE,
    fits: Some(crate::tried::fits),
    holds: None,
};

/// The field of a card that says how it came to be where it is.
pub const MOVED: &str = "moved";

/// The field of a card that says who is on it and what each is to do
/// there, a line a member (`kernel::members`).
pub const MEMBERS: &str = "members";

/// The field of a card that keeps what was pressed on it.
pub const PRESSED: &str = "pressed";

/// The fields of a card that keep what it was last sent back with, and
/// how many more rounds than its stage allows it was given.
pub const SENT: &str = "sent";
pub const GIVEN: &str = "given";

/// The fields of a card that are its own review policy, which whoever may
/// change the card sets by name, as any field its board keeps.
pub const POLICY: [&str; 5] = ["seats", "needed", "picks", "seating", "decides"];

/// The fields of a card that say where what its worker asks or reports
/// for a person goes, over its column's (`deciding::asks`), which whoever
/// may change the card sets by name.
pub const ASKS: [&str; 4] = ["asks_first", "asks_wait", "asks_then", "asks_lead"];

/// The fields of a card that are no column of a view to begin with: where what its worker asks goes, and where it
/// can be tried, which its form and what asks about it show.
const ASIDE: [&str; 5] = ["asks_first", "asks_wait", "asks_then", "asks_lead", TRY];

/// Whether a field of a card's model is set by its name, as any field its board keeps beyond a card's own is: its
/// own review policy, where what its worker asks goes, and where it can be tried.
pub fn set_by_name(name: &str) -> bool {
    POLICY.contains(&name) || ASKS.contains(&name) || name == TRY
}

/// What can be pressed on a card in a column (`kernel::pressed::Action`
/// reads a row of one): a table that says it is one of these, and sits
/// beside a board, offers its rows on that board's cards, and the board
/// asks them who may press and what holds a card where it is.
pub const ACTION: Model = Model {
    name: "action",
    fields: &[
        Has { name: "title", kind: "text", required: true, own: false },
        Has { name: "name", kind: "text", required: false, own: false },
        Has { name: "column", kind: "text", required: false, own: false },
        Has { name: "who", kind: "choice", required: false, own: false },
        Has { name: "scope", kind: "text", required: false, own: false },
        Has { name: "holds", kind: "flag", required: false, own: false },
        Has { name: "again", kind: "flag", required: false, own: false },
        Has { name: "says", kind: "text", required: false, own: false },
    ],
    home: None,
    doors: "nothing",
    aside: &[],
    fits: None,
    holds: None,
};

/// What a topic is (`kernel::topics`): a forum's topic, a row of the
/// factory's own table of them, and a page of a wiki. Where it is, the
/// page it is under and who follows it, the keeper of topics writes
/// through its own doors, and nothing else does.
pub const TOPIC: Model = Model {
    name: kernel::topics::MODEL,
    fields: &[
        Has { name: "title", kind: "text", required: true, own: false },
        Has { name: "body", kind: "document", required: false, own: false },
        Has { name: "summary", kind: "document", required: false, own: false },
        Has { name: "status", kind: "choice", required: false, own: false },
        Has { name: "workspace", kind: "text", required: false, own: true },
        Has { name: "project", kind: "text", required: false, own: true },
        Has { name: "followers", kind: "list", required: false, own: true },
        Has { name: "answer", kind: "text", required: false, own: false },
        // The page it is under, by its id; nothing for a wiki.
        Has { name: kernel::topics::PARENT, kind: "text", required: false, own: true },
        // The kind of part it is the row of (`crate::parts`), set by the keeper alone and holding the row:
        // nothing but the keeper writes or removes such a row (card 905, B3).
        Has { name: kernel::topics::HOME, kind: "text", required: false, own: true },
        // That its block was taken out of the body of the page it is under, and by whom (card 905, B1): the keeper's.
        Has { name: kernel::topics::UNPLACED, kind: "text", required: false, own: true },
        // What stands before its title wherever it is named (`kernel::topics::icon_said`).
        Has { name: kernel::topics::ICON, kind: "text", required: false, own: false },
        // The wide picture across the top of its page, and how far down it its band shows (`kernel::topics::cover`).
        Has { name: kernel::topics::COVER, kind: "text", required: false, own: false },
        Has { name: kernel::topics::COVER_POSITION, kind: "number", required: false, own: false },
        // How its page is drawn where a project's site shows it (`kernel::topics::page`).
        Has { name: kernel::topics::page::TEMPLATE, kind: "text", required: false, own: false },
        Has { name: kernel::topics::page::WIDTH, kind: "text", required: false, own: false },
        Has { name: kernel::topics::page::HERO, kind: "text", required: false, own: false },
        Has { name: kernel::topics::page::BACKGROUNDS, kind: "text", required: false, own: false },
        // Whether it is drawn as a web page in the factory: its Web page switch (card 1221).
        Has { name: kernel::topics::page::WEB, kind: "flag", required: false, own: false },
        // Its colour scheme, typeface and text size, tokens of its design library (card 1221, This page).
        Has { name: kernel::topics::page::SCHEME, kind: "text", required: false, own: false },
        Has { name: kernel::topics::page::TYPEFACE, kind: "text", required: false, own: false },
        Has { name: kernel::topics::page::TEXT, kind: "text", required: false, own: false },
        // The moving pictures agents made of its passages and sections (`kernel::topics::visual`), written by its keeper alone.
        Has { name: kernel::topics::visual::VISUALS, kind: "list", required: false, own: true },
        // Whether it has a discussion: replies, an answer, a status, followers (`kernel::topics::discussion_of`).
        Has { name: kernel::topics::DISCUSSION, kind: "flag", required: false, own: false },
        // The page it is a branch of, and its name (`kernel::topics::branch`, card 1221 P7): the keeper's alone.
        Has { name: kernel::topics::branch::OF, kind: "text", required: false, own: true },
        Has { name: kernel::topics::branch::NAME, kind: "text", required: false, own: true },
        // The projects' libraries placed under it among the pages, each and where it stands (`kernel::topics::libraries`,
        // card 1474): the keeper's alone.
        Has { name: kernel::topics::libraries::LIBRARIES, kind: "list", required: false, own: true },
    ],
    home: None,
    doors: "the page's own commands (New page, Move to… and Follow in the Pages panel and on its page, \
            `page make --under`, `page move`, `page follow` and `page branch`; `page.make` in a blueprint)",
    // Its icon is drawn before its title and its cover over them, and neither is a column of the table's views
    // to begin with.
    aside: &[
        kernel::topics::ICON,
        kernel::topics::COVER,
        kernel::topics::COVER_POSITION,
        kernel::topics::page::TEMPLATE,
        kernel::topics::page::WIDTH,
        kernel::topics::page::HERO,
        kernel::topics::page::BACKGROUNDS,
        kernel::topics::page::WEB,
        kernel::topics::page::SCHEME,
        kernel::topics::page::TYPEFACE,
        kernel::topics::page::TEXT,
        kernel::topics::visual::VISUALS,
        kernel::topics::DISCUSSION,
        kernel::topics::UNPLACED,
        kernel::topics::branch::OF,
        kernel::topics::branch::NAME,
        kernel::topics::libraries::LIBRARIES,
    ],
    // A cover is one of its kinds, its position a number from 0 to 100, and its page settings what they may be.
    fits: Some(crate::parts::fits),
    holds: Some(kernel::topics::HOME),
};

/// What a request saved to be sent again is: a request of the factory's
/// own API, or of an address outside it, with its method, path, query,
/// headers and body, each of which may say `{{name}}` of an environment,
/// who it is sent as, the folder it is kept in and what is checked of
/// each answer (`requests::checks`). The answers it was given are rows of `responses`, each
/// naming it; the newest of them are listed on it by the keeper of saved
/// requests alone (`answers`).
pub const REQUEST: Model = Model {
    name: "request",
    fields: &[
        Has { name: "title", kind: "text", required: true, own: false },
        Has { name: "method", kind: "text", required: true, own: false },
        Has { name: "path", kind: "text", required: true, own: false },
        Has { name: "query", kind: "text", required: false, own: false },
        Has { name: "headers", kind: "text", required: false, own: false },
        Has { name: "body", kind: "text", required: false, own: false },
        Has { name: "as", kind: "text", required: false, own: false },
        Has { name: "folder", kind: "text", required: false, own: false },
        Has { name: "notes", kind: "text", required: false, own: false },
        Has { name: "environment", kind: "text", required: false, own: false },
        Has { name: "checks", kind: "text", required: false, own: false },
        Has { name: "answers", kind: "list", required: false, own: true },
    ],
    home: None,
    doors: "sending it (Send on a saved request in Try, `api run`)",
    aside: &[],
    fits: None,
    holds: None,
};

/// What one answer to a saved request is, as it was sent and kept: its
/// status, how long it took, how large it was and its body up to what is
/// kept, with what was sent written with each secret as its name, and
/// what came of each of the request's checks, a line each, and whether
/// every one held (neither, where it checked nothing).
pub const RESPONSE: Model = Model {
    name: "response",
    fields: &[
        Has { name: "title", kind: "text", required: true, own: false },
        Has { name: "request", kind: "record", required: false, own: false },
        Has { name: "status", kind: "number", required: false, own: false },
        Has { name: "ms", kind: "number", required: false, own: false },
        Has { name: "size", kind: "number", required: false, own: false },
        Has { name: "body", kind: "text", required: false, own: false },
        Has { name: "cut", kind: "flag", required: false, own: false },
        Has { name: "kind", kind: "text", required: false, own: false },
        Has { name: "sent", kind: "text", required: false, own: false },
        Has { name: "as", kind: "text", required: false, own: false },
        Has { name: "environment", kind: "text", required: false, own: false },
        Has { name: "checks", kind: "list", required: false, own: false },
        Has { name: "passed", kind: "flag", required: false, own: false },
    ],
    home: None,
    doors: "nothing",
    aside: &[],
    fits: None,
    holds: None,
};

/// What a project's setting of visuals picked as its pages are written is (`kernel::topics::visual::TABLE`): the one
/// row the keeper of topics reads before a writer is asked for passages, and `std/visualise` reads after, checked
/// at every door that writes it (a cell, a settings file, `page visuals`).
pub const PAGE_VISUALS: Model = Model {
    name: kernel::topics::visual::MODEL,
    fields: &[
        Has { name: "title", kind: "text", required: true, own: false },
        Has { name: "on", kind: "flag", required: false, own: false },
        Has { name: "most", kind: "number", required: false, own: false },
    ],
    home: None,
    doors: "nothing",
    aside: &[],
    // Whether it is on, and how many at most, from 0 to `MOST_WRITTEN`.
    fits: Some(kernel::topics::visual::fits),
    holds: None,
};

/// What a project's setting of what its commands are shown is (`kernel::fenced::TABLE`): the one row the factory reads
/// as a step's command is started (`setup::shown`), checked at every door that writes it.
pub const COMMAND_WALL: Model = Model {
    name: kernel::fenced::MODEL,
    fields: &[
        Has { name: "title", kind: "text", required: true, own: false },
        Has { name: "wall", kind: "choice", required: false, own: false },
        Has { name: kernel::fenced::WALL_BY, kind: "text", required: false, own: false },
        Has { name: "toolchains", kind: "flag", required: false, own: false },
        Has { name: "reads", kind: "list", required: false, own: false },
        Has { name: "changes", kind: "list", required: false, own: false },
    ],
    home: None,
    doors: "nothing",
    aside: &[],
    // Each folder written from the top or from `~`, none that climbs.
    fits: Some(kernel::fenced::fits),
    holds: None,
};

/// How long a project keeps its runs whole, and when it packs them (`crate::runs_kept::TABLE`): the one row its
/// conductor's nightly process is applied with (`conducting`), checked at every door that writes it (a cell, a
/// settings file, `/api/projects/<project>/runs-whole`).
pub const RUNS_KEPT: Model = Model {
    name: crate::runs_kept::MODEL,
    fields: &[
        Has { name: "title", kind: "text", required: true, own: false },
        Has { name: "whole_days", kind: "number", required: false, own: false },
        Has { name: "always", kind: "flag", required: false, own: false },
        Has { name: "at", kind: "text", required: false, own: false },
        Has { name: "within", kind: "number", required: false, own: false },
        Has { name: "deleted_days", kind: "number", required: false, own: false },
        Has { name: "never_deleted", kind: "flag", required: false, own: false },
        Has { name: crate::runs_kept::DELETED_BY, kind: "text", required: false, own: false },
    ],
    home: None,
    doors: "nothing",
    aside: &[],
    fits: Some(crate::runs_kept::fits),
    holds: None,
};

/// How a project runs its work (`crate::run_mode::TABLE`, card 1426): the one row a guided process reads at each gate
/// and whatever begins one reads first, checked at every door that writes it (a cell, a settings file, `project
/// mode`).
pub const RUN_MODE: Model = Model {
    name: crate::run_mode::MODEL,
    fields: &[
        Has { name: "title", kind: "text", required: true, own: false },
        Has { name: "mode", kind: "choice", required: false, own: false },
    ],
    home: None,
    doors: "nothing",
    aside: &[],
    fits: Some(crate::run_mode::fits),
    holds: None,
};

/// What an automation of a table is (`crate::automations`): the table, when it acts and on which rows, and what is
/// done, read in the write of every row of that table and checked at every door that writes one.
pub const AUTOMATION: Model = Model {
    name: crate::automations::MODEL,
    fields: &[
        Has { name: "title", kind: "text", required: true, own: false },
        Has { name: crate::automations::ON_TABLE, kind: "text", required: true, own: false },
        Has { name: crate::automations::WHEN, kind: "choice", required: false, own: false },
        Has { name: crate::automations::IF, kind: "text", required: false, own: false },
        Has { name: crate::automations::THEN, kind: "text", required: true, own: false },
        Has { name: crate::automations::ON, kind: "flag", required: false, own: false },
        Has { name: crate::automations::LIMIT, kind: "number", required: false, own: false },
        Has { name: crate::automations::WRITERS[0].0, kind: "text", required: false, own: false },
        Has { name: crate::automations::WRITERS[1].0, kind: "text", required: false, own: false },
        Has { name: crate::automations::WRITERS[2].0, kind: "text", required: false, own: false },
        Has { name: crate::automations::WRITERS[3].0, kind: "text", required: false, own: false },
    ],
    home: None,
    doors: "nothing",
    aside: &[],
    fits: Some(crate::automations::fits),
    holds: None,
};

/// What a pipeline that fills a table is (`crate::contract`): its name, its contract as TOML and whether it is on,
/// read by what runs it and checked at every door that writes one.
pub const FILL: Model = Model {
    name: crate::contract::MODEL,
    fields: &[
        Has { name: "title", kind: "text", required: true, own: false },
        Has { name: crate::contract::CONTRACT, kind: "text", required: true, own: false },
        Has { name: crate::contract::ON, kind: "flag", required: false, own: false },
    ],
    home: None,
    doors: "nothing",
    aside: &[],
    fits: Some(crate::contract::fits),
    holds: None,
};

/// A row that guards a column (`crate::guards`): a row of a project's `segments`, which the board reads at every
/// move to know which columns a card passes only by its stage's list, who else a row lets by, what a card must have
/// written on it to come there, and in what words a move is refused. Safety, not policy: the cells are the row's, and nothing here names a column.
pub const GUARD: Model = Model {
    name: crate::guards::MODEL,
    fields: &[
        Has { name: "title", kind: "text", required: true, own: false },
        Has { name: "stage", kind: "text", required: false, own: false },
        Has { name: crate::guards::GUARDS, kind: "text", required: false, own: false },
        Has { name: crate::guards::FINISH_PARTS, kind: "text", required: false, own: false },
        Has { name: crate::guards::WHO, kind: "list", required: false, own: false },
        Has { name: crate::guards::CLOSES, kind: "list", required: false, own: false },
        Has { name: crate::guards::BECAUSE, kind: "text", required: false, own: false },
        Has { name: crate::guards::REFUSED, kind: "text", required: false, own: false },
        Has { name: crate::guards::READY, kind: "text", required: false, own: false },
        Has { name: crate::guards::REQUIRES, kind: "list", required: false, own: false },
        Has { name: crate::guards::UNSAID, kind: "flag", required: false, own: false },
    ],
    home: Some(crate::guards::HOME),
    doors: "nothing",
    aside: &[],
    fits: Some(crate::guards::fits),
    holds: None,
};

/// Every model there is.
pub const MODELS: &[Model] = &[
    CARD,
    ACTION,
    TOPIC,
    REQUEST,
    RESPONSE,
    PAGE_VISUALS,
    COMMAND_WALL,
    RUNS_KEPT,
    RUN_MODE,
    AUTOMATION,
    FILL,
    GUARD,
];

/// Says that `named` writes none of the fields `collection`'s model keeps
/// for itself (`own`): those are written through the model's own doors.
pub fn own_refused<'a>(
    collection: &crate::Collection,
    mut named: impl Iterator<Item = &'a String>,
) -> Result<()> {
    let Some(model) = model_of(collection) else {
        return Ok(());
    };
    match named.find(|name| {
        model.fields.iter().any(|has| has.own && has.name == name.as_str()) && held_as_model(collection, name)
    }) {
        None => Ok(()),
        Some(name) => Err(Error::invalid(format!(
            "`{name}` of a `{}` is written by {} and by nothing else",
            model.name, model.doors
        ))),
    }
}

/// The model a collection's records are held to: the one it names, and for a library what its documents have of a
/// page ([`crate::documents::PAGE`]), so that a document's own and checked fields are held at every door as a page's.
fn model_of(collection: &crate::Collection) -> Option<&'static Model> {
    match collection.model.as_deref() {
        Some(model) => MODELS.iter().find(|one| one.name == model),
        None if collection.store == crate::Store::Documents => Some(&crate::documents::PAGE),
        None => None,
    }
}

/// The field that holds a record of `collection` (`Model::holds`), where its model has one.
pub fn holding_field(collection: &crate::Collection) -> Option<&'static str> {
    model_of(collection)?.holds
}

/// The value of the field that holds a record of `collection` (`Model::holds`), where its model has one and the
/// record (`data`) has it set: such a record is written and removed by its model's keeper alone.
pub fn held_by<'a>(collection: &crate::Collection, data: &'a Map<String, Value>) -> Option<&'a str> {
    let holds = model_of(collection)?.holds?;
    data.get(holds).and_then(Value::as_str).filter(|said| !said.is_empty())
}

/// Refuses a change of a record its model's keeper holds ([`held_by`]: a part's row of the topics table, card 905,
/// B3), whatever door it comes by: such a row is written by the keeper alone until its project's tree is drawn.
pub fn not_held(collection: &crate::Collection, id: &str, data: &Map<String, Value>) -> Result<()> {
    match held_by(collection, data) {
        None => Ok(()),
        Some(_) => Err(Error::invalid(format!(
            "`{}`'s page is written once the project's tree is drawn",
            data.get("title").and_then(Value::as_str).unwrap_or(id)
        ))),
    }
}

/// Refuses taking away a record its model's keeper holds, by any door: a part's row goes only with its part, by the
/// keeper, and never through the Trash, where giving it back would hand a private table's row to anyone.
pub fn not_removed_held(collection: &crate::Collection, id: &str, data: &Map<String, Value>) -> Result<()> {
    let Some(kind) = held_by(collection, data) else { return Ok(()) };
    let title = data.get("title").and_then(Value::as_str).unwrap_or(id);
    let project = data.get("project").and_then(Value::as_str).unwrap_or("its project");
    Err(Error::invalid(match kind {
        "table" | "mockups" => {
            format!(
                "`{title}` is the page of a table of `{project}`: it goes with the table: remove the table"
            )
        }
        _ => format!("`{title}` is `{project}`'s own page: it goes only with the project"),
    }))
}

/// Says that each field of `named` is what `collection`'s model says it may
/// be, of the record as the change leaves it (`data`): a sentence of what it
/// may be where one is not.
pub fn values_refused<'a>(
    collection: &crate::Collection,
    named: impl Iterator<Item = &'a String>,
    data: &Map<String, Value>,
) -> Result<()> {
    let fits = model_of(collection).and_then(|model| model.fits);
    let Some(fits) = fits else { return Ok(()) };
    for name in named.filter(|name| held_as_model(collection, name)) {
        fits(data, name).map_err(Error::invalid)?;
    }
    Ok(())
}

/// Whether `name` of a record of `collection` is held to its model: always, but in a library, where a field of its own
/// called what a page's is (a `status` of its tickets, say) is its own and held to nothing of a page's.
fn held_as_model(collection: &crate::Collection, name: &str) -> bool {
    collection.model.is_some()
        || collection.fields.iter().any(|field| field.name == name && crate::documents::of_the_page(field))
}

/// The model of the collection called `collection`: the one its behaviour
/// names (`said`), or the one that collection always is.
pub fn of(collection: &str, said: Option<&str>) -> Result<Option<&'static Model>> {
    match said.map(str::trim).filter(|said| !said.is_empty()) {
        Some(said) => MODELS.iter().find(|model| model.name == said).map(Some).ok_or_else(|| {
            let known: Vec<&str> = MODELS.iter().map(|model| model.name).collect();
            Error::invalid(format!(
                "`{said}` is not a model a collection can be; there is: {}. A collection that is none of them says no `model`, and its fields are all its own",
                known.join(", ")
            ))
        }),
        None => Ok(MODELS.iter().find(|model| model.home == Some(collection))),
    }
}

impl Model {
    /// Whether `name` is one of the model's own fields.
    pub fn has(&self, name: &str) -> bool {
        self.fields.iter().any(|has| has.name == name)
    }

    /// The fields of `collection` as its behaviour declared them, held to
    /// the model: one of the model's that is declared must be what the
    /// model says it is, one that is not declared is added where a record
    /// can do without it, and the rest are the behaviour's own.
    pub fn hold(&self, collection: &str, mut declared: Vec<Field>) -> Result<Vec<Field>> {
        for has in self.fields {
            match declared.iter().find(|field| field.name == has.name) {
                Some(field) if field.kind != has.kind || field.required != has.required => {
                    return Err(Error::invalid(format!(
                        "`{collection}` is a `{}`, whose `{}` is {}; it is declared here as {}. Write it as the model has it, or leave it out",
                        self.name,
                        has.name,
                        said(has.kind, has.required),
                        said(&field.kind, field.required)
                    )));
                }
                Some(_) => {}
                None if has.required || !has.stands_alone() => {
                    return Err(Error::invalid(format!(
                        "`{collection}` is a `{}`, which has `{}`: {}. Declare it among the fields",
                        self.name,
                        has.name,
                        said(has.kind, has.required)
                    )));
                }
                None => declared.push(self.given(has)),
            }
        }
        Ok(declared)
    }

    /// A field of the model as it is given to a collection that leaves it
    /// out: one set aside is no column of a view to begin with.
    fn given(&self, has: &Has) -> Field {
        let mut field = has.field(Vec::new());
        field.hidden |= self.aside.contains(&has.name);
        field
    }

    /// Gives a collection declared before the model had them the fields
    /// it would be given now, so that what reads the model finds them.
    pub fn complete(&self, fields: &mut Vec<Field>) {
        for has in self.fields.iter().filter(|has| has.stands_alone()) {
            if !fields.iter().any(|field| field.name == has.name) {
                fields.push(self.given(has));
            }
        }
    }

    /// Says that `fields`, as a behaviour writes them, write every field
    /// of the model out and say of each what the model says. A collection
    /// is not held to this when it is declared, where a field left out is
    /// simply given; the behaviours that ship are, so that each can be
    /// read by itself and says the whole of what it makes.
    pub fn written(&self, fields: &Value) -> Result<()> {
        for has in self.fields {
            let Some(about) = fields.get(has.name) else {
                return Err(Error::invalid(format!(
                    "the model `{}` has `{}` ({}), and it is not written among the fields",
                    self.name,
                    has.name,
                    said(has.kind, has.required)
                )));
            };
            let kind = about.get("type").and_then(Value::as_str).unwrap_or("text");
            let required = about.get("required").and_then(Value::as_bool).unwrap_or(false);
            if kind != has.kind || required != has.required {
                return Err(Error::invalid(format!(
                    "the model `{}` has `{}` as {}, and it is written as {}",
                    self.name,
                    has.name,
                    said(has.kind, has.required),
                    said(kind, required)
                )));
            }
        }
        Ok(())
    }
}

/// A card, as the board reads it out of the record that holds it. Its
/// fields are `CARD`'s, one for one; a test says so.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Card {
    #[serde(default, deserialize_with = "kept")]
    pub title: String,
    #[serde(default, deserialize_with = "kept")]
    pub body: String,
    /// The column it is in.
    #[serde(default, deserialize_with = "kept")]
    pub status: String,
    /// `user:<id>` or `agent:<slot>`.
    #[serde(default, deserialize_with = "kept")]
    pub assignee: Option<String>,
    #[serde(default, deserialize_with = "kept")]
    pub labels: Vec<String>,
    /// The day it is wanted by, `2026-11-30`.
    #[serde(default, deserialize_with = "kept")]
    pub due: Option<String>,
    /// How it came to be where it is, written with the move that put it
    /// there and by nothing else ([`Moved`]); empty for a card that was
    /// never moved.
    #[serde(default, deserialize_with = "kept")]
    pub moved: Vec<String>,
    /// What was pressed on it of what its column offers, written by
    /// nothing but the board (`kernel::pressed::Pressed`).
    #[serde(default, deserialize_with = "kept")]
    pub pressed: Vec<String>,
    /// What it was last sent back with, and how many more rounds than its
    /// stage allows it was given: written with a move by nothing but the
    /// board (`kernel::cards::sending`).
    #[serde(default, deserialize_with = "kept")]
    pub sent: String,
    #[serde(default, deserialize_with = "count")]
    pub given: u64,
    /// Its own review policy, each where it says one and nothing where
    /// the column's is to be taken (`POLICY`): how many look, how many of
    /// them have to approve, which of the role sit, whether the seats are
    /// taken together or each when its agent is ready, and whether the
    /// verdict waits for every seat or only for enough.
    #[serde(default, deserialize_with = "some_count")]
    pub seats: Option<u64>,
    #[serde(default, deserialize_with = "some_count")]
    pub needed: Option<u64>,
    #[serde(default, deserialize_with = "some_text")]
    pub picks: Option<String>,
    #[serde(default, deserialize_with = "some_text")]
    pub seating: Option<String>,
    #[serde(default, deserialize_with = "some_text")]
    pub decides: Option<String>,
    /// Where what its worker asks or reports for a person goes, each where
    /// it says one and nothing where the column's is to be taken (`ASKS`):
    /// on the card or in the channel first, how long it waits there for an
    /// answer, where it goes then, and whether the card's lead is named.
    #[serde(default, deserialize_with = "some_text")]
    pub asks_first: Option<String>,
    #[serde(default, deserialize_with = "some_text")]
    pub asks_wait: Option<String>,
    #[serde(default, deserialize_with = "some_text")]
    pub asks_then: Option<String>,
    #[serde(default, deserialize_with = "some_text")]
    pub asks_lead: Option<String>,
    /// Where its change can be tried (`crate::tried`): a web address, and
    /// what to call it after a space.
    #[serde(default, rename = "try", deserialize_with = "some_text")]
    pub tried: Option<String>,
    /// Who is on it beyond who has it, and what each is to do on it, a
    /// line a member (`kernel::members`): written through its Members alone.
    #[serde(default, deserialize_with = "kept")]
    pub members: Vec<String>,
    /// What else its board keeps of it: the fields the board's behaviour
    /// declared beyond a card's own, each by its name, where it has one.
    /// Nothing here reads them; they are carried.
    #[serde(default, skip_serializing_if = "Map::is_empty")]
    pub more: Map<String, Value>,
}

/// How a card came to be where it is: what its row says of the move that
/// put it there, in the same write as the move.
///
/// What is done with a card when it comes somewhere is decided from its
/// row, and a row that said only where the card is left the rest to
/// whoever heard the move: why it was sent there was known to a handler,
/// and whatever looked at the row before that handler had its turn took
/// the card for one nobody had said anything of. So the row says it: the
/// column it was moved from, the kind of actor that moved it, what was
/// said as it was moved, and how many times it has been moved, which is
/// what tells one move from the next for whoever has to say which of
/// them it has taken up. It is kept as a list of four words, as a record
/// keeps any list.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Moved {
    /// The column it was moved from.
    pub from: String,
    /// The kind of actor that moved it: what its name begins with
    /// (`user`, `key`, `agent`, `bot`, `system`), or `behaviour` where a
    /// step did.
    pub by: String,
    /// What was said as it was moved; empty where nothing was.
    pub said: String,
    /// How many times it has been moved between columns, this one counted.
    pub count: u64,
}

impl Moved {
    /// What a card's `moved` says; nothing for a card never moved, or
    /// whose row says something that is not this.
    pub fn read(kept: &[String]) -> Option<Moved> {
        let [from, by, said, count] = kept else { return None };
        let count = count.parse().ok()?;
        Some(Moved { from: from.clone(), by: by.clone(), said: said.clone(), count })
    }

    /// As a card's `moved` keeps it.
    pub fn kept(&self) -> Vec<String> {
        vec![self.from.clone(), self.by.clone(), self.said.clone(), self.count.to_string()]
    }
}

/// Reads a count, kept as a number with a point in it or not, taking
/// anything else as none.
fn count<'de, D: Deserializer<'de>>(from: D) -> std::result::Result<u64, D::Error> {
    Ok(Value::deserialize(from)?.as_f64().filter(|count| *count > 0.0).map_or(0, |count| count as u64))
}

/// Reads a count that may be left unsaid: none, or 0, is nothing said.
fn some_count<'de, D: Deserializer<'de>>(from: D) -> std::result::Result<Option<u64>, D::Error> {
    Ok(Value::deserialize(from)?.as_f64().filter(|count| *count >= 1.0).map(|count| count as u64))
}

/// Reads words that may be left unsaid: none, or no words, is nothing said.
fn some_text<'de, D: Deserializer<'de>>(from: D) -> std::result::Result<Option<String>, D::Error> {
    let said = Value::deserialize(from)?;
    Ok(said.as_str().map(str::trim).filter(|said| !said.is_empty()).map(str::to_string))
}

/// Reads one field of a record, taking what does not fit as nothing.
/// Records kept as files are written by people as well, and a card with
/// one odd value is still a card: reading must not fail on it.
pub(crate) fn kept<'de, D, T>(from: D) -> std::result::Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Default + DeserializeOwned,
{
    Ok(serde_json::from_value(Value::deserialize(from)?).unwrap_or_default())
}

impl Card {
    /// The card a record's `data` holds.
    pub fn read(mut data: Map<String, Value>) -> Card {
        let mut own = Map::new();
        for has in CARD.fields {
            if let Some(value) = data.remove(has.name) {
                own.insert(has.name.to_string(), value);
            }
        }
        data.retain(|_, value| !value.is_null());
        own.insert("more".into(), Value::Object(data));
        serde_json::from_value(Value::Object(own)).unwrap_or_default()
    }

    /// The card as a record's `data` holds it.
    pub fn data(&self) -> Map<String, Value> {
        let mut data = match serde_json::to_value(self) {
            Ok(Value::Object(data)) => data,
            _ => Map::new(),
        };
        if let Some(Value::Object(more)) = data.remove("more") {
            data.extend(more);
        }
        data
    }
}

/// A saved request, as the keeper of saved requests reads it out of its
/// row. Its fields are `REQUEST`'s, one for one; a test says so.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Request {
    #[serde(default, deserialize_with = "kept")]
    pub title: String,
    #[serde(default, deserialize_with = "kept")]
    pub method: String,
    /// From the daemon's address, without the query: `/api/records/{{card}}`.
    #[serde(default, deserialize_with = "kept")]
    pub path: String,
    /// A parameter a line, `name=value`, as they are read and not encoded.
    #[serde(default, deserialize_with = "kept")]
    pub query: String,
    /// A header a line, `Name: value`.
    #[serde(default, deserialize_with = "kept")]
    pub headers: String,
    /// JSON once each `{{name}}` in it is filled, or nothing.
    #[serde(default, deserialize_with = "kept")]
    pub body: String,
    /// Who it is sent as: `me`, whoever sends it, or a key of theirs by its id.
    #[serde(default, rename = "as", deserialize_with = "kept")]
    pub sent_as: String,
    /// The folder it is kept in, `/` between one folder and one inside it.
    #[serde(default, deserialize_with = "kept")]
    pub folder: String,
    #[serde(default, deserialize_with = "kept")]
    pub notes: String,
    /// The environment it is sent under unless another is chosen.
    #[serde(default, deserialize_with = "kept")]
    pub environment: String,
    /// What is checked of each answer, a check a line (`requests::checks`).
    #[serde(default, deserialize_with = "kept")]
    pub checks: String,
    /// The newest of its answers, by their ids, the newest first.
    #[serde(default, deserialize_with = "kept")]
    pub answers: Vec<String>,
}

impl Request {
    /// The request a record's `data` holds.
    pub fn read(data: &Map<String, Value>) -> Request {
        let own: Map<String, Value> = REQUEST
            .fields
            .iter()
            .filter_map(|has| data.get(has.name).map(|value| (has.name.to_string(), value.clone())))
            .collect();
        serde_json::from_value(Value::Object(own)).unwrap_or_default()
    }
}

/// Who a card's Members say is told of everything said on it, and who of
/// nothing (`kernel::members::notify`): its people, each an actor.
pub fn notified(data: &Map<String, Value>) -> (Vec<String>, Vec<String>) {
    let lines: Vec<String> = data
        .get(MEMBERS)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_string)
        .collect();
    let (mut every, mut muted) = (Vec::new(), Vec::new());
    for member in kernel::members::read(&lines).iter().filter(|one| !one.is_agent()) {
        match kernel::members::notify(Some(member)).0 {
            "all" => every.push(member.actor.clone()),
            "none" => muted.push(member.actor.clone()),
            _ => {}
        }
    }
    (every, muted)
}

/// Whether the records of `collection` are pages: a wiki's, or a library's documents (card 735).
pub fn paged(collection: &crate::Collection) -> bool {
    collection.model.as_deref() == Some(kernel::topics::MODEL) || collection.store == crate::Store::Documents
}

/// Complete a team row on creation or when the program or model changes.
pub fn fleet_program<'a>(
    collection: &crate::Collection,
    data: &'a Map<String, Value>,
    was: Option<&Map<String, Value>>,
) -> Option<(&'a str, bool)> {
    let (adapter, _) = fleet_mode(collection, data, None)?;
    if was.is_some_and(|cells| !cells.contains_key("adapter") && !cells.contains_key("model")) {
        return None;
    }
    let needs = data.get("model").and_then(Value::as_str).is_none_or(|s| matches!(s.trim(), "" | "default"))
        || was.is_some_and(|cells| cells.contains_key("adapter") && !cells.contains_key("model"));
    Some((adapter, needs))
}

/// The program and approval mode newly paired on a fleet row. An older
/// pair may predate the package now installed, so leave it alone when
/// the writer changes only other cells. `was` holds only changed cells.
pub fn fleet_mode<'a>(
    collection: &crate::Collection,
    data: &'a Map<String, Value>,
    was: Option<&Map<String, Value>>,
) -> Option<(&'a str, &'a str)> {
    if collection.name != "agents"
        || collection.takes.as_deref() != Some("agents:write")
        || was.is_some_and(|cells| !cells.contains_key("adapter") && !cells.contains_key("permission"))
    {
        return None;
    }
    let text = |name: &str| data.get(name).and_then(Value::as_str).filter(|s| !s.is_empty());
    Some((text("adapter").unwrap_or_default(), text("permission").unwrap_or("edit")))
}

/// Who follows a record of `collection` that holds `data`: nobody, but of a
/// page of a wiki or a library's document.
pub fn followers(collection: &crate::Collection, data: &Map<String, Value>) -> Vec<String> {
    match paged(collection) {
        true => Topic::read(data).followers,
        false => Vec::new(),
    }
}
