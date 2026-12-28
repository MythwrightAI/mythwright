//! One latest list per turn, regardless of who last changed it. The turn's
//! status determines whether it is live, including after a restart.
//! An outside worker can also hold a card without a queued turn.

use std::sync::Arc;

use extensions::planned::{Planned, Task};
use journal::Journal;
use kernel::{Error, Principal, PrincipalKind, Result, Source};
use serde_json::{Value, json};
use slotted::external::SETTINGS;

use crate::kept::{Asked, Leave, Shown, opened};
use crate::{Agents, Slot, TurnInfo};

const PLANS: &str = "agent.plans";
const AFTER: &str = "working_after";
pub(crate) const USUAL: u64 = 300_000;

fn about(slot: &Slot, turn: Option<&TurnInfo>) -> Value {
    let mut data = json!({"slot":slot.name});
    if let Some(project) = &slot.project {
        data["project"] = json!(project);
    }
    if let Some(turn) = turn {
        data["turn"] = json!(turn.id);
        if !turn.thread.is_empty() {
            data["thread"] = json!(turn.thread);
        }
        if let Some(card) = crate::holding::card_in(&turn.thread) {
            data["card"] = json!(card);
        }
        if let Some(channel) = &turn.channel {
            data["channel"] = json!(channel);
        }
        if let Some(message) = &turn.reply_to {
            data["reply_to"] = json!(message);
        }
    }
    data
}

