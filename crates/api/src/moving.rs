//! Decision 0058. The factory installs a watcher with no general write
//! scopes. Each operation checks the installed instance and its supervisor.
//! Only metadata crosses into the script, never turn prompts or replies.
use std::sync::{Arc, OnceLock};

use agents::{Agents, TurnRequest};
use behaviour::{ActionSpec, ValueType as T};
use kernel::{BoxFut, Fields, Principal, Result};
use runner::{ActionCx, ActionResult, Apply, Registry};
use serde_json::{Value, json};
use studio::{Studio, models::Moved};

const NAME: &str = "std/keep-moving";
const KEY: &str = "keep-moving";
const RULES: &str = "reminders";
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
        app.settings
            .apply(
                &project,
                kind,
                Some(include_str!("../../../behaviours/std/keep-moving.toml")),
                &system,
                false,
            )
            .await?;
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
                if matches!(action.as_str(), "turn.queue" | "board.return") {
                    permitted(&cx, &studio, &shaped, &project, &action, &args).await?;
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

async fn read(
    cx: &ActionCx,
    studio: &Studio,
    agents: &Agents,
    shaped: &shaped::Shaped,
    project: &str,
    args: &Fields,
) -> ActionResult {
    let rules = instructions(studio, project).await?;
    if !enabled(&rules) {
        let cursor: Fields = cx
            .engine()
            .journal()
            .every()
            .into_iter()
            .map(|journal| (journal.name().to_owned(), json!(journal.last_seq())))
            .collect();
        return Ok(json!({"rules":rules,"cursor":cursor,"cards":[],"events":[],"slots":[]}));
    }
    let mut cards = Vec::new();
    for card in studio.board.all().await? {
        if rules.iter().any(|row| row.get("find").and_then(Value::as_str) == Some(card.status.as_str())) {
            let moves = Moved::read(&card.moved).map_or(0, |m| m.count);
            cards.push(json!({
                "id": card.id, "status": card.status, "project": card.project,
                "agent": card.assignee, "since": card.updated, "moves": moves
            }));
        }
    }
    let slots = agents.slots().await?;
    let busy = agents.in_hand(slots.iter().map(|s| s.name.as_str())).await?;
    let slots: Vec<_> = slots
        .iter()
        .filter(|s| s.active && !s.leaving && covered(studio, s))
        .map(|s| {
            json!({
                "name": s.name, "project": s.project, "role": s.role,
                "outside": s.external(), "busy": busy.get(&s.name).copied().unwrap_or(0) > 0
            })
        })
        .collect();
    let owner = studio.identity.owner().await?;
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
                    topics:
                        "agent.named,agent.turn.started,agent.turn.finished,channel.message,record.commented"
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
    let prompt = words(cx, shaped, project).await?;
    Ok(
        json!({"rules":rules,"cards":cards,"slots":slots,"events":events,"cursor":cursor,"owner":owner,"owners":owners,"prompt":prompt,"now":cx.clock().now_ms()}),
    )
}

// Every writer holds at least these scopes. Check the current slot again
// at dispatch, including its groups and permission to run unasked.
fn covered(studio: &Studio, slot: &agents::Slot) -> bool {
    let writer = Principal::system().within(&kernel::principal::watcher_scopes());
    let grouped = studio.identity.grouped().held_by(&format!("agent:{}", slot.name));
    writer.lacks_for(&slot.scopes, slot.permission_mode == "full").is_none()
        && writer.lacks_for(&grouped, false).is_none()
}

async fn instructions(studio: &Studio, project: &str) -> Result<Vec<Fields>> {
    let table = studio.collections.get(project, RULES).await?;
    if !settings::Settings::guarded_reminders(&table) {
        return Err(kernel::Error::denied("The watcher's rules are not protected."));
    }
    Ok(studio.collections.records(&table).await?.into_iter().map(|row| row.data).collect())
}

fn enabled(rules: &[Fields]) -> bool {
    let mut switches = rules.iter().filter(|r| r.get("find").and_then(Value::as_str) == Some("watcher"));
    switches.next().and_then(|r| r.get("on")).and_then(Value::as_bool) == Some(true)
        && switches.next().is_none()
}

async fn words(cx: &ActionCx, shaped: &shaped::Shaped, project: &str) -> Result<String> {
    let shipped = include_str!("../../../behaviours/std/prompts/keep-moving.md");
    if let Some(text) = shaped.file(PROMPT)
        && text != shipped
        && cx.engine().journal().kv_get(PROMPT, project).await? == Some(json!(modules::hash(text.as_bytes())))
    {
        return Ok(text);
    }
    Ok(shipped.into())
}

// Only a completed activity.read of this run can grant an effect. Bind
// each to one step key so a replacement cannot repeat it under new keys.
async fn permitted(
    cx: &ActionCx,
    studio: &Studio,
    shaped: &shaped::Shaped,
    project: &str,
    action: &str,
    args: &Fields,
) -> Result<()> {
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
    let rules = instructions(studio, project).await?;
    if enabled(&rules)
        && data["rules"] == json!(rules)
        && data["prompt"] == words(cx, shaped, project).await?
        && data["permitted"].as_array().is_some_and(|steps| {
            steps.iter().any(|step| {
                step["key"] == cx.step() && step["do"] == action && step["with"].as_object() == Some(args)
            })
        })
    {
        return Ok(());
    }
    Err(kernel::Error::denied("The current reminder rules do not permit this step."))
}
