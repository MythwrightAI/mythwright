//! What somebody is shown of an ask (`crate::asks`), as its record and
//! they stand now, and the asks they are listed.

use kernel::approvals::{self, Of, Status};
use kernel::{Principal, Result};
use serde_json::{Value, json};

use crate::asks::{Asks, cells_of, needs};

impl Asks {
    /// What `who` is shown of an ask, as the record and they stand now:
    /// each cell before, now and after with what it takes and whether
    /// they hold it, how the ask stands, and whether they may decide it.
    /// Kept from whoever may not read the record, but for that it is; and
    /// not there for whoever does not open where the record is.
    pub async fn shown(&self, who: &Principal, id: &str) -> Result<Value> {
        let ask = self.one_for(who, id).await?;
        if ask.is_go() {
            return self.shown_go(who, &ask).await;
        }
        if ask.is_take() {
            return self.shown_take(who, &ask).await;
        }
        let (collection, kept) = self.studio.collections.record(&ask.record).await?;
        crate::opened::reads_row(&collection, &kept, who, || crate::opened::none(id))?;
        let cells = cells_of(&ask.cells);
        let mut after = kept.data.clone();
        for cell in &cells {
            after.insert(cell.name.clone(), cell.after.clone());
        }
        let needs = needs(&collection, &after, &cells);
        let shown: Vec<Value> = cells
            .iter()
            .map(|cell| {
                let takes: Vec<Value> = needs
                    .iter()
                    .filter(|need| need.of == Of::Cell(cell.name.clone()))
                    .flat_map(|need| &need.scopes)
                    .map(|scope| json!({ "scope": scope, "held": kernel::principal::covers(&who.scopes, scope) }))
                    .collect();
                json!({
                    "name": cell.name, "before": cell.before, "after": cell.after,
                    "now": kept.data.get(&cell.name).cloned().unwrap_or(Value::Null), "takes": takes,
                })
            })
            .collect();
        // What changing the record at all takes, beside what each cell takes.
        let whole: Vec<Value> = needs
            .iter()
            .filter(|need| !matches!(need.of, Of::Cell(_)))
            .flat_map(|need| &need.scopes)
            .map(|scope| json!({ "scope": scope, "held": kernel::principal::covers(&who.scopes, scope) }))
            .collect();
        let standing =
            approvals::stands(ask.status(), ask.at, (ask.updated, kept.updated), self.journal.now_ms());
        let may = match standing {
            Status::Waiting if who.actor() == ask.asker().actor() => {
                Err("You asked for this change: somebody who could make it decides it.".to_string())
            }
            Status::Waiting => {
                let fields = ask.fields();
                self.may_make(&collection, &kept, &fields, who).await.map_err(|refused| refused.message)
            }
            other => Err(approvals::decided(other, &ask.record, "", "")),
        };
        Ok(json!({
            "ask": ask.id, "project": ask.project, "record": ask.record, "collection": ask.collection,
            "title": kept.data.get("title").cloned().unwrap_or(Value::Null),
            "asker": { "actor": ask.asker().actor(), "name": ask.asker().name },
            "why": ask.why, "cells": shown, "takes": whole, "status": standing.as_str(), "decided": ask.decided, "at": ask.at,
            "may": may.is_ok(), "why_not": may.err(),
        }))
    }

    /// The asks `who` made, and those waiting that they could decide, the
    /// newest first.
    pub async fn listed(&self, who: &Principal) -> Result<Vec<Value>> {
        let mut listed = Vec::new();
        for ask in self.found("1 = 1 OR ?1 = ''", String::new()).await?.into_iter().rev() {
            let mine = ask.asker().actor() == who.actor();
            if !mine && !(ask.status() == Status::Waiting && ask.named.contains(&who.actor())) {
                continue;
            }
            if let Ok(shown) = self.shown(who, &ask.id).await {
                listed.push(shown);
            }
        }
        Ok(listed)
    }
}
