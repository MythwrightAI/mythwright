//! Keeping the index current: a full pass over every source (at start-up,
//! and when asked), each event a source hears as it happens, and how far
//! a pass has got, said as it goes.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use journal::Places;
use kernel::{Event, Result, Source as Said};
use serde_json::{Value, json};

use crate::index::Entry;
use crate::sources::{Changes, Pending, Source};
use crate::{Progress, Search};

/// Entries read before they are handed to the index and how far a pass
/// has got is said: few, so that it is said often and nothing waits long.
const BATCH: usize = 25;

/// Whether `topic` is one `heard` (a topic, or a family ending in `*`) names.
fn hears(heard: &str, topic: &str) -> bool {
    match heard.strip_suffix('*') {
        Some(family) => topic.starts_with(family),
        None => heard == topic,
    }
}

impl Search {
    fn set_progress(&self, change: impl FnOnce(&mut Progress)) {
        let progress = {
            let mut progress = self.progress.lock().expect("search lock");
            change(&mut progress);
            progress.clone()
        };
        // Progress is for whoever is watching; it is not kept.
        let data = serde_json::to_value(&progress).unwrap_or(Value::Null);
        self.journal().emit_ephemeral("search.progress", Said::actor("system"), data);
    }

    /// The events the index is kept current from: every source's.
    pub fn topics(&self) -> String {
        let mut topics: Vec<&'static str> = Vec::new();
        for source in self.sources() {
            for topic in source.hears() {
                if !topics.contains(topic) {
                    topics.push(topic);
                }
            }
        }
        topics.join(", ")
    }

    /// Brings `pending` into the index, a batch at a time, skipping what
    /// `known` holds at the same stamp. Says how far it has got as it goes
    /// where `told`. Gives how many were read.
    async fn bring(
        &self,
        pending: Vec<(Arc<dyn Source>, Pending)>,
        known: &HashMap<String, String>,
        told: bool,
    ) -> Result<usize> {
        let mut written = 0;
        let mut batch: Vec<Entry> = Vec::with_capacity(BATCH);
        let index = self.index();
        for (done, (source, item)) in pending.into_iter().enumerate() {
            if known.get(&item.reference).is_some_and(|stamp| *stamp == item.stamp) {
                continue;
            }
            let entry = match item.entry {
                Some(entry) => Some(entry),
                None => source.load(&item).await?,
            };
            batch.extend(entry);
            if batch.len() == BATCH {
                written += batch.len();
                index.put(std::mem::take(&mut batch)).await?;
                if told {
                    self.set_progress(|progress| progress.done = done + 1);
                }
                // Let anything else that is waiting have a turn.
                tokio::task::yield_now().await;
            }
        }
        written += batch.len();
        index.put(batch).await?;
        Ok(written)
    }

    /// Indexes everything, skipping what is already current, and drops what
    /// no longer exists. Returns how many documents were written.
    pub async fn reindex(&self) -> Result<usize> {
        let started = self.journal().now_ms();
        self.set_progress(|progress| {
            *progress = Progress { phase: "scanning", docs: progress.docs, ..Progress::default() }
        });
        let mut pending: Vec<(Arc<dyn Source>, Pending)> = Vec::new();
        for source in self.sources() {
            source.before_pass().await?;
            pending.extend(source.everything().await?.into_iter().map(|one| (source.clone(), one)));
        }
        let index = self.index();
        let known = index.stamps().await?;
        let current: HashSet<&str> = pending.iter().map(|(_, one)| one.reference.as_str()).collect();
        let stale: Vec<crate::Gone> = known
            .keys()
            .filter(|reference| !current.contains(reference.as_str()))
            .map(|reference| crate::Gone::One(reference.clone()))
            .collect();
        let total = pending.len();
        self.set_progress(|progress| {
            *progress = Progress { phase: "indexing", done: 0, total, docs: progress.docs }
        });
        let written = self.bring(pending, &known, true).await?;
        index.take_out(stale).await?;
        let docs = index.count().await?;
        self.set_progress(|progress| *progress = Progress { phase: "idle", done: total, total, docs });
        let data = json!({ "docs": docs, "written": written, "took_ms": self.journal().now_ms() - started });
        let _ = self.journal().emit("search.indexed", Said::actor("system"), data).await;
        Ok(written)
    }

    /// Forgets everything the index holds and reads it all again.
    pub async fn rebuild(&self) -> Result<usize> {
        self.index().clear().await?;
        self.reindex().await
    }

    /// Applies one event to the index: whatever each source that hears it
    /// says it changes.
    async fn apply(&self, event: &Event) -> Result<()> {
        for source in self.sources() {
            if !source.hears().iter().any(|heard| hears(heard, &event.topic)) {
                continue;
            }
            let Changes { put, gone, against_kept } = source.heard(event).await?;
            self.index().take_out(gone).await?;
            if put.is_empty() {
                continue;
            }
            let known = if against_kept { self.index().stamps().await? } else { HashMap::new() };
            self.bring(put.into_iter().map(|one| (source.clone(), one)).collect(), &known, false).await?;
        }
        Ok(())
    }

    /// Applies every event recorded since the index was last brought up to
    /// date. After this returns, a search sees everything that had happened
    /// when it was called.
    pub async fn catch_up(&self) -> Result<()> {
        // Where it has read to is a place in each journal: a number
        // alone, as a program from before kept, is one in the factory's.
        let kept = self.journal().kv_get("search", "cursor").await?;
        let mut cursor = kept.and_then(|kept| Places::from_kept(&kept)).unwrap_or_default();
        let topics = self.topics();
        loop {
            let (events, read_to) = self.journal().read_after(&cursor, &topics, 200).await?;
            if events.is_empty() {
                break;
            }
            cursor = read_to;
            for event in &events {
                self.apply(event).await?;
            }
            self.journal().kv_set("search", "cursor", &cursor.kept()).await?;
        }
        let docs = self.index().count().await?;
        self.set_progress(|progress| progress.docs = docs);
        Ok(())
    }

    /// Runs the indexer for as long as the returned task lives: one full
    /// pass, then every change as it happens.
    pub fn start(&self) -> tokio::task::JoinHandle<()> {
        let search = self.clone();
        tokio::spawn(async move {
            // Everything recorded so far is covered by the full pass.
            let start = search.journal().now();
            let _ = search.reindex().await;
            let _ = search.journal().kv_set("search", "cursor", &start.kept()).await;
            let mut follow = search.journal().follow_every(start, search.topics());
            while let Ok(event) = follow.next().await {
                if event.is_durable() {
                    let _ = search.apply(&event).await;
                    let _ = search.journal().kv_set("search", "cursor", &follow.places().kept()).await;
                }
            }
        })
    }
}
