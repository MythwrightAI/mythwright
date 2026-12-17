//! The tickets a document lists: read out of it, and filed in it once
//! they have come to something.
//!
//! Whoever plans work writes a document, and says the pieces it comes to
//! in a block of that document: a list written as JSON between a line that
//! says ` ```tickets ` and one that says ` ``` `, each a mapping with a
//! `title` and, where wanted, a `body` and `after`, the places in the list
//! of the tickets it waits on. A behaviour makes something of each
//! (`std/plan` adds a card), and then has the document say what they came
//! to where the block was, so that the same document read again lists
//! none.
//!
//! A ticket may also say what the card it becomes is labelled (`labels`, a
//! list of words), its `kind` (one of the board's kinds, by what it is
//! called) and its `priority` (one of the words the board's priority
//! offers), so that a stage that gives cards by label or kind (`gives =
//! "labels"`) routes the cards of a plan as it routes any.
//!
//! Taking the block out of the text, reading it, working out what each
//! ticket's `after` comes to once the tickets are things with ids, and
//! writing the document with the block replaced, are [`read`] and
//! [`filed`]; what each ticket gives the card it becomes beyond its title,
//! body and waiting, checked against what the board has, is [`given`].
//! None reads or writes a file, and none knows what a ticket becomes.

use serde_json::{Map, Value, json};

/// What opens the block, and what closes it.
const OPENS: &str = "```tickets";
const CLOSES: &str = "```";

/// Where the ids of what the tickets came to are written in the words
/// that take the block's place.
pub const IDS: &str = "{ids}";

/// What reading a document for its tickets came to. The kernel stands on
/// no language, so its words are written out as `kernel::came!`
/// writes them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Came {
    /// It lists none: it has no block. One whose tickets were filed is
    /// such a document.
    None,
    /// Its tickets were read.
    Read,
    /// It has a block, and what is in it is not a list of tickets.
    Unread,
}

impl Came {
    /// Every word it can come to, in the order they are declared.
    pub const ALL: &'static [Came] = &[Came::None, Came::Read, Came::Unread];

    /// The word a behaviour reads.
    pub const fn word(self) -> &'static str {
        match self {
            Came::None => "none",
            Came::Read => "read",
            Came::Unread => "unread",
        }
    }

    /// The words, as a sentence lists them: `` `a`, `b` or `c` ``.
    pub fn words() -> String {
        let words: Vec<String> = Self::ALL.iter().map(|one| format!("`{}`", one.word())).collect();
        match words.split_last() {
            Some((last, rest)) if !rest.is_empty() => format!("{} or {last}", rest.join(", ")),
            _ => words.concat(),
        }
    }
}

/// A document read for its tickets.
#[derive(Clone, Debug, PartialEq)]
pub struct Read {
    pub came: Came,
    /// The tickets, in the order they are listed; none unless they were read.
    pub tickets: Vec<Value>,
    /// Why they could not be read, where they could not.
    pub why: String,
}

/// What stands between the first line that opens a block and the next
/// thing that closes one; nothing where no block is opened.
fn listed(content: &str) -> Option<&str> {
    let (_, after) = content.split_once(OPENS)?;
    Some(after.split(CLOSES).next().unwrap_or(after))
}

/// The tickets a document lists.
pub fn read(content: &str) -> Read {
    let unread = |why: String| Read { came: Came::Unread, tickets: Vec::new(), why };
    let Some(listed) = listed(content) else {
        return Read { came: Came::None, tickets: Vec::new(), why: String::new() };
    };
    match serde_json::from_str::<Value>(listed) {
        Ok(Value::Array(tickets)) => match tickets.iter().position(|ticket| !ticket.is_object()) {
            None => Read { came: Came::Read, tickets, why: String::new() },
            Some(place) => unread(format!(
                "ticket {} is {}, and a ticket is a mapping with a `title`",
                place + 1,
                tickets[place]
            )),
        },
        Ok(other) => unread(format!("they are a list, and what is written is {}", kind(&other))),
        Err(err) => unread(format!("this is not JSON: {err}")),
    }
}

