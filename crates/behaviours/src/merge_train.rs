//! `std/merge-train`: a stage's approved cards gathered into a group,
//! gated once, and landed together.
//!
//! Two behaviours. What the stage calls for each card that is to be
//! merged is `std/merge-train` ([`MergeTrain`]), with `std/merge`'s params,
//! as it calls `std/merge-each`: it makes sure the stage's train stands,
//! hands it the card (`train.joined`), waits for the train to say what
//! became of it (`train.landed`, `train.refused` or `train.left`, naming
//! the card), and ends as a merge ends (`on`, `back`, `left`), so that the
//! stage, a comparison and a restart treat the two strategies alike. The
//! train is `std/merge-train-keeper` ([`Keeper`]): one instance for the
//! stage at the project's top level (`train-<column>`), with the cards
//! waiting in what it keeps, which hears each card handed to it, and lands
//! a train when `size` cards wait, or when the first has waited `wait`.
//!
//! A train, in one run of the keeper, each thing a step keyed by what it
//! is of ([`train`]): the cards are taken from those waiting; gathered onto
//! `into` in a place of the train's own (`place.gather`: whole or not at
//! all; a card whose branch does not go with those before it is sent back
//! with git's words, and the rest gathered again); the row's `gates` run
//! once on what was gathered; passed, `into` brought forward at once to the
//! commit they ran on (`place.forward`: a fast-forward, so the branch holds
//! all of the train or none of it; gathered again where `into` moved
//! meanwhile; refused where the train's own branch did, its cards left
//! with why) and each card said landed. Failed, which cards broke it is found by halving
//! ([`breakers`]: each half gathered and gated on its own, keyed by the
//! cards in it, so a stop finds what was found) and those go back
//! (`on_fail = "back"`) with the gates' words while the rest land; or a
//! card is added for the row's `fixer` (`on_fail = "fix"`) and the train's
//! cards wait for the next train.

use behaviour::{Behaviour, Failed, Hears, Meta, View};
use serde_json::{Value, json};

use crate::gating;
use crate::merge_each::{self, Came};
use crate::merging::{self, Merging};
use crate::plan::{Plan, end, setting, text_at, view_of};

pub const NAME: &str = "std/merge-train";
pub const KEEPER: &str = "std/merge-train-keeper";
/// What it is for, in a sentence: shown where blueprints are listed.
pub const DESCRIPTION: &str =
    "Gathers a stage's approved cards into a train, gates it once, and lands them together.";
/// What the keeper is for, in a sentence.
pub const KEEPER_DESCRIPTION: &str = "Keeps a stage's merge train: the cards waiting gathered, gated once and landed together, those that broke it sent back.";
/// 2 is the first that lands the commit its gates ran on and no other
/// (card 1563). A card's own instance begun under 1 goes on with a train of 1.
/// 3 takes the commit a person who passed a card looked at (`seen`) and merges
/// that for them ([`merge_each`], card 1827). It rides the train 2 does.
pub const VERSION: &str = "3";
/// The train's own.
pub const KEEPER_VERSION: &str = "2";

/// How many things a card's own instance hears at most while it waits on
/// its train: what became of it, and each time somebody routed it.
const HEARD: usize = 16;

pub struct MergeTrain {
    meta: Meta,
}

/// The versions before this one, which instances may be on.
pub fn was() -> ([MergeTrain; 2], Keeper) {
    let trains = ["1", "2"].map(|version| {
        let mut train = MergeTrain::default();
        train.meta.version = version.into();
        train.meta.takes = merge_each::takes();
        train
    });
    let mut keeper = Keeper::default();
    keeper.meta.version = "1".into();
    (trains, keeper)
}

impl Default for MergeTrain {
    fn default() -> MergeTrain {
        let mut does = merge_each_does();
        does.push("instance.start".into());
        let meta = Meta {
            name: NAME.into(),
            version: VERSION.into(),
            description: DESCRIPTION.into(),
            takes: merge_each::takes_seen(),
            does,
            ends: ["on", "back", "left", "nothing", "stuck", "merge"].map(str::to_string).to_vec(),
            ..Meta::default()
        };
        MergeTrain { meta }
    }
}

