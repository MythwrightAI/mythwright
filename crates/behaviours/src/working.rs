//! `std/working`: a column where cards are worked, as the shipped
//! blueprint of the same name does it (`blueprints/std/working.bp`,
//! version 17), decided in Rust.
//!
//! An agent of the row's role does what a card asks, on a branch of its
//! own, in a round (`std/lane-round`). Worked, the card goes to `pass`. As
//! many are worked at once as the role has agents; the rest wait their
//! turn in the column. Sent back, put in the column again, or answered
//! where its agent asked, a card is taken up again by the same agent in the
//! same conversation, worktree and branch. What the stage keeps of a card
//! it keeps on the card. The row can be changed while work is under way,
//! and this takes what it now says where it is.
//!
//! Each run is the text's handler of the same name, deciding the text's
//! steps under their names. What the text called is done here: the look
//! at the column (`std/due`), the check of the row (`std/looked`), the
//! cards a stage before this one left in hand (`std/resumed`), what was
//! owed at a start (`std/owed`) and a card's place tidied
//! (`std/cleared`).

#[path = "grant.rs"]
mod grant;
#[path = "released.rs"]
mod released;

use behaviour::View;
use serde_json::{Value, json};

use crate::ruling;
use crate::stage::{
    self, Handler, handler, heard, heard_or, heard_text, is, its_own, kept, over, row, row_or, row_text,
};
use crate::stepped::{Did, Stands, Steps, ended, shown, truthy};

pub const NAME: &str = "std/working";
/// What it is for, in a sentence: shown where blueprints are listed.
pub const DESCRIPTION: &str = "A column where cards are worked by the fleet's agents.";
pub const VERSION: &str = "27";

const ROW: &str = "The stage's row of the project's `stages`, as the fleet read it, with what the fleet says of \
                   every stage beside it: `column`, `role`, `agents` (how many the role has), `pass` (and \
                   `hands_to`, where that comes to), `next_after`, `rounds`, `picks`, `after_restart`, \
                   `restarts`, `moved_away`, the rule it is (`driven`, `paused`, `gives`, `gives_to`), which \
                   cards it is for (`only`, `skip`), and \
                   `push`, `fetch`, `base`, `remote` and `key`.";

/// What it hears, in the text's order, each by the text's handler's name;
/// what the row changed comes to is taken in first.
fn heard_by() -> Vec<Handler> {
    let column = "${params.row.column}";
    let project = "${params.project}";
    vec![
        handler("updated", "instance.active", json!({})).own(),
        handler("looked", "instance.active", json!({})).own(),
        handler("arrived", "board.item.moved", json!({ "project": project, "to": column })),
        handler("added", "board.item.created", json!({ "project": project, "status": column })),
        handler("first", "instance.active", json!({})).own(),
        handler("staffed", "fleet.arranged", json!({ "project": project })),
        handler("listening", "pool.listening", json!({ "pool": "${params.pool}" })).tree(),
        handler("took", "instance.active", json!({})).own(),
        handler("begun", "stage.due", json!({ "project": project, "stage": column })),
        handler("pressed", "board.item.pressed", json!({ "project": project, "status": column })),
        handler("cleared", "after.clear", json!({ "project": project })),
        handler(
            "unmerged",
            "board.item.moved",
            json!({ "project": project, "from": "${params.row.hands_to}" }),
        ),
        handler("tidying", "stage.tidy", json!({ "project": project })),
        handler("unboarded", "board.item.removed", json!({ "project": project })),
        // A place is given by the stage's pool, or by the stage itself where it has none: both of its tree,
        // and nobody else's word that one was given is taken (card 1645).
        handler("go", "pool.granted", json!({ "pool": "${params.pool}" })).tree().by("${event.data.as}"),
        // A card's name the stage was refused, another having asked for it first, is free again: told by its
        // pool, to the stage that was refused it alone (card 1645).
        handler("freed", "pool.freed", json!({ "pool": "${params.pool}" })).tree().by("${event.data.as}"),
        handler("once_more", "stage.again", json!({ "project": project, "stage": column }))
            .by("${event.data.card}"),
        handler("resumed", "stage.resumed", json!({ "project": project, "stage": column }))
            .by("${event.data.card}"),
        handler("back", "board.item.moved", json!({ "project": project, "to": "doing" }))
            .by("${event.data.id}"),
        handler("answered", "card.answered", json!({ "project": project })).by("${event.data.card}"),
        handler("away", "board.item.moved", json!({ "project": project, "from": "doing" })),
        handler("done", "board.item.moved", json!({ "project": project, "to": "done" })),
        handler("started", "system.started", json!({})),
        handler("tidied", "stage.tidy", json!({ "project": project })).by("${event.data.card}"),
        handler("assigned", "board.item.updated", json!({ "project": project, "status": column })),
        handler("regiven", "board.item.updated", json!({ "project": project, "status": "doing" })),
    ]
}

