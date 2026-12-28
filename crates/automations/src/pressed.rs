//! A button of a table pressed for one of its rows (`typed::button`):
//! where it does something, that thing done now, for that row, as whoever
//! pressed it and with what they may do, never as the factory's bot. A
//! button that opens something opens it where it was pressed, and nothing
//! is asked of the daemon for that but reading what it opens.
//!
//! What it does is one of the things an automation does, asked of the
//! presser as an automation's are asked of whoever wrote it
//! ([`Automations::may`]): somebody told in their inbox, as a told line or a notice,
//! something said in a channel, a field of the row set, an agent asked.
//! An agent is asked as a person asks one: named in the project's channel
//! by whoever pressed, in their words, and answering there.
//!
//! The row's turn is held from the reading of the row to the end, so that
//! what it says is what a change is made from (`Collections::changing`).
//! What is done is said once, by what does it: the change of the row,
//! saying which button made it (`pressed`), the line in somebody's inbox,
//! the message.

use kernel::{Error, Principal, Result};
use serde_json::{Map, Value, json};
use studio::board::Through;
use studio::{Checking, Collection, Record};
use talk::noticing::Noticed;
use talk::telling::Telling;
use typed::BOARD;
use typed::automations::Step;
use typed::button::{Button, KIND, PRESSED};
use typed::changed::known_by;

use crate::{Automations, scope};

/// Why a line is in somebody's inbox: a button was pressed.
pub const WHY: &str = "button";

impl Automations {
    /// Presses the button `field` of the row `id` as `by`, the `which`th
    /// of its column's buttons counted from 1: what it does is done, and
    /// what was done is said back. One that opens something does nothing
    /// here, and says so.
    pub async fn press(&self, id: &str, field: &str, which: usize, by: &Principal) -> Result<Value> {
        let (table, _) = self.studio.collections.record(id).await?;
        // A card's change holds its turn itself (`Board::update`).
        let _turn = match table.name == BOARD {
            true => None,
            false => Some(self.studio.collections.changing(id).await),
        };
        let (table, row) = self.studio.collections.record(id).await?;
        by.require(&scope(&table, "read"))?;
        if table.may_read(by).is_err() {
            return Err(Error::not_found(format!("there is no row `{id}` you may read")));
        }
        let button = match table.field(field).filter(|one| one.kind == KIND) {
            Some(one) => match Button::nth(one, which) {
                Some(button) => button,
                None => {
                    let has = one.button.as_ref().map_or(1, |all| all.0.len());
                    return Err(Error::not_found(format!(
                        "`{field}` of `{}` has {has} button{}, and no button {which}",
                        table.name,
                        if has == 1 { "" } else { "s" }
                    )));
                }
            },
            None => {
                return Err(Error::not_found(format!("`{}` has no button called `{field}`", table.name)));
            }
        };
        let Some(step) = button.does else {
            return Err(Error::invalid(format!(
                "`{field}` of `{}` opens something, which is opened where it is pressed: nothing is done here",
                table.name
            )));
        };
        match &step {
            Step::Ask { .. } => self.studio.channels.may_write(&table.project, by).await.map(|_| ())?,
            other => self.may(other, &table, by).await?,
        }
        let words = self.filled(step.says().unwrap_or_default(), &table, &row, by).await;
        let did = match &step {
            Step::Tell { to, .. } => self.told(&table, &row, field, (to, words), (by, false)).await?,
            Step::Ring { to, .. } => self.told(&table, &row, field, (to, words), (by, true)).await?,
            Step::Say { channel, .. } => {
                let body = format!("{words} ({})", row.id);
                self.studio.channels.post(channel, by, &body, None).await?;
                json!({ "said": channel })
            }
            Step::Set { field: set, to } => self.pressed_set(&table, &row, field, (set, to), by).await?,
            Step::Ask { agent, .. } => self.asked(&table, &row, agent, &words, by).await?,
        };
        Ok(json!({ "record": row.id, "field": field, "did": did }))
    }

    /// Tells those of `to` who open the row's place, and says who was told: nobody, where none does.
    async fn told(
        &self,
        table: &Collection,
        row: &Record,
        field: &str,
        (to, says): (&[String], String),
        (by, notice): (&Principal, bool),
    ) -> Result<Value> {
        let to = self.opening(table, row, to, by).await?;
        if to.is_empty() {
            return Ok(json!({ "told": to }));
        }
        let rung = Noticed {
            project: Some(table.project.clone()),
            takes: table.reads.clone(),
            hears: Some(scope(table, "read")),
        };
        let about = match (notice, table.name == BOARD) {
            (false, _) => row.id.clone(),
            (true, true) => format!("card:{}", row.id),
            (true, false) => format!("record:{}", row.id),
        };
        // Each press is told: two presses are two lines.
        let at = self.studio.collections.journal_of(&table.project).now_ms();
        let telling = Telling {
            to,
            says,
            why: format!("{WHY}:{}:{field}", table.name),
            about,
            place: row.id.clone(),
            said_by: format!("once press {} {field} {} {at}", row.id, by.actor()),
            parts: Vec::new(),
            agent: String::new(),
            notice: notice.then_some(rung),
            kind: String::new(),
        };
        let told = self.studio.channels.tell(by, telling).await?;
        Ok(json!({ "told": told.told }))
    }

    async fn pressed_set(
        &self,
        table: &Collection,
        row: &Record,
        field: &str,
        (set, to): (&str, &Value),
        by: &Principal,
    ) -> Result<Value> {
        let said: Map<String, Value> = [(PRESSED.to_string(), json!(field))].into_iter().collect();
        if table.name == BOARD {
            let changes = crate::doing::card_changes(set, to, said);
            let through: Option<&Through> = None;
            self.studio.board.update_through(&row.id, changes, by, through).await?;
            return Ok(json!({ "set": set }));
        }
        let fields: Map<String, Value> = [(set.to_string(), to.clone())].into_iter().collect();
        let records = &self.studio.records;
        match records.checked(&row.id, fields, by).await? {
            Checking::Same(_) => {}
            Checking::Change(checked) => {
                records.write_also(*checked, by, None, (Value::Object(said), None)).await?;
            }
        }
        Ok(json!({ "set": set }))
    }

    /// An agent asked as a person asks one: named in the project's channel.
    async fn asked(
        &self,
        table: &Collection,
        row: &Record,
        agent: &str,
        words: &str,
        by: &Principal,
    ) -> Result<Value> {
        let agent = agent.trim();
        if self.studio.identity.holder(&format!("agent:{agent}")).await?.is_none() {
            return Err(Error::not_found(format!("there is no agent called `{agent}`")));
        }
        let body = format!(
            "@{agent} {words}\n\nThis is about the row `{}` ({}) of the table `{}`: `{} record show {}` reads it.",
            row.id,
            known_by(table, row),
            table.name,
            brand::CLI,
            row.id
        );
        self.studio.channels.post(&table.project, by, &body, None).await?;
        Ok(json!({ "said": table.project, "asked": agent }))
    }
}
