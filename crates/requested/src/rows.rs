//! What each event comes to as rows of the Agent requests table, worked out from the event and from the row it is of
//! as it stands, and nothing else: a pure reading, its cases this crate's suite (`rows.rs`).
//!
//! A row is known by its key, kept in its `turn` cell: an ask is its turn's id, which every event of the turn says;
//! a name that asked nobody is `named:<agent>:<where it was said>`, said once however often it is heard. A turn asked
//! by a name is made a row by the name (`agent.named`, said in the write that queues it, before the turn), and one a
//! blueprint gives, which no name asked, by its being queued. From there each event of the turn says how it stands:
//! picked up, ended well, failed, called off, or handed to another agent, which ends its row as handed and begins one
//! of the agent it went to.

use kernel::Event;
use serde_json::{Map, Value, json};

/// The events the table is kept from.
pub const HEARD: &str = "agent.named,agent.turn.queued,agent.turn.started,agent.turn.finished,\
                         agent.turn.called_off,agent.turn.handed,agent.turn.again";

/// The cell a row is known by.
pub const KEY: &str = "turn";

/// The cell that says what said the name that made a row (`<record>#<number>`, or a message's id): what a removal of
/// those words finds the row by.
pub const SAID_AT: &str = "said_at";

/// How an ask stands, as the table keeps it.
pub const STATUSES: [&str; 7] =
    ["not-asked", "waiting", "working", "answered", "failed", "called-off", "handed"];

/// Where it came from, as the table keeps it: `article` is a comment on words of an article read beside the page that
/// links it, kept on that page (card 1289).
pub const FROM: [&str; 9] =
    ["channel", "reply", "card", "page", "document", "article", "row", "council", "blueprint"];

/// What one event does to the table, of the row its key finds (none where it found none).
#[derive(Clone, Debug, PartialEq)]
pub enum Change {
    /// A row made, with these cells.
    Add(Map<String, Value>),
    /// The row found, these cells of it changed.
    Update(Map<String, Value>),
}

fn said<'a>(event: &'a Event, key: &str) -> &'a str {
    event.data.get(key).and_then(Value::as_str).unwrap_or_default()
}

/// The key of the row `event` is of: its turn, or the name it dropped.
pub fn key_of(event: &Event) -> Option<String> {
    if event.topic == "agent.named" && event.data["asked"] != true {
        return Some(format!("named:{}:{}", said(event, "slot"), said(event, "at")));
    }
    Some(said(event, "turn")).filter(|turn| !turn.is_empty()).map(str::to_string)
}

/// Where in the client a resource's address opens.
fn opened(address: &str) -> String {
    format!("/resource/{address}")
}

/// Where a turn no name asked was given, from the conversation it is part of: a card's work, a page's reply, a
/// channel's, or the process of the blueprint that gave it.
pub fn given_in(thread: &str, project: &str) -> Option<String> {
    let card = |card: &str| {
        let project = match project {
            "" => card.rsplit_once('-').map_or(card, |(project, _)| project),
            project => project,
        };
        format!("record:{project}/board/{card}")
    };
    let (kind, rest) = thread.split_once(':')?;
    let first = rest.split(':').next().unwrap_or(rest);
    match kind {
        "instance" => Some(format!("process:{rest}")),
        "lane" | "plan" | "review" | "card" => Some(card(first)),
        "topic" => Some(format!("page:{first}")),
        "channel" => Some(format!("channel:{rest}")),
        _ => None,
    }
}

/// Whether a turn no name asked is a council's seat: its asking says `<word>:<seat>`, or it is a seat of a card's
/// review.
fn a_seat(event: &Event) -> bool {
    let seat = said(event, "asking").rsplit_once(':').is_some_and(|(_, seat)| seat.parse::<u32>().is_ok());
    seat || said(event, "thread").starts_with("review:")
}

