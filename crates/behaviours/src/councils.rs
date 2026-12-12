//! What `std/reviewing` does for a card whose review policy takes its
//! seats each (`seating: each`, `deciding::policy`): the card's council,
//! as runs of the stage in the card's turn.
//!
//! The card stays in the column and waits for the council, which says so
//! on it (`waiting`, `card.waiting`). Each seat is an instance of its own
//! (`std/seat`, keyed `seat-<card>-<seq>-<seat>`, under the stage), whose
//! agent takes it in its own queue when it is ready, and marks it
//! (`card.marked`). The stage keeps the marks with the card's entry in
//! what it keeps as under way (`reviewing`, its `council`), and weighs
//! them as each comes in, under the card's policy as it is then: the
//! verdict is said as a review's is (`review.passed`, `review.failed`,
//! `review.undecided`, naming the council), and the stage's `decided` takes
//! it from there as it takes any review's.
//!
//! The policy is the column's row with the card's own over it, a field at
//! a time, and either may change at any moment (`retake`): a seat added
//! is asked, one taken away that has not marked is called off and one that
//! has keeps its mark, no longer counted, and the marks are weighed again.
//! A council whose card no longer takes its seats each goes as the row's
//! `in_flight` says: `finish`, on as it was; `restart`, its seats called
//! off and the card reviewed again as it is now arranged. Each change is
//! said on the card (`card.council`).

use deciding::policy::{self, Mark};
use serde_json::{Map, Value, json};

use crate::stage::{heard, heard_text, kept, row_text, seq};
use crate::stepped::{Did, Steps, shown};

/// What a card says of its own review policy, as `board.get` gives it.
pub fn own_of(card: &Did) -> Map<String, Value> {
    let fields: Map<String, Value> =
        policy::FIELDS.iter().map(|cell| (cell.to_string(), card.at(&format!("/{cell}")).clone())).collect();
    policy::own(&fields)
}

/// The stage's row with the card's own policy over it.
pub fn layered(steps: &Steps, card: &Did) -> Map<String, Value> {
    let row = steps.about("row").as_object().cloned().unwrap_or_default();
    policy::layered(&row, &own_of(card))
}

/// What the stage keeps as under way for the card `id`, where it keeps
/// anything.
pub fn entry(steps: &Steps, id: &str) -> Option<Map<String, Value>> {
    let kept = kept(steps, "reviewing");
    kept.as_array()?
        .iter()
        .find(|entry| entry["card"].as_str() == Some(id))
        .and_then(Value::as_object)
        .cloned()
}

/// The policy a council is taken under, as the stage keeps it.
fn taken(layered: &Map<String, Value>) -> Value {
    let count =
        |cell: &str| layered.get(cell).and_then(Value::as_f64).map_or(0, |count| count.max(0.0) as i64);
    // The reviewers the card names sit in the first seats, one a seat.
    let named = layered.get(policy::REVIEWERS).cloned().unwrap_or(json!([]));
    let many = named.as_array().map_or(0, Vec::len) as i64;
    json!({
        "seats": count("seats").max(1).max(many),
        "named": named,
        "needed": count("needed"),
        "decides": policy::decides(layered),
        "picks": shown(layered.get("picks").unwrap_or(&json!("first"))),
        "role": shown(layered.get("role").unwrap_or(&json!(""))),
    })
}

/// The policy in words, each field said where it came from, for the card's history.
fn says(steps: &Steps, card: &Did) -> String {
    let row = steps.about("row").as_object().cloned().unwrap_or_default();
    let fields: Map<String, Value> =
        policy::FIELDS.iter().map(|cell| (cell.to_string(), card.at(&format!("/{cell}")).clone())).collect();
    let agents = row.get("agents").and_then(Value::as_i64).unwrap_or(0);
    policy::says(&policy::effective(&row, &fields, agents))
}

/// The seat instance of `seat` for a council begun at `at`.
fn seat_key(id: &str, at: &str, seat: i64) -> String {
    format!("seat-{id}-{at}-{seat}")
}

