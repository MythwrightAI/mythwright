//! The keeper of a page's sub-pages' places (card 905, B1): takes up what a change of them left (`placed`, in
//! `pages.placing`), holding the arranging turn and the turn of the page and of every sub-page, so that no save of a
//! sub-page reads before it and writes after; and in one write of its own puts each arrived page's block in the body,
//! takes each gone page's out, writes each sub-page's `position` to the order they are drawn in and its `unplaced`
//! mark, and forgets the entry.
//!
//! **The order under a page** is its blocks first, in the body's order, then the sub-pages with no block, in their
//! `position` order: written from the body each time, so it never drifts.
//!
//! | An arrived page | Where its block goes |
//! |---|---|
//! | made under it, or given every page a block as B1 came (`all`) | at the end of the body, where it has none |
//! | moved to the end of its sub-pages | at the end of the body |
//! | moved before a page with a block | before that block |
//! | moved before a page with none | nowhere: among the pages with none, before that one, and not marked `unplaced` |
//! | whose block is already in the body | that paragraph, moved where the move asked; no other is written |
//! | given back from the Trash | its block, where still in the body; else at the end |
//!
//! A page is marked `unplaced` where its block left the body and it is still a sub-page with no block; a block typed
//! back clears it. It follows what changes the topics table, and takes up every entry left as it starts.

use std::collections::BTreeMap;

use kernel::topics::{BLOCKED, PLACING, TOPICS, UNPLACED, UNPLACED_BY_NOBODY, held};
use kernel::{Principal, Result, Source};
use serde_json::{Value, json};
use studio::collections::Say;
use studio::{Collection, Record};

use crate::placed::Entry;
use crate::tree::ARRANGING;
use crate::{FACTORY, Topics};

/// What gives every page's sub-pages their blocks as B1 comes, kept in [`BLOCKED`] once it is done.
const BLOCKED_VERSION: u64 = 1;

/// One sub-page as the keeper finds it.
struct Under {
    record: Record,
    title: String,
}

impl Topics {
    /// Takes up the entries left, for as long as the daemon runs: after giving every page's sub-pages a block where
    /// that was never done, and every entry a stop left.
    pub async fn follow_placing(self) {
        let mut heard = self.journal.follow_every(
            self.journal.now(),
            "record.created,record.updated,topic.moved,topic.placed,trash.restored",
        );
        let _ = self.blocks_for_all().await;
        let _ = self.place_all().await;
        while let Ok(event) = heard.next().await {
            let of_topics = event.topic.starts_with("topic.")
                || event.topic == "trash.restored"
                || (event.data.get("collection").and_then(Value::as_str) == Some(TOPICS)
                    && event.data.get("project").and_then(Value::as_str) == Some(FACTORY));
            if of_topics {
                let _ = self.place_all().await;
            }
        }
    }

    /// Takes up every entry there is. How many pages' sub-pages were written.
    pub async fn place_all(&self) -> Result<usize> {
        let Ok(table) = self.studio.collections.get(FACTORY, TOPICS).await else { return Ok(0) };
        let mut done = 0;
        for (page, _) in self.journal.kv_list(PLACING).await? {
            done += usize::from(self.place_under(&table, &page).await?);
        }
        Ok(done)
    }

    /// Takes up at once what a door's change left for the keeper of each of `pages` (those whose sub-pages it changed),
    /// so that whoever made the change and reads the page as it is answered finds its blocks and order written: a body
    /// read after a move said the old order until the keeper came round to it (card 1022). The keeper takes up whatever
    /// this does not, so a failure here is left to it.
    pub(crate) async fn placed_now(
        &self,
        table: &Collection,
        pages: impl IntoIterator<Item = Option<String>>,
    ) {
        let mut pages: Vec<String> = pages.into_iter().flatten().collect();
        pages.sort();
        pages.dedup();
        for page in pages {
            let _ = self.place_under(table, &page).await;
        }
    }

    /// Gives each sub-page of every page a block where it has none and was not taken out, at the end of the body in
    /// the order they stand, once: kept in [`BLOCKED`], so that it is never done again. Stopped half way, it is done
    /// again from the start, and gives a block only to a sub-page with none that is not marked `unplaced`.
    pub async fn blocks_for_all(&self) -> Result<usize> {
        if self.journal.kv_get(BLOCKED, "done").await?.is_some() {
            return Ok(0);
        }
        let done = json!({ "version": BLOCKED_VERSION });
        // A factory with no pages yet has nothing to give: done, so that no start after gives a block to a page whose
        // block went since.
        let Ok(table) = self.studio.collections.get(FACTORY, TOPICS).await else {
            self.journal.kv_set(BLOCKED, "done", &done).await?;
            return Ok(0);
        };
        let (_, lines) = self.pages(&table).await?;
        let mut parents: Vec<String> =
            lines.iter().filter(|line| line.home.is_none()).filter_map(|line| line.parent.clone()).collect();
        parents.sort();
        parents.dedup();
        let mut given = 0;
        for parent in parents {
            let unders: Vec<String> = lines
                .iter()
                .filter(|line| line.parent.as_deref() == Some(parent.as_str()) && line.home.is_none())
                .map(|line| line.id.clone())
                .collect();
            let journal = self.journal.clone();
            let kept = journal.write(move |writing| {
                let mut entry = Entry::of(writing.kept(PLACING, &parent)?);
                for one in unders {
                    entry.arrived.entry(one).or_insert_with(|| "all".into());
                }
                writing.keep(PLACING, &parent, &entry.said())
            });
            kept.await?;
            given += 1;
        }
        self.place_all().await?;
        self.journal.kv_set(BLOCKED, "done", &done).await?;
        Ok(given)
    }