pub fn behaviour() -> Stands {
    let mut does = stage::DOES.to_vec();
    does.extend([
        "board.settle",
        "rows.read",
        "agent.let_go",
        "place.clear",
        "record.lead",
        "agent.assign",
        "text.put",
    ]);
    let mut meta = stage::meta(NAME, VERSION, DESCRIPTION, ROW, &heard_by(), &does);
    meta.asked_as_carried = true;
    meta.does.push("board.after".into());
    meta.does.push("agent.released".into());
    for (name, topic) in [("short", "agent.slot.stopped"), ("removed", "agent.slot.removed")] {
        meta.hears.push(handler(name, topic, json!({"project":"${params.project}"})).hears());
    }
    let mut departed = handler(
        "departed",
        "board.item.moved",
        json!({ "project": "${params.project}", "from": "${params.row.column}" }),
    )
    .hears();
    // A round claiming its own grant has already left the queue.
    departed.when = Some("event.data.to != 'doing' || event.data.through != 'std/lane-round'".into());
    meta.hears.push(departed);
    Stands { meta, next }
}

/// Until 24 removal only prompted a look at what was waiting; until 27 the
/// column was looked at only where the row had changed.
pub fn was() -> Vec<Stands> {
    ["18", "19", "20", "21", "22", "23", "24", "25", "26"]
        .into_iter()
        .map(|version| {
            let mut was = behaviour();
            was.meta.version = version.into();
            was.meta.asked_as_carried = false;
            if version == "26" {
                was.next = |view| decide(view, 26);
                return was;
            }
            was.meta.hears.retain(|h| !matches!(h.name.as_deref(), Some("short" | "removed")));
            was.meta.does.retain(|action| action != "agent.released");
            if version == "25" {
                was.next = |view| decide(view, 25);
                return was;
            }
            was.meta.hears.retain(|h| h.name.as_deref() != Some("departed"));
            was.meta.does.retain(|action| action != "board.after");
            was.next = if version == "24" { |view| decide(view, 24) } else { |view| decide(view, 23) };
            was
        })
        .collect()
}

/// What is next for `view`.
pub fn next(view: &View) -> Value {
    decide(view, 27)
}

