//! What somebody is shown of an ask (`crate::asks`), as its record and
//! they stand now, and the asks they are listed.

use kernel::approvals::{self, Cell, Of, Status};
use kernel::{Error, Principal, Result};
use serde_json::{Map, Value, json};
use studio::{Collection, Record};

use crate::asks::{Asks, Came, cells_of, needs};

/// The ids a cell names, as a list or, as a command line writes them, between commas.
fn named(cell: &Value) -> Vec<String> {
    let said: Vec<&str> = match cell {
        Value::Array(each) => each.iter().filter_map(Value::as_str).collect(),
        one => one.as_str().into_iter().collect(),
    };
    said.iter().flat_map(|one| one.split(',')).map(|id| id.trim().to_string()).collect()
}

impl Asks {
    /// Asks for a change ([`Asks::asked`]), and hands the record it was made
    /// of, or that says it already, as `by` may read it: without the cards
    /// of a board they may not read (`studio::withheld`).
    pub async fn ask(
        &self,
        by: &Principal,
        record: &str,
        fields: Map<String, Value>,
        why: &str,
        to: Option<&str>,
        place: Value,
    ) -> Result<Came> {
        let mut came = self.asked(by, record, fields, why, to, place).await?;
        if let Came::Nothing(kept) | Came::Made(kept) = &mut came {
            let collections = &self.studio.collections;
            let table = collections.get(&kept.project, &kept.collection).await?;
            collections.withheld(&table, std::slice::from_mut(kept), by).await?;
        }
        Ok(came)
    }

    /// [`Asks::may_make`], for whoever is to decide it: a refusal that names
    /// a card of a board they may not read, which the asker may, says that
    /// there is one and not which.
    pub(crate) async fn may_decide(
        &self,
        collection: &Collection,
        record: &Record,
        fields: &Map<String, Value>,
        who: &Principal,
    ) -> Result<()> {
        let Err(refused) = self.may_make(collection, record, fields, who).await else { return Ok(()) };
        let mut read = [Record { data: fields.clone(), ..record.clone() }];
        self.studio.collections.withheld(collection, &mut read, who).await?;
        let kept = |field: &str| read[0].data.get(field).map(named).unwrap_or_default();
        let unseen = |field: &String| {
            let kept = kept(field);
            named(&fields[field]).into_iter().any(|id| !kept.contains(&id) && refused.message.contains(&id))
        };
        if read[0].withheld.keys().any(unseen) {
            return Err(Error::denied(
                "the change names a card of a board you may not read, and making it takes being able to read it",
            ));
        }
        Err(refused)
    }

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
        // Each cell as they may read it: a card may name ones of a board they may not (`studio::withheld`).
        let holding = |held: fn(&Cell) -> &Value| {
            let data = cells.iter().map(|cell| (cell.name.clone(), held(cell).clone())).collect();
            Record { data, ..kept.clone() }
        };
        let mut read = [holding(|cell| &cell.before), kept.clone(), holding(|cell| &cell.after)];
        self.studio.collections.withheld(&collection, &mut read, who).await?;
        let shown: Vec<Value> = cells
            .iter()
            .map(|cell| {
                let takes: Vec<Value> = needs
                    .iter()
                    .filter(|need| need.of == Of::Cell(cell.name.clone()))
                    .flat_map(|need| &need.scopes)
                    .map(|scope| json!({ "scope": scope, "held": kernel::principal::covers(&who.scopes, scope) }))
                    .collect();
                let [before, now, after] =
                    read.each_ref().map(|one| one.data.get(&cell.name).cloned().unwrap_or(Value::Null));
                let mut said = json!({
                    "name": cell.name, "before": before, "after": after, "now": now, "takes": takes,
                });
                let [before, now, after] =
                    read.each_ref().map(|one| one.withheld.get(&cell.name).copied().unwrap_or(0));
                if before + now + after > 0 {
                    said["withheld"] = json!({ "before": before, "now": now, "after": after });
                }
                said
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
                self.may_decide(&collection, &kept, &fields, who).await.map_err(|refused| refused.message)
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
