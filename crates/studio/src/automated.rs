//! What acts by itself on a row that is written (`typed::automations`),
//! asked in the write that keeps it: the row as it was and as it is now
//! are both in hand there, so that one coming to match is what that write
//! did, judged by the code a view's filter is, and the event that says an
//! automation is due is kept with the row or not at all. A table with none
//! is asked whether it has any, and nothing more. What is done of it is
//! whatever hears the event (`std/automations`).

use journal::Writing;
use kernel::Source;
use serde_json::{Value, json};
use typed::automations::{Automation, CHAIN, DEEPEST};
use windowed::acts::{self, Act};

use crate::collections::{Collection, RECORD, Record, Say, read_record};

/// Said where an automation is due, and where one was held back.
pub const DUE: &str = "automation.due";
pub const HELD: &str = "automation.held";

/// The automations of a row's table, and the row as it was before the write.
pub(crate) struct Watched {
    rules: Vec<Automation>,
    before: Option<Record>,
    /// The automations that made the change, where some did.
    chain: Vec<String>,
    news: bool,
}

/// What acts on the row `id` of `table`, asked before it is written with
/// `say` said of it: nothing for a write that says nothing.
pub(crate) fn watched(
    writing: &mut Writing<'_>,
    table: &Collection,
    id: &str,
    say: &[Say],
) -> rusqlite::Result<Watched> {
    let none = Watched { rules: Vec::new(), before: None, chain: Vec::new(), news: false };
    let kept = match say.is_empty() {
        true => return Ok(none),
        false => acts::rules(writing.transaction(), &table.project, &table.name)?,
    };
    if kept.is_empty() {
        return Ok(none);
    }
    let read = |(id, data, by): &(String, String, String)| {
        Automation::read(id, &serde_json::from_str(data).ok()?, by).ok()
    };
    let asked = format!("SELECT {RECORD} FROM records WHERE id = ?1");
    Ok(Watched {
        rules: kept.iter().filter_map(read).collect(),
        before: journal::optional(writing.transaction().query_row(&asked, [id], read_record))?,
        chain: say
            .iter()
            .find_map(|one| serde_json::from_value(one.data.get(CHAIN)?.clone()).ok())
            .unwrap_or_default(),
        news: say.iter().any(|one| !typed::changed::not_news(table, &one.data)),
    })
}

impl Watched {
    /// Says which are due for the `row` just written, each once.
    pub(crate) fn said(
        self,
        writing: &mut Writing<'_>,
        table: &Collection,
        row: &Record,
    ) -> rusqlite::Result<()> {
        let now = writing.ts();
        for one in &self.rules {
            if self.chain.contains(&one.id) || !one.acts(table, self.before.as_ref(), row, (now, self.news)) {
                continue;
            }
            let lately = acts::lately(writing.transaction(), &one.id, now)?;
            let over = if self.chain.len() >= DEEPEST {
                Some("chain")
            } else {
                (lately >= one.limit).then_some("limit")
            };
            let mut said: Value = json!({ "automation": one.id, "project": table.project, "collection": table.name, "record": row.id });
            let source = Source::actor("system").taking(table.reads.as_deref());
            if let Some(why) = over {
                let of = (table.project.as_str(), one.id.as_str(), row.id.as_str());
                if acts::held(writing.transaction(), of, why, now)? {
                    said["why"] = json!(why);
                    writing.say(HELD, source, said)?;
                }
                continue;
            }
            let chain: Vec<&String> = self.chain.iter().chain([&one.id]).collect();
            let act = Act {
                act: kernel::id::new("act", now),
                automation: one.id.clone(),
                record: row.id.clone(),
                ts: now,
                chain: json!(chain).to_string(),
                came: None,
                held: 0,
            };
            acts::due(writing.transaction(), &table.project, &act)?;
            said["act"] = json!(act.act);
            writing.say(DUE, source, said)?;
        }
        Ok(())
    }
}