fn merge_each_does() -> Vec<String> {
    merge_each::MergeEach::unheld().meta().does.clone()
}

impl Behaviour for MergeTrain {
    fn meta(&self) -> &Meta {
        &self.meta
    }

    fn next(&self, view: &Value) -> Result<Value, Failed> {
        Ok(next(&view_of(view)?, &self.meta.version))
    }
}

/// What is next for a card's own instance, under `version`, which says which train it rides.
pub fn next(view: &View, version: &str) -> Value {
    let mut plan = Plan::new(view);
    // A card a person passed is merged for them at once, as each card is
    // by the version of `std/merge-each` this version began beside.
    if plan.by_hand() {
        return merge_each::next(view, false);
    }
    match card(&mut plan, version) {
        Some(came) => end(&came.came, came.said()),
        None => plan.answer(),
    }
}

/// What the stage's train is called.
pub fn train_of(here: &str) -> String {
    format!("train-{here}")
}

fn card(plan: &mut Plan<'_>, version: &str) -> Option<Came> {
    let (item, project) = (plan.text("item").to_string(), plan.text("project").to_string());
    let merging = merging::read(plan)?;
    let (here, _) = plan.columns();
    let train = train_of(&here);
    let of = if version == "1" { version } else { KEEPER_VERSION };
    let keeper = json!({
        "blueprint": behaviour::named(KEEPER, of),
        "key": train,
        "params": { "project": project, "here": here, "train": train },
        "wait": true,
    });
    plan.needed("train", "instance.start", keeper)?;
    // Its card handed to the train, once the wait for what becomes of it
    // has its place: nothing the train says of it can come too soon.
    // What becomes of it in the train, and somebody routing it elsewhere
    // while it rides (`board route`), which it keeps and goes on waiting.
    let about = format!(
        "event.data.card == '{item}' && (event.topic == 'card.routed' || (event.data.train == '{train}' && \
         event.topic != 'train.joined' && event.topic != 'train.go'))"
    );
    let joined = json!({ "topic": "train.joined", "project": project, "train": train, "card": item, "title": plan.text("title") });
    let go = json!({ "topic": "train.go", "project": project, "train": train, "card": item });
    let (mut say, mut timeout) = (Some(joined), Some(merging.wait.clone()));
    let (mut heard, mut routed, mut after) = (Value::Null, Routed::None, None);
    for nth in 1..=HEARD {
        let key = if nth == 1 { "joined".to_string() } else { format!("heard-{nth}") };
        let mut waited = json!({ "event": "**", "where": about });
        if let Some(said) = say.take() {
            waited["say"] = said;
        }
        if let Some(timeout) = &timeout {
            waited["timeout"] = json!(timeout);
        }
        // Heard from just after what the wait before it heard: what was
        // said of the card meanwhile, a stop between the two included.
        if let Some(after) = after {
            waited["after"] = json!(after);
        }
        heard = plan.needed(&key, "wait", waited)?.clone();
        after = heard.pointer("/event/seq").and_then(Value::as_u64).or(after);
        // The first to wait so long asks for the train to go with what it has.
        if heard.get("timed_out").and_then(Value::as_bool) == Some(true) {
            (say, timeout) = (Some(go.clone()), None);
            continue;
        }
        let data = heard.pointer("/event/data").cloned().unwrap_or(Value::Null);
        match text_at(&heard, "/event/topic") {
            // Somebody sent it elsewhere, or the rule of the stage that sent
            // it here changed: kept, and gone on with once its train lands.
            "card.routed" => routed = Routed::of(&data),
            // Its train was cancelled while its gates ran, and it gathers
            // again: where it is to go elsewhere, it goes now, as a card
            // routed while it waits does, and its train gives it up.
            "train.back" => {
                // Gathering again, it waits as long again before it asks
                // for the train to go with what it has.
                timeout = Some(merging.wait.clone());
                let (to, note) = match std::mem::replace(&mut routed, Routed::None) {
                    Routed::None => (None, String::new()),
                    Routed::To(to) => {
                        let note = format!("routed to {to} as it was asked while its train's gates ran");
                        (Some(to), note)
                    }
                    Routed::Rule(rule) => {
                        let tag = format!("back-{nth}");
                        let to = merging::asked_again(plan, &item, &rule, &tag)?;
                        let note = crate::reroute::note(&to, &rule);
                        (Some(to), note)
                    }
                };
                if let Some(to) = to.filter(|to| *to != here) {
                    let moved = json!({ "id": item, "to": to, "note": note });
                    plan.needed(&format!("moved-{nth}"), "board.move", moved)?;
                }
            }
            _ => break,
        }
    }
    let event = heard.get("event").cloned().unwrap_or(Value::Null);
    let data = event.get("data").cloned().unwrap_or(Value::Null);
    let said = text_at(&data, "/said").to_string();
    let mut came = match text_at(&event, "/topic") {
        "train.landed" => verdict(plan, &item, "merged", "", "")?,
        "train.refused" if text_at(&data, "/why") == "conflict" => {
            verdict(plan, &item, "conflict", &said, "")?
        }
        "train.refused" => {
            Came { came: "back".into(), merged: String::new(), says: said, behind: false, to: None }
        }
        // Moved away by somebody while it waited: nothing is done with it here.
        "train.left" if text_at(&data, "/why") == "moved" => {
            Came { came: "nothing".into(), merged: String::new(), says: said, behind: false, to: None }
        }
        _ => Came { came: "left".into(), merged: String::new(), says: said, behind: false, to: None },
    };
    let since = text_at(&data, "/was").to_string();
    if came.merged == "merged" && !merge_each::follows(plan, &item, merging.into.as_deref(), &since)? {
        return None;
    }
    // Routed by somebody while it rode: there, and no router is asked.
    // The rule of the stage that sent it here changed while it rode: that
    // rule is asked again, now that it has landed, and where it says here
    // it goes on as this stage's own rule says.
    let again = match (&came.came[..], routed) {
        ("on", Routed::To(to)) => Some(to),
        ("on", Routed::Rule(rule)) => {
            Some(merging::asked_again(plan, &item, &rule, "landed")?).filter(|to| *to != here)
        }
        _ => None,
    };
    if again.is_some() {
        came.to = again;
    } else if came.came == "on" {
        plan.decide("card", "board.get", json!({ "id": item }))?;
        came.to = merging::route(plan, &item, &merging)?;
    }
    Some(came)
}