fn decide(view: &View, version: u8) -> Value {
    let stop_removed = version >= 24;
    let recheck = version >= 25;
    let recover = version >= 26;
    let again = version >= 27;
    let mut steps = Steps::new(view);
    let came = match view.by.as_str() {
        "" => begins(&mut steps),
        "on_update" if again => stage::carried(&mut steps),
        "updated" => updated(&mut steps, recover, again),
        "looked" => looked(&mut steps),
        "arrived" => {
            let note = heard_or(&steps, "/data/note", json!(""));
            due_said(&mut steps, "/data/id", note, false)
        }
        "added" => due_said(&mut steps, "/data/id", json!(""), false),
        // The row given is taken in first: `updated` looks with it.
        "first" | "staffed" if again && stage::row_waits(&steps) => Some(()),
        "first" => first(&mut steps, again),
        "staffed" => staffed(&mut steps),
        "listening" => listening(&mut steps),
        "took" => took(&mut steps),
        "begun" => begun(&mut steps, recheck),
        "freed" => freed(&mut steps),
        "pressed" => pressed(&mut steps),
        "cleared" => cleared(&mut steps),
        "unmerged" => unmerged(&mut steps),
        "unboarded" if stop_removed => stop_round(&mut steps).and_then(|_| tidying(&mut steps)),
        "tidying" | "unboarded" => tidying(&mut steps),
        "go" => grant::go(&mut steps, recheck, recover),
        "once_more" => once_more(&mut steps, recheck),
        "resumed" => resumed(&mut steps, recover),
        "back" => back(&mut steps),
        "answered" => answered(&mut steps),
        "away" => away(&mut steps),
        "done" => done(&mut steps),
        "started" => started(&mut steps),
        "tidied" => tidied(&mut steps),
        "departed" if recheck => withdraw(&mut steps),
        "assigned" if recheck && changed_after(&steps) => changed(&mut steps),
        "assigned" => ruling::assigned(&mut steps),
        "regiven" => ruling::regiven(&mut steps),
        _ => Some(()),
    };
    let came = if recover && matches!(view.by.as_str(), "short" | "removed" | "staffed" | "started") {
        came.and_then(|_| released::look(&mut steps))
    } else {
        came
    };
    match came {
        Some(()) => ended(json!({})),
        None => steps.answer(),
    }
}

/// Whether the role has somebody (`params.row.agents != 0`).
pub(crate) fn staffed_now(steps: &Steps) -> bool {
    !is(&row(steps, "agents"), 0)
}

pub(crate) fn card_said(steps: &Steps, path: &str) -> String {
    heard_text(steps, path)
}

/// A stage that begins with agents has the cards already in its column to
/// take up, once it is listening (`first`), and what was left in hand by
/// one that was here before it (`took`). What it keeps of its row is what
/// the row changed is held against.
fn begins(steps: &mut Steps) -> Option<()> {
    let set = json!({ "catch_up": over(&row(steps, "agents"), 0), "anew": true, "row": steps.about("row") });
    steps.must("begun", "set", set)?;
    Some(())
}

/// What the text's `on_update` did: where the role came to have somebody,
/// or the column, what is pressed here or when the next card is taken
/// changed, the column is looked at again (`first`). From version 27
/// (`again`) that look is owed each time it is given its row with somebody
/// there, noted as it is given it ([`stage::carried`]).
fn updated(steps: &mut Steps, recover: bool, again: bool) -> Option<()> {
    if !its_own(steps) {
        return Some(());
    }
    // Where the row changed, this run looks at the column itself: what
    // else hears that the stage is active (`first`) weighed it before the
    // row was taken in, where the text's `on_update` had taken it in first.
    if taken(steps, again)? {
        catch_up(steps)?;
        if recover {
            released::look(steps)?;
        }
    }
    Some(())
}

fn taken(steps: &mut Steps, again: bool) -> Option<bool> {
    stage::take(steps, |steps, changed| {
        if again {
            return Some(serde_json::Map::new());
        }
        let again = changed.staffed()
            && (changed.came_to_have()
                || changed.moved("column")
                || changed.moved("actions")
                || changed.moved("next_after")
                // The rule resumed, its cards no longer moved on by hand, or
                // given otherwise: what waited may be taken now.
                || changed.moved("paused")
                || changed.moved("driven")
                || changed.moved("gives"))
            // Which cards it is for: a card waiting here it is no longer for passes through.
            || changed.moved("only")
            || changed.moved("skip");
        let mut set = serde_json::Map::new();
        set.insert("catch_up".into(), json!(truthy(&kept(steps, "catch_up")) || again));
        Some(set)
    })
}