enum Change {
    Set(Vec<Value>),
    Mark(usize, &'static str),
}

fn check(tasks: &[Value]) -> Result<()> {
    if tasks.len() > 20 {
        return Err(Error::invalid("Give at most 20 lines of work."));
    }
    for task in tasks {
        let words = task["words"].as_str().unwrap_or_default();
        if words.trim().is_empty() || words.chars().count() > 160 || words.chars().any(char::is_control) {
            return Err(Error::invalid("Give each task on one nonempty line of at most 160 characters."));
        }
    }
    Ok(())
}

fn change(body: &Value) -> Result<Change> {
    match body["action"].as_str() {
        Some("clear") => Ok(Change::Set(vec![])),
        Some("set") => {
            let lines = body["lines"]
                .as_array()
                .filter(|a| !a.is_empty())
                .ok_or_else(|| Error::invalid("Give at least one line of work."))?;
            let tasks: Vec<_> = lines.iter().map(|words| json!({"words":words,"state":"pending"})).collect();
            check(&tasks)?;
            Ok(Change::Set(tasks))
        }
        Some("doing" | "done") => {
            let line = body["line"]
                .as_u64()
                .and_then(|n| usize::try_from(n).ok())
                .and_then(|n| n.checked_sub(1))
                .ok_or_else(|| Error::invalid("Number the lines from 1."))?;
            Ok(Change::Mark(line, if body["action"] == "doing" { "doing" } else { "done" }))
        }
        _ => Err(Error::invalid("Say set, doing, done or clear.")),
    }
}

fn current(tasks: &[Value]) -> Option<usize> {
    tasks
        .iter()
        .position(|t| t["state"] == "doing")
        .or_else(|| tasks.iter().position(|t| t["state"] == "pending"))
        .or_else(|| tasks.len().checked_sub(1))
}

// Journal::write queues the transaction synchronously, so package callbacks
// and commands take effect in order even when the program exits immediately.
fn write(
    journal: &Journal,
    key: String,
    mut data: Value,
    takes: Option<String>,
    change: Change,
    origin: &'static str,
) -> impl Future<Output = Result<Value>> + use<> {
    let pending = journal.write(move |writing| {
        let old = if let Some(turn) = data["turn"].as_str() {
            let found = journal::optional(writing.transaction().query_row(
                "SELECT plan FROM turns WHERE id=?1 AND status IN ('queued','running')",
                [turn],
                |r| r.get::<_, Option<String>>(0),
            ))?;
            let Some(previous) = found else { return Ok(Err("That turn is over.")) };
            previous.and_then(|s| serde_json::from_str(&s).ok())
        } else {
            writing.kept(PLANS, &key)?
        }
        .unwrap_or_default();
        let old = if old["card"] == data["card"] && old["stay"] == data["stay"] { old } else { Value::Null };
        let before = old["tasks"].as_array().map(Vec::as_slice).unwrap_or_default();
        let tasks = match change {
            Change::Set(tasks) => tasks,
            Change::Mark(index, state) => {
                if index >= before.len() {
                    return Ok(Err("Choose a line in your current list, numbered from 1."));
                }
                let mut tasks = before.to_vec();
                if state == "doing" {
                    for task in &mut tasks {
                        if task["state"] == "doing" {
                            task["state"] = json!("pending");
                        }
                    }
                }
                tasks[index]["state"] = json!(state);
                tasks
            }
        };
        let at = current(&tasks);
        let same = at == current(before) && at.is_some_and(|i| tasks[i] == before[i]);
        data["since"] = if same { old["since"].clone() } else { json!(writing.ts()) };
        data["source"] = json!(origin);
        data["tasks"] = Value::Array(tasks);
        if data != old {
            let source =
                Source::actor(format!("agent:{}", data["slot"].as_str().unwrap())).taking(takes.as_deref());
            if let Some(turn) = data["turn"].as_str() {
                writing
                    .transaction()
                    .execute("UPDATE turns SET plan=?2 WHERE id=?1", [turn, &data.to_string()])?;
            } else {
                writing.keep(PLANS, &key, &data)?;
                if let Some(card) = data["card"].as_str() {
                    writing.keep(PLANS, &format!("card:{card}"), &data)?;
                }
            }
            writing.pass_on("agent.planned", source, data.clone())?;
        }
        Ok(Ok(data))
    });
    async move { pending.await?.0.map_err(Error::invalid) }
}

pub(crate) fn telling(
    journal: &Journal,
    slot: &Slot,
    turn: &TurnInfo,
    unsaid: impl Fn(&str) -> String + Send + Sync + 'static,
) -> Planned {
    let journal = journal.clone();
    let (data, key, takes) = (about(slot, Some(turn)), turn.id.clone(), turn.takes());
    let runtime = tokio::runtime::Handle::current();
    Arc::new(move |plan: &[Task]| {
        let tasks: Vec<_> = plan.iter().map(|t| json!({"words":unsaid(&t.words),"state":t.state})).collect();
        if check(&tasks).is_ok() {
            runtime.spawn(write(
                &journal,
                key.clone(),
                data.clone(),
                takes.clone(),
                Change::Set(tasks),
                "package",
            ));
        }
    })
}

fn display(mut plan: Value, now: i64, live: bool, after: u64) -> Value {
    let Some(tasks) = plan["tasks"].as_array() else { return Value::Null };
    let Some(i) = current(tasks) else { return Value::Null };
    let task = &tasks[i];
    let words = task["words"].as_str().unwrap_or_default();
    let prefix = match task["state"].as_str() {
        Some("done") => "Done · ",
        Some("pending") => "Waiting · ",
        _ => "",
    };
    let line = format!("{prefix}{words}, {} of {}", i + 1, tasks.len());
    let since = plan["since"].as_i64().unwrap_or(now);
    let elapsed = now.saturating_sub(since).max(0) as u64;
    let duration = match elapsed / 60_000 {
        0 => "less than a minute".to_string(),
        1 => "1 minute".to_string(),
        n => format!("{n} minutes"),
    };
    let minutes = since.div_euclid(60_000).rem_euclid(1440);
    plan["line"] = json!(line);
    plan["live"] = json!(live);
    if live {
        plan["elapsed_ms"] = json!(elapsed);
        plan["stale"] = json!(elapsed >= after);
        plan["age"] = json!(format!("since {:02}:{:02} UTC, {duration}", minutes / 60, minutes % 60));
    }
    plan
}

impl Agents {
    pub async fn working_after(&self) -> Result<u64> {
        Ok(self.inner.journal.kv_get(SETTINGS, AFTER).await?.and_then(|v| v.as_u64()).unwrap_or(USUAL))
    }

