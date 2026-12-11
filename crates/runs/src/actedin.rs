//! Where the steps of runs listed acted, read in one asking (card 1076): a run listed is handed without its
//! steps, and who may read it whole is judged by where they acted (`crate::handed::places`). Of each step only the
//! names of its places are read: those its row keeps of where it acted (`crate::received::ACTED_IN`), those of what
//! it was handed, the table and project of a row it gave and the channel of a message it said. Never the rest of what
//! it was handed or gave.

use kernel::Result;
use serde_json::Value;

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
    /// The steps of each of `runs` as far as where they acted goes: each its run, its name, how it stands, and a
    /// decision and an output holding nothing but the names of its places (nothing where it gave nothing). Steps not yet written (held by an instance that keeps
    /// nothing as it goes) and those of a packed run are not here: read them with the run.
    pub async fn acted_in(&self, runs: Vec<String>) -> Result<Vec<StepInfo>> {
        if runs.is_empty() {
            return Ok(Vec::new());
        }
        let sql = format!(
            "SELECT run, step, json_object('{}', {}, 'with', {}), \
                    CASE WHEN output IS NULL OR output = 'null' THEN 'null' ELSE \
                    json_object('project', json_extract(output, '$.project'), \
                                'collection', json_extract(output, '$.collection'), 'id', json_extract(output, '$.id'), \
                                'channel', json_extract(output, '$.channel')) END, status \
             FROM steps WHERE run IN ({})",
            crate::received::ACTED_IN,
            named(crate::received::ACTED_IN),
            named("with"),
            vec!["?"; runs.len()].join(", ")
        );
        self.db
            .call(move |connection| {
                let mut asked = connection.prepare(&sql)?;
                let rows = asked.query_map(rusqlite::params_from_iter(runs.iter()), |row| {
                    let json = |at: usize| -> rusqlite::Result<Value> {
                        Ok(serde_json::from_str(&row.get::<_, String>(at)?).unwrap_or(Value::Null))
                    };
                    Ok(StepInfo {
                        run: row.get(0)?,
                        step: row.get(1)?,
                        status: StepStatus::parse(&row.get::<_, String>(4)?),
                        attempt: 0,
                        tolerated: false,
                        output: json(3)?,
                        error: None,
                        saved: Value::Null,
                        started: 0,
                        finished: None,
                        decided: Some(json(2)?),
                    })
                })?;
                rows.collect::<rusqlite::Result<Vec<StepInfo>>>()
            })
            .await
    }
}
