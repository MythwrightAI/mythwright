//! An agent asked in a topic: named in a reply, by somebody
//! who may reply there, or talked with in the chain of replies it answered
//! in. It is given the topic as its context (title, where it stands, where
//! it is in its wiki and the pages under it by title, the summary, the body
//! and the chain it answers, `topics::context`), and
//! never a channel's history (a person's reply to what an agent said
//! asks it as naming it would, card 1169), and what it answers is said as a reply
//! under the one that asked it. Where it may, it is told it can ask for a
//! visual of the page (`topics::asked`), which comes back to that reply. A
//! library's document is a page as a topic is, and asks the same (cards 1244, 836).
//!
//! A turn of a topic is a turn as any message's is (`kind: message`), with
//! no channel: its conversation is the chain it is asked in
//! (`topic:<topic>:<the chain's top>`, remembered as one conversation for
//! each chain), and what it answers is the reply it was asked by
//! (`<topic>#<the number it was said at>`), which is what tells one asking
//! from the next however often the reply is heard. Only one that may read
//! the page, and whom whoever names it may ask, is asked (`not_asked_on`).

use behaviour::Labels;
use kernel::topics::TOPICS;
use kernel::{Event, Principal, PrincipalKind};
use serde_json::Value;
use topics::context::{About, May, Said, prompt};

use crate::together::Answer;
use crate::{Agents, Slot, TurnInfo, TurnRequest};

/// The topic a turn was asked in, and the reply it answers: from what it
/// answers (`<topic>#<number>`).
pub(crate) fn topic_of(turn: &TurnInfo) -> Option<(String, u64)> {
    if !turn.thread.starts_with("topic:") || turn.channel.is_some() {
        return None;
    }
    let (topic, seq) = turn.reply_to.as_deref()?.rsplit_once('#')?;
    Some((topic.to_string(), seq.parse().ok()?))
}

/// Whether an event is something said in a topic.
fn of_a_topic(event: &Event) -> bool {
    event.data.get("project").and_then(Value::as_str) == Some(kernel::place::FACTORY)
        && event.data.get("collection").and_then(Value::as_str) == Some(TOPICS)
}

/// The project and table an event says something was said in, where it is a project's: of a library's document,
/// if that table is a library.
fn of_a_project(event: &Event) -> Option<(&str, &str)> {
    let said = |key: &str| event.data.get(key).and_then(Value::as_str).filter(|one| !one.is_empty());
    let project = said("project").filter(|project| *project != kernel::place::FACTORY)?;
    Some((project, said("collection")?))
}