    pub async fn set_working_after(&self, who: &Principal, value: &str) -> Result<u64> {
        who.require("agents:write")?;
        if who.kind == PrincipalKind::Agent {
            return Err(Error::denied("An agent cannot change when lists are requested."));
        }
        let ms =
            if value == "usual" { USUAL } else { kernel::duration::parse(value).map_err(Error::invalid)? };
        if ms == 0 {
            return Err(Error::invalid("Give a positive duration such as 5m."));
        }
        let source = Source::actor(who.actor());
        self.inner
            .journal
            .write(move |w| {
                w.keep(SETTINGS, AFTER, &json!(ms))?;
                w.say("agent.working_after.set", source, json!({"working_after":ms}))?;
                Ok(())
            })
            .await?;
        Ok(ms)
    }

    async fn planning(&self, slot: &Slot) -> Vec<TurnInfo> {
        let status = if slot.external() { "status = 'queued'" } else { "status = 'running'" };
        self.of_status(&slot.name, status).await
    }

    pub async fn say_working(&self, who: &Principal, body: Value) -> Result<Value> {
        if who.kind != PrincipalKind::Agent
            || ["slot", "agent"].iter().any(|k| body.get(k).is_some_and(|v| v != &who.id))
        {
            return Err(Error::denied("An agent may change only its own list."));
        }
        let slot = self.slot(&who.id).await?;
        let mut change = change(&body)?;
        if !slot.external()
            && let Change::Set(tasks) = &mut change
        {
            let keys = self.keys_for(&slot).map_err(Error::invalid)?;
            for task in tasks {
                task["words"] = json!(keys.unsaid(task["words"].as_str().unwrap_or_default()));
            }
        }
        let mut turns = self.planning(&slot).await;
        if let Some(id) = body["turn"].as_str() {
            turns.retain(|t| t.id == id);
            if turns.is_empty() {
                return Err(Error::denied("Choose a turn of your own that is still open."));
            }
        }
        let after = self.working_after().await?;
        if slot.external() && body["card"].is_string() && body["turn"].is_null() {
            turns.clear();
        }
        let plan = match turns.as_slice() {
            [turn] if body["card"].is_null() => {
                write(
                    &self.keeps(turn),
                    turn.id.clone(),
                    about(&slot, Some(turn)),
                    turn.takes(),
                    change,
                    "agent",
                )
                .await?
            }
            [] if slot.external() => self.outside_plan(&slot, body["card"].as_str(), change).await?,
            [] => return Err(Error::invalid("There is no turn in hand.")),
            _ => return Err(Error::invalid("Choose one of your open turns with --turn.")),
        };
        Ok(display(plan, self.inner.journal.now_ms(), true, after))
    }

    /// What the agent `name` is at work on now, for the agent itself or whoever may read agents. The right is asked
    /// first, and one of a project `who` does not open is answered as a name that is nobody's, by the same line, so
    /// that nobody learns by asking that it is there.
    pub async fn working(&self, name: &str, who: &Principal) -> Result<Value> {
        let itself = who.actor() == format!("agent:{name}");
        if !itself {
            who.require("agents:read")?;
        }
        let slot = self
            .find(name)
            .await?
            .filter(|slot| itself || slot.shown_to(who))
            .ok_or_else(|| Error::not_found(format!("there is no agent called `{name}`")))?;
        let after = self.working_after().await?;
        let (mut plans, mut leave) = (Vec::new(), Leave::new());
        for t in self.planning(&slot).await {
            // Nothing of a turn that is not there for `who`: of an agent moved since, or of no project and asked
            // elsewhere.
            if !itself && !self.there_for(&t, Some(&slot), who, &mut leave).await {
                continue;
            }
            if let Some(channel) = &t.kept {
                self.ask_leave(channel, who, &mut leave).await;
                if leave[channel].is_none() {
                    continue;
                }
            }
            let plan = self.turn_plan(&t, after);
            if !plan.is_null() {
                plans.push(plan);
            }
        }
        // What an outside agent keeps of a card is of no turn, and says its project and no channel.
        let of_card = |plan: &Value| {
            let asked = Asked { project: plan["project"].as_str(), channel: None, kept: None };
            itself || opened(asked, Shown::of(Some(&slot), who), &who.opens, |_| false)
        };
        if slot.external()
            && let Some(plan) = self.outside_live(&slot, after).await?
            && of_card(&plan)
        {
            plans.push(plan);
        }
        Ok(json!({"slot":name,"working":plans}))
    }