    /// Takes up the entry of `page`, where one is left: whether anything was written.
    async fn place_under(&self, table: &Collection, page: &str) -> Result<bool> {
        let collections = &self.studio.collections;
        let _arranging = collections.changing(ARRANGING).await;
        let (_, lines) = self.pages(table).await?;
        let mut ids: Vec<String> = vec![page.to_string()];
        ids.extend(
            lines.iter().filter(|line| line.parent.as_deref() == Some(page)).map(|line| line.id.clone()),
        );
        let _turns = collections.changing_all(&[ARRANGING], &ids).await;
        // Read again under every turn: nothing of it changes now until this is written.
        let Some(entry) = self.journal.kv_get(PLACING, page).await? else { return Ok(false) };
        let entry = Entry::of(Some(entry));
        let Ok(Some(above)) = collections.record_in(table, page).await else {
            // Its page is gone (to the Trash, or for good): what it left is nobody's to do.
            let page = page.to_string();
            self.journal.write(move |writing| writing.forget(PLACING, &page)).await?;
            return Ok(false);
        };
        let (_, lines) = self.pages(table).await?;
        let mut unders = Vec::new();
        for line in lines.iter().filter(|line| line.parent.as_deref() == Some(page) && line.home.is_none()) {
            if let Ok(Some(record)) = collections.record_in(table, &line.id).await {
                let title = record.data.get("title").and_then(Value::as_str).unwrap_or_default().to_string();
                unders.push(Under { record, title });
            }
        }
        unders.sort_by(|a, b| a.record.position.total_cmp(&b.record.position));
        let body = above.data.get("body").and_then(Value::as_str).unwrap_or_default().to_string();
        let placed = placed_body(&body, &entry, &unders);
        self.write_placed(table, above, unders, (&entry, placed)).await?;
        Ok(true)
    }

    /// Writes the body, each sub-page's `position` and `unplaced`, in one write that forgets the entry.
    async fn write_placed(
        &self,
        table: &Collection,
        mut above: Record,
        unders: Vec<Under>,
        (entry, body): (&Entry, String),
    ) -> Result<()> {
        let ids: Vec<String> = unders.iter().map(|under| under.record.id.clone()).collect();
        let sub = |one: &str| ids.iter().any(|id| id == one);
        let blocks: Vec<String> = held::held(&body, &sub).into_iter().map(|one| one.page).collect();
        // Blocks first, in the body's order; then the pages with none, as they stood.
        let mut order: Vec<&Under> =
            blocks.iter().filter_map(|id| unders.iter().find(|one| one.record.id == *id)).collect();
        order.extend(unders.iter().filter(|one| !blocks.contains(&one.record.id)));
        let mut positions: Vec<f64> = unders.iter().map(|one| one.record.position).collect();
        positions.sort_by(f64::total_cmp);
        let system = Principal::system();
        let source = Source::actor(system.actor()).taking(table.reads.as_deref());
        let mut records = Vec::new();
        let mut says: Vec<(String, Say)> = Vec::new();
        let was_body = above.data.get("body").and_then(Value::as_str).unwrap_or_default().to_string();
        if was_body != body {
            above.data.insert("body".into(), json!(body));
            let about = json!({ "id": above.id, "project": above.project, "collection": above.collection, "changed": ["body"] });
            says.push((above.id.clone(), Say::new("record.updated", (source.clone(), about))));
        }
        let parent = above.id.clone();
        records.push(above);
        for (under, position) in order.into_iter().zip(positions) {
            let mut record = under.record.clone();
            let id = record.id.clone();
            let mut changed = false;
            if record.position != position {
                let mut said = crate::revised::about(&id, &record.data);
                said["parent"] = json!(parent);
                said["position"] = json!(position);
                said["was"] = json!({ "parent": parent, "position": record.position });
                said["by"] = json!(system.actor());
                says.push((id.clone(), Say::new("topic.moved", (source.clone(), said))));
                record.position = position;
                changed = true;
            }
            let marked = record
                .data
                .get(UNPLACED)
                .and_then(Value::as_str)
                .filter(|said| !said.is_empty())
                .map(str::to_string);
            let has_block = blocks.contains(&id);
            let unplaced = match (has_block, entry.left.get(&id)) {
                (true, _) => None,
                (false, Some(by)) => Some(by.clone().unwrap_or_else(|| UNPLACED_BY_NOBODY.into())),
                (false, None) => marked.clone(),
            };
            if unplaced != marked {
                let mut said = crate::revised::about(&id, &record.data);
                said["parent"] = json!(parent);
                said["cleared"] = json!(unplaced.is_none());
                // Marked, by who took it out where that is known; cleared by a block typed back, by nobody named.
                if let Some(by) = unplaced.as_deref().filter(|by| *by != UNPLACED_BY_NOBODY) {
                    said["by"] = json!(by);
                }
                says.push((id.clone(), Say::new("topic.unplaced", (source.clone(), said))));
                record.data.insert(UNPLACED.into(), unplaced.map_or(Value::Null, Value::String));
                changed = true;
            }
            if changed {
                records.push(record);
            }
        }
        // Where what was left changed nothing (a page given back whose block was still there), that it was taken up is
        // said all the same: whatever waits on the keeper hears it.
        if says.is_empty() {
            let said = crate::revised::about(&records[0].id, &records[0].data);
            says.push((records[0].id.clone(), Say::new("topic.blocks.kept", (source.clone(), said))));
        }
        let placing_body =
            records[0].data.get("body").and_then(Value::as_str).unwrap_or_default().to_string();
        let _placing = crate::placed::placing(self.journal.factory(), vec![(parent, placing_body)]);
        let said = move |written: &[Record]| {
            says.into_iter()
                .filter_map(|(id, say)| written.iter().position(|record| record.id == id).map(|at| (at, say)))
                .collect()
        };
        self.studio.collections.put_many_saying(table, records, said).await?;
        Ok(())
    }
}

