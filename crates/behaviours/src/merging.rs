//! What the merge behaviours share: how a stage's row sets them, a card's
//! work brought onto a branch the row names, the tests run after a merge,
//! and where a card that went on goes next.
//!
//! **The row.** What a merge behaviour is set to beyond `std/merge`'s
//! params is cells of the stage's row (`stages`, the one whose column is
//! `here`), read as it decides, so that the stage calls each strategy
//! with the same params and a race between them, or against the text, is
//! started alike. Each cell has its default here ([`Merging`]).
//!
//! **Into a branch of its own** (`into`): a card's branch is gathered onto
//! that branch in a place of its own (`place.gather`, begun from the
//! project's branch where `into` is not there yet) and the branch brought
//! forward to it (`place.forward`, made where it is not there): taken
//! whole or not at all, and gathered again where the branch moved
//! meanwhile. So stages can merge into one branch after another, a card
//! at a time or a train at a time.
//!
//! **The project's place to merge** (`after`): a merge whose tests run
//! after it in the project's folder is made, tested and taken back holding
//! the project's one place to merge ([`hold`]), so that no other card's
//! merge is in the folder while its tests run.
//!
//! **Where it goes** (`routes`): a card that went on goes to the row's
//! `pass` (the next column, [`crate::routes`]), or where the behaviour the
//! row names answers, asked once for the card and kept as a step of the
//! card's run, so a restart takes it up the same way and a rule changed
//! since does not move it.

use kernel::looked::SEEN;
use serde_json::{Value, json};

use crate::merge_each::{Came, LATER};
use crate::plan::{Plan, text_at};
use crate::routes;

/// How often at most a card is gathered onto a branch that moved while it
/// was gathered, in one asking, where its row says nothing (`regather_most`).
pub(crate) const AGAIN: usize = 3;

/// How many times at most a train is gathered in one run, where its row
/// says nothing (`train_most`): once, again for each card sent back, and
/// again where `into` moved meanwhile.
pub(crate) const ATTEMPTS: usize = 12;

/// What a stage's row sets a merge behaviour to.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Merging {
    /// The stage's row as it was read, and every row beside it.
    pub row: Value,
    pub rows: Vec<Value>,
    /// The branch merged onto; the one the project's folder has checked
    /// out where none is said.
    pub into: Option<String>,
    /// A command run in the project's folder after a merge, and what a
    /// failure of it does: `card` (a card is added that fixes it) or
    /// `revert` (the merge is taken back and the card goes back).
    pub after: String,
    pub after_fail: String,
    /// The behaviour that says where a card that went on goes; the next
    /// column where none is said.
    pub routes: String,
    /// A train's: how many cards make one, how long the first waits for
    /// more, the command run once on the group, what a failure does
    /// (`back` or `fix`), and the role a card to fix it is for.
    pub size: usize,
    pub wait: String,
    pub gates: String,
    pub on_fail: String,
    pub fixer: String,
    /// Where a train's branch is sent once it lands, where the fleet says.
    pub push: bool,
    pub remote: String,
    /// How many times at most: a card is gathered onto `into` where it
    /// moved meanwhile (`regather_most`), a check that never exited is
    /// begun (`rerun_most`), and a train is gathered in one run
    /// (`train_most`); and how many files that conflict are named to
    /// whoever works a card (`conflicts_named`, 0 for the verdict's own).
    pub regather_most: usize,
    pub rerun_most: usize,
    pub train_most: usize,
    pub conflicts_named: i64,
    /// How a card's branch goes into the project's (`merge_as`: `merge`,
    /// `squash` or `rebase`), and what the commit that puts it there says,
    /// a template filled with the card's `item` and `title` (`message`).
    pub merge_as: String,
    pub message: String,
}

/// A cell that says how many, where it says one more than nothing.
fn most(row: &Value, name: &str, otherwise: usize) -> usize {
    row.get(name).and_then(Value::as_u64).filter(|most| *most > 0).map_or(otherwise, |most| most as usize)
}

pub(crate) fn cell<'v>(row: &'v Value, name: &str) -> &'v str {
    row.get(name).and_then(Value::as_str).map(str::trim).unwrap_or_default()
}

/// A column as the fleet names one after its title, where the row says none.
pub(crate) fn column_of(row: &Value) -> String {
    match cell(row, "column") {
        "" => cell(row, "title").to_lowercase().split_whitespace().collect::<Vec<_>>().join("-"),
        column => column.to_string(),
    }
}

/// The column of the stage whose role is `role`, where one is.
pub(crate) fn worked_by(rows: &[Value], role: &str) -> Option<String> {
    let role = role.trim();
    rows.iter().find(|row| !role.is_empty() && cell(row, "role") == role).map(column_of)
}