/// What a card riding a train was routed to while it waited: nothing; a
/// column somebody named (`board route`); or the column of the stage whose
/// routing rule changed, whose rule is asked again (`reroute`).
enum Routed {
    None,
    To(String),
    Rule(String),
}

impl Routed {
    fn of(data: &Value) -> Routed {
        match (text_at(data, "/rule"), text_at(data, "/to")) {
            ("", "") => Routed::None,
            ("", to) => Routed::To(to.to_string()),
            (rule, _) => Routed::Rule(rule.to_string()),
        }
    }
}

/// Why a card is routed again where the rule of the stage that routed it
/// changed, as `card.routed` says it.
pub const RULE_CHANGED: &str = "rule changed";

/// What a merge that came to `merged` comes to, as the verdict says it.
fn verdict(plan: &mut Plan<'_>, item: &str, merged: &str, said: &str, why: &str) -> Option<Came> {
    let (here, pass) = plan.columns();
    let then = plan.needed(
        "then",
        "review.verdict",
        json!({
            "verdict": "passed", "merged": merged, "failed": false, "why": why, "conflict": said,
            "begun": false, "files": [], "item": item, "status": here, "here": here, "pass": pass,
            "fail": plan.text("fail"), "merge": true, "by": plan.text("by"), "words": plan.text("words"),
            "approved": plan.about("approved"), "against": plan.about("against"), "seats": plan.about("looked"),
            "person": plan.flag("person"),
        }),
    )?;
    Some(Came {
        came: text_at(then, "/word").to_string(),
        merged: merged.to_string(),
        says: text_at(then, "/says").to_string(),
        behind: then.get("behind").and_then(Value::as_bool).unwrap_or(false),
        to: None,
    })
}

/// The train that stands for a stage.
pub struct Keeper {
    meta: Meta,
}