impl Agents {
    /// Decides which agents, if any, something said in a topic is for,
    /// and queues a turn for each.
    pub(crate) async fn topical(&self, event: &Event) {
        // A library's document is a page as a topic is, and what is said on it asks as a reply does (card 1244).
        if !of_a_topic(event) {
            let Some((project, table)) = of_a_project(event) else { return };
            match self.inner.studio.collections.get(project, table).await {
                Ok(table) if table.store == studio::Store::Documents => {}
                _ => return,
            }
        }
        let text = |key: &str| event.data.get(key).and_then(Value::as_str).unwrap_or_default().to_string();
        let (id, body, author) = (text("id"), text("body"), text("by"));
        let person = crate::projectheld::a_persons(&author);
        let collections = &self.inner.studio.collections;
        let Ok((_, record)) = collections.record(&id).await else { return };
        // Its replies as the topic's page reads them: those the keeper of
        // histories has written, and those said a moment ago that it has not
        // come to yet, which may be the chain this one answers.
        let keeper = topics::Topics::new(self.inner.journal.clone(), self.inner.studio.clone(), None);
        let read = keeper.read(&id, &Principal::system()).await.unwrap_or_default();
        // Those a person said: who is said by name, and a person may be called what an agent is.
        let mut persons: Vec<u64> = Vec::new();
        let mut replies: Vec<(u64, Option<u64>, String, String)> = read["replies"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|reply| {
                let seq = reply["seq"].as_u64().filter(|seq| *seq != event.seq)?;
                let text = |key: &str| reply[key].as_str().unwrap_or_default().to_string();
                if crate::projectheld::a_persons(&text("by")) {
                    persons.push(seq);
                }
                Some((seq, reply["parent"].as_u64(), text("who"), text("body")))
            })
            .collect();
        let parent = event.data.get("parent").and_then(Value::as_u64);
        replies.push((event.seq, parent, author.clone(), body.clone()));
        let tree: Vec<(u64, Option<u64>)> = replies.iter().map(|(seq, parent, ..)| (*seq, *parent)).collect();
        let saying = self.named_on_page(event, &record, (&id, &body, &author)).await;
        let chain = kernel::topics::chain(&tree, event.seq);
        let Ok(mut slots) = self.slots().await else { return };
        let up = |slot: &&Slot| slot.active && !slot.leaving && !slot.external();
        let named = studio::channels::mentions(&body);
        let said_by = |seq: u64, by: &str, slot: &Slot| {
            !persons.contains(&seq) && (by == slot.name || by == format!("agent:{}", slot.name))
        };
        let replied = parent.and_then(|parent| replies.iter().find(|reply| reply.0 == parent));
        // Named by somebody who is not shown it, an agent is a name nobody has (`crate::found`), but for one that did
        // something on the page already. What a behaviour's step says is looked up as whoever it runs as.
        let writer = match kernel::worded::through(&event.data) {
            Some(_) => event.source.actor.clone().unwrap_or_default(),
            None => author.clone(),
        };
        let spoke = read["replies"].as_array().into_iter().flatten().filter_map(|reply| reply["by"].as_str());
        let spoke: Vec<&str> = spoke.collect();
        let history = Default::default();
        let unshown = self.unshown_on((&id, &history), &slots, (&named, &writer), &spoke).await;
        slots.retain(|slot| !unshown.contains(&slot.name));
        let mut targets: Vec<&Slot> =
            slots.iter().filter(up).filter(|slot| named.contains(&slot.name)).collect();
        // One a person names that is not up to be asked is said so, and why (card 1245).
        if author.starts_with("user:") {
            self.named_not_up(&slots, &saying).await;
        }
        // A person's reply to what an agent said asks it as naming it would (card 1169).
        if let Some((seq, _, by, _)) = replied.filter(|_| author.starts_with("user:"))
            && let Some(slot) = slots.iter().filter(up).find(|slot| said_by(*seq, by, slot))
            && !targets.iter().any(|one| one.name == slot.name)
        {
            targets.push(slot);
        }
        // Named by nobody, a person is talking to the agent that spoke last
        // in the chain, as in a thread of a channel.
        if targets.is_empty() && author.starts_with("user:") {
            let spoke = chain.iter().rev().skip(1).find_map(|seq| {
                let by = &replies.iter().find(|reply| reply.0 == *seq)?.2;
                slots.iter().filter(up).find(|slot| said_by(*seq, by, slot))
            });
            targets.extend(spoke);
        }
        // What an agent says asks no agent: in a channel agents that answer
        // one another are held to so many turns an hour, which nothing
        // holds in a topic yet, and two that named each other would go on.
        if author.starts_with("agent:") {
            for slot in targets.iter().filter(|slot| named.contains(&slot.name)) {
                self.say_not_asked(&saying, slot, "what an agent says on a page asks no other agent").await;
            }
            return;
        }
        // A page is handed to an agent as what it is asked about only where it opens the page's place and may read
        // its table (a library may be kept private), and only by whoever opens all it opens (decision 0012, §3).
        // One named that is not asked is said so under what named it, once, as on a card: nobody asks into nothing.
        if let Ok((table, row)) = self.inner.studio.collections.record(&id).await {
            let mut kept = Vec::new();
            for slot in targets {
                match self.not_asked_on(slot, &author, &table, &row.data).await {
                    None => kept.push(slot),
                    Some(why) => {
                        if named.contains(&slot.name) {
                            let note = format!("{} was not asked: {}", slot.name, why.trim_end_matches('.'));
                            let _ = self.say_once(&id, event.seq, &Principal::system(), &note, true).await;
                        }
                        self.say_not_asked(&saying, slot, &why).await;
                    }
                }
            }
            targets = kept;
        }
        if targets.is_empty() {
            return;
        }
        // On words of an article read beside the page, it is given that article and the thread, not the page (card 1272).
        let on_article = self.on_article(event, &record);
        let about = keeper.about(&record).await;
        // What it may ask a visual of: the section the reply is on, made by an agent of the page's project, or of the
        // factory's where the page is of none.
        let heading = topics::asked::section_asked(&about.body, &read, &chain, event.data.get("anchor"));
        let project = keeper.visualised_in(&record).await;
        let visualise =
            topics::asked::visualise_told(&id, (&about.title, &heading), project.is_some(), |w, with| {
                self.told(w, project.as_deref(), with)
            });
        let said = |seq: &u64| {
            let (_, _, who, body) = replies.iter().find(|reply| reply.0 == *seq)?;
            // One that was deleted keeps its place and says nothing.
            (!body.is_empty()).then(|| Said { who: who.clone(), body: body.clone() })
        };
        let earlier: Vec<Said> = chain.iter().filter(|seq| **seq != event.seq).filter_map(said).collect();
        let who = event.source.actor.clone().unwrap_or(author);
        let newest = Said { who, body };
        let top = chain.first().copied().unwrap_or(event.seq);
        let reply_to = format!("{id}#{}", event.seq);
        for slot in targets {
            // Heard a second time (after a restart), it starts no second turn.
            if self.has_turn_for(&slot.name, &reply_to).await {
                continue;
            }
            // Offered only what it may run: what it is refused it would
            // try, and fill its answer with having been refused.
            let principal = self.principal_of(slot);
            let may = May { read: principal.can("records:read"), write: principal.can("records:write") };
            let asks = if may.read && may.write { visualise.clone() } else { String::new() };
            let about = About { asks, ..about.clone() };
            let request = TurnRequest {
                slot: slot.name.clone(),
                kind: "message".into(),
                thread: format!("topic:{id}:{top}"),
                prompt: match &on_article {
                    Some(article) => topics::onarticle::prompt(article, &earlier, &newest),
                    None => prompt(&about, &earlier, &newest, may),
                },
                channel: None,
                reply_to: Some(reply_to.clone()),
                options: Vec::new(),
                labels: Labels::from([("topic".to_string(), id.clone())]),
                cwd: None,
                hidden: Vec::new(),
                again: None,
                most: None,
                until: None,
                asking: None,
                asked_by: None,
                place: project.clone(),
                person,
            };
            if let Err(refused) = self.enqueue_named(request, &saying).await {
                self.say_not_asked(&saying, slot, &refused.message).await;
            }
        }
    }

