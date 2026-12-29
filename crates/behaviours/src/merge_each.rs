//! `std/merge-each`: each card's branch merged as the card passes, one
//! after another. What `std/merge` and `std/pass-by-hand` do
//! (`blueprints/std/merge.bp`, version 5; `pass-by-hand.bp`, version 4),
//! as one behaviour in Rust, and the tests after a merge where the stage's
//! row names them.
//!
//! It takes `std/merge`'s params and gives its outputs (`came`, `merged`,
//! `says`, `behind`), and says the same events with the same data, so a
//! stage cannot tell it from the text, and a race between the two counts
//! the same. A card passed by hand is said so (`by_hand`, with who moved it
//! as `actor`), and is then what `std/pass-by-hand` does with it.
//!
//! What it is set to beyond that is cells of the stage's row (`stages`,
//! the row whose column is `here`), read as it decides ([`Merging`]):
//! `into`, `after`, `after_fail` and `routes`. With none of them said it
//! does what the text does, step for step.
//!
//! Each decision's key is the text's step's name.
//!
//! **Held one at a time where tests run after a merge** (version 2, card
//! 766). The tests after a merge run in the project's folder, so a merge
//! made while another card's tests run is seen by them: a card whose own
//! work was sound was taken back for the work of the card merged before
//! it. So where the row names `after`, a card's merge, its tests and its
//! being taken back are done holding the project's one place to merge
//! (`std/pool` with one place, `<project>:merging`, asked for as a wait
//! and given back once the tests have said, or as the instance ends,
//! however it ends): stopped anywhere, the place is the instance's still
//! and is taken up with it. A row with no `after` asks for nothing and
//! waits for nothing. Version 1 is the same without the hold, kept for
//! what was begun under it.
//!
//! **The commit somebody looked at** (version 3, card 1827). A person who
//! passes a card may name the commit of its branch they looked at (`seen`):
//! that commit is merged, and nothing the branch was given after it. It is
//! handed to `place.merge` (or to `place.gather`, onto a branch the row
//! names), which reads where the branch is in the repository's own turn,
//! right before it merges. Where the branch has moved on, nothing is merged
//! and the card goes back to the column it was passed from, uncounted, with
//! which commits came after; one somebody moved on meanwhile stays where
//! they put it. With none named it does what version 2 does. The versions
//! before take none: `seen` handed to one of them is refused, and never
//! dropped unsaid.

use behaviour::{Behaviour, Failed, Meta, View};
use kernel::looked::{SEEN, short};
use serde_json::{Value, json};

use crate::merging;
use crate::plan::{Plan, end, setting, text_at, view_of};

pub const NAME: &str = "std/merge-each";
/// What it is for, in a sentence: shown where blueprints are listed.
pub const DESCRIPTION: &str = "Merges each card's branch as the card passes, one after another.";
pub const VERSION: &str = "3";
/// The version from before a pass named the commit that was looked at.
pub const UNSEEN: &str = "2";
/// The version from before a merge with tests after it held the
/// project's place to merge: what was begun under it goes on without.
pub const UNHELD: &str = "1";

pub struct MergeEach {
    meta: Meta,
    /// Whether a merge with tests after it holds the project's place to merge.
    holds: bool,
}

impl Default for MergeEach {
    fn default() -> MergeEach {
        MergeEach::standing_in(NAME, VERSION, Kind::LATEST)
    }
}

/// What a version does that one before it did not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Kind {
    /// It holds the project's place to merge while the tests after a merge run.
    pub holds: bool,
    /// It takes the commit that was looked at, and merges that.
    pub sees: bool,
}

impl Kind {
    const FIRST: Kind = Kind { holds: false, sees: false };
    const HOLDS: Kind = Kind { holds: true, sees: false };
    const LATEST: Kind = Kind { holds: true, sees: true };
}

/// The texts it does the work of, each with the version after its last,
/// and what that version does: whatever names one of them (a stage's row
/// from before the merge cells, a running tree that reached one) is given
/// this under that name. The first two are as they were before the hold,
/// and the next two as before a pass named a commit, for what was begun
/// under them.
pub const STANDS_IN: &[(&str, &str, Kind)] = &[
    ("std/merge", "6", Kind::FIRST),
    ("std/pass-by-hand", "5", Kind::FIRST),
    ("std/merge", "7", Kind::HOLDS),
    ("std/pass-by-hand", "6", Kind::HOLDS),
    ("std/merge", "8", Kind::LATEST),
    ("std/pass-by-hand", "7", Kind::LATEST),
];

