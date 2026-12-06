//! A project's ready-made insights (cards 949 and 950): its Builds, Test runs and Deploys, each a table filled by a
//! pipeline from what `measure` says of the project, switched on in one press and off again, its rows kept. Each
//! pipeline's contract is a part of the factory (`shaped::insights`), read from the application project first.
//!
//! Switched on, a project also has its measuring key (`crate::measuring`).

use kernel::{Error, Principal, Result};
use serde_json::{Value, json};
use settings::Fills;
use shaped::insights::{SHIPPED, for_project, path_of};
use typed::whose::Saving;

use crate::Handles;

/// The insights asked for by their words (`builds`, `tests`, `deploys`), every one where none is said.
fn asked<'a>(words: &[String]) -> Result<Vec<&'a (&'static str, &'static str, &'static str, &'static str)>> {
    if words.is_empty() {
        return Ok(SHIPPED.iter().collect());
    }
    words
        .iter()
        .map(|word| {
            SHIPPED.iter().find(|(said, _, table, _)| said == word || table == word).ok_or_else(|| {
                Error::invalid(format!("`{word}` is no insight: there are builds, tests and deploys"))
            })
        })
        .collect()
}

/// What the second chart each insight's table is offered is called.
pub const PASSED: &str = "Passed and failed";

/// The views each insight's table is offered: its time over days, and how its runs went. A chart that counts rows
/// draws no colours, so how they went is each run's point coloured by its result; for tests, the passed and the failed
/// stacked by the day.
fn charts(kind: &str) -> Vec<Value> {
    let went = match kind {
        "test" => json!({ "kind": "stacked", "x": "date", "y": ["passed", "failed"] }),
        _ => json!({ "kind": "scatter", "x": "date", "y": ["seconds"], "colour": "result" }),
    };
    vec![
        json!({ "name": "Time over days", "kind": "chart", "chart": { "kind": "lines", "x": "date", "y": ["seconds"] } }),
        json!({ "name": PASSED, "kind": "chart", "chart": went }),
    ]
}

impl Handles {
    /// Each insight of `project`, whether it is on, and whether its measuring key is kept here.
    pub async fn insights(&self, project: &str, by: &Principal) -> Result<Value> {
        self.studio.projects.get(project).await?;
        let fills = Fills::new(&self.studio, &self.engine);
        let mut listed = Vec::new();
        for (word, kind, table, text) in SHIPPED {
            let name = self.insight_name(table, text);
            let on = fills.is_on(project, &name, by).await?;
            listed.push(json!({ "insight": word, "kind": kind, "table": table, "name": name,
                                "topic": hosting::measured::topic(kind, project), "on": on == Some(true),
                                "set": on.is_some() }));
        }
        let keyed = self.agents.measure_key_path(project).is_file();
        Ok(
            json!({ "project": project, "insights": listed, "key": keyed, "topics": crate::measuring::topics(project) }),
        )
    }

    /// The contract of the insight that fills `table`, as the factory has it now: its own where it changed it.
    fn contract(&self, table: &str, shipped: &str) -> String {
        self.shaped.own(&path_of(table)).unwrap_or_else(|| shipped.to_string())
    }

    /// What the pipeline of an insight is called, as its contract says.
    fn insight_name(&self, table: &str, shipped: &str) -> String {
        let text = for_project(&self.contract(table, shipped), "a-project");
        typed::contract::read(&text).map(|contract| contract.name).unwrap_or_else(|_| table.to_string())
    }

    /// Switches on the insights `words` names (every one where none is said): each pipeline set from its contract
    /// and its table offered its charts, and the project's measuring key made and kept where it was not.
    pub async fn insights_on(&self, project: &str, words: &[String], by: &Principal) -> Result<Value> {
        self.studio.projects.get(project).await?;
        if !self.agents.measure_key_path(project).is_file() {
            crate::measuring::may_make(project, by)?;
        }
        let fills = Fills::new(&self.studio, &self.engine);
        for (_, kind, table, shipped) in asked(words)? {
            let text = for_project(&self.contract(table, shipped), project);
            let name = self.insight_name(table, shipped);
            match fills.is_on(project, &name, by).await? {
                // Never set: set from the factory's contract, which makes its table as it starts.
                None => {
                    fills.set(project, &text, by).await?;
                }
                // Paused: switched on as it was, its contract the version it had.
                Some(false) => {
                    fills.switch(project, &name, true, by).await?;
                }
                Some(true) => {}
            }
            self.offer_charts(project, kind, table, by).await?;
        }
        self.keep_key(project, by).await?;
        self.insights(project, by).await
    }

    /// Switches off the insights `words` names (every one where none is said): each pipeline paused, its rows kept.
    /// With every one off, the measuring key is withdrawn and its files taken away.
    pub async fn insights_off(&self, project: &str, words: &[String], by: &Principal) -> Result<Value> {
        self.studio.projects.get(project).await?;
        let fills = Fills::new(&self.studio, &self.engine);
        for (_, _, table, shipped) in asked(words)? {
            let name = self.insight_name(table, shipped);
            if fills.is_on(project, &name, by).await? == Some(true) {
                fills.switch(project, &name, false, by).await?;
            }
        }
        let mut any = false;
        for (_, _, table, shipped) in SHIPPED {
            any |= fills.is_on(project, &self.insight_name(table, shipped), by).await? == Some(true);
        }
        if !any {
            self.drop_key(project, by).await?;
        }
        self.insights(project, by).await
    }

    /// Offers the charts of an insight's table where it has not got views of those names.
    async fn offer_charts(&self, project: &str, kind: &str, table: &str, by: &Principal) -> Result<()> {
        let Ok(collection) = self.studio.collections.get(project, table).await else { return Ok(()) };
        for chart in charts(kind) {
            let name = chart["name"].as_str().unwrap_or_default();
            if collection.views.iter().any(|view| view.name == name) {
                continue;
            }
            let view: typed::View = serde_json::from_value(chart.clone())
                .map_err(|err| Error::internal(format!("an insight's chart is not a view: {err}")))?;
            let saving = Saving { was: None, share: true };
            self.studio.collections.save_view(project, table, view, &saving, by).await?;
        }
        Ok(())
    }
}
