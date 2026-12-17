//! What was said in channels as a source: each message, found under the
//! project its channel is of, by its channel and its author. Read by
//! whoever may read channels, and what was said in a channel kept to its
//! members by them alone.

use std::sync::Arc;

use kernel::{Event, Principal};
use serde_json::{Value, json};
use talk::{Channel, Channels, Message};

use crate::index::{Entry, Gone};
use crate::sources::{Changes, Pending, Source, by, text};
use crate::{Asked, Hit, Kept};

/// Why the index reads every channel: it is the daemon's own, handed to
/// nobody as it is, and what a search finds in it is held to what its
/// asker reads when it is answered ([`Source::readable`]).
const INDEXING: &str = "the search index is made from everything said, and answered by what its asker reads";
const HEARS: &[&str] =
    &["channel.message", "channel.removed", "channel.placed", "channel.renamed", "channel.created"];

/// What a message is known by: under its channel, so that everything said
/// in one goes with it.
fn reference(message: &Message) -> String {
    format!("msg:{}/{}", message.channel, message.id)
}

/// What a hit says of where it was said: an open channel by its name after its `#`, a kept one as it is called, and a
/// conversation by its subject with who it is with (card 1482: one read `#ch_…`, its id, which nobody calls it).
pub(crate) fn called(channel: &Channel) -> String {
    let title = channel.title.as_deref().filter(|title| !title.trim().is_empty());
    if channel.conversation {
        let names: Vec<&str> = channel.members.iter().map(|member| member.name.as_str()).collect();
        let subject = title.unwrap_or("A conversation");
        return if names.is_empty() {
            subject.to_string()
        } else {
            format!("{subject}, with {}", names.join(", "))
        };
    }
    match title {
        Some(title) if channel.kept => title.to_string(),
        _ => format!("#{}", channel.name),
    }
}

pub(crate) fn entry(message: &Message, channel_name: &str, called: &str, project: Option<String>) -> Entry {
    Entry {
        reference: reference(message),
        stamp: message.created.to_string(),
        kind: "message".into(),
        project,
        title: format!("{called} · {}", message.author_name),
        body: message.body.clone(),
        link: json!({ "channel": message.channel, "id": message.id }),
        by: by(&message.author, &message.author_name),
        fields: crate::fts::fields([("channel".into(), json!(channel_name))]),
        updated: message.created,
        ..Entry::default()
    }
}

pub(crate) struct Said {
    pub(crate) kept: Arc<Kept>,
}

impl Said {
    fn channels(&self) -> &Channels {
        &self.kept.channels
    }

    /// Everything said in `channel` (every channel where none), each
    /// with its channel's name and project as they are now.
    async fn said_in(&self, channel: Option<&str>) -> kernel::Result<Vec<Pending>> {
        let own = Channels::daemon(INDEXING);
        let known: std::collections::HashMap<String, (String, String, Option<String>)> = self
            .channels()
            .list(&own)
            .await?
            .into_iter()
            .map(|one| (one.id.clone(), (one.name.clone(), called(&one), one.project)))
            .collect();
        let channel = match channel {
            Some(channel) => match self.channels().get(&own, channel).await {
                Ok(found) => Some(found.id),
                Err(_) => return Ok(Vec::new()),
            },
            None => None,
        };
        let mut all = Vec::new();
        let mut after = 0;
        loop {
            let page = self.channels().all_messages(&own, after, 500).await?;
            let Some((last, _)) = page.last() else { break };
            after = *last;
            for (_, message) in &page {
                if channel.as_ref().is_some_and(|channel| *channel != message.channel) {
                    continue;
                }
                let (name, said, project) = known.get(&message.channel).cloned().unwrap_or_default();
                all.push(Pending::ready(entry(message, &name, &said, project)));
            }
        }
        Ok(all)
    }
}

impl Source for Said {
    fn name(&self) -> &'static str {
        "messages"
    }

    fn holds(&self, kind: &str) -> bool {
        kind == "message"
    }

    fn prefix(&self) -> &'static str {
        "msg:"
    }

    fn hears(&self) -> &'static [&'static str] {
        HEARS
    }

    fn everything(&self) -> Asked<'_, Vec<Pending>> {
        Box::pin(self.said_in(None))
    }

    fn heard<'a>(&'a self, event: &'a Event) -> Asked<'a, Changes> {
        Box::pin(async move {
            let channel = text(event, "channel");
            Ok(match event.topic.as_str() {
                "channel.message" => {
                    let own = Channels::daemon(INDEXING);
                    let Ok(message) = self.channels().message(&own, &text(event, "id")).await else {
                        return Ok(Changes::default());
                    };
                    let project = event.data["project"].as_str().map(str::to_string);
                    let name = text(event, "channel_name");
                    let said = match self.channels().get(&own, &message.channel).await {
                        Ok(channel) => called(&channel),
                        Err(_) => format!("#{name}"),
                    };
                    Changes::put(vec![Pending::ready(entry(&message, &name, &said, project))])
                }
                "channel.removed" => Changes::gone(vec![Gone::Under(format!("msg:{channel}/"))]),
                // Each thing said there is written again under the project the
                // channel is of now, or under what it is called now; given
                // back from the Trash, with everything said there.
                "channel.placed" | "channel.renamed" => Changes::put(self.said_in(Some(&channel)).await?),
                "channel.created" if event.data["restored"] == true => {
                    Changes::put(self.said_in(Some(&channel)).await?)
                }
                _ => Changes::default(),
            })
        })
    }

    fn readable<'a>(&'a self, who: &'a Principal, hits: &'a [Hit]) -> Asked<'a, Vec<bool>> {
        Box::pin(async move {
            if !who.can("channels:read") {
                return Ok(vec![false; hits.len()]);
            }
            let kept = self.channels().kept_from(Some(who)).await?;
            Ok(hits
                .iter()
                .map(|hit| {
                    !hit.link.get("channel").and_then(Value::as_str).is_some_and(|of| kept.contains(of))
                })
                .collect())
        })
    }
}
