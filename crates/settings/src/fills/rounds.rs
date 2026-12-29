//! A pipeline's rounds a window at a time, each with the rows it wrote (card 1099): what its drawer's Runs draws as a
//! table of what each round wrote, a row for each row, with the filled table's own values. A round says what
//! [`super::round`] says of it, who said what began it, and the rows it wrote (`wrote`): added with their values, changed with what each
//! field was and is (and the row's other values as it is now, so that it is known by its title), removed with its key.
//! A round of a pipeline that keeps no history says only its counts. Said whole to whoever may read the table and hear
//! what set it off, as a round is everywhere; to anybody else, when it was and how it went.

use std::collections::HashSet;

use kernel::{Principal, Result};
use serde_json::{Map, Value, json};

use super::{Fills, MOST_READ, ROUND, Told, contract_of, reads_table};

/// The most rounds a window holds.
const MOST: usize = 200;
/// How many rounds a window holds where none is asked.
pub const WINDOW: usize = 50;

/// The most changed rows of one window whose other values are read as they are now.
const MOST_LOOKED: usize = 400;

impl Fills {
    /// A window of the rounds of `name`, the latest first: at most `limit` of those after the round whose run is
    /// `after` (from the latest where it is nothing), and whether there are more after the last.
    pub async fn rounds(
        &self,
        project: &str,
        name: &str,
        after: Option<&str>,
        limit: usize,
        by: &Principal,
        told: &dyn Told,
    ) -> Result<Value> {
        let row = self.row(project, name, by).await?;
        let engines = self.engines(project, super::ENGINE).await?;
        let ran = self.ran_for(project, &row, &engines).await?;
        let mut runs = Vec::new();
        for one in &ran {
            if runs.len() < MOST_READ {
                runs.extend(self.engine.runs(&one.id, MOST_READ - runs.len()).await?);
            }
        }
        runs.sort_by_key(|run| std::cmp::Reverse(run.started));
        let contract = contract_of(&row).ok();
        let file = contract.as_ref().is_some_and(|contract| contract.source.kind == "file");
        let round_of = if file { crate::connected::ROUND } else { ROUND };
        let reads = match &contract {
            Some(contract) => reads_table(&self.studio, project, contract, by).await,
            None => false,
        };
        let limit = limit.clamp(1, MOST);
        let all = runs.iter().filter(|run| run.flow == round_of).collect::<Vec<_>>();
        // A window goes on from the round it ended at, by its run: two rounds begun in the same moment are both read.
        let from = match after {
            Some(after) => all.iter().position(|run| run.id == after).map_or(all.len(), |at| at + 1),
            None => 0,
        };
        let mut rounds = all.into_iter().skip(from).take(limit + 1).collect::<Vec<_>>();
        let more = rounds.len() > limit;
        rounds.truncate(limit);
        // Asked of this window's alone, together: what set a packed round off is read from the archive.
        let told = if reads { told.whole(&rounds).await } else { HashSet::new() };
        let mut looked = 0;
        let mut said = Vec::new();
        for run in rounds {
            let whole = told.contains(&run.id);
            let mut one = super::round(run, whole);
            if whole {
                one["wrote"] = json!(self.written(&run.outputs, &mut looked).await);
                one["unkept"] = json!(run.outputs.get("diff").is_none());
                let source: Option<kernel::Source> = serde_json::from_value(run.event["source"].clone()).ok();
                one["from"] = match &source {
                    Some(source) => self.said_by(source).await,
                    None => Value::Null,
                };
            }
            said.push(one);
        }
        let table = contract.map(|contract| contract.fills);
        Ok(json!({ "pipeline": name, "fills": table, "rounds": said, "more": more }))
    }

    /// The rows a round wrote, as its run said them as it ended: each with what it came to, its values, and for one
    /// changed, what its fields were before.
    async fn written(&self, said: &Value, looked: &mut usize) -> Vec<Value> {
        let diff = &said["diff"];
        let mut rows = Vec::new();
        for one in diff["added"].as_array().into_iter().flatten() {
            rows.push(json!({ "id": one["id"], "was": "added", "values": one["fields"] }));
        }
        for one in diff["changed"].as_array().into_iter().flatten() {
            let mut values = Map::new();
            let mut before = Map::new();
            // The row as it is now, where it still is, so that it is known by its title; what changed, as it was then.
            if *looked < MOST_LOOKED {
                *looked += 1;
                if let Some(id) = one["id"].as_str()
                    && let Ok((_, now)) = self.studio.collections.record(id).await
                {
                    values.extend(now.data);
                }
            }
            for (field, change) in one["fields"].as_object().into_iter().flatten() {
                values.insert(field.clone(), change["now"].clone());
                before.insert(field.clone(), change["was"].clone());
            }
            rows.push(json!({ "id": one["id"], "was": "changed", "values": values, "before": before }));
        }
        for one in diff["removed"].as_array().into_iter().flatten() {
            rows.push(json!({ "id": one["id"], "was": "removed", "key": one["key"], "trash": one["trash"] }));
        }
        rows
    }
}