impl Default for Keeper {
    fn default() -> Keeper {
        // Each handler is called what it hears, as a text's would be. All
        // of them take one turn (`one_at_a_time`): a card's joining and its
        // being moved away are never taken at once.
        let hears = |name: &str, on: &str, matches: Value| Hears {
            name: Some(name.into()),
            on: on.into(),
            matches: matches.as_object().cloned().unwrap_or_default(),
            turn: None,
            scope: None,
            ..Hears::default()
        };
        let train = json!({ "train": "${params.train}", "project": "${params.project}" });
        let text = |name, sentence| setting(name, "text", Some(json!("")), sentence);
        let meta = Meta {
            name: KEEPER.into(),
            version: KEEPER_VERSION.into(),
            description: KEEPER_DESCRIPTION.into(),
            takes: vec![
                setting("project", "text", None, "The project it works in."),
                text("here", "The column of the stage whose train it is."),
                text("train", "What the train is called, which the cards handed to it say."),
            ],
            hears: vec![
                hears("joined", "train.joined", train.clone()),
                hears("go", "train.go", train),
                // A card moved out of its column by somebody while it waits.
                hears("moved", "board.item.moved", json!({ "from": "${params.here}" })),
            ],
            does: [
                "record.list",
                "place.gather",
                "place.forward",
                "place.clear",
                "board.add",
                "board.get",
                "text.put",
            ]
            .map(str::to_string)
            .to_vec(),
            ends: vec!["on".into()],
            one_at_a_time: true,
            ..Meta::default()
        };
        Keeper { meta }
    }
}

impl Behaviour for Keeper {
    fn meta(&self) -> &Meta {
        &self.meta
    }

    fn next(&self, view: &Value) -> Result<Value, Failed> {
        Ok(keeper(&view_of(view)?, self.meta.version != "1"))
    }
}

/// A card as the train keeps it while it waits.
fn waiting(plan: &Plan<'_>, list: &str) -> Vec<Value> {
    plan.kept(list).as_array().cloned().unwrap_or_default()
}

fn ids(cards: &[Value]) -> Vec<String> {
    cards.iter().map(|card| text_at(card, "/card").to_string()).collect()
}

/// What is next for the train; `held` where it lands the commit its gates
/// ran on and no other.
pub fn keeper(view: &View, held: bool) -> Value {
    let mut plan = Plan::new(view);
    let heard = view.heard.clone();
    // By the handler the run was begun for, which a run taken up again
    // after a stop is still begun for, whatever is shown of what it heard.
    let by = match view.by.as_str() {
        "" => text_at(&heard, "/topic").trim_start_matches("train.").to_string(),
        by => by.to_string(),
    };
    let done = match by.as_str() {
        "joined" => joined(&mut plan, &heard["data"], held),
        "go" => went(&mut plan, held),
        "moved" | "board.item.moved" => moved(&mut plan, &heard["data"]),
        // Its own run, as it is applied: it stands, and waits for cards.
        _ => Some(()),
    };
    match done {
        Some(()) => end("on", json!({})),
        None => plan.answer(),
    }
}

/// The cards this run took for a train, where it took them: what it set
/// is in what it keeps from then on, so a train is read from the decision.
fn taken(plan: &Plan<'_>) -> Option<Vec<Value>> {
    let riding = plan.view.done("riding")?.ended()?.get("riding")?.as_array()?;
    Some(riding.clone())
}

/// Whether this run has decided to take its train and that is still in
/// hand: asked again then (as it is after a stop, the `set` taken up), it
/// waits for it, and never reads what it keeps as though it had not.
fn taking(plan: &Plan<'_>) -> bool {
    plan.view.done("riding").is_some_and(|done| done.status == behaviour::DoneStatus::InHand)
}

