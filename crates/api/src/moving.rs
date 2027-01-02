//! Decision 0058. The factory installs a watcher with no general write
//! scopes. Each operation checks the installed instance and its supervisor.
//! Only metadata crosses into the script, never turn prompts or replies.
use std::sync::{Arc, OnceLock};

use agents::{Agents, Boards, TurnRequest};
use behaviour::{ActionSpec, ValueType as T};
use kernel::{BoxFut, ErrorKind, Fields, Principal, Result};
use runner::{ActionCx, ActionResult, Apply, Registry};
use serde_json::{Value, json};
use settings::Settings;
use settings::reminders::{Rules, SHIPPED, TABLE, WATCHER};
use studio::{Studio, models::Moved};

const NAME: &str = "std/keep-moving";
const KEY: &str = "keep-moving";
const LOG: &str = "stalls";
pub const PROMPT: &str = "prompts/keep-moving.md";
type Parts = Arc<OnceLock<(shaped::Reading, std::sync::Weak<modules::Kept>)>>;

fn grant() -> Principal {
    let mut by = Principal::conductor(None);
    by.scopes = ["run:std/keep-moving", "run:std/later", "emit:later.over", "board:read", "inbox:write"]
        .map(String::from)
        .to_vec();
    by
}

pub async fn install(app: &crate::state::App, conducting: &conducting::Conducting) -> Result<()> {
    let Some(project) = app.shaped.application() else { return Ok(()) };
    let tables = &app.studio.collections;
    let system = Principal::system();
    // A table somebody made under this name is theirs: the watcher has no rules there, and the daemon starts without it.
    if tables.find(&project, TABLE).await?.is_some_and(|table| table.owner.as_deref() != Some(NAME)) {
        return Ok(());
    }
    app.settings.ensure_reminders(&project, &system).await?;
    if tables.find(&project, LOG).await?.is_none() {
        let table = json!({
            "fields": {
                "title":{"type":"text"}, "agent":{"type":"text"}, "project":{"type":"text"},
                "place":{"type":"text"}, "since":{"type":"number"}, "at":{"type":"number"},
                "action":{"type":"text"}, "recipient":{"type":"text"}, "attempt":{"type":"number"},
                "moved":{"type":"number"}
            },
            "anew":true, "by_hand":false, "views":{"all":{"kind":"table"}}
        });
        let spec = studio::declared(table.as_object().unwrap(), "")?;
        tables.ensure(&project, LOG, spec, Some(NAME), &system).await?;
    }
    let kind = settings::file::kind(KEY).unwrap();
    if app.settings.kept(&project, kind).await?.is_none() {
        app.settings.apply(&project, kind, Some(SHIPPED), &system, false).await?;
    }
    let mut apply = Apply::new(NAME, grant());
    apply.key = Some(KEY.into());
    apply.supervisor = conducting.answer.said(None);
    apply.environment = Some(String::new());
    app.engine.apply(apply).await?;
    Ok(())
}