/// What the rows of `stages` say of the stage whose column is `here`.
pub(crate) fn of_rows(rows: &[Value], here: &str) -> Merging {
    let rows: Vec<Value> = rows.iter().map(|one| one.get("data").cloned().unwrap_or(one.clone())).collect();
    let row = rows.iter().find(|row| column_of(row) == here).cloned().unwrap_or(Value::Null);
    let or = |name: &str, otherwise: &str| match cell(&row, name) {
        "" => otherwise.to_string(),
        said => said.to_string(),
    };
    Merging {
        into: Some(cell(&row, "into").to_string()).filter(|into| !into.is_empty()),
        after: or("after", ""),
        after_fail: or("after_fail", "card"),
        routes: or("routes", routes::NAME),
        size: most(&row, "size", 4),
        wait: or("wait", "15m"),
        gates: or("gates", ""),
        on_fail: or("on_fail", "back"),
        fixer: or("fixer", ""),
        push: row.get("push").and_then(Value::as_bool).unwrap_or(false),
        remote: or("remote", "origin"),
        regather_most: most(&row, "regather_most", AGAIN),
        rerun_most: most(&row, "rerun_most", RAN),
        train_most: most(&row, "train_most", ATTEMPTS),
        conflicts_named: most(&row, "conflicts_named", 0) as i64,
        merge_as: or("merge_as", "merge"),
        message: or("message", deciding::templated::MESSAGE),
        rows,
        row,
    }
}

/// The stage's row, read once for the run.
pub(crate) fn read(plan: &mut Plan<'_>) -> Option<Merging> {
    let read = plan.needed("row", "record.list", json!({ "collection": "stages" }))?;
    let rows = read.get("items").and_then(Value::as_array).cloned().unwrap_or_default();
    Some(of_rows(&rows, &plan.columns().0))
}

/// What the pool that holds a project's merges with tests after them is
/// called: by the project, since the tests run in the project's folder
/// whichever stage merged and onto whichever branch.
pub(crate) fn merging_pool(project: &str) -> String {
    format!("{project}:merging")
}

/// The project's place to merge, held where the row names tests after a
/// merge: the project's pool of one place stood up (applied again where it
/// stands, which changes nothing), and a place asked for as the wait for
/// it begins, so that the grant cannot come before it is waited for. The
/// pool's name, where one is held; nothing where the row names no tests,
/// which waits for nothing. The place is the instance's until it is given
/// back ([`give_back`]) or the instance ends, however it ends: a stop
/// leaves it held, and the instance taken up goes on holding it.
pub(crate) fn hold(plan: &mut Plan<'_>, merging: &Merging) -> Option<Option<String>> {
    if merging.after.is_empty() {
        return Some(None);
    }
    let (project, item) = (plan.text("project").to_string(), plan.text("item").to_string());
    let pool = merging_pool(&project);
    let stands = json!({
        "blueprint": behaviour::named(crate::pool::NAME, crate::pool::VERSION),
        "key": "merging",
        "params": { "name": pool, "project": project, "limit": 1 },
        "wait": true,
    });
    // The place is taken from the pool this very step started or found, and from nobody else who may say that
    // one was given (card 1645): it is an instance of its own, shared by every card's merge, and of no card's tree.
    let started = plan.needed("merging", "instance.start", stands)?.clone();
    let asked = json!({ "topic": "pool.asked", "pool": pool, "about": item });
    plan.needed("held", "wait", crate::stage::place_waited_of(&started, asked))?;
    Some(Some(pool))
}

/// The project's place to merge given back, for the next card waiting.
pub(crate) fn give_back(plan: &mut Plan<'_>, pool: &str) -> Option<()> {
    plan.needed("given-back", "emit", json!({ "topic": "pool.released", "pool": pool, "as": "" }))?;
    Some(())
}

/// What a place of a card's or a train's own is called: under `.lanes/`,
/// on a branch `lane/<it>`, apart from any card's.
pub(crate) fn place_for(of: &str, here: &str, nth: usize) -> String {
    format!("{of}--{here}-{nth}")
}

