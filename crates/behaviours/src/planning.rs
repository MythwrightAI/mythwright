//! `std/planning`: a column where something is begun for each card that
//! comes, as the shipped blueprint of the same name does it
//! (`blueprints/std/planning.bp`, version 6), decided in Rust.
//!
//! To be planned, a card is put to an agent of the row's role
//! (`std/proposal`); any other word is the name of a behaviour, which is
//! started for the card. What the project's `segments` lays before it is
//! gone through first, and what it lays after it once what was begun says
//! what it came to and leaves the handing on to its stage (`stage.came`
//! with `hands`): the card is then moved on from here, as `std/onward` did,
//! looking at the card as it then is, so that asked again after a stop it
//! hands nothing on twice.

use behaviour::View;
use serde_json::{Map, Value, json};

use crate::going::{Going, Gone, through};
use crate::stage::{
    self, Handler, handler, heard, heard_or, heard_text, its_own, kept, over, row, row_text, seq,
};
use crate::stepped::{Stands, Steps, ended, shown, truthy, within};

pub const NAME: &str = "std/planning";
/// What it is for, in a sentence: shown where blueprints are listed.
pub const DESCRIPTION: &str =
    "A column where something is begun for each card that comes to it, such as a proposal of how to do it.";
pub const VERSION: &str = "10";

const ROW: &str = "The stage's row of the project's `stages`, as the fleet read it, with what the fleet says of \
                   every stage beside it: `column`, `does`, `role`, `agents` (how many the role has), `pass`, \
                   `rounds`, `picks`, `after_restart`, `restarts`, which cards it is for (`only`, `skip`), and \
                   `begins`, the blueprint that is begun for a card.";

fn heard_by() -> Vec<Handler> {
    let column = "${params.row.column}";
    let project = "${params.project}";
    vec![
        handler("updated", "instance.active", json!({})).own(),
        handler("looked", "instance.active", json!({})).own(),
        handler("arrived", "board.item.moved", json!({ "project": project, "to": column })),
        handler("added", "board.item.created", json!({ "project": project, "status": column })),
        handler("pressed", "board.item.pressed", json!({ "project": project, "status": column })),
        handler("first", "instance.active", json!({})).own(),
        handler("staffed", "fleet.arranged", json!({ "project": project })),
        handler("begun", "stage.due", json!({ "project": project, "stage": column }))
            .by("${event.data.card}"),
        handler("after", "stage.came", json!({ "project": project, "stage": column }))
            .own()
            .by("${event.data.card}"),
        handler("went", "board.item.moved", json!({ "project": project, "from": column }))
            .by("${event.data.id}"),
        handler("taken_off", "board.item.removed", json!({ "project": project })),
    ]
}

pub fn behaviour() -> Stands {
    let mut does = stage::DOES.to_vec();
    does.extend(["work.owed", "segments.next"]);
    let mut meta = stage::meta(NAME, VERSION, DESCRIPTION, ROW, &heard_by(), &does);
    meta.asked_as_carried = true;
    Stands { meta, next }
}

/// The same under the versions before, before a card it is not for passed
/// through (7), before a card that went stopped its proposal here (8), and
/// before it looked at its column each time it is given its row with
/// somebody there (9): a stage begun under one goes on, with what it keeps,
/// under what it is now, but that it looks as it did then.
pub fn was() -> [Stands; 3] {
    ["7", "8", "9"].map(|version| {
        let mut was = behaviour();
        was.meta.version = version.into();
        was.meta.asked_as_carried = false;
        was.next = |view| decide(view, false);
        was
    })
}

/// What is next for `view`.
pub fn next(view: &View) -> Value {
    decide(view, true)
}

