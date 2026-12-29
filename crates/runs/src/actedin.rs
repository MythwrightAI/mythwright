//! Where the steps of runs listed acted, read in one asking (card 1076): a run listed is handed without its
//! steps, and who may read it whole is judged by where they acted (`crate::handed::places`). Of each step only the
//! names of its places are read: those its row keeps of where it acted (`crate::received::ACTED_IN`), those of what
//! it was handed, the table and project of a row it gave and the channel of a message it said. Never the rest of what
//! it was handed or gave, but of a step that waited for something and heard it (card 1845): what that one gave is
//! read whole, since the event it heard is asked of the run's reader as what set the run off is.
//!
//! A run may be packed, or deleted, after it was listed, and its steps are gone with that. So each run's steps are
//! read in one statement with whether they are there to be read (card 1869): asked apart, a run whose steps went
//! between the two would look like one that acted nowhere.

use std::collections::HashMap;

use kernel::Result;
use serde_json::Value;

use crate::handed::TIMED_OUT;
use crate::store::{StepInfo, StepStatus, Store};

/// The names of a step's places as a JSON object, read from what its row keeps of its decision under `at`.
fn named(at: &str) -> String {
    let each: Vec<String> = crate::received::PLACES
        .iter()
        .map(|name| format!("'{name}', json_extract(decided, '$.{at}.{name}')"))
        .collect();
    format!("json_object({})", each.join(", "))
}

impl Store {
    /// The steps of each of `runs` as far as where they acted goes, by run: each its run, its name, how it stands, and
    /// a decision and an output holding nothing but its action and the names of its places (nothing where it gave
    /// nothing). What a `wait` gave with an event in it is here whole, and so is what may hold what a wait gave: of
    /// an `each`, or of a row that says no action (`crate::handed::places`).
    ///
    /// A run that is there and has no steps is here with none. One that is packed, or is not there, is not here at
    /// all, however it stood when it was listed: nothing says where it acted but itself, read whole ([`Store::run`]).
    /// Steps not yet written (held by an instance that keeps nothing as it goes) are not here either.
    pub async fn acted_in(&self, runs: Vec<String>) -> Result<HashMap<String, Vec<StepInfo>>> {
        if runs.is_empty() {
            return Ok(HashMap::new());
        }
        let sql = format!(
            "SELECT runs.id, step, json_object('do', json_extract(decided, '$.do'), '{}', {}, 'with', {}), \
                    CASE WHEN output IS NULL OR output = 'null' THEN 'null' \
                    WHEN json_extract(decided, '$.do') = 'wait' AND instr(output, '\"event\"') > 0 THEN output \
                    WHEN coalesce(json_extract(decided, '$.do'), 'each') = 'each' \
                         AND instr(output, '\"{TIMED_OUT}\"') > 0 THEN output ELSE \
                    json_object('project', json_extract(output, '$.project'), \
                                'collection', json_extract(output, '$.collection'), 'id', json_extract(output, '$.id'), \
                                'channel', json_extract(output, '$.channel')) END, steps.status \
             FROM runs LEFT JOIN steps ON steps.run = runs.id WHERE runs.archived IS NULL AND runs.id IN ({})",
            crate::received::ACTED_IN,
            named(crate::received::ACTED_IN),
            named("with"),
            vec!["?"; runs.len()].join(", ")
        );
        self.db
            .call(move |connection| {
                let mut asked = connection.prepare(&sql)?;
                let mut rows = asked.query(rusqlite::params_from_iter(runs.iter()))?;
                let mut found: HashMap<String, Vec<StepInfo>> = HashMap::new();
                while let Some(row) = rows.next()? {
                    let run: String = row.get(0)?;
                    let steps = found.entry(run.clone()).or_default();
                    // The row of a run with no steps.
                    let Some(step) = row.get(1)? else { continue };
                    let json = |at: usize| -> rusqlite::Result<Value> {
                        Ok(serde_json::from_str(&row.get::<_, String>(at)?).unwrap_or(Value::Null))
                    };
                    steps.push(StepInfo {
                        run,
                        step,
                        status: StepStatus::parse(&row.get::<_, String>(4)?),
                        attempt: 0,
                        tolerated: false,
                        output: json(3)?,
                        error: None,
                        saved: Value::Null,
                        started: 0,
                        finished: None,
                        decided: Some(json(2)?),
                    });
                }
                Ok(found)
            })
            .await
    }
}