/// Each time the stage is as its row now says, its row is looked at, and
/// what in it would leave a card stuck is said (`std/looked`).
fn looked(steps: &mut Steps) -> Option<()> {
    if !its_own(steps) || steps.text("channel").is_empty() {
        return Some(());
    }
    let usual = json!([
        { "order": 10, "does": "std/work" },
        { "order": 20, "does": "std/keep" },
        { "order": 30, "does": "std/send" },
    ]);
    stage::looked(steps, json!({ "works": true }), usual)
}

/// A card arrived in the column, or was added there, or the last of what
/// held it was pressed: it is due what the stage does, said as an event of
/// the stage's own.
pub(crate) fn due_said(steps: &mut Steps, card: &str, note: Value, clear: bool) -> Option<()> {
    let mut said = json!({
        "topic": "stage.due",
        "card": heard(steps, card),
        "project": steps.text("project"),
        "stage": row_text(steps, "column"),
        "note": note,
    });
    if clear {
        said["clear"] = json!(true);
    }
    let key = steps.view.by.clone();
    steps.must(&key, "emit", said)?;
    Some(())
}

/// When the stage is first listening with somebody in its role, and each
/// time it becomes so again: the cards in its column are looked at. Where
/// it looks `again` with its row as it was, those in hand too, whose worker
/// may have gone as the role emptied; as a stage begins `took` finds them.
fn first(steps: &mut Steps, again: bool) -> Option<()> {
    if !its_own(steps) {
        return Some(());
    }
    let owed = truthy(&kept(steps, "catch_up")) || steps.view.done("taken").is_some();
    catch_up(steps)?;
    if again && owed && !truthy(&kept(steps, "anew")) {
        released::look(steps)?;
    }
    Some(())
}

/// And when the fleet has been arranged again, where that is said later.
/// The row changed is taken in where the stage hears it is active again
/// (`updated`), and only there, as the text's `on_update` took it in one
/// place: heard first, this finds nothing to catch up on yet, and `first`
/// looks once it has been taken in.
fn staffed(steps: &mut Steps) -> Option<()> {
    catch_up(steps)
}

fn catch_up(steps: &mut Steps) -> Option<()> {
    if !truthy(&kept(steps, "catch_up")) && steps.view.done("taken").is_none() {
        return Some(());
    }
    steps.must("taken", "set", json!({ "catch_up": false }))?;
    stage::look(steps, "look", false)
}

/// The pool the cards here take turns in says that it is listening: each
/// card here is due again, and asks again.
fn listening(steps: &mut Steps) -> Option<()> {
    if !staffed_now(steps) {
        return Some(());
    }
    stage::look(steps, "look", false)
}

/// The stage is newly there: each card a stage before it was stopped with
/// in hand is found (`std/resumed`) and taken up again in its own turn
/// (`resumed`).
fn took(steps: &mut Steps) -> Option<()> {
    if !its_own(steps) || (!truthy(&kept(steps, "anew")) && steps.view.done("seen").is_none()) {
        return Some(());
    }
    steps.must("seen", "set", json!({ "anew": false }))?;
    if !staffed_now(steps) {
        return Some(());
    }
    let (project, column) = (steps.text("project"), row_text(steps, "column"));
    let cards =
        steps.step("again-cards", "rows.read", json!({ "project": project, "collection": "board" }))?;
    if !cards.ok {
        return Some(());
    }
    let asked = json!({ "items": cards.at("/rows"), "doing": "doing", "worked": [column] });
    let left = crate::stepped::answered("work.left", asked);
    let found = left.or("/found", json!([])).as_array().cloned().unwrap_or_default();
    for (nth, one) in found.iter().enumerate() {
        let said = json!({
            "topic": "stage.resumed", "card": one["id"], "moved": one["moved"], "project": project,
            "stage": column,
        });
        if steps.step(&format!("again-{nth}"), "emit", said)?.failed {
            break;
        }
    }
    Some(())
}

/// A card here is due what the stage does with one: its turn is asked
/// for, it waits on others or for something to be pressed, or nothing.
fn begun(steps: &mut Steps, recheck: bool) -> Option<()> {
    let id = card_said(steps, "/data/card");
    due(steps, id, recheck)
}