fn joined(plan: &mut Plan<'_>, data: &Value, held: bool) -> Option<()> {
    if taking(plan) {
        return None;
    }
    if let Some(riding) = taken(plan) {
        let merging = merging::read(plan)?;
        return train(plan, &merging, riding, held);
    }
    let card = text_at(data, "/card").to_string();
    let there =
        ids(&waiting(plan, "waiting")).contains(&card) || ids(&waiting(plan, "riding")).contains(&card);
    // Its being moved away may have been heard before its joining: one no
    // longer in the column is not kept, and its instance is told so.
    if !there {
        let now = plan.needed("there", "board.get", json!({ "id": card }))?;
        if text_at(now, "/status") != plan.text("here") {
            let said = format!("{card} was moved out of {} before the train took it", plan.text("here"));
            let left = json!({
                "topic": "train.left", "project": plan.text("project"), "train": plan.text("train"), "card": card,
                "why": "moved", "said": said,
            });
            plan.needed("told", "emit", left)?;
            return Some(());
        }
    }
    if !there || plan.view.done("waits").is_some() {
        let what = json!({ "card": card, "title": data.get("title").cloned().unwrap_or(json!("")) });
        plan.needed("waits", "keep", json!({ "in": "waiting", "by": "card", "what": what }))?;
    }
    let merging = merging::read(plan)?;
    let now = waiting(plan, "waiting");
    if now.len() < merging.size {
        return Some(());
    }
    train(plan, &merging, now, held)
}

/// A card moved out of the stage's column by somebody while it waited for
/// a train is not in it: it is taken out of those waiting, and its own
/// instance told, which then ends having merged nothing. One already
/// riding a train goes on with it, since the train is gathered and gated
/// whole: it lands, or goes back, with the rest.
fn moved(plan: &mut Plan<'_>, data: &Value) -> Option<()> {
    let card = text_at(data, "/id").to_string();
    let waits = ids(&waiting(plan, "waiting")).contains(&card);
    if !waits && plan.view.done("out").is_none() {
        return Some(());
    }
    plan.needed("out", "drop", json!({ "from": "waiting", "by": "card", "is": card }))?;
    let said = format!("{card} was moved out of {} while it waited for a train", plan.text("here"));
    let left = json!({
        "topic": "train.left", "project": plan.text("project"), "train": plan.text("train"), "card": card,
        "why": "moved", "said": said,
    });
    plan.needed("told", "emit", left)?;
    Some(())
}

fn went(plan: &mut Plan<'_>, held: bool) -> Option<()> {
    if taking(plan) {
        return None;
    }
    if let Some(riding) = taken(plan) {
        let merging = merging::read(plan)?;
        return train(plan, &merging, riding, held);
    }
    let now = waiting(plan, "waiting");
    if now.is_empty() {
        return Some(());
    }
    let merging = merging::read(plan)?;
    train(plan, &merging, now, held)
}

/// What one gathering came to.
enum Tested {
    /// Gathered and gated, in this place, at this commit (empty, where its
    /// gathering said none).
    Passed(String, String),
    /// This card's branch did not go with those before it; what git said.
    Conflict(String, String),
    /// The gates failed, and what they printed.
    Failed(String),
    /// Something else in the way.
    Stuck(String),
    /// The train was cancelled while its gates ran, with who and why.
    Cancelled(String),
}