    pub fn turn_plan(&self, t: &TurnInfo, after: u64) -> Value {
        display(t.plan.clone().unwrap_or_default(), self.inner.journal.now_ms(), !t.is_finished(), after)
    }
}

// A card can come back to the same agent. Its last move or reassignment
// identifies this stay even when both happened in one clock tick.
fn stay(lines: &[studio::history::Line]) -> u64 {
    lines
        .iter()
        .rev()
        .find(|line| {
            line.topic == "board.item.moved"
                || line.data["changed"]
                    .as_array()
                    .is_some_and(|keys| keys.iter().any(|k| k == "assignee" || k == "status"))
        })
        .map_or(0, |line| line.seq)
}

fn outside_key(slot: &Slot) -> String {
    format!("outside:{}:{}", slot.name, slot.created)
}

impl Agents {
    async fn outside_plan(&self, slot: &Slot, card: Option<&str>, change: Change) -> Result<Value> {
        let journal = &self.inner.journal;
        let key = outside_key(slot);
        let board = &self.inner.studio.board;
        let mut data = about(slot, None);
        let mut id = card.map(str::to_owned);
        if id.is_none() {
            if !matches!(change, Change::Set(ref v) if !v.is_empty()) {
                let previous = journal.kv_get(PLANS, &key).await?.unwrap_or_default();
                id = previous["card"].as_str().map(str::to_owned);
            } else if let Some(project) = &slot.project {
                let actor = slot.principal().actor();
                let mut assigned = board
                    .column(project, "doing")
                    .await
                    .unwrap_or_default()
                    .into_iter()
                    .filter(|item| item.card.assignee.as_ref() == Some(&actor));
                id = assigned.next().map(|item| item.id);
                if assigned.next().is_some() {
                    return Err(Error::invalid("Choose one of your cards with --card."));
                }
            }
        }
        if let Some(id) = id {
            let item = board.get(&id).await?;
            if item.card.assignee != Some(slot.principal().actor()) || item.card.status != "doing" {
                return Err(Error::denied("Choose a card in Doing assigned to you."));
            }
            data["project"] = json!(item.project);
            data["card"] = json!(id);
            // The plan keeps the stay it was said in: read before the line of its being given, that is the one before.
            data["stay"] = json!(stay(&self.inner.studio.record_history(&id).await?));
        }
        write(journal, key, data, None, change, "agent").await
    }

    async fn outside_live(&self, slot: &Slot, after: u64) -> Result<Option<Value>> {
        let j = &self.inner.journal;
        let Some(plan) = j.kv_get(PLANS, &outside_key(slot)).await? else { return Ok(None) };
        if !slot.active || !self.standing(slot).await?.joined {
            return Ok(None);
        }
        if let Some(id) = plan["card"].as_str() {
            let Ok(item) = self.inner.studio.board.get(id).await else { return Ok(None) };
            if item.card.assignee != Some(slot.principal().actor())
                || item.card.status != "doing"
                || plan["stay"] != stay(&self.inner.studio.collections.history(id).await?)
            {
                return Ok(None);
            }
        }
        Ok(Some(display(plan, j.now_ms(), true, after)).filter(|v| !v.is_null()))
    }

    pub(crate) async fn card_plans<'a>(
        &self,
        id: &str,
        assignee: &str,
        lines: &[studio::history::Line],
        turns: impl Iterator<Item = &'a (String, TurnInfo)>,
    ) -> Result<Vec<Value>> {
        let after = self.working_after().await?;
        let mut plans = Vec::new();
        for (_, turn) in turns {
            let plan = self.turn_plan(turn, after);
            if !plan.is_null() {
                plans.push(plan);
            }
        }
        let j = &self.inner.journal;
        if let Some(plan) = j.kv_get(PLANS, &format!("card:{id}")).await? {
            let live = if let Some(name) = assignee.strip_prefix("agent:")
                && plan["slot"] == name
                && plan["stay"] == stay(lines)
                && let Some(slot) = self.find(name).await?
                && slot.external()
                && slot.active
            {
                j.kv_get(PLANS, &outside_key(&slot)).await?.as_ref() == Some(&plan)
                    && self.standing(&slot).await?.joined
            } else {
                false
            };
            let plan = display(plan, j.now_ms(), live, after);
            if !plan.is_null() {
                plans.push(plan);
            }
        }
        Ok(plans)
    }
}