fn kind(value: &Value) -> &'static str {
    match value {
        Value::Null => "nothing",
        Value::Bool(_) => "true or false",
        Value::Number(_) => "a number",
        Value::String(_) => "a text",
        Value::Array(_) => "a list",
        Value::Object(_) => "one mapping",
    }
}

/// What tickets came to, once each is a thing with an id.
#[derive(Clone, Debug, PartialEq)]
pub struct Filed {
    /// For each ticket in turn: the `id` of what it came to, and `after`,
    /// the ids of what the tickets it waits on came to.
    pub links: Vec<Value>,
    /// The ids, in the order of the tickets.
    pub ids: Vec<String>,
    /// The document, saying `in_place` wherever its block was.
    pub content: String,
}

/// The ids of what `made` came to, each by its `id`.
fn ids_of(made: &[Value]) -> Result<Vec<String>, String> {
    made.iter()
        .enumerate()
        .map(|(place, one)| match &one["id"] {
            Value::String(id) if !id.is_empty() => Ok(id.clone()),
            _ => Err(format!("what ticket {} came to has no `id`: {one}", place + 1)),
        })
        .collect()
}

/// `tickets` that came to `made`, one each and in the same order, filed
/// in the document they were read from.
///
/// A ticket's `after` names places in the list, counted from 1; a place
/// no ticket is at is left out, as it always was. `in_place` is what the
/// document says where its block was, with the ids in it where it says
/// `{ids}`.
pub fn filed(content: &str, tickets: &[Value], made: &[Value], in_place: &str) -> Result<Filed, String> {
    if tickets.len() != made.len() {
        return Err(format!(
            "there are {} tickets and {} things they came to: one each, in the same order",
            tickets.len(),
            made.len()
        ));
    }
    let ids = ids_of(made)?;
    let mut links = Vec::new();
    for (place, ticket) in tickets.iter().enumerate() {
        let after: Vec<String> = match &ticket["after"] {
            Value::Null => Vec::new(),
            Value::Array(places) => places
                .iter()
                .filter_map(|at| at.as_u64().and_then(|at| usize::try_from(at).ok()))
                .filter_map(|at| at.checked_sub(1).and_then(|at| ids.get(at)))
                .cloned()
                .collect(),
            other => {
                return Err(format!(
                    "`after` of ticket {} is the places in the list of the tickets it waits on ([1, 2]); it is \
                     {other}",
                    place + 1
                ));
            }
        };
        links.push(json!({ "id": ids[place], "after": after }));
    }
    let says = in_place.replace(IDS, &ids.join(", "));
    let content = match listed(content) {
        Some(listed) => content.replace(&format!("{OPENS}{listed}{CLOSES}"), &says),
        None => content.to_string(),
    };
    Ok(Filed { links, ids, content })
}

/// What a plan's tickets give the cards they become, beyond a title, a body
/// and what they wait on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gave {
    /// Each ticket's labels, kind and priority are what the board has (or
    /// it says none).
    Given,
    /// A ticket says something the board has not got, or says it in a way
    /// that is not read: nothing is to be added.
    Unfit,
}

impl Gave {
    /// Every word it can come to, in the order they are declared.
    pub const ALL: &'static [Gave] = &[Gave::Given, Gave::Unfit];

    /// The word a behaviour reads.
    pub const fn word(self) -> &'static str {
        match self {
            Gave::Given => "given",
            Gave::Unfit => "unfit",
        }
    }

    /// The words, as a sentence lists them: `` `a` or `b` ``.
    pub fn words() -> String {
        format!("`{}` or `{}`", Gave::Given.word(), Gave::Unfit.word())
    }
}

/// What [`given`] came to.
#[derive(Clone, Debug, PartialEq)]
pub struct Given {
    pub came: Gave,
    /// For each ticket in turn, what the card it becomes is given: its
    /// `labels` (a list, empty where it says none) and `fields`, the
    /// board's own fields it sets (`kind`, the id of the kind; `priority`,
    /// the board's word), each only where the ticket says it. None where
    /// they do not fit.
    pub given: Vec<Value>,
    /// Every way they do not fit, in a sentence; empty where they do.
    pub why: String,
}