impl Topics {
    /// What a save of the body of `page` and the body there now, both from `base`, come to where one changed nothing
    /// but its sub-pages' blocks (`kernel::topics::held::merged`): nothing where both changed more.
    pub(crate) async fn blocks_merged(
        &self,
        table: &Collection,
        page: &str,
        (base, mine, there): (&str, &str, &str),
    ) -> Result<Option<String>> {
        if table.store != studio::Store::Local {
            return Ok(None);
        }
        let (_, lines) = self.pages(table).await?;
        let ids: Vec<&str> = lines
            .iter()
            .filter(|line| line.parent.as_deref() == Some(page) && line.home.is_none())
            .map(|line| line.id.as_str())
            .collect();
        if ids.is_empty() {
            return Ok(None);
        }
        Ok(held::merged(base, mine, there, &|one: &str| ids.contains(&one)))
    }
}

/// The body of a page with what its entry says done: gone pages' blocks taken out, arrived pages' put in or moved.
fn placed_body(body: &str, entry: &Entry, unders: &[Under]) -> String {
    let ids: Vec<&str> = unders.iter().map(|under| under.record.id.as_str()).collect();
    let sub = |one: &str| ids.contains(&one);
    let mut body = body.to_string();
    for gone in entry.gone.iter().filter(|gone| !ids.contains(&gone.as_str())) {
        body = held::without(&body, gone, &|one: &str| one == gone.as_str());
    }
    let unplaced = |under: &Under| {
        under.record.data.get(UNPLACED).and_then(Value::as_str).is_some_and(|said| !said.is_empty())
    };
    let has = |body: &str, id: &str| held::held(body, &sub).iter().any(|one| one.page == id);
    let block = |under: &Under, body: &str| {
        held::held(body, &sub).into_iter().find(|one| one.page == under.record.id).map_or_else(
            || held::block_of(&under.record.id, &under.title),
            |one| body[one.start..one.end].to_string(),
        )
    };
    // Made and given back first, in the order they stand; then moves, the last first, so that each finds the page
    // after it where it is to be.
    let arrived: BTreeMap<&str, &str> =
        entry.arrived.iter().map(|(id, how)| (id.as_str(), how.as_str())).collect();
    for under in unders {
        match arrived.get(under.record.id.as_str()).copied() {
            Some("made" | "back") if !has(&body, &under.record.id) => {
                body = held::at_end(&body, &block(under, &body))
            }
            Some("all") if !has(&body, &under.record.id) && !unplaced(under) => {
                body = held::at_end(&body, &block(under, &body));
            }
            _ => {}
        }
    }
    for (at, under) in unders.iter().enumerate().rev() {
        if arrived.get(under.record.id.as_str()) != Some(&"moved") {
            continue;
        }
        let paragraph = block(under, &body);
        body = held::without(&body, &under.record.id, &sub);
        match unders.get(at + 1) {
            None => body = held::at_end(&body, &paragraph),
            Some(next) if has(&body, &next.record.id) => {
                body = held::with(&body, &paragraph, Some(&next.record.id), &sub);
            }
            // Before a page with none: among the pages with none, with no block, and not taken out.
            Some(_) => {}
        }
    }
    body
}