pub fn register(
    registry: &mut Registry,
    studio: &Studio,
    agents: &Agents,
    conducting: &conducting::Conducting,
) -> Parts {
    let parts = Parts::default();
    for spec in [
        ActionSpec::new("activity.read", "Read board positions, turn activity and the watcher's rules.")
            .arg("after", T::Object, "last sequence read in each journal")
            .capability("board:read"),
        ActionSpec::new("turn.queue", "Queue an agent turn without waiting for a reply.")
            .required("agent", T::String, "agent name")
            .required("prompt", T::String, "what to ask")
            .required("thread", T::String, "conversation"),
        ActionSpec::new("board.return", "Return the same visit from Doing to Ready.")
            .required("id", T::String, "card")
            .required("moves", T::Int, "visit")
            .required("agent", T::String, "current assignee")
            .idempotent(),
        ActionSpec::new("activity.append", "Append a row to the watcher's activity table.").required(
            "fields",
            T::Object,
            "the activity",
        ),
    ] {
        let (studio, agents, answer, parts, action) =
            (studio.clone(), agents.clone(), conducting.answer.clone(), parts.clone(), spec.name.clone());
        registry.add_fn(spec, move |cx, args| -> BoxFut<'static, ActionResult> {
            let (studio, agents, answer, parts, action) =
                (studio.clone(), agents.clone(), answer.clone(), parts.clone(), action.clone());
            Box::pin(async move {
                let me = cx.engine().process(cx.process()).await?;
                if me.key != KEY
                    || me.parent.is_some()
                    || me.project.is_some()
                    || conducting::answer::named(&me.behaviour) != NAME
                    || cx.principal().id != me.principal.id
                    || cx.principal().scopes != me.principal.scopes
                    || me.principal.id != grant().id
                    || me.principal.scopes != grant().scopes
                    || me.supervisor.is_none()
                    || me.supervisor != answer.said(None)
                {
                    return Err("Only the factory's supervised work watcher may do this.".into());
                }
                let (reading, kept) = parts.get().ok_or("The application is unavailable.")?;
                let shaped = reading.get().ok_or("The application is unavailable.")?;
                let project = shaped.application().ok_or("There is no application project.")?;
                let mut read_then = Value::Null;
                if matches!(action.as_str(), "turn.queue" | "board.return") {
                    read_then = permitted(&cx, &studio, &shaped, &project, &action, &args).await?;
                }
                match action.as_str() {
                    "activity.read" => {
                        let mut data = read(&cx, &studio, &agents, &shaped, &project, &args).await?;
                        if data["prompt"].is_string() {
                            // Derive permitted steps once, from the real read and the shipped
                            // planner, even when another version is current.
                            let shipped = kept
                                .upgrade()
                                .and_then(|k| k.shipped_of(NAME))
                                .ok_or("The shipped watcher is unavailable.")?;
                            let view = json!({"kept":me.state, "done":[{
                                "key":"read","do":"activity.read","status":"ended","output":data
                            }]});
                            let planned = modules::kept::asked(shipped, &view).await?;
                            let steps = planned["answer"]["do"]
                                .as_array()
                                .ok_or("The shipped watcher could not plan this round.")?;
                            data["permitted"] = Value::Array(
                                steps
                                    .iter()
                                    .filter(|step| {
                                        matches!(step["do"].as_str(), Some("turn.queue" | "board.return"))
                                    })
                                    .cloned()
                                    .collect(),
                            );
                        }
                        Ok(data)
                    }
                    "turn.queue" => {
                        let slot = agents.slot(&word(&args, "agent")).await?;
                        if !slot.active || slot.leaving || slot.external() || !covered(&studio, &slot) {
                            return Err("The agent is no longer available to the reminder writer.".into());
                        }
                        // Which rules may ask it was read with the rest: asked again, and the same.
                        let rules = Settings::new(&studio).rules(&project).await?;
                        let (_, words_by) = words(&studio, &shaped, &project).await?;
                        let slots = read_then["slots"].as_array().into_iter().flatten();
                        let was = slots.clone().find(|one| one["name"] == slot.name.as_str());
                        let now = json!(not_for(&agents, &slot, &rules, &words_by).await);
                        if was.is_none_or(|was| was["not_for"] != now) {
                            return Err(
                                "What the reminder writer opens has changed since this round began.".into()
                            );
                        }
                        // And whether it waits for somebody else: what is asked about is a card's, or said in a channel.
                        let place = word(&args, "thread");
                        let mut cards = read_then["cards"].as_array().into_iter().flatten();
                        let waits = match cards.any(|card| card["id"] == place.as_str()) {
                            true => {
                                let card = studio.board.get(&place).await?;
                                waits(&cx, &agents, &card, &mut Boards::default()).await.0
                            }
                            false => halted(&cx, slot.project.as_deref()).then_some(STOPPED),
                        };
                        if waits.is_some() {
                            return Err(WAITS_NOW.into());
                        }
                        let turn = agents
                            .enqueue(TurnRequest {
                                slot: word(&args, "agent"),
                                kind: "task".into(),
                                thread: format!("reminder:{}", word(&args, "thread")),
                                prompt: word(&args, "prompt"),
                                ..Default::default()
                            })
                            .await?;
                        Ok(json!({"turn":turn}))
                    }
                    "board.return" => give_back(&cx, &studio, &agents, &args).await,
                    _ => {
                        let table = studio.collections.get(&project, LOG).await?;
                        if table.owner.as_deref() != Some(NAME) {
                            return Err("The activity table has another owner.".into());
                        }
                        let mut by = grant();
                        by.scopes.push("records:write".into());
                        let row = studio
                            .collections
                            .add(&table, args["fields"].as_object().unwrap().clone(), 0., &by)
                            .await?;
                        Ok(json!({"id":row.id}))
                    }
                }
            })
        });
    }
    parts
}

fn word(args: &Fields, key: &str) -> String {
    args[key].as_str().unwrap_or_default().to_owned()
}

