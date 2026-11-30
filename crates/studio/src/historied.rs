//! A table told to keep the history of some events it keeps none of.
//!
//! What a table's history is made of is said as it is declared, by what
//! declares it. A table somebody made for themselves (`std/table`) keeps
//! none, and what follows its rows for them and changes them (a schedule
//! of study, `std/spaced`) has what it did said nowhere. Declaring the
//! table again would say everything else it is too, over what a person
//! made of it; this says only the words of the events it is asked of,
//! each where the table has none for that event (`collection.history`).
//! A rule the table holds, whoever wrote it, stands as it is, and a rule
//! given speaks from then on, as one given by a start does
//! (`crate::grown`): the rules and what is said of them
//! (`collection.grown`) are one write.

use behaviour::ActionSpec;
use behaviour::ValueType as T;
use conductor::Registry;
use kernel::{Error, Principal, Result, Source};
use rusqlite::params;
use serde_json::{Value, json};

use crate::Studio;
use crate::actions::{add, project_of, text};
use crate::board::BOARD;
use crate::collections::Collections;
use crate::grown::{lacking_rules, said};
use crate::history::rules;

impl Collections {
    /// Has `project`'s table `name` keep the history of each event of
    /// `written` (as `collection.ensure` takes `history`) it keeps none
    /// of, in the words said there: the events it was given words of,
    /// none where it had words of each. `by` is what asked, as it is said.
    pub async fn keep_history_of(
        &self,
        (project, name): (&str, &str),
        written: &Value,
        by: &Principal,
        asked_by: &str,
    ) -> Result<Vec<String>> {
        by.require("projects:write")?;
        let asked = rules(written)?;
        let Some(table) = self.find(project, name).await? else {
            return Err(Error::not_found(format!("`{project}` has no table called `{name}`")));
        };
        if table.name == BOARD {
            return Err(Error::invalid("a board's history is said by its blueprint, and nothing else"));
        }
        table.may_change(by)?;
        let now = self.factory().now_ms();
        let (project_at, name_at, asked_by) = (project.to_string(), name.to_string(), asked_by.to_string());
        let written = self.rows(project).write(move |writing| {
            let transaction = writing.transaction();
            let Some((_, reads, mut history)) = said(transaction, &project_at, &name_at)? else {
                return Ok(Vec::new());
            };
            let given = lacking_rules(&asked, &history);
            if given.is_empty() {
                return Ok(Vec::new());
            }
            let worded: Vec<String> = given.iter().map(|rule| rule.topic.clone()).collect();
            history.extend(given);
            transaction.execute(
                "UPDATE collections SET updated = ?3, history = ?4 WHERE project = ?1 AND name = ?2",
                params![project_at, name_at, now, serde_json::to_string(&history).unwrap_or_default()],
            )?;
            let said = json!({
                "project": project_at, "name": name_at, "fields": [], "retyped": [], "worded": worded,
                "by": asked_by,
            });
            // Of a table kept private it is heard by whoever may read the table.
            writing.say("collection.grown", Source::default().taking(reads.as_deref()), said)?;
            Ok(worded)
        });
        Ok(written.await?.0)
    }
}

pub(crate) fn register(registry: &mut Registry, studio: &Studio) {
    add(
        registry,
        studio,
        ActionSpec::new(
            "collection.history",
            "Have a table keep the history of events it keeps none of, each in the words said here, leaving every word of its history it has as it is.",
        )
        .required("collection", T::String, "the table, by its name")
        .required("history", T::Object, "the events, as `collection.ensure` takes `history`: each topic with the sentence it is said in, or nothing for the usual words (`{ \"record.updated\": \"\" }`)")
        .arg("project", T::String, "which project (default: this instance's)")
        .capability("projects:write")
        .output("worded", "the events it was given the words of, none where it had words of each")
        .idempotent(),
        |studio, cx, args| async move {
            let project = project_of(&cx, &args)?;
            let name = kernel::text::slug(&text(&args, "collection").unwrap_or_default());
            let written = args.get("history").unwrap_or(&Value::Null);
            let asked_by = kernel::worded::bare(cx.behaviour()).to_string();
            let worded =
                studio.collections.keep_history_of((&project, &name), written, cx.principal(), &asked_by).await?;
            Ok(json!({ "worded": worded }))
        },
    );
}
