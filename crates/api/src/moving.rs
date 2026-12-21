//! Decision 0056. The factory installs a watcher with no general write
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
type Parts = Arc<OnceLock<shaped::Reading>>;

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
    for (name, fields) in [
        (
            RULES,
            json!({"title":{"type":"text"},"find":{"type":"text"},"ask":{"type":"text"},"work":{"type":"text"},"minutes":{"type":"number"},"every":{"type":"number"},"asks":{"type":"number"},"tell":{"type":"text"},"on":{"type":"flag"}}),
        ),
        (
            LOG,
            json!({"title":{"type":"text"},"agent":{"type":"text"},"project":{"type":"text"},"place":{"type":"text"},"since":{"type":"number"},"at":{"type":"number"},"action":{"type":"text"},"recipient":{"type":"text"},"attempt":{"type":"number"},"moved":{"type":"number"}}),
        ),
    ] {
        if tables.find(&project, name).await?.is_none() {
            let spec = studio::declared(
                json!({"fields":fields,"anew":true,"by_hand":name==RULES,"views":{"all":{"kind":"table"}}})
                    .as_object()
                    .unwrap(),
                "",
            )?;
            tables.ensure(&project, name, spec, Some(NAME), &system).await?;
        }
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
                    || me.principal.id != grant().id
                    || me.principal.scopes != grant().scopes
                    || me.supervisor.is_none()
                    || me.supervisor != answer.said(None)
                {
                    return Err("Only the factory's supervised work watcher may do this.".into());
                }
                let shaped =
                    parts.get().and_then(shaped::Reading::get).ok_or("The application is unavailable.")?;
                let project = shaped.application().ok_or("There is no application project.")?;
                match action.as_str() {
                    "activity.read" => read(&cx, &studio, &agents, &shaped, &project, &args).await,
                    "turn.queue" => {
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
    let table = studio.collections.get(project, RULES).await?;
    if table.owner.as_deref() != Some(NAME) {
        return Err("The rules table has another owner.".into());
    }
    let rules: Vec<_> = studio.collections.records(&table).await?.into_iter().map(|row| row.data).collect();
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
        .filter(|s| s.active && !s.leaving)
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
    let prompt = shaped
        .file("prompts/keep-moving.md")
        .unwrap_or_else(|| include_str!("../../../behaviours/std/prompts/keep-moving.md").into());
    Ok(
        json!({"rules":rules,"cards":cards,"slots":slots,"events":events,"cursor":cursor,"owner":owner,"owners":owners,"prompt":prompt,"now":cx.clock().now_ms()}),
    )
}