/// What a turn no name asked says it was asked (card 1461): the blueprint that gave it and the first line of what its
/// agent is told (`std/council: Review rocketfactory-31`), as much of that as its queuing said; never nothing.
pub fn given_words(event: &Event) -> String {
    let (blueprint, about, kind) = (said(event, "blueprint"), said(event, "about"), said(event, "kind"));
    let who = match (blueprint, a_seat(event)) {
        ("", true) => "A seat of a council".to_string(),
        ("", false) => "A turn a blueprint gave".to_string(),
        (blueprint, true) => format!("{blueprint}, a seat"),
        (blueprint, false) => blueprint.to_string(),
    };
    match (about, kind) {
        ("", "") => who,
        ("", kind) => format!("{who} ({kind})"),
        (about, _) => format!("{who}: {about}"),
    }
}

/// Whether `status` is how an ask ends: nothing after it changes it.
fn ended(status: &str) -> bool {
    matches!(status, "not-asked" | "answered" | "failed" | "called-off" | "handed")
}

/// The cells of a row the event's place says: where, and whose.
fn placed(cells: &mut Map<String, Value>, project: &str, workspace: &str, agent_project: &str) {
    for (key, value) in
        [("project", project), ("workspace", workspace), (kernel::place::AGENT_PROJECT, agent_project)]
    {
        if !value.is_empty() {
            cells.insert(key.into(), json!(value));
        }
    }
}