/// The same, where `again` says that it looks at its column each time it is
/// given its row with somebody in its role ([`stage::carried`]).
fn decide(view: &View, again: bool) -> Value {
    let mut steps = Steps::new(view);
    let came = match view.by.as_str() {
        "" => {
            let set = json!({ "catch_up": over(&row(&steps, "agents"), 0), "row": steps.about("row") });
            steps.must("begun", "set", set).map(|_| ())
        }
        "on_update" if again => stage::carried(&mut steps),
        "updated" => updated(&mut steps, again),
        "looked" => looked(&mut steps),
        "arrived" => {
            let note = heard_or(&steps, "/data/note", json!(""));
            due_said(&mut steps, note)
        }
        "added" => due_said(&mut steps, json!("")),
        "pressed" => match truthy(heard(&steps, "/data/released")) {
            true => due_said(&mut steps, json!("")),
            false => Some(()),
        },
        // The row given is taken in first: `updated` looks with it.
        "first" | "staffed" if again && stage::row_waits(&steps) => Some(()),
        "first" => first(&mut steps),
        "staffed" => staffed(&mut steps),
        "begun" => begun(&mut steps),
        "after" => after(&mut steps),
        "went" => went(&mut steps),
        "taken_off" => {
            let is = heard(&steps, "/data/id").clone();
            steps.must("taken_off", "drop", json!({ "from": "had", "by": "card", "is": is })).map(|_| ())
        }
        _ => Some(()),
    };
    match came {
        Some(()) => ended(json!({})),
        None => steps.answer(),
    }
}

fn updated(steps: &mut Steps, again: bool) -> Option<()> {
    if !its_own(steps) {
        return Some(());
    }
    // Where the row changed, this run looks at the column itself: what
    // else hears that the stage is active (`first`) weighed it before the
    // row was taken in, where the text's `on_update` had taken it in first.
    if taking(steps, again)? {
        catch_up(steps)?;
    }
    Some(())
}

/// What the text's `on_update` did: where the role came to have somebody,
/// or the column or what is pressed here changed, the column is looked at
/// again (`first`). A stage that looks `again` noted that it owes the look
/// as it was given the row, and only takes the row in here.
fn taking(steps: &mut Steps, again: bool) -> Option<bool> {
    stage::take(steps, |steps, changed| {
        if again {
            return Some(Map::new());
        }
        let again = changed.staffed()
            && (changed.came_to_have() || changed.moved("column") || changed.moved("actions"))
            // Which cards it is for: a card waiting here it is no longer for passes through.
            || changed.moved("only")
            || changed.moved("skip");
        let mut set = Map::new();
        set.insert("catch_up".into(), json!(truthy(&kept(steps, "catch_up")) || again));
        Some(set)
    })
}

fn looked(steps: &mut Steps) -> Option<()> {
    if !its_own(steps) || steps.text("channel").is_empty() {
        return Some(());
    }
    let usual = json!([{ "order": 10, "does": row_text(steps, "begins") }]);
    stage::looked(steps, json!({}), usual)
}

/// A card arrived in the column, was added there, or the last of what held
/// it was pressed: it is due what the stage does.
fn due_said(steps: &mut Steps, note: Value) -> Option<()> {
    let id = heard(steps, "/data/id").clone();
    let said = json!({
        "topic": "stage.due", "card": id, "project": steps.text("project"), "stage": row(steps, "column"),
        "note": note,
    });
    let key = steps.view.by.clone();
    steps.must(&key, "emit", said)?;
    Some(())
}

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

/// What is usually begun here: what the row names, which has the card.
fn usual(steps: &Steps) -> Value {
    json!([{ "order": 10, "does": row_text(steps, "begins"), "spawned": true }])
}