/// The cards gathered in a place of their own onto `into` and gated:
/// keyed by `tag`, which says which gathering it is.
fn tried(plan: &mut Plan<'_>, merging: &Merging, tag: &str, group: &[String]) -> Option<Tested> {
    let here = plan.text("here").to_string();
    let place = format!("train--{here}-{tag}");
    let into = merging.into.clone().unwrap_or_else(|| "HEAD".into());
    let mut gather = json!({ "item": place, "items": group, "start": "HEAD" });
    if into != "HEAD" {
        gather["onto"] = json!(into);
    }
    let gathered = match plan.tried(&format!("gather-{tag}"), "place.gather", gather)? {
        Ok(out) => out.clone(),
        Err(why) => return Some(Tested::Stuck(why)),
    };
    let clear = |plan: &mut Plan<'_>| {
        plan.decide(&format!("clear-{tag}"), "place.clear", json!({ "item": place, "discard": true }))
            .map(|_| ())
    };
    if text_at(&gathered, "/came") == "conflict" {
        clear(plan)?;
        let card = text_at(&gathered, "/with").trim_start_matches("lane/").to_string();
        return Some(Tested::Conflict(card, text_at(&gathered, "/said").to_string()));
    }
    let commit = text_at(&gathered, "/commit").to_string();
    if merging.gates.is_empty() || text_at(&gathered, "/came") == "none" {
        return Some(Tested::Passed(place, commit));
    }
    // Run as a child of the train's own, one for each gathering of each
    // train (keyed by what set the train off), so that a cancel heard while
    // they run cuts them off.
    let seq = plan.view.heard.get("seq").and_then(Value::as_u64).unwrap_or_default();
    let mut gates = json!({
        "blueprint": behaviour::named(gating::NAME, gating::VERSION),
        "as": format!("gates-{seq}-{tag}"),
        "with": {
            "project": plan.text("project"), "train": plan.text("train"), "run": merging.gates,
            "cwd": text_at(&gathered, "/dir"), "cards": group.join(" "),
        },
    });
    if merging.rerun_most != merging::RAN {
        gates["with"]["runs"] = json!(merging.rerun_most);
    }
    let ran = match plan.tried(&format!("gates-{tag}"), "call", gates)? {
        Ok(ran) if ran.get("error").is_none() => Ok(ran.clone()),
        Ok(ran) => Err(text_at(ran, "/error").to_string()),
        Err(why) => Err(why),
    };
    let (code, words) = match &ran {
        Ok(ran) if ran.get("cancelled").and_then(Value::as_bool) == Some(true) => {
            clear(plan)?;
            let by = Some(text_at(ran, "/by")).filter(|by| !by.is_empty()).unwrap_or("somebody");
            let said = match text_at(ran, "/why") {
                "" => format!("the train was cancelled by {by} while its gates ran"),
                why => format!("the train was cancelled by {by} while its gates ran: {why}"),
            };
            return Some(Tested::Cancelled(said));
        }
        Ok(ran) => (ran.get("code").and_then(Value::as_i64).unwrap_or(-1), merging::printed(ran)),
        Err(why) => {
            clear(plan)?;
            return Some(Tested::Stuck(format!("`{}` could not be run: {why}", merging.gates)));
        }
    };
    if code == 0 {
        return Some(Tested::Passed(place, commit));
    }
    clear(plan)?;
    Some(Tested::Failed(words))
}