/// What `event` comes to, of `was`, the row its key found as it stands (none where none was found). Of a name, what
/// was said is its `words`, which the keeper reads from the event that said it and hands in so: no event carries it.
pub fn of(event: &Event, was: Option<&Map<String, Value>>) -> Vec<Change> {
    let at = kernel::clock::rfc3339(event.ts);
    let status = was.and_then(|row| row.get("status")).and_then(Value::as_str).unwrap_or_default();
    match event.topic.as_str() {
        "agent.named" => {
            if was.is_some() {
                return Vec::new();
            }
            let asked = event.data["asked"] == true;
            let mut cells = Map::new();
            // Its name alone, where nothing was said beside it: no row says nothing (card 1461).
            let words = match said(event, "words").trim() {
                "" => format!("@{}", said(event, "slot")),
                words => words.to_string(),
            };
            cells.insert("words".into(), json!(words));
            cells.insert("agent".into(), json!(format!("agent:{}", said(event, "slot"))));
            cells.insert("status".into(), json!(if asked { "waiting" } else { "not-asked" }));
            cells.insert("from".into(), json!(said(event, "from")));
            cells.insert("asked_by".into(), json!(said(event, "by")));
            cells.insert("where".into(), json!(opened(said(event, "place"))));
            // On an article's words, the article's address, as the page links it.
            if !said(event, "article").is_empty() {
                cells.insert("article".into(), json!(said(event, "article")));
            }
            cells.insert("asked_at".into(), json!(at));
            cells.insert("asked_ms".into(), json!(event.ts));
            if !asked {
                cells.insert("why".into(), json!(said(event, "why")));
            }
            cells.insert(KEY.into(), json!(key_of(event)));
            cells.insert(SAID_AT.into(), json!(said(event, "at")));
            placed(
                &mut cells,
                said(event, "project"),
                said(event, "workspace"),
                said(event, "agent_project"),
            );
            vec![Change::Add(cells)]
        }
        "agent.turn.queued" => {
            if was.is_some() {
                return Vec::new();
            }
            let project = said(event, "project");
            let mut cells = Map::new();
            cells.insert("words".into(), json!(given_words(event)));
            cells.insert("agent".into(), json!(format!("agent:{}", said(event, "slot"))));
            cells.insert("status".into(), json!("waiting"));
            cells.insert("from".into(), json!(if a_seat(event) { "council" } else { "blueprint" }));
            if let Some(address) = given_in(said(event, "thread"), project) {
                cells.insert("where".into(), json!(opened(&address)));
            } else if !said(event, "channel").is_empty() {
                cells.insert("where".into(), json!(opened(&format!("channel:{}", said(event, "channel")))));
            }
            cells.insert("asked_at".into(), json!(at));
            cells.insert("asked_ms".into(), json!(event.ts));
            cells.insert(KEY.into(), json!(said(event, "turn")));
            // Where no name says where it was asked, it was asked where its agent works.
            placed(&mut cells, project, "", project);
            vec![Change::Add(cells)]
        }
        _ if was.is_none() || ended(status) => Vec::new(),
        "agent.turn.started" => {
            let asked = was.and_then(|row| row.get("asked_ms")).and_then(Value::as_i64).unwrap_or(event.ts);
            let mut cells = Map::new();
            cells.insert("status".into(), json!("working"));
            // Begun again by a daemon that found it in hand, it was picked up when it was first.
            if status != "working" {
                cells.insert("picked_at".into(), json!(at));
                cells.insert("picked_ms".into(), json!(event.ts));
                cells.insert("waited".into(), json!(seconds(event.ts - asked)));
            }
            vec![Change::Update(cells)]
        }
        "agent.turn.finished" => {
            let row = was.expect("found");
            let picked = row.get("picked_ms").and_then(Value::as_i64);
            let ok = event.data["ok"] == true;
            let status = match () {
                _ if ok => "answered",
                _ if event.data["called_off"] == true => "called-off",
                _ => "failed",
            };
            let mut cells = Map::new();
            cells.insert("status".into(), json!(status));
            cells.insert("finished_at".into(), json!(at));
            match picked {
                Some(picked) => cells.insert("worked".into(), json!(seconds(event.ts - picked))),
                // Never picked up: it waited all the while.
                None => {
                    let asked = row.get("asked_ms").and_then(Value::as_i64).unwrap_or(event.ts);
                    cells.insert("waited".into(), json!(seconds(event.ts - asked)))
                }
            };
            if let Some(error) = event.data.get("error").and_then(Value::as_str).filter(|_| !ok) {
                cells.insert("why".into(), json!(error));
            }
            // The helpers its program started (card 1324): how many, and what each was given to do.
            if let Some(helpers) =
                event.data.get("helpers").and_then(Value::as_array).filter(|all| !all.is_empty())
            {
                let words: Vec<&str> = helpers.iter().filter_map(|one| one["words"].as_str()).collect();
                cells.insert("helpers".into(), json!(helpers.len()));
                cells.insert("helped".into(), json!(words.join("; ")));
            }
            // What it answered is said under what asked it, where that was.
            if let Some(place) = row.get("where").filter(|_| ok) {
                cells.insert("answer".into(), place.clone());
            }
            vec![Change::Update(cells)]
        }
        "agent.turn.called_off" => {
            let mut cells = Map::new();
            cells.insert("status".into(), json!("called-off"));
            cells.insert("finished_at".into(), json!(at));
            cells.insert("why".into(), json!(format!("called off by {}", said(event, "by"))));
            vec![Change::Update(cells)]
        }
        "agent.turn.handed" => {
            let row = was.expect("found");
            let (from, to) = (said(event, "from"), said(event, "slot"));
            let mut ending = Map::new();
            ending.insert("status".into(), json!("handed"));
            ending.insert("finished_at".into(), json!(at));
            ending.insert("why".into(), json!(format!("handed to {to}: {from} was stopped")));
            // Kept apart from the turn it handed, which is the next row's now.
            ending.insert(KEY.into(), json!(format!("{}~{from}", said(event, "turn"))));
            let mut begun = row.clone();
            begun.insert("agent".into(), json!(format!("agent:{to}")));
            begun.insert("status".into(), json!("waiting"));
            begun.insert("why".into(), json!(format!("handed on by {from}, which was stopped")));
            for cell in ["picked_at", "picked_ms", "finished_at", "waited", "worked", "answer"] {
                begun.remove(cell);
            }
            placed(&mut begun, "", "", said(event, "project"));
            vec![Change::Update(ending), Change::Add(begun)]
        }
        "agent.turn.again" => {
            let mut cells = Map::new();
            cells.insert("why".into(), json!(format!("tried again: {}", said(event, "error"))));
            vec![Change::Update(cells)]
        }
        _ => Vec::new(),
    }
}

/// Milliseconds as seconds, to the tenth.
fn seconds(ms: i64) -> f64 {
    (ms.max(0) as f64 / 100.0).round() / 10.0
}