    /// What is said of the agents a reply or comment on a page names (`crate::named`): a page of the factory's, or a
    /// library's document, held to where it is.
    async fn named_on_page(
        &self,
        event: &Event,
        record: &studio::Record,
        (id, body, author): (&str, &str, &str),
    ) -> crate::named::Named {
        let topic = record.project == kernel::place::FACTORY;
        let (project, workspace) = match kernel::topics::Place::of(&record.data) {
            _ if !topic => (Some(record.project.clone()), None),
            Some(kernel::topics::Place::Project(project)) => (Some(project), None),
            Some(kernel::topics::Place::Workspace(workspace)) => (None, Some(workspace)),
            None => (None, None),
        };
        let table = event.data.get("collection").and_then(Value::as_str).unwrap_or_default();
        // On words of an article read beside the page (card 1272), it came from the article, whose address the page
        // says (card 1289).
        let part = event.data.get("anchor").and_then(|anchor| anchor["part"].as_str());
        let article = part.filter(|part| kernel::onarticle::key_of_part(part).is_some()).map(|part| {
            let says = ["body", "summary"]
                .map(|field| record.data.get(field).and_then(Value::as_str).unwrap_or_default());
            kernel::onarticle::linked_as(says, part).unwrap_or_default()
        });
        crate::named::Named {
            by: author.to_string(),
            from: match (&article, topic) {
                (Some(_), _) => "article",
                (None, true) => "page",
                (None, false) => "document",
            },
            article,
            place: if topic {
                format!("page:{id}")
            } else {
                format!("record:{}/{table}/{id}", record.project)
            },
            at: format!("{id}#{}", event.seq),
            words: body.to_string(),
            said: event.seq,
            said_in: Some(record.project.clone()),
            project,
            workspace,
            takes: event.source.takes.clone(),
        }
    }

    /// Why `slot` is not asked on the page whose row is `data` of `table` by `asker`, where it is not: it may not
    /// read the page (its place is not one it opens, or its table is kept from it), or `asker` does not open all it
    /// opens. What the box a page is written in says of an agent as it is named, and what the page says of one named.
    pub(crate) async fn not_asked_on(
        &self,
        slot: &Slot,
        asker: &str,
        table: &studio::Collection,
        data: &serde_json::Map<String, Value>,
    ) -> Option<String> {
        if let Err(refused) = self.may_be_asked(slot, asker).await {
            return Some(refused.message);
        }
        let agent = self.principal_of(slot);
        // What it holds is not asked here: one that may not change records answers all the same, said for it by the
        // factory. Only where the page is, and whether its table is kept from it.
        if !agent.opens.row_opened(&table.project, &table.name, data) {
            return Some("it may not read this page, which is of a place it does not open".to_string());
        }
        table
            .open_to(&agent)
            .err()
            .map(|refused| format!("it may not read this page: {}", refused.message.trim_end_matches('.')))
    }