/// One train of the cards waiting: taken, gathered, gated and landed, or
/// sent back, each card once.
fn train(plan: &mut Plan<'_>, merging: &Merging, now: Vec<Value>, held: bool) -> Option<()> {
    // Taken already by this run: those it took, and the rest as they were.
    let (riding, rest) = match taken(plan) {
        Some(riding) => {
            let rest =
                plan.view.done("riding").and_then(|done| done.ended()).and_then(|set| set.get("waiting"));
            (riding, rest.and_then(Value::as_array).cloned().unwrap_or_default())
        }
        None => (
            now.iter().take(merging.size).cloned().collect(),
            now.iter().skip(merging.size).cloned().collect(),
        ),
    };
    let first = ids(&riding).first().cloned().unwrap_or_default();
    plan.needed("riding", "set", json!({ "riding": riding, "waiting": rest }))?;
    let project = plan.text("project").to_string();
    let train = plan.text("train").to_string();
    let into = merging.into.clone().unwrap_or_default();
    let tell = |plan: &mut Plan<'_>, topic: &str, card: &str, why: &str, said: &str, was: &str| {
        let mut event = json!({
            "topic": topic, "project": project, "train": train, "card": card, "into": into,
            "why": why, "said": said, "with": first,
        });
        if !was.is_empty() {
            event["was"] = json!(was);
        }
        plan.decide(&format!("{}-{card}", topic.trim_start_matches("train.")), "emit", event).map(|_| ())
    };
    let say = |plan: &mut Plan<'_>, topic: &str, card: &str, why: &str, said: &str| {
        tell(plan, topic, card, why, said, "")
    };
    // Gathered in one order whatever order they came in: a train lands
    // whole, so what is merged first is the same however they arrived.
    let mut group = ids(&riding);
    group.sort_by_key(|card| (card.len(), card.clone()));
    for attempt in 1..=merging.train_most {
        if group.is_empty() {
            break;
        }
        let tag = attempt.to_string();
        match tried(plan, merging, &tag, &group)? {
            Tested::Conflict(card, said) => {
                say(plan, "train.refused", &card, "conflict", &said)?;
                group.retain(|one| *one != card);
                // A card git named that is not one of these is in the way of all of them.
                if !ids(&riding).contains(&card) {
                    for card in std::mem::take(&mut group) {
                        say(plan, "train.left", &card, "stuck", &said)?;
                    }
                }
            }
            Tested::Failed(words) if merging.on_fail == "fix" => {
                // The card's words, for the agent that takes it, in words a person may change.
                let onto = merging.into.as_deref().unwrap_or("the project's branch");
                let with = json!({ "cards": group.join(", "), "gates": merging.gates, "onto": onto, "words": words });
                let put = |file: &str| json!({ "parts": [{ "from": file, "with": with }] });
                let (title, body) = (format!("fix-title-{tag}"), format!("fix-body-{tag}"));
                let told = vec![
                    (title.clone(), "text.put", put("merge/train-fix-title.md")),
                    (body.clone(), "text.put", put("merge/train-fix-body.md")),
                ];
                if !plan.all(told) {
                    return None;
                }
                let said = |key: &str| {
                    plan.view.done(key).and_then(|done| done.ended()).map(|out| text_at(out, "/text"))
                };
                let mut fix = json!({
                    "project": project,
                    "title": said(&title).unwrap_or_default(),
                    "body": said(&body).unwrap_or_default(),
                    "fields": { "fixes": group },
                });
                // For the role `fixer` names: in the column of the stage
                // that role works, where there is one.
                if let Some(column) = merging::worked_by(&merging.rows, &merging.fixer) {
                    fix["status"] = json!(column);
                }
                plan.needed(&format!("fix-{tag}"), "board.add", fix)?;
                // They wait for the next train, with the fix.
                let back: Vec<Value> = riding
                    .iter()
                    .filter(|one| group.contains(&text_at(one, "/card").to_string()))
                    .cloned()
                    .collect();
                let waiting = [back, waiting(plan, "waiting")].concat();
                plan.needed("waits-again", "set", json!({ "riding": [], "waiting": waiting }))?;
                return Some(());
            }
            Tested::Cancelled(said) => return cancelled(plan, &riding, &group, &said),
            Tested::Failed(words) => {
                let broke = match breakers(plan, merging, &tag, &group)? {
                    Ok(broke) => broke,
                    Err(said) => return cancelled(plan, &riding, &group, &said),
                };
                for card in &broke {
                    let said = format!(
                        "`{}` fails with {card} in the train onto {}:\n{words}",
                        merging.gates,
                        name_of(merging)
                    );
                    say(plan, "train.refused", card, "gates", &said)?;
                }
                group.retain(|one| !broke.contains(one));
            }
            Tested::Stuck(why) => {
                for card in std::mem::take(&mut group) {
                    say(plan, "train.left", &card, "stuck", &why)?;
                }
            }
            Tested::Passed(place, commit) => {
                let mut forward = json!({ "item": place, "make": true });
                if let Some(into) = &merging.into {
                    forward["onto"] = json!(into);
                }
                // What the gates ran on, and nothing put on its branch since.
                if held && !commit.is_empty() {
                    forward["commit"] = json!(commit);
                }
                if merging.push {
                    forward["remote"] = json!(merging.remote);
                }
                let forwarded = plan.tried(&format!("forward-{tag}"), "place.forward", forward)?;
                plan.decide(
                    &format!("clear-{tag}"),
                    "place.clear",
                    json!({ "item": place, "discard": true }),
                )?;
                let forwarded = match forwarded {
                    Ok(out) => out.clone(),
                    Err(why) => json!({ "came": "stuck", "why": why }),
                };
                match text_at(&forwarded, "/came") {
                    "diverged" => continue,
                    "forwarded" | "nothing" => {
                        for card in std::mem::take(&mut group) {
                            let (at, was) = (text_at(&forwarded, "/at"), text_at(&forwarded, "/was"));
                            tell(plan, "train.landed", &card, "", at, was)?;
                        }
                    }
                    _ => {
                        let why = text_at(&forwarded, "/why").to_string();
                        for card in std::mem::take(&mut group) {
                            say(plan, "train.left", &card, "stuck", &why)?;
                        }
                    }
                }
            }
        }
    }
    for card in std::mem::take(&mut group) {
        let times = match merging.train_most {
            1 => "once".to_string(),
            most => format!("{most} times"),
        };
        let why = format!("{} was gathered {times} and never landed", name_of(merging));
        say(plan, "train.left", &card, "stuck", &why)?;
    }
    plan.needed("landed", "set", json!({ "riding": [] }))?;
    Some(())
}