/// A card's name its pool refused this stage, another having asked for it
/// first, is free again: the card is due as it was, and asks once more.
/// Told to another stage, it is that one's.
fn freed(steps: &mut Steps) -> Option<()> {
    if *heard(steps, "/data/to") != own(steps) {
        return Some(());
    }
    let id = card_said(steps, "/data/as");
    due(steps, id, false)
}

/// What a stage does with a card due here (`id`).
fn due(steps: &mut Steps, id: String, recheck: bool) -> Option<()> {
    // A card the stage is not for passes through, whoever is in its role.
    let (project, column) = (steps.text("project"), row_text(steps, "column"));
    let card = steps.step("card", "board.get", json!({ "id": id }))?;
    if card.text_or("/status", "") == column
        && let Some(passed) = crate::passing::passes(steps, &id, &card, &row_text(steps, "hands_to"))?
    {
        return crate::passing::on(steps, &id, &passed);
    }
    if !staffed_now(steps) {
        return Some(());
    }
    // A retry refused at its grant is still in hand. Only its own
    // stage should ask again when the board clears its dependencies.
    if recheck
        && heard(steps, "/data/clear") == true
        && card.at("/status") == "doing"
        && card.at("/more/taken") == &row(steps, "column")
        && grant::turn(steps, &card)?.text_or("/came", "") == "round"
    {
        return request(steps, &id, &card);
    }
    let asked = json!({
        "found": card.ok,
        "status": card.text_or("/status", ""),
        "here": column,
        "after": card.or("/more/after", json!([])),
        "clear": heard_or(steps, "/data/clear", json!(false)),
        "item": id,
        "actions": row_or(steps, "actions", json!([])),
        "pressed": card.or("/pressed", json!([])),
        "moved": card.or("/moved", json!([])),
    });
    let due = steps.decided("due", "work.due", asked)?;
    let mut came = due.text_or("/came", "");
    // Its turn is asked only where the rule takes it now: not while it is
    // paused or moved on by hand, nor one given to a person.
    if came == "turn" && !ruling::taking(steps, &card, "waits")? {
        came = String::new();
    }
    if came == "held" {
        steps.must("hold", "board.hold", json!({ "id": id }))?;
    }
    if came == "waits" {
        ask_after(steps, &id)?;
    }
    let mut board = Did::skipped();
    if came == "turn" && row_text(steps, "next_after") == "merged" {
        board = steps.must("board", "board.list", json!({ "project": project }))?;
    }
    let ahead = ahead(steps, &id, &card, &board)?;
    let behind = ahead.text_or("/came", "") == "behind";
    if came == "turn" && !behind {
        request(steps, &id, &card)?;
    }
    Some(())
}

fn request(steps: &mut Steps, id: &str, card: &Did) -> Option<()> {
    let pool = steps.text("pool");
    if !pool.is_empty() {
        let asked = json!({
            "topic": "pool.asked", "pool": pool, "about": id, "as": id,
            "priority": card.or("/ranked/priority", json!(0)),
        });
        steps.must("turn", "emit", asked)?;
    } else {
        let granted = json!({
            "topic": "pool.granted", "pool": "", "to": format!("key:{id}"), "as": id, "waited": false,
            "for": own(steps),
        });
        steps.must("at_once", "emit", granted)?;
    }
    Some(())
}

/// A queued name may also hold a place. Withdraw only its request.
fn withdraw(steps: &mut Steps) -> Option<()> {
    let pool = steps.text("pool");
    if !pool.is_empty() {
        let said = json!({ "topic": "pool.released", "pool": pool, "withdraw": heard(steps, "/data/id") });
        steps.must("withdraw", "emit", said)?;
    }
    Some(())
}

fn changed_after(steps: &Steps) -> bool {
    heard(steps, "/data/changed").as_array().is_some_and(|fields| fields.iter().any(|field| field == "after"))
}