/// Begins the card's council: the entry kept with its policy and its
/// seats, the card said to wait for it, and each seat begun.
pub fn begin(steps: &mut Steps, id: &str, mut what: Map<String, Value>, card: &Did) -> Option<()> {
    let layered = layered(steps, card);
    let mut council = taken(&layered);
    let at = seq(steps);
    let seats = council["seats"].as_i64().unwrap_or(1);
    let live: Map<String, Value> =
        (1..=seats).map(|seat| (seat.to_string(), json!(seat_key(id, &at, seat)))).collect();
    council["at"] = json!(at);
    council["live"] = Value::Object(live);
    council["marks"] = json!([]);
    what.insert("council".into(), council.clone());
    steps.must("begun", "keep", json!({ "in": "reviewing", "by": "card", "what": what }))?;
    let said = says(steps, card);
    steps.must(
        "council",
        "emit",
        json!({ "topic": "card.council", "card": id, "project": steps.text("project"), "said": said }),
    )?;
    let waits = waiting(&council, 0);
    steps.must("waiting", "board.update", json!({ "id": id, "fields": { "waiting": waits } }))?;
    let told =
        json!({ "topic": "card.waiting", "card": id, "project": steps.text("project"), "what": waits });
    steps.must("waits", "emit", told)?;
    for seat in 1..=seats {
        start(steps, id, &council, seat)?;
    }
    Some(())
}

/// What a card waiting for its council says it waits for.
fn waiting(council: &Value, marked: i64) -> String {
    let (seats, needed) = (council["seats"].as_i64().unwrap_or(1), council["needed"].as_i64().unwrap_or(0));
    let needed = if needed < 1 { policy::more_than_half(seats) } else { needed };
    format!("the council: {marked} of {seats} marked, {needed} to approve")
}

fn start(steps: &mut Steps, id: &str, council: &Value, seat: i64) -> Option<()> {
    let key = shown(&council["live"][seat.to_string()]);
    let mut with = json!({
        "project": steps.text("project"),
        "item": id,
        "stage": row_text(steps, "column"),
        "council": council_key(council, id),
        "seat": seat,
        "seats": council["seats"],
        "role": council["role"],
        "picks": council["picks"],
        "agent": council["named"].get((seat - 1) as usize).cloned().unwrap_or(json!("")),
        "after_restart": steps.about("row").get("after_restart").cloned().unwrap_or(json!("again")),
        "restarts": steps.about("row").get("restarts").cloned().unwrap_or(json!(3)),
    });
    // Which programs it keeps out, and how long an external agent is waited for, where the row says (cards 1336,
    // 1337): said only where said, so that a seat of a stage whose row says neither is begun as it always was.
    for cell in deciding::segments::SEATED {
        if let Some(said) = steps.about("row").get(*cell).filter(|said| !said.is_null()) {
            with[*cell] = said.clone();
        }
    }
    steps.must(
        &format!("seat-{seat}"),
        "start",
        json!({ "blueprint": crate::seat::NAME, "as": key, "with": with }),
    )?;
    Some(())
}

/// What the stage names the council as, as it names a review.
fn council_key(council: &Value, id: &str) -> String {
    format!("council-{id}-{}", shown(&council["at"]))
}

/// The marks the council has, by seat.
fn marks(council: &Value) -> Vec<Mark> {
    council["marks"].as_array().into_iter().flatten().map(Mark::read).collect()
}

/// A seat marked the card: kept, and what the marks come to weighed.
pub fn marked(steps: &mut Steps) -> Option<()> {
    let id = heard_text(steps, "/data/card");
    let Some(mut entry) = entry(steps, &id) else { return Some(()) };
    let mut council = entry.get("council").cloned().unwrap_or(Value::Null);
    if council.is_null() || council_key(&council, &id) != heard_text(steps, "/data/council") {
        return Some(());
    }
    let data = heard(steps, "/data").clone();
    let mark = Mark::read(&data);
    let mut all = marks(&council);
    all.retain(|one| one.seat != mark.seat);
    all.push(mark);
    all.sort_by_key(|one| one.seat);
    council["marks"] = Value::Array(all.iter().map(Mark::kept).collect());
    entry.insert("council".into(), council.clone());
    steps.must("mark", "keep", json!({ "in": "reviewing", "by": "card", "what": entry }))?;
    weigh(steps, &id, &council)
}