/// A card here is due what the stage does with one: something is started
/// for it, after what the project lays before it; or nothing.
fn begun(steps: &mut Steps) -> Option<()> {
    let (project, column, channel) =
        (steps.text("project"), row_text(steps, "column"), steps.text("channel"));
    let id = heard_text(steps, "/data/card");
    let note = heard_or(steps, "/data/note", json!(""));
    let card = steps.step("card", "board.get", json!({ "id": id }))?;
    // A card the stage is not for passes through, whoever is in its role:
    // not one something was begun for here already.
    let begun = match kept(steps, "had") {
        Value::Array(had) => had.iter().any(|entry| shown(&entry["card"]) == id),
        _ => false,
    };
    if card.text_or("/status", "") == column
        && !begun
        && let Some(passed) = crate::passing::passes(steps, &id, &card, &row_text(steps, "pass"))?
    {
        return crate::passing::on(steps, &id, &passed);
    }
    if stage::is(&row(steps, "agents"), 0) {
        return Some(());
    }
    let asked = json!({
        "item": id,
        "found": card.ok,
        "status": card.text_or("/status", ""),
        "here": column,
        "moved": card.or("/moved", json!([])),
        "kept": match kept(steps, "had") { Value::Null => json!([]), had => had },
        "name": row_text(steps, "does"),
        "said": row(steps, "rounds"),
        "most": 8,
        "rows": steps.about("segments"),
        "of": { "stage": row_text(steps, "title") },
        "usual": usual(steps),
        "labels": card.or("/labels", json!([])),
        "part_of": card.text_or("/more/part_of", ""),
        "own": { "role": row_text(steps, "role"), "picks": row_text(steps, "picks") },
        "actions": stage::row_or(steps, "actions", json!([])),
        "pressed": card.or("/pressed", json!([])),
    });
    let owed = steps.must("owed", "work.owed", asked)?;
    let came = owed.text_or("/came", "");
    if came == "held" {
        steps.must("hold", "board.hold", json!({ "id": id }))?;
    }
    if came == "begin" {
        let what = json!({ "card": id, "at": owed.text_or("/at", "") });
        steps.must("taken_up", "keep", json!({ "in": "had", "by": "card", "what": what }))?;
    }
    let mut listed = Gone::default();
    let lists = owed.holds("/lists");
    if lists {
        let going = Going {
            at: "list",
            item: id.clone(),
            here: column.clone(),
            seq: seq(steps),
            usual: usual(steps),
            begin: true,
            row: json!(""),
            order: json!(0),
            says: json!(""),
            journey: json!({
                "title": card.text_or("/title", ""), "note": note, "asking": seq(steps), "from": column,
                "to": row_text(steps, "pass"),
            }),
        };
        listed = through(steps, &going)?;
    }
    let listed_came = listed.text("/came");
    if listed.failed || listed_came.as_deref().is_some_and(|came| !came.is_empty()) {
        let said = json!({
            "topic": "stage.came",
            "card": id,
            "project": project,
            "stage": column,
            "row": listed.text("/row").unwrap_or_default(),
            "order": if listed.at("/order").is_null() { json!(0) } else { listed.at("/order").clone() },
            "segment": listed.text("/title").unwrap_or_default(),
            "came": listed_came.unwrap_or_else(|| "left".into()),
            "says": listed.text("/says").unwrap_or_else(|| listed.error.clone()),
            "hands": listed.failed || listed.holds("/ends"),
        });
        steps.must("came", "emit", said)?;
    }
    // What is started, where the list says it is begun (or there was none).
    let of = |path: &str| -> Value {
        match lists && !listed.at(path).is_null() {
            true => listed.at(path).clone(),
            false => owed.at(path).clone(),
        }
    };
    let begins = match lists && !listed.at("/begins").is_null() {
        true => listed.holds("/begins"),
        false => owed.holds("/begins"),
    };
    if !begins {
        return Some(());
    }
    let (does, begins_as) = (row_text(steps, "does"), row_text(steps, "begins"));
    let mut with = json!({
        "project": project,
        "item": id,
        "channel": channel,
        "role": shown(&of("/with/role")),
        "picks": shown(&of("/with/picks")),
        "from": column,
        "to": row_text(steps, "pass"),
    });
    let (key, named) = if begins_as == "std/proposal" {
        with["after_restart"] = json!(row_text(steps, "after_restart"));
        with["restarts"] = row(steps, "restarts");
        with["rounds"] = owed.at("/most").clone();
        with["note"] = note;
        with["hands"] = of("/usual");
        ("proposal", format!("proposal-{id}"))
    } else if does == "plan" {
        with["rounds"] = owed.at("/most").clone();
        with["note"] = note;
        ("proposal_own", format!("proposal-{id}"))
    } else {
        with["pool"] = json!(steps.text("pool"));
        with["note"] = note;
        ("other", owed.text_or("/called", ""))
    };
    steps.must(key, "start", json!({ "blueprint": begins_as, "as": named, "with": with }))?;
    Some(())
}