fn waits(steps: &mut Steps, id: &str) -> Option<bool> {
    let checked = steps.step("after", "board.after", json!({ "id": id, "done": "done" }))?;
    Some(checked.failed || checked.at("/came") == "waits")
}

fn changed(steps: &mut Steps) -> Option<()> {
    let id = card_said(steps, "/data/id");
    if waits(steps, &id)? {
        withdraw(steps)?;
        return ask_after(steps, &id);
    }
    ruling::assigned(steps)
}

fn ask_after(steps: &mut Steps, id: &str) -> Option<()> {
    let said = json!({ "topic": "after.asked", "card": id, "project": steps.text("project") });
    steps.must("held", "emit", said)?;
    Some(())
}

/// This stage's own instance: whom a place it is given is for.
fn own(steps: &Steps) -> Value {
    steps.view.instance.get("id").cloned().unwrap_or(Value::Null)
}

/// Whether the card waits behind one worked from here that is not merged
/// yet, where the board was read for it; and that is said of it where it
/// says something else now.
fn ahead(steps: &mut Steps, id: &str, card: &Did, board: &Did) -> Option<Did> {
    if !board.ok {
        return Some(Did::skipped());
    }
    let asked = json!({
        "item": id,
        "status": card.text_or("/status", ""),
        "here": row(steps, "column"),
        "doing": "doing",
        "hands_to": row_text(steps, "hands_to"),
        "done": "done",
        "next_after": row_text(steps, "next_after"),
        "items": board.at("/items"),
        "waiting": card.text_or("/more/waiting", ""),
    });
    let ahead = steps.decided("ahead", "work.ahead", asked)?;
    if ahead.holds("/news") {
        let said = json!({
            "topic": "pool.waiting", "pool": steps.text("pool"), "project": steps.text("project"),
            "about": id, "limit": 1, "why": ahead.at("/why"),
        });
        steps.must("behind", "emit", said)?;
    }
    Some(ahead)
}

/// The last of what held a card here was pressed: it is due.
fn pressed(steps: &mut Steps) -> Option<()> {
    if !truthy(heard(steps, "/data/released")) {
        return Some(());
    }
    due_said(steps, "/data/id", json!(""), false)
}

/// The cards a card waited on are done: it is due, and is not asked again.
fn cleared(steps: &mut Steps) -> Option<()> {
    if !staffed_now(steps) {
        return Some(());
    }
    due_said(steps, "/data/card", json!(""), true)
}

/// Where the next card is taken only once none worked from here waits
/// unmerged, a card that goes on from where this stage handed it may be
/// what the cards here waited behind: each is due again. One a person
/// passed to done from where what is passed by hand is merged is looked
/// at once it is tidied (`tidying`).
fn unmerged(steps: &mut Steps) -> Option<()> {
    if row_text(steps, "next_after") != "merged" || !staffed_now(steps) {
        return Some(());
    }
    if !by_hand_to_done(steps) {
        stage::look(steps, "look", false)?;
    }
    Some(())
}

/// Whether a person passed the card to done from a column whose stage
/// merges what is passed by hand (`event.data.through == null &&
/// event.data.from in params.merged_by_hand && event.data.to == "done"`).
fn by_hand_to_done(steps: &Steps) -> bool {
    let from = heard(steps, "/data/from");
    let by_hand = steps.about("merged_by_hand").as_array().is_some_and(|all| all.contains(from));
    heard(steps, "/data/through").is_null() && by_hand && heard_text(steps, "/data/to") == "done"
}

fn tidying(steps: &mut Steps) -> Option<()> {
    if row_text(steps, "next_after") != "merged" || !staffed_now(steps) {
        return Some(());
    }
    stage::look(steps, "look", false)
}

