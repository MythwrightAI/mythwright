//! What an automation that is due does, one thing at a time, each by the
//! factory's bot and as whoever wrote what it does may (`crate`).

use kernel::{Principal, Result, Source};
use runner::{ActionCx, ActionError, ActionResult};
use serde_json::{Map, Value, json};
use studio::board::Through;
use studio::{Changes, Checking, Collection, Record};
use talk::noticing::Noticed;
use talk::telling::Telling;
use typed::BOARD;
use typed::automations::{self as plain, Automation, Step};
use typed::changed::known_by;
use windowed::acts::{self, Act};

use crate::events::ACTED;
use crate::{Automations, scope};

/// Why a line is in somebody's inbox. Two automations
/// that tell somebody of one row are two lines: each says which it is.
pub const WHY: &str = "automation";

/// An automation that is due, as everything it goes by is now.
struct Due {
    act: Act,
    automation: Automation,
    table: Collection,
    row: Record,
    maker: Principal,
}

impl Automations {
    async fn act(&self, project: &str, act: &str) -> Result<Option<Act>> {
        let act = act.to_string();
        self.studio
            .collections
            .journal_of(project)
            .db()
            .call(move |connection| acts::one(connection, &act))
            .await
    }

    /// The automation `act` names, where it is still to be done and may
    /// be; why not, in a sentence, otherwise.
    async fn found(&self, project: &str, act: &str) -> Result<std::result::Result<Due, String>> {
        let Some(act) = self.act(project, act).await? else {
            return Ok(Err("there is no such acting: it was done more than an hour ago".into()));
        };
        let Ok((own, row)) = self.studio.collections.record(&act.automation).await else {
            return Ok(Err("the automation was deleted".into()));
        };
        if own.model.as_deref() != Some(plain::MODEL) || row.project != project {
            return Ok(Err("it is no automation of this project".into()));
        }
        let automation = match Automation::read(&row.id, &row.data, &row.created_by) {
            Ok(automation) => automation,
            Err(why) => return Ok(Err(why)),
        };
        if !automation.on {
            return Ok(Err("the automation was switched off".into()));
        }
        let Ok((table, row)) = self.studio.collections.record(&act.record).await else {
            return Ok(Err("the row was deleted".into()));
        };
        let makers = match self.makers(&automation).await? {
            Ok(makers) => makers,
            Err(why) => return Ok(Err(why)),
        };
        if let Some(why) = self.wrong(&automation, &table, &makers).await? {
            return Ok(Err(why));
        }
        // A row held to a place one of them does not open is as one deleted: what is done, they may do.
        if makers.iter().any(|maker| !table.opens_row(&row.data, maker)) {
            return Ok(Err("the row was deleted".into()));
        }
        let Some(maker) = makers.into_iter().next() else { return Ok(Err("nobody wrote it".into())) };
        Ok(Ok(Due { act, automation, table, row, maker }))
    }

    /// What the automation `act` names is to do.
    pub(crate) async fn due(&self, project: &str, act: &str) -> ActionResult {
        if self.act(project, act).await?.is_some_and(|act| act.came.is_some()) {
            return Ok(json!({ "steps": [], "why": "it was done already" }));
        }
        match self.found(project, act).await? {
            Ok(due) => Ok(json!({ "steps": due.automation.steps, "why": "" })),
            Err(why) => Ok(json!({ "steps": [], "why": why })),
        }
    }

    /// Does the thing `step` of the automation `act` names.
    pub(crate) async fn step(&self, cx: &ActionCx, project: &str, act: &str, step: usize) -> ActionResult {
        let due = self.found(project, act).await?.map_err(ActionError::new)?;
        let Some(one) = due.automation.steps.get(step) else {
            return Err(ActionError::new("the automation was changed, and does this no more"));
        };
        let words = self.filled(one.says().unwrap_or_default(), &due.table, &due.row, &due.maker).await;
        match one {
            Step::Tell { to, .. } => self.tell(&due, step, to, words, false).await?,
            Step::Ring { to, .. } => self.tell(&due, step, to, words, true).await?,
            Step::Say { channel, .. } => self.say(cx, &due, channel, &words).await?,
            Step::Set { field, to } => self.set(cx, &due, field, to).await?,
            Step::Ask { agent, .. } => return Ok(json!({ "ask": self.ask(&due, agent, words).await })),
        }
        Ok(json!({}))
    }

    /// Tells those of `to` who open the row's place; where none does, nobody is told, which is no failure.
    async fn tell(&self, due: &Due, step: usize, to: &[String], says: String, notice: bool) -> Result<()> {
        let to = self.opening(&due.table, &due.row, to, &due.maker).await?;
        if to.is_empty() {
            return Ok(());
        }
        let rung = Noticed {
            project: Some(due.table.project.clone()),
            takes: due.table.reads.clone(),
            hears: Some(scope(&due.table, "read")),
        };
        // A notice says what kind of thing it opens; a told line is the thing itself.
        let about = match (notice, due.table.name == BOARD) {
            (false, _) => due.row.id.clone(),
            (true, true) => format!("card:{}", due.row.id),
            (true, false) => format!("record:{}", due.row.id),
        };
        let telling = Telling {
            to,
            says,
            why: format!("{WHY}:{}", due.automation.id),
            about,
            place: due.row.id.clone(),
            said_by: format!("once {} {step}", due.act.act),
            parts: Vec::new(),
            agent: String::new(),
            notice: notice.then_some(rung),
            kind: String::new(),
        };
        self.studio.channels.tell(&due.maker, telling).await.map(|_| ())
    }