impl MergeEach {
    /// The version before the hold ([`UNHELD`]).
    pub fn unheld() -> MergeEach {
        MergeEach::standing_in(NAME, UNHELD, Kind::FIRST)
    }

    /// The version before a pass named the commit that was looked at ([`UNSEEN`]).
    pub fn unseen() -> MergeEach {
        MergeEach::standing_in(NAME, UNSEEN, Kind::HOLDS)
    }

    /// The same, called by the name and version of a text it stands in for.
    pub fn standing_in(name: &str, version: &str, kind: Kind) -> MergeEach {
        let mut meta = meta(kind);
        (meta.name, meta.version) = (name.into(), version.into());
        MergeEach { meta, holds: kind.holds }
    }
}

impl Behaviour for MergeEach {
    fn meta(&self) -> &Meta {
        &self.meta
    }

    fn next(&self, view: &Value) -> Result<Value, Failed> {
        Ok(next(&view_of(view)?, self.holds))
    }
}

/// What it takes: `std/merge`'s params, and `std/pass-by-hand`'s for a
/// card a person passed.
pub(crate) fn takes() -> Vec<behaviour::Setting> {
    let text = |name, default: &str, sentence| setting(name, "text", Some(json!(default)), sentence);
    let int = |name, default: i64, sentence| setting(name, "number", Some(json!(default)), sentence);
    let flag = |name, sentence| setting(name, "flag", Some(json!(false)), sentence);
    vec![
        setting("project", "text", None, "The project it works in."),
        setting("item", "text", None, "The card."),
        text("title", "", "What the card is called: what the merge's commit says after the card's id."),
        text("here", "", "The column the card is reviewed in, whose stage's row says how it merges."),
        text("pass", "", "Where it goes on to."),
        text("fail", "", "Where it is sent back to."),
        text("by", "", "Who approved it."),
        text("words", "", "What they said."),
        flag("person", "Passed by a person (`by`) who moved it on."),
        int(
            "within",
            14,
            "How many days after an earlier card's merge this one changing the same files is said of it.",
        ),
        int("approved", 0, "How many approved."),
        int("against", 0, "How many sent it back."),
        int("looked", 1, "How many looked."),
        // `std/pass-by-hand`'s, for a card a person passed: called with
        // `from`, it is one.
        text("from", "", "The column it was passed from, where a person passed it by hand."),
        text("to", "", "The column it was moved to, where a person passed it by hand."),
        text("channel", "", "Where a card passed by hand is reported; nowhere if empty."),
        text("actor", "", "Who moved it, as the event of the move says, where it was passed by hand."),
    ]
}

/// The same, with the commit that was looked at.
pub(crate) fn takes_seen() -> Vec<behaviour::Setting> {
    let seen = "The commit of its branch that whoever passed it looked at, by its whole id: that one is merged, and \
                nothing that came after it. Whatever is at the branch's tip, if empty.";
    let mut takes = takes();
    takes.push(setting(SEEN, "text", Some(json!("")), seen));
    takes
}

fn meta(kind: Kind) -> Meta {
    let mut does: Vec<String> = [
        "record.list",
        "place.merge",
        "place.gather",
        "place.forward",
        "place.clear",
        "place.follows",
        "place.changed",
        "place.revert",
        "review.verdict",
        "board.get",
        "board.add",
        "text.put",
        "board.move",
        "actor.holds",
        "channel.post",
        "shell",
    ]
    .map(str::to_string)
    .to_vec();
    if kind.holds {
        does.push("instance.start".into());
    }
    Meta {
        name: NAME.into(),
        version: VERSION.into(),
        description: DESCRIPTION.into(),
        takes: if kind.sees { takes_seen() } else { takes() },
        does,
        ends: ["on", "back", "left", "nothing", "stuck", "merge"].map(str::to_string).to_vec(),
        ..Meta::default()
    }
}

/// What is next for `view`; `holds` where a merge with tests after it
/// holds the project's place to merge.
pub fn next(view: &View, holds: bool) -> Value {
    let mut plan = Plan::new(view);
    let ended = match plan.by_hand() {
        true => by_hand(&mut plan, holds),
        false => merge(&mut plan, None, holds).map(|came| came.said()),
    };
    match ended {
        Some(said) => {
            let came = said["came"].as_str().filter(|came| !came.is_empty()).unwrap_or("on").to_string();
            end(&came, said)
        }
        None => plan.answer(),
    }
}