async fn give_back(cx: &ActionCx, studio: &Studio, agents: &Agents, args: &Fields) -> ActionResult {
    let slot = word(args, "agent");
    if agents.in_hand(std::iter::once(slot.as_str())).await?.get(&slot).copied().unwrap_or(0) > 0 {
        return Err("The agent has taken up work since this round began.".into());
    }
    let card = studio.board.get(&word(args, "id")).await?;
    let moves = Moved::read(&card.moved).map_or(0, |m| m.count);
    if card.status != "doing" || card.assignee != Some(format!("agent:{slot}")) || args["moves"] != moves {
        return Err("The assigned visit to Doing has changed.".into());
    }
    // Handed back since, it has kept its visit and its agent. One written after this is asked is refused by the move.
    if waits(cx, agents, &card, &mut Boards::default()).await.0.is_some() {
        return Err(WAITS_NOW.into());
    }
    let through = studio::board::Through {
        behaviour: cx.behaviour().into(),
        source: cx.source(),
        had: Some(moves),
        ..Default::default()
    };
    let mut by = grant();
    by.scopes.push("board:write".into());
    let moved = studio
        .board
        .moved(
            &card.id,
            "ready",
            studio::board::Moving { release: Some(&card), ..Default::default() },
            &by,
            Some(&through),
            (None, None),
        )
        .await?;
    Ok(json!({"status":moved.status}))
}

/// What is said of a card whose path cannot be asked: it counts as waiting, so nobody is asked and nothing is put back.
const UNKNOWN: &str = "unknown";
/// What the path says of a card whose project's work is stopped, said here of an agent of such a project.
const STOPPED: &str = "stopped";
const WAITS_NOW: &str = "It has come to wait for somebody else since this round began.";

/// What keeps `card` from its agent, in one word (`Waits::held`), and
/// whether it could be asked at all. The path is asked as the factory, since
/// the watcher may read none of the tables it goes by: the word is all that
/// is handed on, and never a row, a name, a reason or what was refused.
async fn waits(
    cx: &ActionCx,
    agents: &Agents,
    card: &studio::Item,
    boards: &mut Boards,
) -> (Option<&'static str>, bool) {
    match agents.waits(card, boards, cx.engine()).await {
        Ok(waits) => (waits.and_then(|waits| waits.held()), true),
        Err(refused) => (Some(UNKNOWN), refused.kind != ErrorKind::Unavailable),
    }
}

/// Whether the work of `project` is stopped, or being stopped.
fn halted(cx: &ActionCx, project: Option<&str>) -> bool {
    let hold = project.and_then(|project| cx.engine().hold_of(project));
    hold.is_some_and(|hold| hold.stands != runner::Stands::GoingOn)
}