/// What was started for a card here says what it came to and leaves the
/// handing on to this stage: what is laid after it is gone through, and the
/// card goes on or is left for a person.
fn after(steps: &mut Steps) -> Option<()> {
    if !truthy(&heard_or(steps, "/data/hands", json!(false))) {
        return Some(());
    }
    let (project, column, channel) =
        (steps.text("project"), row_text(steps, "column"), steps.text("channel"));
    let id = heard_text(steps, "/data/card");
    let card = steps.step("card", "board.get", json!({ "id": id }))?;
    let mut listed = Gone::default();
    let lists = heard(steps, "/data/segment").is_null();
    if lists {
        let going = Going {
            at: "after",
            item: id.clone(),
            here: column.clone(),
            seq: seq(steps),
            usual: usual(steps),
            begin: false,
            row: json!(""),
            order: json!(10),
            says: heard_or(steps, "/data/says", json!("")),
            journey: json!({
                "title": card.text_or("/title", ""), "asking": seq(steps), "from": column,
                "to": row_text(steps, "pass"),
            }),
        };
        listed = through(steps, &going)?;
    }
    let came = listed.text("/came").unwrap_or_else(|| shown(&heard_or(steps, "/data/came", json!("on"))));
    let now = steps.step("on-card", "board.get", json!({ "id": id }))?;
    let asked = json!({
        "item": id,
        "found": now.ok,
        "status": now.text_or("/status", ""),
        "here": column,
        "pass": row_text(steps, "pass"),
        "came": came,
        "says": listed.text("/says").unwrap_or_default(),
        "said": heard_or(steps, "/data/says", json!("")),
        "failed": listed.failed,
        "why": listed.error,
        "moved": now.or("/moved", json!([])),
        "had": card.or("/moved", json!([])),
    });
    // Handed on as `std/onward` did, which this did not let fail.
    let comes = crate::stepped::answered("work.came", asked);
    if comes.failed {
        steps.fail("on", within("comes", &comes.error_or("")));
        return None;
    }
    let (on, says) = (comes.text_or("/came", ""), comes.text_or("/says", ""));
    if on == "on" {
        // How often the card had been moved when it was looked at just now:
        // moved again by the time this is done (as by this very move, taken
        // up again after a stop), it is left where it is, as `std/onward`,
        // which kept nothing and looked again, left it.
        let had = now.at("/moved/3").as_str().and_then(|count| count.parse::<u64>().ok()).unwrap_or(0);
        let moved = json!({ "id": id, "to": row(steps, "pass"), "note": says, "had": had });
        steps.must("on", "board.move", moved)?;
    }
    if on == "left" {
        if !channel.is_empty() {
            steps.step("left", "channel.post", json!({ "channel": channel, "body": says }))?;
        }
        let said = json!({ "topic": "card.left", "card": id, "project": project, "why": says });
        steps.must("gone", "emit", said)?;
    }
    Some(())
}

/// A card left the column: the proposal begun for it here is stopped, and
/// what was kept of its coming is kept no longer, but where it has come back
/// by now.
///
/// The proposal hears the move too and stops itself, but in its own time:
/// a card sent back at once (card 1493) was begun again here under the same
/// key while that proposal was still open, which took the begun one over and
/// then stopped as it heard the move. Stopped here first, in the card's turn,
/// what is begun as it comes back is a proposal of its own.
fn went(steps: &mut Steps) -> Option<()> {
    let id = heard(steps, "/data/id").clone();
    if *heard(steps, "/data/to") != row(steps, "column") {
        let key = format!("proposal-{}", shown(&id));
        steps.must("stopped", "stop", json!({ "instance": key, "missing_ok": true }))?;
    }
    let card = steps.step("card", "board.get", json!({ "id": id }))?;
    if *card.at("/status") != row(steps, "column") {
        steps.must("gone", "drop", json!({ "from": "had", "by": "card", "is": id }))?;
    }
    Some(())
}