/// What a ticket says of `key`, where it says something: nothing, `null`
/// and an empty or blank text say nothing.
fn said<'a>(ticket: &'a Value, key: &str) -> Option<&'a Value> {
    match ticket.get(key) {
        None | Some(Value::Null) => None,
        Some(Value::String(text)) if text.trim().is_empty() => None,
        Some(value) => Some(value),
    }
}

/// `words` as a sentence lists them, or `none` where there are none.
fn listed_or_none(words: &[String]) -> String {
    if words.is_empty() { "none".to_string() } else { words.join(", ") }
}

/// What each of `tickets` gives the card it becomes, checked against the
/// board: `kinds` are the rows of its kinds as they are listed (each with
/// its `id` and its `data`'s `title`), and `choices` what each of its
/// choices offers by the field's name (`priority`: its words).
///
/// Labels are a list of words, or one word; each is kept as it is written,
/// blank ones and the same twice left out, as adding a card keeps any
/// label it is given. A kind is named by what it is called, whatever its
/// letters' case, or by its id; a priority by one of the words the board
/// offers, whatever its case. Anything else is said, every one of them,
/// and nothing is given.
pub fn given(tickets: &[Value], kinds: &[Value], choices: &Map<String, Value>) -> Given {
    let kind_named = |name: &str| -> Option<String> {
        let wanted = name.trim().to_lowercase();
        kinds.iter().find_map(|kind| {
            let id = kind["id"].as_str()?;
            let title = kind["data"]["title"].as_str().unwrap_or_default();
            (id == name.trim() || title.trim().to_lowercase() == wanted).then(|| id.to_string())
        })
    };
    let kind_titles: Vec<String> =
        kinds.iter().filter_map(|kind| kind["data"]["title"].as_str()).map(str::to_string).collect();
    let priorities: Vec<String> = choices
        .get("priority")
        .and_then(Value::as_array)
        .map(|words| words.iter().filter_map(Value::as_str).map(str::to_string).collect())
        .unwrap_or_default();
    let mut wrong = Vec::new();
    let mut given = Vec::new();
    for (place, ticket) in tickets.iter().enumerate() {
        let number = place + 1;
        let mut labels: Vec<String> = Vec::new();
        let mut keep = |label: &str| {
            let label = label.trim();
            if !label.is_empty() && !labels.iter().any(|had| had == label) {
                labels.push(label.to_string());
            }
        };
        match said(ticket, "labels") {
            None => {}
            Some(Value::String(one)) => keep(one),
            Some(Value::Array(many)) => {
                for one in many {
                    match one {
                        Value::String(label) => keep(label),
                        other => wrong.push(format!(
                            "the `labels` of ticket {number} are words ([\"ui\", \"docs\"]), and one is {other}"
                        )),
                    }
                }
            }
            Some(other) => wrong.push(format!(
                "the `labels` of ticket {number} are words ([\"ui\", \"docs\"]); they are {other}"
            )),
        }
        let mut fields = Map::new();
        match said(ticket, "kind") {
            None => {}
            Some(Value::String(name)) => match kind_named(name) {
                Some(id) => {
                    fields.insert("kind".into(), json!(id));
                }
                None => wrong.push(format!(
                    "the kind of ticket {number}, `{}`, is none of the board's kinds ({})",
                    name.trim(),
                    listed_or_none(&kind_titles)
                )),
            },
            Some(other) => wrong.push(format!(
                "the kind of ticket {number} is what one of the board's kinds is called (\"bug\"); it is {other}"
            )),
        }
        match said(ticket, "priority") {
            None => {}
            Some(Value::String(word)) => {
                match priorities.iter().find(|offered| offered.to_lowercase() == word.trim().to_lowercase()) {
                    Some(offered) => {
                        fields.insert("priority".into(), json!(offered));
                    }
                    None => wrong.push(format!(
                        "the priority of ticket {number}, `{}`, is none of the board's priorities ({})",
                        word.trim(),
                        listed_or_none(&priorities)
                    )),
                }
            }
            Some(other) => wrong.push(format!(
                "the priority of ticket {number} is one of the board's priorities (\"high\"); it is {other}"
            )),
        }
        given.push(json!({ "labels": labels, "fields": fields }));
    }
    if wrong.is_empty() {
        Given { came: Gave::Given, given, why: String::new() }
    } else {
        Given { came: Gave::Unfit, given: Vec::new(), why: wrong.join("; ") }
    }
}