/// `item`'s branch brought onto `into`: what `place.merge` would answer,
/// for the verdict to read; or why it could not be asked.
pub(crate) fn into_branch(
    plan: &mut Plan<'_>,
    item: &str,
    into: &str,
    merging: &Merging,
) -> Option<Result<Value, String>> {
    let here = plan.columns().0;
    for nth in 1..=merging.regather_most {
        let place = place_for(item, &here, nth);
        let mut gathered = json!({ "item": place, "items": [item], "onto": into, "start": "HEAD" });
        // The commit whoever passed it looked at, where they named one: that is gathered, and nothing after it.
        let seen = plan.text(SEEN);
        if !seen.is_empty() {
            gathered[SEEN] = json!({ item: seen });
        }
        let gathered = match plan.tried(&format!("gathered-{nth}"), "place.gather", gathered)? {
            Ok(out) => out.clone(),
            Err(why) => return Some(Err(why)),
        };
        match text_at(&gathered, "/came") {
            "gathered" => {}
            "none" => return Some(Ok(json!({ "came": "nothing" }))),
            came => {
                plan.decide(
                    &format!("cleared-{nth}"),
                    "place.clear",
                    json!({ "item": place, "discard": true }),
                )?;
                // Its branch was given more after the commit that was looked at: nothing was gathered.
                if came == LATER {
                    return Some(Ok(json!({ "came": LATER, "why": text_at(&gathered, "/why") })));
                }
                let said = text_at(&gathered, "/said");
                return Some(Ok(
                    json!({ "came": "conflict", "said": said, "why": "", "begun": false, "files": [] }),
                ));
            }
        }
        let mut forward = json!({ "item": place, "onto": into, "make": true });
        if merging.push {
            forward["remote"] = json!(merging.remote);
        }
        let forwarded = match plan.tried(&format!("forwarded-{nth}"), "place.forward", forward)? {
            Ok(out) => out.clone(),
            Err(why) => return Some(Err(why)),
        };
        plan.decide(&format!("cleared-{nth}"), "place.clear", json!({ "item": place, "discard": true }))?;
        match text_at(&forwarded, "/came") {
            "forwarded" => {
                let was = text_at(&forwarded, "/was");
                return Some(Ok(json!({ "came": "merged", "said": "", "why": "", "was": was })));
            }
            // It moved while this was gathered: gathered again onto it.
            "diverged" => continue,
            _ => return Some(Ok(json!({ "came": "stuck", "why": text_at(&forwarded, "/why") }))),
        }
    }
    let why =
        format!("{into} moved on each of the {} times {item} was gathered onto it", merging.regather_most);
    Some(Ok(json!({ "came": "stuck", "why": why })))
}

/// Every exit code, so that a command that fails says what it printed.
pub(crate) fn every_code() -> Value {
    json!((0..256).collect::<Vec<_>>())
}

/// The last of what a command printed.
pub(crate) fn printed(ran: &Value) -> String {
    let (out, err) = (text_at(ran, "/stdout").trim(), text_at(ran, "/stderr").trim());
    [out, err].iter().filter(|said| !said.is_empty()).copied().collect::<Vec<_>>().join("\n")
}

/// How many times a command is begun that could not come to an end (one
/// cut off by a stop, or that could not be started), where the row says
/// nothing (`rerun_most`): every exit is an answer, so one that has no
/// exit is begun again under a key of its own.
pub(crate) const RAN: usize = 3;

/// A command of the row's, a check, run as `key` until it exits, begun at
/// most `most` times, or why it never did; `None` while it is in hand.
pub(crate) fn ran(plan: &mut Plan<'_>, key: &str, with: Value, most: usize) -> Option<Result<Value, String>> {
    let mut why = String::new();
    for nth in 1..=most.max(1) {
        let key = if nth == 1 { key.to_string() } else { format!("{key}-again-{nth}") };
        match plan.tried(&key, "shell", with.clone())? {
            Ok(ran) => return Some(Ok(ran.clone())),
            Err(said) => why = said,
        }
    }
    Some(Err(why))
}