    async fn say(&self, cx: &ActionCx, due: &Due, channel: &str, words: &str) -> Result<()> {
        let channels = &self.studio.channels;
        let said_by = talk::SaidBy {
            behaviour: cx.behaviour().to_string(),
            instance: cx.process().to_string(),
            run: cx.run().to_string(),
            step: cx.step().to_string(),
            at: cx.at(),
            doing: Some(cx.doing().to_string()),
            detail: None,
            about_run: None,
        };
        let reader = channels.may_write(channel, &due.maker).await?;
        if cx.again() && channels.said_already(&reader, &said_by).await?.is_some() {
            return Ok(());
        }
        let place = talk::Place {
            said_by: Some(&said_by),
            about: Some(&due.table.project),
            ..talk::Place::default()
        };
        let body = format!("{words} ({})", due.row.id);
        channels.post_speaker(&reader, channel, &body, place).await.map(|_| ())
    }

    async fn set(&self, cx: &ActionCx, due: &Due, field: &str, to: &Value) -> Result<()> {
        let through = Through {
            behaviour: kernel::worded::bare(cx.behaviour()).to_string(),
            source: cx.source(),
            doing: Some(cx.doing().to_string()),
            ..Default::default()
        };
        // Said with the change, so that this never sets itself off.
        let chain: Value = serde_json::from_str(&due.act.chain).unwrap_or_default();
        let said: Map<String, Value> = [(plain::CHAIN.to_string(), chain)].into_iter().collect();
        let fields: Map<String, Value> = [(field.to_string(), to.clone())].into_iter().collect();
        if due.table.name == BOARD {
            let changes = card_changes(field, to, said);
            self.studio.board.update_through(&due.row.id, changes, &due.maker, Some(&through)).await?;
            return Ok(());
        }
        let records = &self.studio.records;
        let _turn = self.studio.collections.changing(&due.row.id).await;
        match records.checked(&due.row.id, fields, &due.maker).await? {
            Checking::Same(_) => Ok(()),
            Checking::Change(checked) => {
                let more = (Value::Object(said), None);
                records.write_also(*checked, &due.maker, Some(&through), more).await.map(|_| ())
            }
        }
    }

    /// What an agent is asked: the automation's words, and the row they
    /// are about, which it reads and changes as it may.
    async fn ask(&self, due: &Due, agent: &str, words: String) -> Value {
        let (project, row) = (&due.table.project, &due.row.id);
        let prompt = format!(
            "{words}\n\nThis is about the row `{row}` ({}) of the table `{}` of the project `{project}`: `{} record \
             show {row}` reads it.",
            known_by(&due.table, &due.row),
            due.table.name,
            brand::CLI
        );
        let channel = self.studio.channels.may_write(project, &due.maker).await.is_ok();
        json!({
            "slot": agent.trim(), "prompt": prompt, "thread": format!("{WHY}:{}", due.automation.id),
            "channel": if channel { json!(project) } else { Value::Null },
        })
    }

    /// Says what came of `act`, once.
    pub(crate) async fn done(&self, project: &str, act: &str, came: &str, source: Source) -> ActionResult {
        let Some(kept) = self.act(project, act).await? else { return Ok(json!({})) };
        if kept.came.is_some() {
            return Ok(json!({}));
        }
        let table = self.studio.collections.record(&kept.record).await.ok().map(|(table, _)| table);
        let said = json!({
            "automation": kept.automation, "project": project, "record": kept.record, "act": kept.act,
            "collection": table.as_ref().map(|table| table.name.clone()).unwrap_or_default(),
            "went": came.is_empty(), "came": came,
        });
        let source = source.taking(table.as_ref().and_then(|table| table.reads.as_deref()));
        let (act, came) = (act.to_string(), came.to_string());
        let journal = self.studio.collections.journal_of(project);
        journal
            .write(move |writing| {
                acts::came(writing.transaction(), &act, &came)?;
                writing.say(ACTED, source, said)
            })
            .await?;
        Ok(json!({}))
    }
}

/// A field of a card set to `to`, as the board takes it.
pub(crate) fn card_changes(field: &str, to: &Value, said: Map<String, Value>) -> Changes {
    let words = || to.as_str().map(str::to_string).filter(|words| !words.is_empty());
    let mut changes = Changes { said, ..Changes::default() };
    match field {
        "title" => changes.title = Some(words().unwrap_or_default()),
        "body" => changes.body = Some(words().unwrap_or_default()),
        "assignee" => changes.assignee = Some(words()),
        "due" => changes.due = Some(words()),
        "labels" => {
            let all = to.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_string);
            changes.labels = Some(all.collect());
        }
        other => {
            changes.more.insert(other.to_string(), to.clone());
        }
    }
    changes
}