/// What `place.merge` and `place.gather` say where a branch is no longer at the commit that was looked at.
pub(crate) const LATER: &str = "later";

/// What a merge came to, as the text's outputs say it.
pub(crate) struct Came {
    pub came: String,
    pub merged: String,
    pub says: String,
    pub behind: bool,
    /// Where the card goes on to, where its stage's row routes it
    /// elsewhere than `pass`.
    pub to: Option<String>,
}

impl Came {
    pub fn said(&self) -> Value {
        let mut said =
            json!({ "came": self.came, "merged": self.merged, "says": self.says, "behind": self.behind });
        if let Some(to) = &self.to {
            said["to"] = json!(to);
        }
        said
    }
}

/// The card's branch merged, and what that came to: what `std/merge`
/// does. `by` is who passed it by hand, where a person did. Where `holds`
/// and the row names tests after a merge, all of it is done holding the
/// project's place to merge, given back once it is done.
pub(crate) fn merge(plan: &mut Plan<'_>, by: Option<&str>, holds: bool) -> Option<Came> {
    let merging = merging::read(plan)?;
    let held = match holds {
        true => merging::hold(plan, &merging)?,
        false => None,
    };
    let came = merged(plan, by, &merging)?;
    if let Some(pool) = held {
        merging::give_back(plan, &pool)?;
    }
    Some(came)
}

fn merged(plan: &mut Plan<'_>, by: Option<&str>, merging: &merging::Merging) -> Option<Came> {
    let item = plan.text("item").to_string();
    let (here, pass) = plan.columns();
    let message = deciding::templated::filled(
        &merging.message,
        deciding::templated::MESSAGE,
        &item,
        plan.text("title"),
    );
    // Into the project's branch as its folder has it, which is the text's
    // way, as the row says it goes in; or into a branch the row names,
    // gathered and brought forward.
    let mut asked = json!({ "item": item, "message": message, "bring": true });
    if merging.merge_as != "merge" {
        asked["as"] = json!(merging.merge_as);
    }
    // The commit whoever passed it looked at, where they named one: that goes in, and nothing after it.
    let seen = plan.text(SEEN);
    if !seen.is_empty() {
        asked[SEEN] = json!(seen);
    }
    let (merged, merge_failed, why) = match merging.into.as_deref() {
        None => match plan.tried("merged", "place.merge", asked)? {
            Ok(out) => (out.clone(), false, text_at(out, "/why").to_string()),
            Err(why) => (Value::Null, true, why),
        },
        Some(into) => match merging::into_branch(plan, &item, into, merging)? {
            Ok(out) => (out, false, String::new()),
            Err(why) => (Value::Null, true, why),
        },
    };
    let came = text_at(&merged, "/came").to_string();
    let why = match text_at(&merged, "/why") {
        "" => why,
        said => said.to_string(),
    };
    if came == LATER {
        let says = format!(
            "It was passed as of {}, and nothing of it was merged: {why}. Look at it again, and pass what is there.",
            short(seen)
        );
        // Nobody found its work wrong: it is not counted among the times it was sent back.
        return Some(Came { came: "back".into(), merged: came, says, behind: true, to: None });
    }
    let person = by.is_some() || plan.flag("person");
    let by = by.map_or_else(|| plan.text("by").to_string(), str::to_string);
    let mut asked = json!({
            "verdict": "passed",
            "merged": came,
            "branch": text_at(&merged, "/branch"),
            "failed": merge_failed,
            "why": why,
            "conflict": text_at(&merged, "/said"),
            "begun": merged.get("begun").and_then(Value::as_bool).unwrap_or(false),
            "files": merged.get("files").cloned().unwrap_or(json!([])),
            "item": item,
            "status": here,
            "here": here,
            "pass": pass,
            "fail": plan.text("fail"),
            "merge": true,
            "by": by,
            "words": plan.text("words"),
            "approved": plan.about("approved"),
            "against": plan.about("against"),
            "seats": plan.about("looked"),
            "person": person,
    });
    // As many of the files that conflict as the row says are named.
    if merging.conflicts_named > 0 {
        asked["named"] = json!(merging.conflicts_named);
    }
    // Those git could not mark are said as such, where there are any.
    if let Some(unmarked) =
        merged.get("unmarked").filter(|one| one.as_array().is_some_and(|all| !all.is_empty()))
    {
        asked["unmarked"] = unmarked.clone();
    }
    let then = plan.needed("then", "review.verdict", asked)?;
    let word = text_at(then, "/word").to_string();
    let mut result = Came {
        came: word.clone(),
        merged: came.clone(),
        says: text_at(then, "/says").to_string(),
        behind: then.get("behind").and_then(Value::as_bool).unwrap_or(false),
        to: None,
    };
    if came == "merged" && !follows(plan, &item, merging.into.as_deref(), text_at(&merged, "/was"))? {
        return None;
    }
    if word == "on" && !fixed(plan, &item)? {
        return None;
    }
    if came == "merged" && word == "on" {
        merging::after(plan, &item, merging, &mut result)?;
        if result.came == "on" {
            result.to = merging::route(plan, &item, merging)?;
        }
    }
    Some(result)
}