async fn read(
    cx: &ActionCx,
    studio: &Studio,
    agents: &Agents,
    shaped: &shaped::Shaped,
    project: &str,
    args: &Fields,
) -> ActionResult {
    let rules = Settings::new(studio).rules(project).await?;
    let owner = studio.identity.owner().await?;
    let notices = notices(studio, project, &rules).await?;
    if !rules.on() {
        let cursor: Fields = cx
            .engine()
            .journal()
            .every()
            .into_iter()
            .map(|journal| (journal.name().to_owned(), json!(journal.last_seq())))
            .collect();
        return Ok(json!({"rules":rules.rows,"cursor":cursor,"cards":[],"events":[],"slots":[],
            "owner":owner,"notices":notices}));
    }
    let (prompt, words_by) = words(studio, shaped, project).await?;
    let mut cards = Vec::new();
    let (mut boards, mut asking) = (Boards::default(), true);
    for card in studio.board.all().await? {
        if rules.rows.iter().any(|row| row.get("find").and_then(Value::as_str) == Some(card.status.as_str()))
        {
            let moves = Moved::read(&card.moved).map_or(0, |m| m.count);
            // Where histories cannot catch up each card would wait for it in turn: the rest are not asked this round.
            let waiting = match asking {
                true => {
                    let (waiting, more) = waits(cx, agents, &card, &mut boards).await;
                    asking = more;
                    waiting
                }
                false => Some(UNKNOWN),
            };
            // Since it was last edited: what the factory keeps on a card for itself (`taken`, `waiting`) is written too,
            // and is no sign that anybody acted.
            cards.push(json!({
                "id": card.id, "status": card.status, "project": card.project,
                "agent": card.assignee, "since": card.edited, "moves": moves, "waits": waiting
            }));
        }
    }
    let all = agents.slots().await?;
    let busy = agents.in_hand(all.iter().map(|s| s.name.as_str())).await?;
    let mut slots = Vec::new();
    for s in all.iter().filter(|s| s.active && !s.leaving) {
        // One that holds more than a rule's writer had to is asked by none of them.
        let not_for = match covered(studio, s) {
            true => not_for(agents, s, &rules, &words_by).await,
            false => (0..rules.rows.len()).collect(),
        };
        slots.push(json!({
            "name": s.name, "project": s.project, "role": s.role,
            "outside": s.external(), "busy": busy.get(&s.name).copied().unwrap_or(0) > 0,
            "not_for": not_for, "stopped": halted(cx, s.project.as_deref())
        }));
    }
    let mut owners = Fields::new();
    for p in studio.projects.list().await? {
        if p.made_by.starts_with("user:") {
            owners.insert(p.id, json!(p.made_by));
        }
    }
    let mut events = Vec::new();
    let reader = grant();
    let mut cursor = Fields::new();
    for journal in cx.engine().journal().every() {
        let end = journal.last_seq();
        let mut after =
            args.get("after").and_then(|v| v.get(journal.name())).and_then(Value::as_u64).unwrap_or(0);
        while after < end {
            let page = journal
                .read(journal::EventQuery {
                    after,
                    before: end + 1,
                    topics: "agent.named,agent.turn.started,agent.turn.finished,channel.message,\
                             record.commented,board.item.moved"
                        .into(),
                    limit: 500,
                    ..Default::default()
                })
                .await?;
            let Some(last) = page.last() else { break };
            after = last.seq;
            for event in page {
                if !journal.may_tell(&reader, &event) {
                    continue;
                }
                let d = event.data;
                // Outside agents receive channel names directly in their inbox, without a queued turn.
                let activity = match event.topic.as_str() {
                    "channel.message" => {
                        if d["mentions"].as_array().is_none_or(Vec::is_empty) && d["reply_to"].is_null() {
                            continue;
                        }
                        json!({"topic":event.topic,"ts":event.ts,"project":d["project"],
                            "place":format!("channel:{}",d["channel"].as_str().unwrap_or_default()),
                            "at":d["id"],"author":d["author"],"mentions":d["mentions"],"reply":d["reply_to"]})
                    }
                    "record.commented" => {
                        if !d["by"].as_str().is_some_and(|by| by.starts_with("agent:")) {
                            continue;
                        }
                        json!({"topic":event.topic,"ts":event.ts,"author":d["by"],
                            "record":d["id"]})
                    }
                    // A card moved by hand, a key somebody made counted as them: no blueprint's step, and no agent.
                    "board.item.moved" => {
                        let by = d["by"].as_str().unwrap_or_default();
                        if !d["through"].is_null() || !(by.starts_with("user:") || by.starts_with("key:")) {
                            continue;
                        }
                        json!({"topic":event.topic,"ts":event.ts,"record":d["id"]})
                    }
                    "agent.named" => json!({"topic":event.topic,"ts":event.ts,"slot":d["slot"],
                        "turn":d["turn"],"project":d["project"],"place":d["place"],"at":d["at"]}),
                    "agent.turn.started" => {
                        json!({"topic":event.topic,"ts":event.ts,"slot":d["slot"],"thread":d["thread"]})
                    }
                    _ => json!({"topic":event.topic,"ts":event.ts,"turn":d["turn"],"ok":d["ok"]}),
                };
                events.push(activity);
            }
        }
        cursor.insert(journal.name().into(), json!(end));
    }
    Ok(json!({"rules":rules.rows,"cards":cards,"slots":slots,"events":events,"cursor":cursor,"owner":owner,
        "owners":owners,"prompt":prompt,"now":cx.clock().now_ms(),"notices":notices}))
}

/// What the factory's owner is told once of the rules themselves: that a
/// version which guards them found them as anybody could write them, so
/// the watcher is off; and, once it is on, which of them it does not use.
async fn notices(studio: &Studio, project: &str, rules: &Rules) -> Result<Vec<Value>> {
    let cli = brand::CLI;
    let named: Vec<String> = rules.held.iter().map(|(id, title)| format!("“{title}” (`{id}`)")).collect();
    let held = format!(
        "These rows were not written by anybody who holds every right the watcher's rules take, so it does not use \
         them: {}. Read each, then save it as it is with `{cli} settings apply {project} {KEY}`, or take it away.",
        named.join(", ")
    );
    let journal = studio.collections.journal_of(project);
    let guarded = journal.kv_get(WATCHER, &format!("{project}/guarded")).await?;
    Ok(match (rules.switch.filter(|_| rules.on()), guarded) {
        (Some(_), _) if named.is_empty() => Vec::new(),
        (Some((_, saved)), _) => {
            vec![json!({"key":"held","once":format!("watcher held {saved} {}", named.join(" ")),"says":held})]
        }
        (None, Some(at)) => {
            let more = if named.is_empty() { String::new() } else { format!(" {held}") };
            vec![json!({"key":"guarded","once":format!("watcher guarded {at}"),"says":format!(
                "The watcher (`{NAME}`) is off since this version, in every project: it gives agents paid turns about \
                 work that has waited, and is on only once somebody who holds every right says so. To turn it on: \
                 `{cli} record add {project} {TABLE} title=Watcher find=watcher on=true`.{more}"
            )})]
        }
        (None, None) => Vec::new(),
    })
}