    /// Each agent the factory starts that may be named on the page `id`, and why one would not be asked there by
    /// `asker`, where it would not: what the box a page's comments are written in offers (card 1244). Only for
    /// whoever may read the page and the agents.
    pub async fn askable_on(
        &self,
        id: &str,
        asker: &Principal,
    ) -> kernel::Result<Vec<(String, Option<String>)>> {
        asker.require("agents:read")?;
        let (table, row) = self.inner.studio.collections.record(id).await?;
        table.may_read_row(id, &row.data, asker)?;
        let mut said = Vec::new();
        for slot in self.slots().await? {
            if slot.external()
                || !asker.opens.project_opened(slot.project.as_deref().unwrap_or(kernel::place::FACTORY))
            {
                continue;
            }
            let why = match (slot.active, slot.leaving) {
                (false, _) => Some("it is stopped".to_string()),
                (_, true) => Some("it is leaving, and takes no more".to_string()),
                _ => self.not_asked_on(&slot, &asker.actor(), &table, &row.data).await,
            };
            said.push((slot.name.clone(), why));
        }
        Ok(said)
    }

    /// Says a turn's answer in the topic it was asked in, as its agent,
    /// under the reply that asked it. The factory says it for the agent it
    /// started, on the leave of whoever asked it there, as an answer in a
    /// channel comes into the channel by being one: the agent is not asked
    /// whether it may change records, and is given nothing
    /// ([`studio::Records::answer`]). Where it could not answer, gave no
    /// answer, or its answer could not be said there, the factory says so
    /// there instead, so that whoever asked is never left with nothing.
    /// With `unless_said`, each is said only where it is not there already.
    pub(crate) async fn say_in_topic(&self, turn: &TurnInfo, answer: &Answer, unless_said: bool) {
        let Some((topic, parent)) = topic_of(turn) else { return };
        let began = self.inner.journal.now_ms();
        let name = &turn.slot;
        let note = match &answer.error {
            Some(message) => format!("{name} could not answer: {message}"),
            None if answer.reply.text.trim().is_empty() => format!("{name} gave no answer."),
            None => {
                let agent = match self.slot(name).await {
                    Ok(slot) => self.principal_of(&slot),
                    // Taken away since it answered: its answer is its all the same.
                    Err(_) => Principal {
                        kind: PrincipalKind::Agent,
                        id: name.clone(),
                        name: name.clone(),
                        scopes: Vec::new(),
                        key: None,
                        held_back: Vec::new(),
                        opens: kernel::Opens::nothing(),
                    },
                };
                match self.say_once(&topic, parent, &agent, &answer.reply.text, unless_said).await {
                    Ok(()) => return self.measured(name, began, true),
                    Err(why) => format!(
                        "{name} answered, and its answer could not be said here: {}",
                        why.message.trim_end_matches('.')
                    ),
                }
            }
        };
        let said = self.say_once(&topic, parent, &Principal::system(), &note, unless_said).await;
        // Where not even that could be said (the topic is gone), it is
        // counted as failed, which is all that is left to do.
        self.measured(name, began, said.is_ok());
    }

    /// Says `words` in `topic` under `parent`, as `by`: an agent's answer
    /// as the factory says one, anything else as `by` may say it. With
    /// `unless_said`, nothing where `by` said the same there already.
    async fn say_once(
        &self,
        topic: &str,
        parent: u64,
        by: &Principal,
        words: &str,
        unless_said: bool,
    ) -> kernel::Result<()> {
        if unless_said {
            let keeper = topics::Topics::new(self.inner.journal.clone(), self.inner.studio.clone(), None);
            let read = keeper.read(topic, &Principal::system()).await.unwrap_or_default();
            // What is said is kept trimmed, so it is found so.
            let there = read["replies"].as_array().into_iter().flatten().any(|reply| {
                // One whose words were removed since is said all the same.
                reply["by"].as_str() == Some(by.actor().as_str())
                    && (reply["body"].as_str().map(str::trim) == Some(words.trim())
                        || kernel::talked::removed(reply))
                    && reply["parent"].as_u64() == Some(parent)
            });
            if there {
                return Ok(());
            }
        }
        let records = &self.inner.studio.records;
        match by.kind {
            PrincipalKind::Agent => records.answer(topic, words, parent, by).await?,
            _ => records.reply(topic, words, Some(parent), by, None).await?,
        };
        Ok(())
    }

    /// Counts a turn's answer said in a topic, or what was said instead,
    /// and whether that could be said.
    fn measured(&self, slot: &str, began: i64, ok: bool) {
        let took = (self.inner.journal.now_ms() - began) as f64;
        self.inner.journal.measure("agent.topic.answer", &[("slot", slot)], took, ok);
    }
}