/// What its merge follows up, as git has it, said of each earlier card:
/// whether all of it is said. Of a merge onto a branch the row names
/// (`into`), what that branch has. `since` is where that branch was before
/// the card's work went in, where the merge said it: its merge is looked
/// for only among what came after.
pub(crate) fn follows(plan: &mut Plan<'_>, item: &str, onto: Option<&str>, since: &str) -> Option<bool> {
    let project = plan.text("project").to_string();
    let within = plan.about("within").as_i64().unwrap_or(14);
    let mut asked = json!({ "item": item, "within": within });
    if let Some(onto) = onto {
        asked["onto"] = json!(onto);
    }
    // Said by an event somebody's own tools may send (`train.landed`): a
    // commit's id, or nothing is handed.
    if !since.is_empty() && since.chars().all(|c| c.is_ascii_hexdigit()) {
        asked["since"] = json!(since);
    }
    let follows = match plan.tried("follows", "place.follows", asked)? {
        Ok(out) => out.clone(),
        Err(_) => Value::Null,
    };
    let reverts = follows.get("reverts").and_then(Value::as_array).cloned().unwrap_or_default();
    let mut said = plan.all(
        reverts
            .iter()
            .enumerate()
            .map(|(at, card)| {
                let with = json!({ "topic": "card.reverted", "card": card, "project": project, "by": item });
                (format!("reverted#{at}"), "emit", with)
            })
            .collect(),
    );
    let again = follows.get("again").and_then(Value::as_array).cloned().unwrap_or_default();
    if !again.is_empty() {
        let with = json!({ "topic": "card.changed_again", "cards": again, "project": project, "by": item });
        said &= plan.decide("again", "emit", with).is_some();
    }
    Some(said)
}

/// Where it goes on: each card it says it fixes said so. Whether all of
/// it is said.
fn fixed(plan: &mut Plan<'_>, item: &str) -> Option<bool> {
    let project = plan.text("project").to_string();
    let card = match plan.tried("card", "board.get", json!({ "id": item }))? {
        Ok(card) => card.clone(),
        Err(_) => Value::Null,
    };
    let fixes = card.pointer("/more/fixes").and_then(Value::as_array).cloned().unwrap_or_default();
    Some(
        plan.all(
            fixes
                .iter()
                .enumerate()
                .map(|(at, fixed)| {
                    let with =
                        json!({ "topic": "card.fixed", "card": fixed, "project": project, "by": item });
                    (format!("fixed#{at}"), "emit", with)
                })
                .collect(),
        ),
    )
}

