//! `std/reviewing`: a column where cards are reviewed, as the shipped
//! blueprint of the same name does it (`blueprints/std/reviewing.bp`,
//! version 18), decided in Rust.
//!
//! The agents of the row's role look at what was done, each for itself,
//! and the card passes when enough of them approve (`std/review`). Passed,
//! the card goes to `pass` (merged first, with `merge`); sent back, to
//! `fail`, with what each said is wrong. With nobody in the role, or too
//! few, the card waits for a person. What the project's `segments` lays
//! before the review, and after it, is gone through for the card here
//! ([`crate::going`], what `std/segments` and `std/through` did).
//!
//! What it keeps is the text's: the cards it sent back (`back`) and those
//! with a review under way from here (`reviewing`). What reads them is a
//! step, so that what a run decided by them stands when it is asked again.
//! The row can be changed while reviews are under way, and this takes what
//! it now says where it is, as the text's `on_update` did.

use behaviour::View;
use kernel::looked::{SEEN, short};
use serde_json::{Map, Value, json};

use crate::councils;
use crate::going::{Going, Gone, through};
use crate::stage::{self, Handler, handler, heard, heard_or, heard_text, its_own, kept, row, row_text, seq};
use crate::stepped::{Did, Stands, Steps, ended, shown, truthy};

pub const NAME: &str = "std/reviewing";
/// What it is for, in a sentence: shown where blueprints are listed.
pub const DESCRIPTION: &str =
    "A column where cards are reviewed, and sent on or back as the review comes out.";
pub const VERSION: &str = "24";

const ROW: &str = "The stage's row of the project's `stages`, as the fleet read it, with what the fleet says of \
                   every stage beside it: `column`, `role`, `agents` (how many the role has), `seated` (how \
                   many look at each card), `needed`, `pass`, `fail`, `rounds`, `merge`, `by_hand`, `picks`, \
                   `in_flight`, `reports`, `after_restart`, `restarts`, which cards it is for (`only`, `skip`), \
                   and `review`, the blueprint that reviews one card.";

fn heard_by() -> Vec<Handler> {
    let column = "${params.row.column}";
    let project = "${params.project}";
    vec![
        handler("updated", "instance.active", json!({})).own(),
        handler("looked", "instance.active", json!({})).own(),
        handler("came", "board.item.moved", json!({ "project": project })).by("${event.data.id}"),
        handler("pressed", "board.item.pressed", json!({ "project": project, "status": column })),
        handler("dropped", "board.item.removed", json!({ "project": project })),
        handler("first", "instance.active", json!({})).own(),
        handler("staffed", "fleet.arranged", json!({ "project": project })),
        handler("due", "review.due", json!({ "project": project, "stage": column })).by("${event.data.card}"),
        // A new version of the router the row names: a routing rule changed.
        handler("rule", "blueprint.current", json!({ "name": "${params.row.routes}" })),
        handler("ended", "instance.finished", json!({})).own(),
        handler("decided", "review.*", json!({ "project": project })).own().by("${event.data.card}"),
        // A card's own review policy changed, or the column's for a card
        // with something of its review under way here; and a seat of a
        // council taken each marked a card.
        handler("retold", "board.item.updated", json!({ "project": project, "status": column }))
            .by("${event.data.id}"),
        handler("policy", "review.policy", json!({ "project": project, "stage": column }))
            .own()
            .by("${event.data.card}"),
        handler("marked", "card.marked", json!({ "project": project, "stage": column }))
            .own()
            .by("${event.data.card}"),
    ]
}

pub fn behaviour() -> Stands {
    let mut does = stage::DOES.to_vec();
    does.extend(["review.owed", "review.over", "review.decided", "segments.next"]);
    let mut meta = stage::meta(NAME, VERSION, DESCRIPTION, ROW, &heard_by(), &does);
    meta.asked_as_carried = true;
    Stands { meta, next }
}