/// A card given to its agent again without having left where it is worked
/// asks for its turn as it did when due.
fn once_more(steps: &mut Steps, recheck: bool) -> Option<()> {
    let id = card_said(steps, "/data/card");
    let card = if steps.text("pool").is_empty() {
        Did::skipped()
    } else {
        steps.step("card", "board.get", json!({ "id": id }))?
    };
    if recheck && truthy(card.at("/more/after")) && waits(steps, &id)? {
        return ask_after(steps, &id);
    }
    request(steps, &id, &card)
}

/// A card a stage before this one left in hand is taken up again in its
/// own turn, where it is still left so and nobody has moved it since it
/// was found: looked at as it was found, a card its own first round had
/// taken meanwhile lost what it was told.
fn resumed(steps: &mut Steps, recover: bool) -> Option<()> {
    let (id, pool) = (card_said(steps, "/data/card"), steps.text("pool"));
    let card = steps.step("card", "board.get", json!({ "id": id }))?;
    if !card.ok {
        return Some(());
    }
    if recover && released::recover(steps, &card, &id)? {
        return Some(());
    }
    let item = json!({
        "id": id,
        "status": card.at("/status"),
        "taken": card.text_or("/more/taken", ""),
        "again": card.or("/more/again", json!([])),
        "moved": card.or("/moved", json!([])),
        "seen": heard_or(steps, "/data/moved", json!([])),
    });
    let asked = json!({ "items": [item], "doing": "doing", "worked": [row(steps, "column")] });
    let left = steps.decided("left", "work.left", asked)?;
    if left.at("/given/0").is_null() {
        return Some(());
    }
    if !pool.is_empty() {
        steps.must("freed", "emit", json!({ "topic": "pool.released", "pool": pool, "as": id }))?;
    }
    steps.step("marked", "board.update", json!({ "id": id, "fields": { "again": ["resumed", ""] } }))?;
    let said = json!({ "topic": "stage.again", "card": id, "project": steps.text("project"), "stage": row(steps, "column") });
    steps.must("again", "emit", said)?;
    Some(())
}

/// Sent back, from review or whatever looked at it after, a card that was
/// worked from here goes round again, told what was said.
fn back(steps: &mut Steps) -> Option<()> {
    if *heard(steps, "/data/from") == row(steps, "column") {
        return ruling::by_hand(steps);
    }
    let id = card_said(steps, "/data/id");
    let card = steps.step("card", "board.get", json!({ "id": id }))?;
    if card.at("/more/taken") == &row(steps, "column") && staffed_now(steps) {
        let said = json!({ "topic": "stage.again", "card": id, "project": steps.text("project"), "stage": row(steps, "column") });
        steps.must("again", "emit", said)?;
    }
    Some(())
}

/// What someone says on a card while it waits on what its agent asked is
/// the answer: the card is taken up again with it.
fn answered(steps: &mut Steps) -> Option<()> {
    if !staffed_now(steps) {
        return Some(());
    }
    let id = card_said(steps, "/data/card");
    let card = steps.step("card", "board.get", json!({ "id": id }))?;
    let mut kept = Did::skipped();
    if card.at("/more/taken") == &row(steps, "column") {
        let fields = json!({ "again": ["answer", heard(steps, "/data/body")] });
        kept = steps.must("kept", "board.update", json!({ "id": id, "fields": fields }))?;
    }
    if kept.ok {
        let said = json!({ "topic": "stage.again", "card": id, "project": steps.text("project"), "stage": row(steps, "column") });
        steps.must("again", "emit", said)?;
    }
    Some(())
}