/// A card a person passed, moving it on themselves: merged for them where
/// they hold what merging takes, and said so where they do not.
fn by_hand(plan: &mut Plan<'_>, held: bool) -> Option<Value> {
    let (item, project) = (plan.text("item").to_string(), plan.text("project").to_string());
    let (channel, actor) = (plan.text("channel").to_string(), plan.text("actor").to_string());
    let (from, to) = (plan.text("from").to_string(), plan.text("to").to_string());
    let may = plan.tried("may", "actor.holds", json!({ "actor": actor, "scope": "projects:write" }))?;
    let holds = may.as_ref().ok().and_then(|out| out.get("holds")).and_then(Value::as_bool);
    let nothing = || Some(json!({ "came": "nothing", "merged": "", "says": "", "behind": false }));
    // Finished, its place is tidied by the stage that worked it, merged or not.
    let tidied = |plan: &mut Plan<'_>| match to == "done" {
        true => plan
            .decide("tidy", "emit", json!({ "topic": "stage.tidy", "card": item, "project": project }))
            .map(|_| ()),
        false => Some(()),
    };
    if holds != Some(true) {
        // Not merged, nothing asked git which branch it has: it is named as
        // it was always called (a template a stage's row says is not read here).
        let branch = format!("lane/{item}");
        let unmerged =
            json!({ "topic": "card.unmerged", "card": item, "project": project, "branch": branch });
        plan.decide("unmerged", "emit", unmerged)?;
        if channel.is_empty() {
            tidied(plan)?;
            return nothing();
        }
        let again = format!(
            "The card is in {to}. Someone who holds `projects:write` can pass it again (move it back to {from}, and \
             on), or merge the branch themselves."
        );
        let head = format!("{item} was passed by hand, and its branch {branch} was not merged.");
        let takes = "merging into the project's branch takes that here.";
        let (key, body) = match (&may, holds) {
            (Err(why), _) => {
                let why = if why.is_empty() { "the question failed" } else { why.as_str() };
                (
                    "refused_unasked",
                    format!(
                        "{head} What whoever passed it holds could not be asked ({why}), and {takes} {again}"
                    ),
                )
            }
            (Ok(_), _) if actor == "system" => (
                "refused_unknown",
                format!(
                    "{head} Who passed it is not known: it was moved as the daemon went down, and the move was said \
                     when it was back. Nobody can be asked whether they hold `projects:write`, and {takes} {again}"
                ),
            ),
            _ => (
                "refused",
                format!("{head} Whoever passed it does not hold `projects:write`, and {takes} {again}"),
            ),
        };
        plan.decide(key, "channel.post", json!({ "channel": channel, "body": body }))?;
        tidied(plan)?;
        return nothing();
    }
    let name = may.as_ref().ok().map(|out| text_at(out, "/name")).unwrap_or_default().to_string();
    let came = merge(plan, Some(&name), held)?;
    if came.merged == "merged" {
        let branch =
            plan.view.done("merged").and_then(|done| done.ended()).map(|out| text_at(out, "/branch"));
        let branch =
            branch.filter(|said| !said.is_empty()).map_or_else(|| format!("lane/{item}"), str::to_string);
        let said =
            json!({ "topic": "card.merged", "card": item, "project": project, "branch": branch, "by": name });
        plan.decide("said", "emit", said)?;
    }
    if came.merged == LATER {
        looks_again(plan, (&item, &from, &to), &came.says, &channel)?;
    } else if came.came == "back" {
        let fail = plan.text("fail").to_string();
        let back = json!({ "id": item, "to": fail, "note": came.says, "uncounted": came.behind });
        plan.decide("back", "board.move", back)?;
    }
    if came.came == "left" && !channel.is_empty() {
        plan.decide("stuck", "channel.post", json!({ "channel": channel, "body": came.says }))?;
    }
    if to == "done" && came.came != "back" {
        plan.decide("tidy", "emit", json!({ "topic": "stage.tidy", "card": item, "project": project }))?;
    }
    Some(came.said())
}

/// A card whose branch was given more after the commit that was looked at, put back where it was passed from for
/// whoever passed it to look again; one somebody moved on since stays where they put it. Where it cannot be put back,
/// that is said where the stage reports, so that nobody takes it for merged.
fn looks_again(
    plan: &mut Plan<'_>,
    (item, from, to): (&str, &str, &str),
    says: &str,
    channel: &str,
) -> Option<()> {
    let there = plan.tried("there", "board.get", json!({ "id": item }))?;
    let card = there.ok().cloned().unwrap_or(Value::Null);
    if !card.is_null() && text_at(&card, "/status") != to {
        return Some(());
    }
    let mut back = json!({ "id": item, "to": from, "note": says, "uncounted": true });
    // Moved between this look and the move, it is left where it is.
    if let Ok(moves) = text_at(&card, "/moved/3").parse::<u64>() {
        back["had"] = json!(moves);
    }
    if plan.tried("back", "board.move", back)?.is_err() && !channel.is_empty() {
        let body = format!("{item} is in {to} and is not merged. {says}");
        plan.decide("not-back", "channel.post", json!({ "channel": channel, "body": body }))?;
    }
    Some(())
}