/// The same under the versions it shipped at before: before it merged
/// with what the row's `merges` names, which the text then took (18),
/// before a card's own review policy (19), and before a card it is not for
/// passed through (20), before what the rows lay before a review was gone
/// through where nobody of the fleet reviews (21), before a person's pass
/// handed on the commit they looked at (22), and before it looked at its
/// column each time it is given its row with somebody there (23). A stage
/// begun under any of them goes on, with what it keeps, under what it is
/// now, but that it looks as it did then.
pub fn was() -> [Stands; 6] {
    ["18", "19", "20", "21", "22", "23"].map(|version| {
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
/// given its row with somebody in its role ([`stage::carried`]), and holds a
/// card that waits for a person to what it was judged under.
fn decide(view: &View, again: bool) -> Value {
    let mut steps = Steps::new(view);
    let came = match view.by.as_str() {
        "" => steps.must("begun", "set", json!({ "catch_up": true, "row": steps.about("row") })).map(|_| ()),
        "on_update" if again => stage::carried(&mut steps),
        "updated" => updated(&mut steps),
        "looked" => looked(&mut steps),
        "came" => came(&mut steps),
        "pressed" => pressed(&mut steps),
        "dropped" => {
            let is = heard(&steps, "/data/id").clone();
            steps.must("dropped", "drop", json!({ "from": "reviewing", "by": "card", "is": is })).map(|_| ())
        }
        // The row given is taken in first: `updated` looks with it.
        "first" | "staffed" if again && stage::row_waits(&steps) => Some(()),
        "first" => first(&mut steps),
        "staffed" => staffed(&mut steps),
        "due" => due(&mut steps, again),
        "rule" => rule(&mut steps),
        "ended" => over(&mut steps),
        "decided" => decided(&mut steps),
        "retold" => retold(&mut steps),
        "policy" => {
            let (id, cells) = (heard_text(&steps, "/data/card"), cells_of(heard(&steps, "/data/cells")));
            councils::retake(&mut steps, &id, &cells, true)
        }
        "marked" => councils::marked(&mut steps),
        _ => Some(()),
    };
    match came {
        Some(()) => ended(json!({})),
        None => steps.answer(),
    }
}

/// What the stage keeps under `key`, as a list.
fn list(steps: &Steps, key: &str) -> Value {
    match kept(steps, key) {
        Value::Null => json!([]),
        some => some,
    }
}

/// How cards are looked at, put together as one word (`review/seats/needed`).
fn arranged(row: &Map<String, Value>) -> String {
    councils::arranged(row)
}

/// The names of a list of cells, as an event said them.
fn cells_of(said: &Value) -> Vec<String> {
    said.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_string).collect()
}

/// A card here was changed: where what changed is of its own review
/// policy, that is taken in for it.
fn retold(steps: &mut Steps) -> Option<()> {
    let changed = cells_of(heard(steps, "/data/changed"));
    // And who sits in its review, which a change of its members says it changed.
    let named = cells_of(heard(steps, "/data/policy"));
    let cells: Vec<String> = changed
        .into_iter()
        .filter(|cell| deciding::policy::CELLS.contains(&cell.as_str()))
        .chain(named.into_iter().filter(|cell| cell == deciding::policy::REVIEWERS))
        .collect();
    if cells.is_empty() {
        return Some(());
    }
    let id = heard_text(steps, "/data/id");
    councils::retake(steps, &id, &cells, false)
}

fn updated(steps: &mut Steps) -> Option<()> {
    if !its_own(steps) {
        return Some(());
    }
    // Where the row changed, this run looks at the column itself: what
    // else hears that the stage is active (`first`) weighed it before the
    // row was taken in, where the text's `on_update` had taken it in first.
    if taking(steps)? {
        catch_up(steps)?;
    }
    Some(())
}

/// What the text's `on_update` did: what its row said before of how cards
/// are looked at is said beside what it says now (`stage.taken`); a card
/// that waited for a person to review it, or was left under the limit it
/// had, is due again; and the column is looked at again.
fn taking(steps: &mut Steps) -> Option<bool> {
    stage::take(steps, |steps, changed| {
        let (project, staffed) = (steps.text("project"), changed.staffed());
        let now = &changed.now;
        let cell = |cell: &str| now.get(cell).cloned().unwrap_or(Value::Null);
        let said = json!({
            "topic": "stage.taken",
            "project": project,
            "stage": cell("column"),
            "was": arranged(&changed.was),
            "now": arranged(now),
            "seats": cell("seats"),
            "needed": cell("needed"),
            "agents": cell("agents"),
            "had": changed.cell("agents").0,
            "in_flight": shown(&cell("in_flight")),
        });
        steps.must("row-taken", "emit", said.clone())?;
        taken(steps, &said)?;
        if changed.moved("routes") {
            reroute(steps, "row-reroute", now)?;
        }
        let cells: Vec<&str> =
            deciding::policy::CELLS.iter().copied().filter(|cell| changed.moved(cell)).collect();
        if !cells.is_empty() {
            let under_way = list(steps, "reviewing");
            let cards: Vec<Value> = under_way
                .as_array()
                .into_iter()
                .flatten()
                .filter(|entry| !shown(&entry["review"]).is_empty())
                .map(|entry| entry["card"].clone())
                .collect();
            for (nth, card) in cards.iter().enumerate() {
                let said = json!({
                    "topic": "review.policy", "project": project, "stage": cell("column"), "card": card,
                    "cells": cells,
                });
                steps.must(&format!("row-policy-{nth}"), "emit", said)?;
            }
        }
        if staffed {
            let person = json!({ "from": "reviewing", "by": "person", "is": true });
            steps.must("row-person", "drop", person)?;
        }
        if staffed && changed.moved("rounds") {
            let most = json!({ "from": "reviewing", "by": "most", "is": changed.cell("rounds").0 });
            steps.must("row-most", "drop", most)?;
        }
        // Which cards it is for: a card waiting here it is no longer for passes through.
        Some(stage::owes(steps, staffed || changed.moved("only") || changed.moved("skip")))
    })
}

/// The stage took what its row now says (`taken`, said as the text's
/// `on_update` said it and heard here before anything else is): where cards
/// are looked at another way from now, the reviews under way are told, and
/// it is said where the stage reports.
fn taken(steps: &mut Steps, said: &Value) -> Option<()> {
    let asked = json!({ "column": said["stage"], "now": said["now"], "taken": said });
    let comes = steps.decided("row-comes", "column.changed", asked)?;
    if comes.text_or("/came", "") == "arranged" {
        let arranged = json!({
            "topic": "review.arranged", "project": steps.text("project"), "stage": said["stage"],
            "arranged": said["now"], "in_flight": said["in_flight"],
        });
        steps.must("row-arranged", "emit", arranged)?;
    }
    let (told, channel) = (comes.text_or("/told", ""), steps.text("channel"));
    if !told.is_empty() && !channel.is_empty() {
        steps.must("row-told", "channel.post", json!({ "channel": channel, "body": told }))?;
    }
    Some(())
}

/// The cards this stage routed, asked its routing rule again as its row's
/// `reroute` says (`std/reroute`), where it says more than `new`: begun
/// as a child of the stage's own, keyed by what it took in, under `key`.
fn reroute(steps: &mut Steps, key: &str, row: &Map<String, Value>) -> Option<()> {
    let mode = row.get("reroute").and_then(Value::as_str).unwrap_or_default();
    if mode != "waiting" && mode != "unlanded" {
        return Some(());
    }
    let column = shown(row.get("column").unwrap_or(&Value::Null));
    let with = json!({ "project": steps.text("project"), "here": column });
    let named = json!({
        "blueprint": crate::reroute::NAME, "as": format!("reroute-{column}-{}", seq(steps)), "with": with,
    });
    steps.must(key, "start", named)?;
    Some(())
}

/// A new version of the router the row names is current: the rule
/// changed, as it does when the row names another.
fn rule(steps: &mut Steps) -> Option<()> {
    if heard_text(steps, "/data/was") == heard_text(steps, "/data/version") {
        return Some(());
    }
    let row = steps.about("row").as_object().cloned().unwrap_or_default();
    reroute(steps, "rerouted", &row)
}

/// What is usually done with a card here: the review, then the merge where
/// the row says so.
fn usual(steps: &Steps, spawned: bool) -> Value {
    let mut review = json!({ "order": 10, "does": row_text(steps, "review") });
    if spawned {
        review["spawned"] = json!(true);
    }
    json!([review, { "order": 20, "does": merges(steps), "only": row(steps, "merge") }])
}

/// What merges a card here, as the row says (`merges`): what the fleet
/// fills in where it says nothing, and the text that merged before there
/// was the cell, for a row from a fleet that had none.
fn merges(steps: &Steps) -> Value {
    match row_text(steps, "merges") {
        none if none.is_empty() => json!("std/merge"),
        said => json!(said),
    }
}

fn looked(steps: &mut Steps) -> Option<()> {
    if !its_own(steps) || steps.text("channel").is_empty() {
        return Some(());
    }
    let usual = usual(steps, false);
    stage::looked(steps, json!({ "reviews": true }), usual)
}

/// A card's moves into the column and out of it, heard by one handler in
/// the card's turn: out of it, it has no review under way from here; into
/// it, it is due one. A person's pass is merged here too, once its leaving
/// is taken in, so it is merged once whichever is heard first.
fn came(steps: &mut Steps) -> Option<()> {
    let column = row(steps, "column");
    let (from, to) = (heard(steps, "/data/from").clone(), heard(steps, "/data/to").clone());
    if from != column && to != column {
        return Some(());
    }
    let id = heard(steps, "/data/id").clone();
    // A card that leaves is taken off what is kept as under way, whatever
    // is kept as the move is heard: a run is weighed as the move is heard,
    // before it waits its turn, and weighed then, a review begun for the
    // card while the move waited behind it was kept after the card had
    // left, and the move had no run. The text's handler always ran, and
    // weighed its step in its turn. Taking off what is not kept changes
    // nothing.
    if from == column {
        councils::left(steps, &shown(&id))?;
        steps.must("left", "drop", json!({ "from": "reviewing", "by": "card", "is": id }))?;
    }
    if to == column {
        let said = json!({
            "topic": "review.due", "card": id, "project": steps.text("project"), "stage": column,
            "note": heard_or(steps, "/data/note", json!("")),
        });
        steps.must("due", "emit", said)?;
    }
    let by_hand = to == row(steps, "pass") && row_text(steps, "by_hand") == "merge";
    if by_hand && heard(steps, "/data/through").is_null() {
        let mut with = json!({
            "project": steps.text("project"),
            "item": id,
            "title": heard_text(steps, "/data/title"),
            "channel": steps.text("channel"),
            "from": row_text(steps, "column"),
            "to": row_text(steps, "pass"),
            "fail": row_text(steps, "fail"),
            "actor": heard_or(steps, "/source/actor", json!("")),
        });
        let hands = match row_text(steps, "hands") {
            none if none.is_empty() => "std/pass-by-hand".to_string(),
            said => said,
        };
        // The commit whoever passed it looked at, where the move names one: that is merged, and nothing after it.
        let seen = heard_text(steps, "/data/seen");
        if !seen.is_empty() {
            with[SEEN] = json!(seen);
        }
        let called = json!({ "blueprint": hands, "as": format!("by-hand-{}", shown(&id)), "with": with });
        let passed = steps.step("pass", "call", called)?;
        if passed.failed && !seen.is_empty() {
            not_passed(steps, &id, &seen, &hands, &passed.error_or("it did not say why"))?;
        }
    }
    Some(())
}

/// What merges a card a person passes could not take the commit they looked at: a blueprint of the project's own, or a
/// version the row names from before there was one, which has no param for it. It is asked nothing less in its place,
/// which would merge what nobody looked at, and the card is not left where it went, unmerged with nothing said: it is
/// back here, with why. One somebody moved on since stays where they put it.
fn not_passed(steps: &mut Steps, id: &Value, seen: &str, hands: &str, why: &str) -> Option<()> {
    let note = format!(
        "It was passed as of {}, and `{hands}`, which merges what a person passes here, could not merge that commit: \
         {why}",
        short(seen)
    );
    let mut back = json!({ "id": id, "to": row(steps, "column"), "note": note, "uncounted": true });
    if let Some(moves) = heard(steps, "/data/moves").as_u64() {
        back["had"] = json!(moves);
    }
    steps.step("not-passed", "board.move", back).map(|_| ())
}

/// The last of what held a card here was pressed: it is due a review.
fn pressed(steps: &mut Steps) -> Option<()> {
    if !truthy(heard(steps, "/data/released")) {
        return Some(());
    }
    let said = json!({
        "topic": "review.due", "card": heard(steps, "/data/id"), "project": steps.text("project"),
        "stage": row(steps, "column"), "note": "",
    });
    steps.must("pressed", "emit", said)?;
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
    stage::catch_up(steps, true).map(|_| ())
}

/// Whether the card `id` is kept as one that waits for a person because
/// nobody, or too few, were there to look at it.
fn waits_for_person(steps: &Steps, id: &str) -> bool {
    let kept = list(steps, "reviewing");
    kept.as_array().into_iter().flatten().any(|entry| shown(&entry["card"]) == id && entry["person"] == true)
}

/// What is kept of the cards here, for one that is due: without the word
/// that `id` waits for a person, where somebody is in the role and that was
/// judged under another count of them, of seats or of approvals than `own`
/// says now (`under`, as `review.owed` gave it). It may have been kept after
/// the marks were dropped as the row was taken in, by a run that had read the
/// row as it was before; so it is weighed here, in the card's own turn, which
/// comes after that run's. One judged under what is so now stands, as where
/// too few are there to look: it is not said again at each look.
fn still_kept(steps: &Steps, id: &str, own: &Map<String, Value>) -> Value {
    let count = |cell: &str| own.get(cell).and_then(Value::as_i64).unwrap_or(0);
    let now = deciding::reviews::under(count("agents"), count("seats"), count("needed"));
    let staffed = stage::over(&row(steps, "agents"), 0);
    let mut kept = list(steps, "reviewing");
    if let Some(entries) = kept.as_array_mut() {
        entries.retain(|entry| {
            !staffed || shown(&entry["card"]) != id || entry["person"] != true || entry["under"] == now
        });
    }
    kept
}

/// A card here is due a review, where there is anyone to give it: with
/// nobody in the role it waits for a person.
fn due(steps: &mut Steps, again: bool) -> Option<()> {
    let (project, column, channel) =
        (steps.text("project"), row_text(steps, "column"), steps.text("channel"));
    let id = heard_text(steps, "/data/card");
    let card = steps.must("card", "board.get", json!({ "id": id }))?;
    // The stage was given its row as it was, and looks for what it missed: a card that was due while nobody was there,
    // which is kept as one that waits for a person. Any other here has its review, or was left by what that or its
    // merge came to, of which nothing is kept: looked at again with nothing changed, it would take its reviewers' turns
    // and be said to be left once more. It is weighed here, in the card's own turn, since the word that it waits may
    // have been kept after the column was read; and once, as the run begins, since what it does next changes that word.
    let waits = again && waits_for_person(steps, &id);
    let begins = steps.view.done.iter().all(|one| one.key == "card");
    if again && begins && stage::missed(steps) && !waits {
        return Some(());
    }
    // A card the stage is not for passes through, merged where the row
    // merges: not one whose review is under way, nor one due again in it.
    let under_way = list(steps, "reviewing")
        .as_array()
        .into_iter()
        .flatten()
        .any(|entry| shown(&entry["card"]) == id && !shown(&entry["review"]).is_empty());
    if card.text_or("/status", "") == column
        && !under_way
        && !truthy(heard(steps, "/data/again"))
        && let Some(passed) = crate::passing::passes(steps, &id, &card, &row_text(steps, "pass"))?
    {
        // It waits for nobody to review it from here, whatever its merge comes to: kept as waiting, one whose merge is
        // stuck would be merged again by the next look for what was missed.
        if waits || steps.view.done("unmarked").is_some() {
            steps.must("unmarked", "drop", json!({ "from": "reviewing", "by": "card", "is": id }))?;
        }
        return match truthy(&row(steps, "merge")) {
            true => crate::passing::merged(steps, &id, &passed, &card, &merges(steps)),
            false => crate::passing::on(steps, &id, &passed, false),
        };
    }
    // The row, with what the card says of its own review policy over it.
    let own = councils::layered(steps, &card);
    let asked = json!({
        "item": id,
        "found": card.ok,
        "status": card.at("/status"),
        "here": column,
        "rounds": card.or("/more/rounds", json!(0)),
        "given": card.or("/given", json!(0)),
        "back": list(steps, "back"),
        "kept": if again { still_kept(steps, &id, &own) } else { list(steps, "reviewing") },
        "said": heard(steps, "/data"),
        "own": own,
        "rows": steps.about("segments"),
        "of": { "stage": row_text(steps, "title") },
        "usual": usual(steps, true),
        "labels": card.or("/labels", json!([])),
        "part_of": card.text_or("/more/part_of", ""),
        "pressed": card.or("/pressed", json!([])),
        "moved": card.or("/moved", json!([])),
        "by": heard_or(steps, "/data/by", json!("")),
    });
    let owed = steps.must("owed", "review.owed", asked)?;
    let came = owed.text_or("/came", "");
    // Where nobody of the fleet reviews, what the rows lay before the review (a project's tests) is gone through all
    // the same, and the card waits for a person only once the list has come to the review: a row is the project's
    // setting whoever looks, and before version 22 it was skipped there with nothing said.
    let person_first = came == "person" && owed.holds("/lists");
    if came == "held" {
        steps.must("hold", "board.hold", json!({ "id": id }))?;
    }
    if came == "left" && !channel.is_empty() {
        steps.must("enough", "channel.post", json!({ "channel": channel, "body": owed.at("/said") }))?;
    }
    if came == "left" || (came == "person" && !person_first) {
        waits_or_left(steps, &id, &came, &owed, again)?;
    }
    if came == "left" {
        let said = json!({
            "topic": "card.left", "card": id, "project": project, "rounds": owed.at("/rounds"),
            "words": card.or("/sent", json!("")),
        });
        steps.must("said", "emit", said)?;
    }
    let mut listed = Gone::default();
    let lists = (came == "review" || person_first) && owed.holds("/lists");
    if lists {
        let going = Going {
            at: "list",
            item: id.clone(),
            here: column.clone(),
            seq: stage::seq(steps),
            usual: usual(steps, true),
            begin: true,
            row: json!(owed.text_or("/row", "")),
            order: owed.at("/order").clone(),
            says: json!(""),
            journey: json!({
                "title": card.text_or("/title", ""),
                "note": heard_or(steps, "/data/note", json!("")),
                "asking": seq(steps),
                "from": column,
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
            "project": heard(steps, "/data/project"),
            "stage": heard(steps, "/data/stage"),
            "row": listed.text("/row").unwrap_or_default(),
            "order": if listed.at("/order").is_null() { json!(0) } else { listed.at("/order").clone() },
            "segment": listed.text("/title").unwrap_or_default(),
            "came": listed_came.clone().unwrap_or_else(|| "left".into()),
            "says": says_of(&listed),
        });
        steps.must("came", "emit", said)?;
    }
    if listed.failed || listed.holds("/ends") {
        let said = json!({
            "topic": "review.came", "card": id, "project": project,
            "came": listed_came.unwrap_or_else(|| "left".into()), "says": says_of(&listed),
        });
        steps.must("ended", "emit", said)?;
    }
    let begins = !lists || listed.failed || listed.at("/begins").is_null() || listed.holds("/begins");
    if person_first && begins && !listed.failed {
        return waits_or_left(steps, &id, &came, &owed, again);
    }
    if came != "review" || !begins || listed.failed {
        return Some(());
    }
    let key = format!("review-{id}-{}", seq(steps));
    let or = |listed: &Value, owed: &Value| if listed.is_null() { owed.clone() } else { listed.clone() };
    let what = json!({
        "card": id,
        "review": key,
        "row": shown(&or(listed.at("/row"), owed.at("/row"))),
        "order": or(listed.at("/order"), owed.at("/order")),
        "usual": or(listed.at("/usual"), owed.at("/usual")),
    });
    // A card whose seats are taken each has a council of its own here,
    // in place of a review begun.
    if deciding::policy::seating(&own) == "each" {
        let what = what.as_object().cloned().unwrap_or_default();
        return councils::begin(steps, &id, what, &card);
    }
    steps.must("begun", "keep", json!({ "in": "reviewing", "by": "card", "what": what }))?;
    let row_now = steps.about("row").as_object().cloned().unwrap_or_default();
    let card_own = councils::own_of(&card);
    let mut with = json!({
        "project": project,
        "item": id,
        "stage": column,
        "pool": steps.text("pool"),
        "arranged": deciding::policy::word(&arranged(&row_now), &row_now, &card_own),
    });
    if let (Some(with), Some(more)) =
        (with.as_object_mut(), or(listed.at("/with"), owed.at("/with")).as_object())
    {
        with.extend(more.clone());
    }
    // Decided only once every seat has said, where its policy says so: the
    // review that ships is told, and one of a project's own is given what
    // it always was.
    let ships = own.get("restarting") == Some(&Value::Bool(true));
    if ships && deciding::policy::decides(&own) == "all" {
        with["decides"] = json!("all");
    }
    if !card_own.is_empty() {
        let row_cells = steps.about("row").as_object().cloned().unwrap_or_default();
        let agents = row_cells.get("agents").and_then(Value::as_i64).unwrap_or(0);
        let fields: Map<String, Value> = deciding::policy::FIELDS
            .iter()
            .map(|cell| (cell.to_string(), card.at(&format!("/{cell}")).clone()))
            .collect();
        let said = deciding::policy::says(&deciding::policy::effective(&row_cells, &fields, agents));
        steps.must(
            "council",
            "emit",
            json!({ "topic": "card.council", "card": id, "project": project, "said": said }),
        )?;
    }
    let review = steps.step(
        "review",
        "start",
        json!({ "blueprint": row(steps, "review"), "as": key, "with": with }),
    )?;
    if review.failed {
        steps.must("unbegun", "drop", json!({ "from": "reviewing", "by": "card", "is": id }))?;
        let message = review.error.clone().unwrap_or_else(|| "the review could not be begun".into());
        steps.must("refused", "fail", json!({ "message": message }))?;
    }
    Some(())
}

/// A card nobody of the fleet is to look at, or that was sent back as often as is allowed: kept as left, so that it
/// is owed nothing more here, and, waiting for a person, said to wait and why. What that was judged under is kept
/// with it (`again`), as it was judged: the row may have changed since (`still_kept`).
fn waits_or_left(steps: &mut Steps, id: &str, came: &str, owed: &Did, again: bool) -> Option<()> {
    let mut what =
        json!({ "card": id, "review": "", "person": came == "person", "most": row(steps, "rounds") });
    if again && came == "person" {
        what["under"] = owed.at("/under").clone();
    }
    steps.must("left", "keep", json!({ "in": "reviewing", "by": "card", "what": what }))?;
    if came == "person" {
        let said = json!({
            "topic": "card.waits", "card": id, "project": steps.text("project"), "stage": row_text(steps, "column"),
            "kind": "review", "why": owed.at("/said"),
        });
        steps.must("waits", "emit", said)?;
    }
    Some(())
}

/// What a going through said as it ended, or why it could not be gone
/// through (`steps.listed.out.says ?? steps.listed.error ?? ''`).
fn says_of(listed: &Gone) -> String {
    listed.text("/says").unwrap_or_else(|| listed.error.clone())
}

/// A review that is over is no longer under way, however it ended: that it
/// is over is said again as the stage's own, and heard where what it said
/// is, after it.
fn over(steps: &mut Steps) -> Option<()> {
    let key = heard_text(steps, "/data/key");
    let any = list(steps, "reviewing").get(0).is_some();
    let came = heard_or(steps, "/data/outputs/came", json!(""));
    if steps.view.done.is_empty() && (!any || key.is_empty() || came != json!("")) {
        return Some(());
    }
    let asked = json!({ "kept": list(steps, "reviewing"), "review": key, "here": row(steps, "column") });
    let whose = steps.must("whose", "review.over", asked)?;
    let item = whose.text_or("/item", "");
    if !item.is_empty() {
        let said = json!({
            "topic": "review.ended", "card": item, "project": steps.text("project"),
            "stage": row(steps, "column"), "review": key,
        });
        steps.must("over", "emit", said)?;
    }
    Some(())
}

/// What a review of a card came to, that it asks for another in its place,
/// that the things done before anybody looks ended with no review to
/// begin, or that a review is over: one answer says what each comes to
/// (`review.decided`), and what follows is done here in the card's turn.
fn decided(steps: &mut Steps) -> Option<()> {
    let topic = heard_text(steps, "/topic");
    let settled = ["review.passed", "review.failed", "review.undecided"].contains(&topic.as_str());
    let named = !heard_text(steps, "/data/review").is_empty();
    if !(settled || topic == "review.came" || topic == "review.ended" || named) {
        return Some(());
    }
    let (project, column, channel) =
        (steps.text("project"), row_text(steps, "column"), steps.text("channel"));
    let id = heard_text(steps, "/data/card");
    let card = steps.step("card", "board.get", json!({ "id": id }))?;
    let asked = json!({
        "topic": topic,
        "item": id,
        "found": card.ok,
        "status": card.text_or("/status", ""),
        "here": column,
        "own": steps.about("row"),
        "lists": steps.about("segments").get(0).is_some(),
        "said": heard(steps, "/data"),
        "title": card.text_or("/title", ""),
        "asking": seq(steps),
        "kept": list(steps, "reviewing"),
        "usual": 10,
        "back": list(steps, "back"),
    });
    let comes = steps.must("comes", "review.decided", asked)?;
    if topic != "review.ended" && topic != "review.due" {
        steps.must("over", "drop", json!({ "from": "reviewing", "by": "card", "is": id }))?;
    }
    if topic == "review.ended" || topic == "review.due" {
        let off = json!({ "from": "reviewing", "by": "review", "is": heard(steps, "/data/review") });
        steps.must("off", "drop", off)?;
    }
    if settled && named {
        let stop = json!({ "instance": heard(steps, "/data/review"), "missing_ok": true });
        steps.step("closed", "stop", stop)?;
    }
    if comes.text_or("/came", "") == "waits" {
        let said = json!({
            "topic": "card.waits", "card": id, "project": project, "stage": column, "kind": "review",
            "why": comes.at("/says"),
        });
        steps.must("waits", "emit", said)?;
    }
    if comes.holds("/counts") {
        let labels = json!({ "stage": row_text(steps, "title"), "verdict": comes.text_or("/verdict", "") });
        steps.must("counted", "measure", json!({ "name": "review.verdict", "labels": labels }))?;
    }
    if comes.holds("/approves") {
        let said = json!({
            "topic": "card.approved", "card": id, "project": project, "by": heard_text(steps, "/data/by"),
            "words": heard_text(steps, "/data/words"),
        });
        steps.must("said", "emit", said)?;
    }
    let told = comes.text_or("/told", "");
    if !told.is_empty() && !channel.is_empty() {
        steps.step("told", "channel.post", json!({ "channel": channel, "body": told }))?;
    }
    let mut listed = Gone::default();
    if comes.holds("/lists") {
        let going = Going {
            at: "after",
            item: id.clone(),
            here: column.clone(),
            seq: seq(steps),
            usual: usual(steps, true),
            begin: false,
            row: json!(comes.text_or("/row", "")),
            order: comes.at("/order").clone(),
            says: json!(comes.text_or("/says", "")),
            journey: comes.at("/journey").clone(),
        };
        listed = through(steps, &going)?;
        if listed.failed {
            steps.fail("listed", listed.error.clone());
            return None;
        }
    }
    let mut merged = Did::skipped();
    if comes.holds("/merges") {
        let mut with = json!({ "project": project, "item": id, "title": card.text_or("/title", "") });
        if let (Some(with), Some(more)) = (with.as_object_mut(), comes.at("/with").as_object()) {
            with.extend(more.clone());
        }
        let called =
            json!({ "blueprint": merges(steps), "as": format!("merge-{id}-{}", seq(steps)), "with": with });
        merged = steps.must("merged", "call", called)?;
    }
    if listed.holds("/begins") {
        let said = json!({
            "topic": "review.due", "card": id, "project": project, "stage": column, "again": true,
            "row": listed.at("/row"), "order": listed.at("/order"),
        });
        steps.must("again", "emit", said)?;
    }
    // What it came to: what was gone through said, or the merge, or what
    // was decided (`listed.out.x ?? merged.out.x ?? comes.out.x`).
    let of = |path: &str| -> Value {
        let found = [listed.at(path), merged.at(path), comes.at(path)].into_iter().find(|one| !one.is_null());
        found.cloned().unwrap_or(Value::Null)
    };
    let word = shown(&of("/came"));
    let says = shown(&of("/says"));
    let behind = [listed.at("/behind"), merged.at("/behind")].into_iter().find(|one| !one.is_null());
    let behind = behind.cloned().unwrap_or(json!(false));
    if word == "back" {
        let what = json!({ "card": id, "at": seq(steps), "behind": behind });
        steps.must("counted_back", "keep", json!({ "in": "back", "by": "at", "what": what }))?;
        let moved = json!({ "id": id, "to": row(steps, "fail"), "note": says, "uncounted": behind });
        steps.must("back", "board.move", moved)?;
    }
    if comes.text_or("/came", "") == "left" && comes.holds("/keeps") {
        let what = json!({ "card": id, "review": "" });
        steps.must("kept", "keep", json!({ "in": "reviewing", "by": "card", "what": what }))?;
    }
    if word == "left" {
        if !channel.is_empty() {
            steps.step("left", "channel.post", json!({ "channel": channel, "body": says }))?;
        }
        let said = json!({ "topic": "card.left", "card": id, "project": project, "why": says });
        steps.must("gone", "emit", said)?;
    }
    if word == "on" {
        // Where what merged it says where it goes next, there; else on.
        let to = match merged.at("/to") {
            Value::Null => row(steps, "pass"),
            to => to.clone(),
        };
        // It went through its list, before the review and after it: said, so that the stage's guards let it by.
        let listed = row(steps, "title");
        steps.must("onward", "board.move", json!({ "id": id, "to": to, "note": says, "listed": listed }))?;
        if comes.holds("/sent") {
            steps.must("forgotten", "drop", json!({ "from": "back", "by": "card", "is": id }))?;
        }
    }
    Some(())
}