/// A card somebody moved out of doing while its agent was at it: its
/// round is stopped, as the row says (`moved_away`), and the card keeps
/// that it was taken out of its agent's hands.
fn away(steps: &mut Steps) -> Option<()> {
    if !heard(steps, "/data/through").is_null() {
        return Some(());
    }
    let id = card_said(steps, "/data/id");
    let card = steps.step("card", "board.get", json!({ "id": id }))?;
    let mut came = Did::skipped();
    if card.ok {
        let asked = json!({
            "from": heard(steps, "/data/from"),
            "to": heard(steps, "/data/to"),
            "here": row(steps, "column"),
            "doing": "doing",
            "taken": card.text_or("/more/taken", ""),
            "again": card.or("/more/again", json!([])),
            "how": row_or(steps, "moved_away", json!("")),
            "moves": heard(steps, "/data/moves"),
        });
        came = steps.decided("away", "work.away", asked)?;
    }
    // Its round may end, and another be begun for a later move, between
    // the card read here and what is done of it: neither what that round
    // keeps on the card nor that round is what this move was away from.
    if came.text_or("/came", "") == "stop" {
        let fields = json!({ "again": came.at("/again") });
        let was = json!({ "again": card.or("/more/again", json!([])) });
        steps.step("kept", "board.update", json!({ "id": id, "fields": fields, "was": was }))?;
        let mut stop = json!({ "instance": format!("round-{id}"), "missing_ok": true });
        let moves = heard(steps, "/data/moves");
        if moves.is_u64() {
            stop["unless"] = json!({ "param": "heard", "at_least": moves });
        }
        steps.must("stopped", "stop", stop)?;
    }
    if row_text(steps, "next_after") == "merged" && staffed_now(steps) {
        stage::look(steps, "look", false)?;
    }
    Some(())
}

/// Removal ends the round just as Done does, but leaves the branch and worktree alone.
fn stop_round(steps: &mut Steps) -> Option<()> {
    let id = card_said(steps, "/data/id");
    steps.must("over", "stop", json!({ "instance": format!("round-{id}"), "missing_ok": true }))?;
    Some(())
}

/// A card that was worked from here is done: a round that still has it is
/// ended, and its place is to be tidied away, but where a person passed it
/// from a column whose stage merges what is passed by hand.
fn done(steps: &mut Steps) -> Option<()> {
    stop_round(steps)?;
    let id = card_said(steps, "/data/id");
    let from = heard(steps, "/data/from");
    let by_hand = steps.about("merged_by_hand").as_array().is_some_and(|all| all.contains(from));
    if !heard(steps, "/data/through").is_null() || !by_hand {
        let said = json!({ "topic": "stage.tidy", "card": id, "project": steps.text("project") });
        steps.must("tidy", "emit", said)?;
    }
    Some(())
}

/// The daemon has started: a card moved as it went down, with nobody told,
/// has its move said now (`std/owed`).
fn started(steps: &mut Steps) -> Option<()> {
    steps.step("owed", "board.settle", json!({ "project": steps.text("project") }))?;
    Some(())
}

/// Its place is tidied away (`std/cleared`): the worktree of a card this
/// stage took is removed, and its branch with it when nothing would be
/// lost; the card is then nobody's to work; and what was kept, or what git
/// would not do, is said where the work was reported.
fn tidied(steps: &mut Steps) -> Option<()> {
    let id = card_said(steps, "/data/card");
    let card = steps.step("card", "board.get", json!({ "id": id }))?;
    if card.at("/more/taken") != &row(steps, "column") {
        return Some(());
    }
    let remote = row(steps, "remote");
    let remote = if remote.is_null() { json!("origin") } else { remote };
    let cleared = steps.step("cleared", "place.clear", json!({ "item": id, "remote": remote }))?;
    steps.step("let_go", "board.update", json!({ "id": id, "fields": { "taken": "" } }))?;
    steps.step("unsaid", "board.update", json!({ "id": id, "fields": { "again": [] } }))?;
    let asked = json!({
        "item": id,
        "came": cleared.text_or("/came", ""),
        "why": cleared.text_or("/why", ""),
        "failed": cleared.failed,
        "error": cleared.error.clone().unwrap_or_default(),
        "remote": remote,
        "branch": cleared.text_or("/branch", ""),
    });
    let says = crate::stepped::answered("place.tidied", asked).text_or("/says", "");
    let channel = steps.text("channel");
    if !channel.is_empty() && !says.is_empty() {
        steps.must("said", "channel.post", json!({ "channel": channel, "body": says }))?;
    }
    Some(())
}
