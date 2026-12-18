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
pub const VERSION: &str = "23";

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
    Stands { meta: stage::meta(NAME, VERSION, DESCRIPTION, ROW, &heard_by(), &does), next }
}

/// The same under the versions before: before what a card's worker asks
/// or reports for a person went where its row and the card say (18),
/// before a stage was a rule of the bot's that gives each card it takes to
/// an agent and may be paused or moved on by hand (19), before a card
/// left said whose words its why is (20), and before a card moved away
/// stopped its round only where that round was begun before the move, and
/// kept that only where the card was as it read it (21), and before a card
/// it is not for passed through (22). A stage begun
/// under any of them goes on, with what it keeps, under what it is now:
/// what its row says nothing of is what it always did, and what it does
/// that it did not is to say whom a card is given to and whose words a card
/// left is, and to leave a round begun since a move be.
pub fn was() -> Vec<Stands> {
    ["18", "19", "20", "21", "22"]
        .into_iter()
        .map(|version| {
            let mut was = behaviour();
            was.meta.version = version.into();
            was
        })
        .collect()
}

/// What is next for `view`.
pub fn next(view: &View) -> Value {
    let mut steps = Steps::new(view);
    let came = match view.by.as_str() {
        "" => begins(&mut steps),
        "updated" => updated(&mut steps),
        "looked" => looked(&mut steps),
        "arrived" => {
            let note = heard_or(&steps, "/data/note", json!(""));
            due_said(&mut steps, "/data/id", note, false)
        }
        "added" => due_said(&mut steps, "/data/id", json!(""), false),
        "first" => first(&mut steps),
        "staffed" => staffed(&mut steps),
        "listening" => listening(&mut steps),
        "took" => took(&mut steps),
        "begun" => begun(&mut steps),
        "freed" => freed(&mut steps),
        "pressed" => pressed(&mut steps),
        "cleared" => cleared(&mut steps),
        "unmerged" => unmerged(&mut steps),
        "tidying" | "unboarded" => tidying(&mut steps),
        "go" => go(&mut steps),
        "once_more" => once_more(&mut steps),
        "resumed" => resumed(&mut steps),
        "back" => back(&mut steps),
        "answered" => answered(&mut steps),
        "away" => away(&mut steps),
        "done" => done(&mut steps),
        "started" => started(&mut steps),
        "tidied" => tidied(&mut steps),
        "assigned" => ruling::assigned(&mut steps),
        "regiven" => ruling::regiven(&mut steps),
        _ => Some(()),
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
/// changed, the column is looked at again (`first`).
fn updated(steps: &mut Steps) -> Option<()> {
    if !its_own(steps) {
        return Some(());
    }
    // Where the row changed, this run looks at the column itself: what
    // else hears that the stage is active (`first`) weighed it before the
    // row was taken in, where the text's `on_update` had taken it in first.
    if taken(steps)? {
        catch_up(steps)?;
    }
    Some(())
}

fn taken(steps: &mut Steps) -> Option<bool> {
    stage::take(steps, |steps, changed| {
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
/// time it becomes so again: the cards in its column are looked at.
fn first(steps: &mut Steps) -> Option<()> {
    if !its_own(steps) {
        return Some(());
    }
    catch_up(steps)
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
fn begun(steps: &mut Steps) -> Option<()> {
    let id = card_said(steps, "/data/card");
    due(steps, id)
}

/// A card's name its pool refused this stage, another having asked for it
/// first, is free again: the card is due as it was, and asks once more.
/// Told to another stage, it is that one's.
fn freed(steps: &mut Steps) -> Option<()> {
    if *heard(steps, "/data/to") != own(steps) {
        return Some(());
    }
    let id = card_said(steps, "/data/as");
    due(steps, id)
}

/// What a stage does with a card due here (`id`).
fn due(steps: &mut Steps, id: String) -> Option<()> {
    // A card the stage is not for passes through, whoever is in its role.
    let (project, column, pool) = (steps.text("project"), row_text(steps, "column"), steps.text("pool"));
    let card = steps.step("card", "board.get", json!({ "id": id }))?;
    if card.text_or("/status", "") == column
        && let Some(passed) = crate::passing::passes(steps, &id, &card, &row_text(steps, "hands_to"))?
    {
        return crate::passing::on(steps, &id, &passed);
    }
    if !staffed_now(steps) {
        return Some(());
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
        steps.must("held", "emit", json!({ "topic": "after.asked", "card": id, "project": project }))?;
    }
    let mut board = Did::skipped();
    if came == "turn" && row_text(steps, "next_after") == "merged" {
        board = steps.must("board", "board.list", json!({ "project": project }))?;
    }
    let ahead = ahead(steps, &id, &card, &board)?;
    let behind = ahead.text_or("/came", "") == "behind";
    if came == "turn" && !pool.is_empty() && !behind {
        let asked = json!({
            "topic": "pool.asked", "pool": pool, "about": id, "as": id,
            "priority": card.or("/ranked/priority", json!(0)),
        });
        steps.must("turn", "emit", asked)?;
    }
    if came == "turn" && pool.is_empty() && !behind {
        let granted = json!({
            "topic": "pool.granted", "pool": "", "to": format!("key:{id}"), "as": id, "waited": false,
            "for": own(steps),
        });
        steps.must("at_once", "emit", granted)?;
    }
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

/// A card's turn has come: a round of it begins (`std/lane-round`), and
/// what its ending comes to is done here.
fn go(steps: &mut Steps) -> Option<()> {
    let id = card_said(steps, "/data/as");
    // A place given to another, which asked by this card's name, is not the stage's to take (card 1645): a grant
    // that says nobody is from a pool kept from before it kept who asked, and taken as it was.
    let given_to = heard(steps, "/data/for");
    if id.is_empty() || (!given_to.is_null() && *given_to != own(steps)) {
        return Some(());
    }
    let (project, column, pool, channel) =
        (steps.text("project"), row_text(steps, "column"), steps.text("pool"), steps.text("channel"));
    let card = steps.step("card", "board.get", json!({ "id": id }))?;
    let mut board = Did::skipped();
    if card.ok && row_text(steps, "next_after") == "merged" {
        board = steps.must("board", "board.list", json!({ "project": project }))?;
    }
    let ahead = ahead(steps, &id, &card, &board)?;
    let behind = ahead.text_or("/came", "") == "behind";
    let mut turn = Did::skipped();
    if !behind {
        let asked = json!({
            "found": card.ok,
            "status": card.text_or("/status", ""),
            "here": column,
            "doing": "doing",
            "taken": card.text_or("/more/taken", ""),
            "again": card.or("/more/again", json!([])),
            "moved": card.or("/moved", json!([])),
            "most": row(steps, "rounds"),
            "to": row(steps, "pass"),
            "else_to": "review",
            "at": heard(steps, "/seq"),
            "rows": steps.about("segments"),
        });
        turn = steps.decided("turn", "work.turn", asked)?;
    }
    let mut round_due = turn.text_or("/came", "") == "round";
    // Taken from its column only where the rule takes it now: the rule may
    // have been paused, or the card given to a person, while it waited.
    let held_back =
        round_due && card.text_or("/status", "") == column && !ruling::taking(steps, &card, "waits")?;
    if held_back {
        round_due = false;
    }
    if !pool.is_empty() && !round_due {
        steps.must("gone", "emit", json!({ "topic": "pool.released", "pool": pool, "as": id }))?;
    }
    let waited = truthy(&heard_or(steps, "/data/waited", json!(false)));
    if card.ok && waited && !behind && !held_back {
        steps.must("taken", "emit", json!({ "topic": "card.taken", "card": id, "project": project }))?;
    }
    let mine = turn.holds("/mine");
    if mine && !card.text_or("/more/waiting", "").is_empty() && !waited {
        steps.must("caught_up", "emit", json!({ "topic": "card.taken", "card": id, "project": project }))?;
    }
    let mut taken = Did::skipped();
    if mine {
        let fields = json!({ "taken": column, "again": turn.at("/again") });
        taken = steps.step("mine", "board.update", json!({ "id": id, "fields": fields }))?;
    }
    if taken.failed && !channel.is_empty() {
        let body = format!(
            "{id} was not begun: the project's board keeps no `taken` of its cards, which is where a stage says \
             a card is its own while it is worked. Apply `std/board` to the project again, or give a board of \
             the project's own the fields `taken` (text) and `again` (list); then put the card in {column} again."
        );
        let detail = taken.error.clone().unwrap_or_default();
        steps.must(
            "unkept",
            "channel.post",
            json!({ "channel": channel, "body": body, "detail": detail }),
        )?;
    }
    if round_due && !mine {
        steps.step("told", "board.update", json!({ "id": id, "fields": { "again": turn.at("/again") } }))?;
    }
    // Where what its worker asks or reports for a person goes, as the
    // row and the card say when its round is begun.
    let asks = deciding::asks::of(
        &steps.about("row").as_object().cloned().unwrap_or_default(),
        &card.out.as_object().cloned().unwrap_or_default(),
    );
    // Given to the agent the rule says, in its history as the bot's doing,
    // before its round asks anybody: the round's turn goes to whom the
    // card names, as it always did.
    let mut given = Did::skipped();
    if round_due && !taken.failed {
        let asked = json!({
            "id": id, "column": column, "role": row_text(steps, "role"), "pick": row_text(steps, "picks"),
            "gives": row_text(steps, "gives"), "gives_to": row_or(steps, "gives_to", json!([])),
            "thread": format!("lane:{id}"),
        });
        given = steps.step("given", "agent.assign", asked)?;
    }
    let mut round = Did::skipped();
    if round_due && !taken.failed {
        let mut called = round_of(steps, &id, &card, &turn);
        // Given to an agent of another role a line of the rule names, the
        // card's work is asked of that role, whose agent the card names.
        if given.holds("/meant")
            && !given.text_or("/role", "").is_empty()
            && given.text_or("/role", "") != row_text(steps, "role")
        {
            called["with"]["role"] = given.at("/role").clone();
        }
        // On the card first, the round leaves saying it to this; in the
        // channel first, its agent's turn and the round say it there, as
        // they always did.
        called["with"]["posts"] = json!(if asks.first == "card" { "card" } else { "turn" });
        round = steps.step("round", "call", called)?;
    }
    if !round_due {
        return Some(());
    }
    steps.must("unasked", "agent.let_go", json!({ "under": format!("round-{id}") }))?;
    let now = steps.step("now", "board.get", json!({ "id": id }))?;
    let asked = json!({
        "gave": round.out,
        "failed": round.failed,
        "untaken": taken.failed,
        "tries": turn.at("/tries"),
        "reason": stage::reason(&round),
        "status": now.text_or("/status", ""),
        "here": column,
        "doing": "doing",
        "moved": now.or("/moved", json!([])),
        "heard": turn.at("/heard"),
        // Stopped as somebody gave it to another agent (`regiven`).
        "regiven": round.failed && now.at("/more/again/0") == "given",
    });
    let came = steps.decided("ended", "work.ended", asked)?;
    // Given by the rule to one agent and worked by another, which a row of
    // the card's list named for its work: it is given to the one that did it.
    let worked_by = round.text_or("/by", "");
    if given.holds("/given")
        && !round.failed
        && !worked_by.is_empty()
        && worked_by != given.text_or("/agent", "")
    {
        let to = json!({ "id": id, "column": column, "role": row_text(steps, "role"), "to": worked_by });
        steps.step("worked_by", "agent.assign", to)?;
    }
    // What its worker asks or reports for a person, where the round left
    // that to this: who leads the card, to be named, first.
    let on_card = round.text_or("/posts", "turn") == "card";
    let in_channel = asks.first == "channel";
    let mut saying = if on_card || in_channel { saying(&came, &round) } else { None };
    // Left with nobody's words, as where there was nobody to give it to, it
    // is said where the fleet reports, as the round said it.
    if let Some(("left", says, by)) = &saying
        && by.is_empty()
    {
        if on_card && !channel.is_empty() {
            steps.step("told", "channel.post", json!({ "channel": channel, "body": says }))?;
        }
        saying = None;
    }
    // What other agents' turns in the round reported, each said the same
    // way, on the card first.
    let reported: Vec<(String, String)> = match on_card && !round.failed {
        true => round
            .or("/reported", json!([]))
            .as_array()
            .into_iter()
            .flatten()
            .map(|one| (shown(&one["by"]), shown(&one["says"])))
            .filter(|(_, says)| !says.trim().is_empty())
            .collect(),
        false => Vec::new(),
    };
    let mut lead = Did::skipped();
    if asks.lead && (saying.is_some() || !reported.is_empty()) {
        let by = saying.as_ref().map(|(_, _, by)| by.clone()).unwrap_or_default();
        lead = steps.must("lead", "record.lead", json!({ "id": id, "not": by }))?;
    }
    // The agent the rule gave the card to as it took it is its worker, and
    // never its lead, whoever did the work this round (an A/B test's
    // contender); one a person gave it to leads it, as before.
    let lead = match lead.text_or("/lead", "") {
        lead if given.holds("/given") && lead == given.text_or("/agent", "") => String::new(),
        lead => lead,
    };
    // Said in the channel by its agent and the round, there is only the
    // lead to name there, where there is one.
    if in_channel && lead.is_empty() {
        saying = None;
    }
    let mut asked_at = Value::Null;
    if came.holds("/asks") {
        let mut said = json!({
            "topic": "card.asked", "card": id, "project": project, "asker": came.at("/asker"),
            "question": came.at("/question"),
        });
        // Said on the card first, the question names the card's lead there.
        if saying.is_some() && asks.first == "card" && !lead.is_empty() {
            said["naming"] = json!([lead]);
        }
        asked_at = steps.must("asked", "emit", said)?.at("/seq").clone();
    }
    let seq = shown(heard(steps, "/seq"));
    let said = |kind: &str, says: &str, by: &str, at: &Value| {
        // The lead is not named to itself.
        let lead = if lead == by { String::new() } else { lead.clone() };
        json!({
            "project": project, "item": id, "by": by, "kind": kind, "says": says,
            "channel": channel, "first": asks.first, "wait": asks.wait.clone().unwrap_or_default(),
            "then": asks.then, "lead": lead, "posted": kind == "asked",
            "after": if at.is_null() { json!(0) } else { at.clone() },
            "moved": now.or("/moved", json!([])),
        })
    };
    if let Some((kind, says, by)) = &saying {
        let mut with = said(kind, says, by, &asked_at);
        with["asking"] = json!(seq);
        let started =
            json!({ "blueprint": crate::asks::NAME, "as": format!("asks-{id}-{seq}"), "with": with });
        steps.must("asks", "start", started)?;
    }
    for (nth, (by, says)) in reported.iter().enumerate() {
        let mut with = said("report", says, by, &Value::Null);
        with["asking"] = json!(format!("{seq}-{}", nth + 1));
        let started = json!({ "blueprint": crate::asks::NAME, "as": format!("asks-{id}-{seq}-{}", nth + 1), "with": with });
        steps.must(&format!("asks-{}", nth + 1), "start", started)?;
    }
    if came.holds("/left") {
        let left_as = round.or("/left_as", json!(""));
        let mut said = json!({
            "topic": "card.left", "card": id, "project": project, "why": came.at("/leaves"), "as": left_as,
        });
        // Why is in its agent's words, but where there was nobody to give it to or it is an external
        // agent's to take up: whose they are is kept with what tells of it, whoever has the card since.
        let agent = round.text_or("/by", "");
        if !agent.is_empty() && !matches!(left_as.as_str(), Some("nobody" | "external")) {
            said["agent"] = json!(agent);
        }
        steps.must("left", "emit", said)?;
    }
    let ended_as = came.text_or("/came", "");
    let mut given = Did::skipped();
    if ended_as == "again" {
        given = steps.step(
            "given_again",
            "board.update",
            json!({ "id": id, "fields": { "again": came.at("/again") } }),
        )?;
    }
    if given.ok {
        let said = json!({ "topic": "stage.again", "card": id, "project": project, "stage": column });
        steps.must("once_more", "emit", said)?;
    }
    if !pool.is_empty() && ended_as == "freed" {
        steps.must("freed", "emit", json!({ "topic": "pool.released", "pool": pool, "as": id }))?;
    }
    // Given to another agent while it was worked: its place is given back
    // and its turn asked for again, for that agent.
    if ended_as == "given" {
        if !pool.is_empty() {
            steps.must(
                "regiven_freed",
                "emit",
                json!({ "topic": "pool.released", "pool": pool, "as": id }),
            )?;
        }
        let said = json!({ "topic": "stage.again", "card": id, "project": project, "stage": column });
        steps.must("regiven_again", "emit", said)?;
    }
    Some(())
}

/// What its worker asks or reports for a person, of what its round came
/// to: what it is (`asked`, `left`, `report`), what is said, and whose
/// words it is. Its question; why it is left for a person; or what it did,
/// where it was handed on and said something. Nothing where a round from
/// before gave none of it.
fn saying(came: &Did, round: &Did) -> Option<(&'static str, String, String)> {
    if round.failed {
        return None;
    }
    let by = round.text_or("/by", "");
    let (kind, said, by) = if came.holds("/asks") {
        let asker = came.text_or("/asker", "");
        ("asked", came.text_or("/question", ""), if by.is_empty() { asker } else { by })
    } else if came.holds("/left") {
        let says = round.text_or("/says", "");
        ("left", if says.trim().is_empty() { came.text_or("/leaves", "") } else { says }, by)
    } else if came.text_or("/came", "") == "done" && round.at("/again") != &json!(true) {
        ("report", round.text_or("/reply", ""), by)
    } else {
        return None;
    };
    (!said.trim().is_empty()).then_some((kind, said, by))
}

/// What the round of a card is called with: the row's say of how it is
/// worked, where its place came from, what the project lays into it, and
/// what its turn came to (`turn.round`) beside.
fn round_of(steps: &Steps, id: &str, card: &Did, turn: &Did) -> Value {
    let mut with = json!({
        "project": steps.text("project"),
        "item": id,
        "channel": steps.text("channel"),
        "role": row_text(steps, "role"),
        "picks": row_text(steps, "picks"),
        "after_restart": row_text(steps, "after_restart"),
        "restarts": row(steps, "restarts"),
        "refused_means": row_or(steps, "refused_means", json!("note")),
        "finish": row_or(steps, "finish", json!([])),
        "later": row_or(steps, "later", json!([])),
        "lasts": row_or(steps, "lasts", json!("")),
        "again_most": row_or(steps, "again_most", json!(1)),
        "branch": row_text(steps, "branch"),
        "from": row_text(steps, "column"),
        "push": row(steps, "push"),
        "fetch": row(steps, "fetch"),
        "base": row_text(steps, "base"),
        "remote": row_text(steps, "remote"),
        "key": row_text(steps, "key"),
        "place": steps.text("pool"),
        "segments": turn.or("/rows", steps.about("segments")),
        "of": { "stage": row_text(steps, "title") },
        "at": card.or("/more/at", json!([])),
        "most_done": row(steps, "most"),
        "most_of": row_text(steps, "id"),
    });
    if let (Some(with), Some(round)) = (with.as_object_mut(), turn.at("/round").as_object()) {
        with.extend(round.clone());
    }
    json!({ "blueprint": "std/lane-round", "as": format!("round-{id}"), "with": with })
}

/// A card given to its agent again without having left where it is worked
/// asks for its turn as it did when due.
fn once_more(steps: &mut Steps) -> Option<()> {
    let (id, pool) = (card_said(steps, "/data/card"), steps.text("pool"));
    if pool.is_empty() {
        let granted = json!({
            "topic": "pool.granted", "pool": "", "to": format!("key:{id}"), "as": id, "waited": false,
            "for": own(steps),
        });
        steps.must("at_once", "emit", granted)?;
        return Some(());
    }
    let card = steps.step("card", "board.get", json!({ "id": id }))?;
    let asked = json!({
        "topic": "pool.asked", "pool": pool, "about": id, "as": id,
        "priority": card.or("/ranked/priority", json!(0)),
    });
    steps.must("turn", "emit", asked)?;
    Some(())
}

/// A card a stage before this one left in hand is taken up again in its
/// own turn, where it is still left so and nobody has moved it since it
/// was found: looked at as it was found, a card its own first round had
/// taken meanwhile lost what it was told.
fn resumed(steps: &mut Steps) -> Option<()> {
    let (id, pool) = (card_said(steps, "/data/card"), steps.text("pool"));
    let card = steps.step("card", "board.get", json!({ "id": id }))?;
    if !card.ok {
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

/// A card that was worked from here is done: a round that still has it is
/// ended, and its place is to be tidied away, but where a person passed it
/// from a column whose stage merges what is passed by hand.
fn done(steps: &mut Steps) -> Option<()> {
    let id = card_said(steps, "/data/id");
    steps.must("over", "stop", json!({ "instance": format!("round-{id}"), "missing_ok": true }))?;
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