/// Every way a plan's `tickets` do not hold together, each a sentence; none where they do (card 1420). A ticket has
/// a `title`; what it waits on (`after`) and what it is part of (`part_of`) are places in the list of other tickets
/// that are there, counted from 1; none wait on each other in a ring; and the milestone it is for (`milestone`) is
/// one of `milestones`, where any are named.
pub fn checked(tickets: &[Value], milestones: &[String]) -> Vec<String> {
    let count = tickets.len();
    let mut reasons = Vec::new();
    let mut waits: Vec<Vec<usize>> = vec![Vec::new(); count];
    let place = |value: &Value| value.as_u64().and_then(|at| usize::try_from(at).ok());
    for (at, ticket) in tickets.iter().enumerate() {
        let nth = at + 1;
        if ticket["title"].as_str().is_none_or(|title| title.trim().is_empty()) {
            reasons.push(format!("ticket {nth} has no `title`"));
        }
        match &ticket["after"] {
            Value::Null => {}
            Value::Array(places) => {
                for one in places {
                    match place(one) {
                        Some(on) if on == nth => reasons.push(format!("ticket {nth} waits on itself")),
                        Some(on) if on >= 1 && on <= count => waits[at].push(on - 1),
                        _ => reasons.push(format!(
                            "ticket {nth} waits on {one}, and there is no such ticket: there are {count}, counted from 1"
                        )),
                    }
                }
            }
            other => reasons.push(format!(
                "`after` of ticket {nth} is the places in the list of the tickets it waits on ([1, 2]); it is {other}"
            )),
        }
        match &ticket["part_of"] {
            Value::Null => {}
            one => match place(one) {
                Some(of) if of == nth => reasons.push(format!("ticket {nth} is part of itself")),
                Some(of) if of >= 1 && of <= count => {}
                _ => reasons.push(format!(
                    "ticket {nth} is part of {one}, and there is no such ticket: there are {count}, counted from 1"
                )),
            },
        }
        let milestone = ticket["milestone"].as_str().map(str::trim).unwrap_or_default();
        if !milestone.is_empty()
            && !milestones.is_empty()
            && !milestones.iter().any(|one| one.trim() == milestone)
        {
            reasons.push(format!(
                "ticket {nth} is for the milestone `{milestone}`, which the plan does not name: it names {}",
                milestones.iter().map(|one| format!("`{}`", one.trim())).collect::<Vec<_>>().join(", ")
            ));
        }
    }
    if let Some(ring) = ring(&waits) {
        let named: Vec<String> = ring.iter().map(|at| (at + 1).to_string()).collect();
        reasons.push(format!(
            "tickets {} wait on each other in a ring, so none of them can begin",
            named.join(", ")
        ));
    }
    reasons
}

/// The first ring of tickets that wait on each other, in the order they wait, where there is one.
fn ring(waits: &[Vec<usize>]) -> Option<Vec<usize>> {
    // 0: not looked at; 1: on the path being walked; 2: done with.
    let mut state = vec![0u8; waits.len()];
    let mut path: Vec<usize> = Vec::new();
    fn walk(at: usize, waits: &[Vec<usize>], state: &mut [u8], path: &mut Vec<usize>) -> Option<Vec<usize>> {
        state[at] = 1;
        path.push(at);
        for &on in &waits[at] {
            match state[on] {
                1 => {
                    let from = path.iter().position(|one| *one == on).unwrap_or(0);
                    return Some(path[from..].to_vec());
                }
                0 => {
                    if let Some(found) = walk(on, waits, state, path) {
                        return Some(found);
                    }
                }
                _ => {}
            }
        }
        path.pop();
        state[at] = 2;
        None
    }
    (0..waits.len()).find_map(|at| match state[at] {
        0 => walk(at, waits, &mut state, &mut path),
        _ => None,
    })
}