/// Which rules, by their places among those in use, may not ask `slot`'s
/// agent: an agent is asked only by whoever opens every project it opens
/// (decision 0012, `Agents::may_be_asked`), and here that is each who has a
/// word in it: whoever wrote the rule, turned the watcher on, or wrote the
/// words it asks in.
async fn not_for(agents: &Agents, slot: &agents::Slot, rules: &Rules, words_by: &str) -> Vec<usize> {
    let mut may: std::collections::BTreeMap<&str, bool> = Default::default();
    for by in rules.by.iter().map(String::as_str).chain([words_by]) {
        if !may.contains_key(by) {
            may.insert(by, agents.may_be_asked(slot, by).await.is_ok());
        }
    }
    let everywhere = may[words_by] && rules.switch.is_some_and(|(at, _)| may[rules.by[at].as_str()]);
    (0..rules.by.len()).filter(|at| !everywhere || !may[rules.by[*at].as_str()]).collect()
}

// Every writer holds at least these scopes. Check the current slot again
// at dispatch, including its groups and permission to run unasked.
fn covered(studio: &Studio, slot: &agents::Slot) -> bool {
    let writer = Principal::system().within(&kernel::principal::watcher_scopes());
    let grouped = studio.identity.grouped().held_by(&format!("agent:{}", slot.name));
    writer.lacks_for(&slot.scopes, slot.permission_mode == "full").is_none()
        && writer.lacks_for(&grouped, false).is_none()
}

/// Vouches for `content`, written as the application project's prompt by
/// `by`, who was asked whether they may direct the watcher as it was
/// written. An edit on the disk has nobody to vouch for it.
pub async fn vouch(studio: &Studio, project: &str, content: &[u8], by: &Principal) -> Result<()> {
    let by = by.key.as_ref().map_or_else(|| by.actor(), |key| format!("key:{key}"));
    let said = json!({"hash":modules::hash(content),"by":by});
    studio.collections.journal_of(project).kv_set(WATCHER, &format!("{project}/prompt"), &said).await
}

/// The words agents are asked in, and who wrote them: the application
/// project's own, where whoever wrote them may direct the watcher still,
/// and those that ship otherwise.
async fn words(studio: &Studio, shaped: &shaped::Shaped, project: &str) -> Result<(String, String)> {
    let shipped = include_str!("../../../behaviours/std/prompts/keep-moving.md");
    if let Some(text) = shaped.file(PROMPT).filter(|text| text != shipped) {
        let journal = studio.collections.journal_of(project);
        let vouched = journal.kv_get(WATCHER, &format!("{project}/prompt")).await?.unwrap_or_default();
        let by = vouched["by"].as_str().unwrap_or_default();
        if vouched["hash"] == modules::hash(text.as_bytes()) && studio.records.directs_watcher(by).await? {
            return Ok((text, by.into()));
        }
    }
    Ok((shipped.into(), "system".into()))
}

// Only a completed activity.read of this run can grant an effect. Bind
// each to one step key so a replacement cannot repeat it under new keys.
// What that read gave is handed back.
async fn permitted(
    cx: &ActionCx,
    studio: &Studio,
    shaped: &shaped::Shaped,
    project: &str,
    action: &str,
    args: &Fields,
) -> Result<Value> {
    let run = cx.engine().run(cx.run()).await?;
    let read = run
        .steps
        .iter()
        .find(|s| {
            s.step == "read"
                && s.status == runner::StepStatus::Ok
                && s.decided.as_ref().is_some_and(|d| d["do"] == "activity.read")
        })
        .ok_or_else(|| kernel::Error::denied("No activity read for this reminder."))?;
    let data = &read.output;
    let rules = Settings::new(studio).rules(project).await?;
    if rules.on()
        && data["rules"] == json!(rules.rows)
        && data["prompt"] == words(studio, shaped, project).await?.0
        && data["permitted"].as_array().is_some_and(|steps| {
            steps.iter().any(|step| {
                step["key"] == cx.step() && step["do"] == action && step["with"].as_object() == Some(args)
            })
        })
    {
        return Ok(json!(data));
    }
    Err(kernel::Error::denied("The current reminder rules do not permit this step."))
}