/// What the marks come to under the council's policy as it is kept: a
/// verdict said where they decide it, the seats still looking called off
/// with it; else the card says how far its council has come.
fn weigh(steps: &mut Steps, id: &str, council: &Value) -> Option<()> {
    let all = marks(council);
    let (seats, needed) = (council["seats"].as_i64().unwrap_or(1), council["needed"].as_i64().unwrap_or(0));
    let weighed = match policy::weigh(&all, seats, needed, council["decides"].as_str().unwrap_or("all")) {
        Ok(weighed) => weighed,
        Err(why) => {
            steps.fail("weighed", why);
            return None;
        }
    };
    if weighed.came.is_empty() {
        let waits = waiting(council, weighed.counted);
        steps.must("waiting", "board.update", json!({ "id": id, "fields": { "waiting": waits } }))?;
        return Some(());
    }
    let marked: Vec<i64> = all.iter().map(|mark| mark.seat).collect();
    for (seat, key) in council["live"].as_object().cloned().unwrap_or_default() {
        if !marked.contains(&seat.parse().unwrap_or(0)) {
            steps.must(&format!("off-{seat}"), "stop", json!({ "instance": key, "missing_ok": true }))?;
        }
    }
    steps.must("waited", "board.update", json!({ "id": id, "fields": { "waiting": "" } }))?;
    let mut said = json!({
        "topic": format!("review.{}", weighed.came), "card": id, "review": council_key(council, id),
        "project": steps.text("project"), "words": weighed.words, "approved": weighed.approved, "seats": seats,
    });
    if weighed.came != "undecided" {
        said["by"] = json!(weighed.by);
        said["against"] = json!(weighed.against);
    }
    steps.must("verdict", "emit", said)?;
    Some(())
}

