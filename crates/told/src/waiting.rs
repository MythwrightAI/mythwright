//! Follow the writes that can end an ask. Subscribe before reading the rows
//! so a change during startup is either seen there or heard afterwards.

use std::collections::{HashMap, HashSet};

use behaviour::taking::{self, Taking};
use kernel::approvals::{self, Status};
use kernel::{ErrorKind, Result, Source};
use serde_json::json;

use crate::{Ask, Asks};

const TOPICS: &str = "record.asked,record.ask.decided,record.updated,record.removed,board.item.*,\
    collection.removed,collection.forgotten,blueprint.take.asked,blueprint.take.decided,\
    blueprint.loaded,blueprint.current,blueprint.removed";

#[derive(Default)]
struct Waiting {
    asks: HashMap<String, Ask>,
    records: HashSet<String>,
    takes: bool,
    next: Option<i64>,
}

impl Waiting {
    fn index(&mut self) {
        self.records.clear();
        self.takes = false;
        self.next = self.asks.values().map(|ask| ask.at + approvals::LASTS_MS).min();
        for ask in self.asks.values() {
            if ask.is_take() {
                self.takes = true;
            } else {
                self.records.insert(ask.record.clone());
            }
        }
    }

    fn hears(&self, event: &kernel::Event) -> bool {
        match event.topic.as_str() {
            "record.asked" | "blueprint.take.asked" => true,
            "record.ask.decided" | "blueprint.take.decided" => {
                event.data["ask"].as_str().is_some_and(|id| self.asks.contains_key(id))
            }
            "blueprint.loaded" | "blueprint.current" | "blueprint.removed" => self.takes,
            "collection.removed" | "collection.forgotten" => !self.records.is_empty(),
            _ => event.data["id"].as_str().is_some_and(|id| self.records.contains(id)),
        }
    }

    async fn update(&mut self, service: &Asks, event: Option<&kernel::Event>) -> Result<()> {
        if let Some(event) = event {
            match event.topic.as_str() {
                "record.asked" | "blueprint.take.asked" => {
                    if let Some(id) = event.data["ask"].as_str() {
                        for ask in service.found("id = ?1 AND status = 'waiting'", id.to_string()).await? {
                            if !service.ended(&ask).await? {
                                self.asks.insert(ask.id.clone(), ask);
                            }
                        }
                    }
                }
                "record.ask.decided" | "blueprint.take.decided" => {
                    if let Some(id) = event.data["ask"].as_str() {
                        self.asks.remove(id);
                    }
                }
                _ => {
                    let mut ended = Vec::new();
                    for ask in self.asks.values() {
                        let matches = if event.topic.starts_with("blueprint.") {
                            ask.is_take()
                        } else {
                            event.topic.starts_with("collection.") || event.data["id"] == ask.record
                        };
                        if matches && service.ended(ask).await? {
                            ended.push(ask.id.clone());
                        }
                    }
                    for id in ended {
                        self.asks.remove(&id);
                    }
                }
            }
            self.index();
        } else {
            // Deadline, missed events or retry. The rows are authoritative.
            *self = service.waiting().await?;
        }
        Ok(())
    }
}

impl Asks {
    pub(crate) async fn standing(&self, ask: &Ask) -> Result<Status> {
        let now = self.journal.now_ms();
        if ask.is_take() {
            let taking = Taking::read(&ask.cells);
            return Ok(taking::stands(ask.status(), ask.at, (&taking.version, &self.finds(ask)), now));
        }
        match self.studio.collections.record(&ask.record).await {
            Ok((_, row)) => Ok(approvals::stands(ask.status(), ask.at, (ask.updated, row.updated), now)),
            Err(gone) if gone.kind == ErrorKind::NotFound => Ok(Status::Stale),
            Err(other) => Err(other),
        }
    }

    async fn ended(&self, ask: &Ask) -> Result<bool> {
        let _turn = self.studio.collections.changing(&ask.record).await;
        let status = self.standing(ask).await?;
        if status == Status::Waiting {
            return Ok(false);
        }
        let decided = json!({"by":"system","name":"","at":self.journal.now_ms(),"why":""});
        let source = Source::actor("system");
        if ask.is_take() {
            self.close_take(ask, status, decided, source).await?;
        } else {
            self.close(ask, status, decided, source).await?;
        }
        Ok(true)
    }

    async fn waiting(&self) -> Result<Waiting> {
        let mut waiting = Waiting::default();
        for ask in self.found("status = ?1 AND kind IN ('cells','take')", "waiting".into()).await? {
            if ask.is_take() && self.engine.is_none() {
                continue;
            }
            if !self.ended(&ask).await? {
                waiting.asks.insert(ask.id.clone(), ask);
            }
        }
        waiting.index();
        Ok(waiting)
    }

    pub(crate) async fn settle_waiting(&self) -> Result<()> {
        self.waiting().await.map(|_| ())
    }

    /// One deadline across all projects. Unrelated record writes do no database work.
    pub async fn watch(self) -> Result<tokio::task::JoinHandle<()>> {
        let mut heard = self.journal.follow_every(self.journal.now(), TOPICS);
        let mut waiting = self.waiting().await?;
        Ok(tokio::spawn(async move {
            loop {
                let deadline = match waiting.next {
                    Some(at) => self.journal.clock().sleep_until(at),
                    None => Box::pin(std::future::pending()),
                };
                tokio::pin!(deadline);
                let event = loop {
                    tokio::select! {
                        () = &mut deadline => break None,
                        event = heard.next_or_behind() => match event {
                            Err(_) => return,
                            Ok(Some(event)) if !waiting.hears(&event) => continue,
                            Ok(event) => break event,
                        }
                    }
                };
                if let Err(error) = waiting.update(&self, event.as_deref()).await {
                    eprintln!("Could not check waiting asks: {error}");
                    // A failed read must not disarm the only deadline.
                    self.journal.clock().sleep(std::time::Duration::from_secs(1)).await;
                    waiting.next = Some(self.journal.now_ms());
                }
            }
        }))
    }
}