/// A train cancelled while its gates ran: its cards that were still in it
/// are told so (`train.back`) and go back to gathering, before those that
/// waited, as a train that waits for a fix does. They are back among
/// those waiting before any is told: a card's own instance, told, may move
/// it at once (routed while it rode), and the train hears that as a move
/// of a card waiting only where it finds it there. Told first, a card
/// moved in that moment was passed by as riding still, and waited for a
/// train for ever.
fn cancelled(plan: &mut Plan<'_>, riding: &[Value], group: &[String], said: &str) -> Option<()> {
    let back: Vec<Value> =
        riding.iter().filter(|one| group.contains(&text_at(one, "/card").to_string())).cloned().collect();
    let others = waiting(plan, "waiting")
        .into_iter()
        .filter(|one| !group.contains(&text_at(one, "/card").to_string()));
    let waiting: Vec<Value> = back.into_iter().chain(others).collect();
    plan.needed("cancelled", "set", json!({ "riding": [], "waiting": waiting }))?;
    let (project, train) = (plan.text("project").to_string(), plan.text("train").to_string());
    let told: Vec<(String, &str, Value)> = group
        .iter()
        .map(|card| {
            let event = json!({
                "topic": "train.back", "project": project, "train": train, "card": card, "why": "cancelled",
                "said": said,
            });
            (format!("back-{card}"), "emit", event)
        })
        .collect();
    plan.all(told).then_some(())
}

fn name_of(merging: &Merging) -> String {
    merging.into.clone().unwrap_or_else(|| "the project's branch".into())
}

/// Which of `group` break the gates, found by halving: each half gathered
/// and gated on its own, and a half that fails halved again, down to one
/// card. Where neither half fails alone, the later half broke it with
/// what came before it, and is what goes back.
/// Cancelled while it halves, it says so and finds nothing (`Err`).
fn breakers(
    plan: &mut Plan<'_>,
    merging: &Merging,
    tag: &str,
    group: &[String],
) -> Option<Result<Vec<String>, String>> {
    if group.len() == 1 {
        return Some(Ok(group.to_vec()));
    }
    let mid = group.len() / 2;
    let (first, second) = group.split_at(mid);
    let fails = |plan: &mut Plan<'_>, part: &[String], name: &str| -> Option<Result<bool, String>> {
        let tag = format!("{tag}{name}");
        Some(match tried(plan, merging, &tag, part)? {
            Tested::Failed(_) => Ok(true),
            Tested::Passed(place, _) => {
                plan.decide(
                    &format!("clear-{tag}"),
                    "place.clear",
                    json!({ "item": place, "discard": true }),
                )?;
                Ok(false)
            }
            Tested::Cancelled(said) => Err(said),
            Tested::Conflict(..) | Tested::Stuck(_) => Ok(false),
        })
    };
    let a = match fails(plan, first, "a")? {
        Ok(a) => a,
        Err(said) => return Some(Err(said)),
    };
    let b = match fails(plan, second, "b")? {
        Ok(b) => b,
        Err(said) => return Some(Err(said)),
    };
    let mut broke = Vec::new();
    for (fails, part, name) in [(a, first, "a"), (b, second, "b")] {
        if fails {
            match breakers(plan, merging, &format!("{tag}{name}"), part)? {
                Ok(found) => broke.extend(found),
                Err(said) => return Some(Err(said)),
            }
        }
    }
    if broke.is_empty() {
        broke = second.to_vec();
    }
    Some(Ok(broke))
}