/// The card's policy, or its column's, changed: what it now says is
/// taken in for the card, where something of its review is under way or
/// waits for a person. `cells` is what changed, and `column` whether it was
/// the column's row.
pub fn retake(steps: &mut Steps, id: &str, cells: &[String], column: bool) -> Option<()> {
    let Some(mut entry) = entry(steps, id) else { return Some(()) };
    let project = steps.text("project");
    // One that waits for a person, nobody being there to look, or too
    // few, is looked at again as it is now arranged.
    if entry.get("person") == Some(&Value::Bool(true)) && !column {
        // What it keeps is changed last: asked again after, this run finds it changed and ends.
        let due = json!({ "topic": "review.due", "card": id, "project": project, "stage": row_text(steps, "column"), "note": "" });
        steps.must("due-again", "emit", due)?;
        steps.must("unwaited", "drop", json!({ "from": "reviewing", "by": "card", "is": id }))?;
        return Some(());
    }
    if shown(entry.get("review").unwrap_or(&Value::Null)).is_empty() {
        return Some(());
    }
    let card = steps.must("card", "board.get", json!({ "id": id }))?;
    let layered = layered(steps, &card);
    let council = entry.get("council").cloned().unwrap_or(Value::Null);
    let said = says(steps, &card);
    if council.is_null() {
        // Reviewed together: the review under way is told, as of a row
        // changed; a change of the column's own seats or approvals it has
        // been told of as the row was taken in.
        if column && !cells.iter().any(|cell| cell == "seating" || cell == "decides") {
            return Some(());
        }
        let row = steps.about("row").as_object().cloned().unwrap_or_default();
        let word = policy::word(&arranged(&row), &row, &own_of(&card));
        let told = json!({
            "topic": "review.arranged", "project": project, "stage": row_text(steps, "column"), "card": id,
            "arranged": word, "in_flight": row_text(steps, "in_flight"),
        });
        steps.must("told", "emit", told)?;
        return steps
            .must(
                "said",
                "emit",
                json!({ "topic": "card.council", "card": id, "project": project, "said": said }),
            )
            .map(|_| ());
    }
    if policy::seating(&layered) != "each" {
        if row_text(steps, "in_flight") != "restart" {
            let said = format!(
                "{said}; its council goes on as it began, its row saying it finishes what is under way"
            );
            return steps
                .must(
                    "said",
                    "emit",
                    json!({ "topic": "card.council", "card": id, "project": project, "said": said }),
                )
                .map(|_| ());
        }
        for (seat, key) in council["live"].as_object().cloned().unwrap_or_default() {
            steps.must(&format!("off-{seat}"), "stop", json!({ "instance": key, "missing_ok": true }))?;
        }
        steps.must("waited", "board.update", json!({ "id": id, "fields": { "waiting": "" } }))?;
        let said =
            format!("{said}; its council is called off, and it is reviewed again as it is now arranged");
        steps.must(
            "said",
            "emit",
            json!({ "topic": "card.council", "card": id, "project": project, "said": said }),
        )?;
        let due = json!({ "topic": "review.due", "card": id, "project": project, "stage": row_text(steps, "column"), "note": "" });
        steps.must("due-again", "emit", due)?;
        return steps
            .must("ended", "drop", json!({ "from": "reviewing", "by": "card", "is": id }))
            .map(|_| ());
    }
    let mut now = taken(&layered);
    // A change that does not reach this card (its own says the field) is
    // nothing to it, and nothing is said.
    let same = ["seats", "needed", "decides", "picks"].iter().all(|cell| now[*cell] == council[*cell]);
    if same {
        return Some(());
    }
    let was_seats = council["seats"].as_i64().unwrap_or(1);
    let all = marks(&council);
    let marked: Vec<i64> = all.iter().map(|mark| mark.seat).collect();
    let mut live = council["live"].as_object().cloned().unwrap_or_default();
    let live_seats: Vec<i64> = live.keys().filter_map(|seat| seat.parse().ok()).collect();
    let seats = now["seats"].as_i64().unwrap_or(1);
    let changes = policy::retaken(&live_seats, &marked, seats);
    let at = seq(steps);
    for seat in &changes.off {
        let key = live.remove(&seat.to_string()).unwrap_or(Value::Null);
        steps.must(&format!("off-{seat}"), "stop", json!({ "instance": key, "missing_ok": true }))?;
    }
    for seat in &changes.ask {
        live.insert(seat.to_string(), json!(seat_key(id, &at, *seat)));
    }
    now["at"] = council["at"].clone();
    now["live"] = Value::Object(live);
    now["marks"] = council["marks"].clone();
    entry.insert("council".into(), now.clone());
    let mut words = vec![said];
    if !changes.ask.is_empty() {
        words.push(format!("seat {} asked", list(&changes.ask)));
    }
    if !changes.off.is_empty() {
        words.push(format!("seat {} called off, having not marked it", list(&changes.off)));
    }
    let uncounted: Vec<i64> = changes.uncounted.iter().copied().filter(|seat| *seat <= was_seats).collect();
    if !uncounted.is_empty() {
        words.push(format!("the mark of seat {} kept and no longer counted", list(&uncounted)));
    }
    let said = words.join("; ");
    steps.must(
        "said",
        "emit",
        json!({ "topic": "card.council", "card": id, "project": project, "said": said }),
    )?;
    for seat in &changes.ask {
        start(steps, id, &now, *seat)?;
    }
    weigh(steps, id, &now)?;
    // What it keeps is changed last: asked again after, this run finds the
    // council as it is now, nothing to take in, and ends.
    steps.must("retaken", "keep", json!({ "in": "reviewing", "by": "card", "what": entry })).map(|_| ())
}

fn list(seats: &[i64]) -> String {
    seats.iter().map(i64::to_string).collect::<Vec<_>>().join(", ")
}

/// How the stage's row reviews, as one word (`review/seats/needed`).
pub fn arranged(row: &Map<String, Value>) -> String {
    let cell = |cell: &str| shown(row.get(cell).unwrap_or(&Value::Null));
    format!("{}/{}/{}", cell("review"), cell("seats"), cell("needed"))
}

/// A card that leaves the column, or the board, has its council's seats
/// still looking called off.
pub fn left(steps: &mut Steps, id: &str) -> Option<()> {
    let Some(entry) = entry(steps, id) else { return Some(()) };
    let council = entry.get("council").cloned().unwrap_or(Value::Null);
    let marked: Vec<i64> = marks(&council).iter().map(|mark| mark.seat).collect();
    for (seat, key) in council["live"].as_object().cloned().unwrap_or_default() {
        if !marked.contains(&seat.parse().unwrap_or(0)) {
            steps.must(&format!("gone-{seat}"), "stop", json!({ "instance": key, "missing_ok": true }))?;
        }
    }
    Some(())
}