/// The tests the row names run after a merge, in the project's folder at
/// the merge's commit, and what a failure does.
pub(crate) fn after(plan: &mut Plan<'_>, item: &str, merging: &Merging, came: &mut Came) -> Option<()> {
    if merging.after.is_empty() {
        return Some(());
    }
    let ran = json!({ "run": merging.after, "env": { "CARD": item }, "ok_codes": every_code() });
    let ran = self::ran(plan, "after", ran, merging.rerun_most)?;
    let (code, words) = match &ran {
        Ok(ran) => (ran.get("code").and_then(Value::as_i64).unwrap_or(-1), printed(ran)),
        Err(why) => (-1, why.clone()),
    };
    if code == 0 {
        return Some(());
    }
    let broke = format!("`{}` fails after {item} was merged", merging.after);
    if merging.after_fail == "revert" {
        let undone = plan.tried("undone", "place.revert", json!({ "item": item }))?;
        if undone.as_ref().is_ok_and(|out| text_at(out, "/came") == "reverted") {
            came.came = "back".into();
            came.says = format!("{broke}, and its merge was taken back:\n{words}");
            came.behind = false;
            return Some(());
        }
    }
    // The card's words, for the agent that takes it, in words a person may change.
    let with = json!({ "item": item, "command": merging.after, "words": words });
    let put = |file: &str| json!({ "parts": [{ "from": file, "with": with }] });
    let told = vec![
        ("fix-title".to_string(), "text.put", put("merge/fix-title.md")),
        ("fix-body".to_string(), "text.put", put("merge/fix-body.md")),
    ];
    if !plan.all(told) {
        return None;
    }
    let said = |key: &str| plan.view.done(key).and_then(|done| done.ended()).map(|out| text_at(out, "/text"));
    let project = plan.text("project").to_string();
    let added = json!({
        "project": project,
        "title": said("fix-title").unwrap_or_default(),
        "body": said("fix-body").unwrap_or_default(),
        "fields": { "fixes": [item] },
    });
    plan.decide("follow-up", "board.add", added)?;
    Some(())
}

/// Where a card that went on goes: nothing for the row's `pass`, or the
/// column the row's `routes` answers, asked once for the card.
pub(crate) fn route(plan: &mut Plan<'_>, item: &str, merging: &Merging) -> Option<Option<String>> {
    let card = plan.view.done("card").and_then(|done| done.ended()).cloned().unwrap_or(Value::Null);
    let (here, pass) = plan.columns();
    let asking = Asking { here: &here, pass: &pass, card: &card, tag: "", tests: true };
    route_with(plan, item, merging, &asking)
}

/// What a rule is asked of a card, and under which keys.
pub(crate) struct Asking<'a> {
    /// The column of the stage whose rule it is, and its `pass`.
    pub here: &'a str,
    pub pass: &'a str,
    /// The card as `board.get` read it.
    pub card: &'a Value,
    /// What tells this asking's steps, and the router's instance, from
    /// another's of the same run: nothing for the one asking of a card that
    /// went on (`route-<card>`).
    pub tag: &'a str,
    /// Whether what the tests after its merge said is shown (`after`).
    pub tests: bool,
}

/// The same, of the stage `merging` is, as `asking` says.
pub(crate) fn route_with(
    plan: &mut Plan<'_>,
    item: &str,
    merging: &Merging,
    asking: &Asking<'_>,
) -> Option<Option<String>> {
    if merging.routes == routes::NAME {
        return Some(None);
    }
    let keyed = |key: &str| match asking.tag {
        "" => key.to_string(),
        tag => format!("{key}-{tag}"),
    };
    let shown = plan.tried(&keyed("shown"), "place.changed", json!({ "item": item }))?;
    let shown = shown.ok().cloned().unwrap_or(Value::Null);
    let tests = if asking.tests { plan.view.done("after").and_then(|done| done.ended()) } else { None };
    let view = json!({
        "project": plan.text("project"),
        "item": item,
        "here": asking.here,
        "pass": asking.pass,
        "card": routes::card_view(asking.card, &shown, tests),
        "stages": merging.rows.iter().map(routes::stage_view).collect::<Vec<_>>(),
    });
    let named = match asking.tag {
        "" => format!("route-{item}"),
        tag => format!("route-{tag}"),
    };
    let asked = json!({ "blueprint": merging.routes, "as": named, "with": view });
    let routed = match plan.tried(&keyed("route"), "call", asked)? {
        Ok(out) => out.clone(),
        Err(_) => return Some(None),
    };
    Some(routes::answered(&routed, &merging.rows))
}

/// Where the stage of `column` sends `item` as its rule now says, asked
/// again: the column its router answers, or its `pass`. Its row is read
/// anew (`rows-<tag>`), so that what is asked is the rule as it is now.
pub(crate) fn asked_again(plan: &mut Plan<'_>, item: &str, column: &str, tag: &str) -> Option<String> {
    let read = plan.needed(&format!("rows-{tag}"), "record.list", json!({ "collection": "stages" }))?;
    let rows = read.get("items").and_then(Value::as_array).cloned().unwrap_or_default();
    let stage = of_rows(&rows, column);
    let pass = cell(&stage.row, "pass").to_string();
    let card = match plan.tried(&format!("card-{tag}"), "board.get", json!({ "id": item }))? {
        Ok(card) => card.clone(),
        Err(_) => Value::Null,
    };
    let asking = Asking { here: column, pass: &pass, card: &card, tag, tests: false };
    let routed = route_with(plan, item, &stage, &asking)?;
    Some(routed.unwrap_or(pass))
}
