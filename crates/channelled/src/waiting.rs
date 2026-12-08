//! What waits for an external agent (`GET /api/agent/waiting`; card 1154, E2 of `docs/design/external-agents.md`):
//! the lines of its own box it has not read nor put away, grouped by where each was said or opens (a channel, a
//! card), the groups and the lines in them oldest first, each with what happened there since. `mw agent connect`
//! prints it as it connects, after the stream says it may have missed something and once it is back after the
//! daemon was lost; for each line told meanwhile it asks for that line alone (`?line=`).
//!
//! Nothing new is kept: the box is read as its owner is shown it (`Channels::inbox_of`, and `inbox_line` for one
//! line), so a line passed over there (of a channel it no longer reads, a card it may not read) is passed over here
//! the same way, whichever is asked. What is said beside each line is read now, as whoever asks may read it, and
//! never kept: for a line of something said, how many messages its thread has after it and who said the last; for a
//! card given, the card's column, whether it is still given to it, and `settled` where it is not or the card is in
//! its board's last column.
//!
//! It answers only an external agent asking with its own credential: a person, a key and an agent the factory
//! starts are refused in a sentence that says what they follow instead. It writes nothing.

use std::collections::HashMap;

use agents::Agents;
use kernel::{Error, ErrorKind, Principal, PrincipalKind, Result};
use serde::Serialize;
use serde_json::{Value, json};
use studio::Studio;
use talk::inbox::Kind;
use talk::inboxed::Shown;

/// A line that waits, with what is said beside it.
#[derive(Serialize)]
struct Waits {
    #[serde(flatten)]
    shown: Shown,
    /// Of a line of something said: what was said in its thread after it.
    #[serde(skip_serializing_if = "Option::is_none")]
    since: Option<Since>,
    /// Of a card given: the card as it is now.
    #[serde(skip_serializing_if = "Option::is_none")]
    card: Option<Card>,
    /// Of a card given: whether it was given to another since, or is in its board's last column.
    #[serde(skip_serializing_if = "Option::is_none")]
    settled: Option<bool>,
}

#[derive(Serialize)]
struct Since {
    /// How many messages its thread has after it.
    said: usize,
    /// Who said the last of them, and when.
    #[serde(skip_serializing_if = "Option::is_none")]
    last: Option<Last>,
}

#[derive(Serialize)]
struct Last {
    author: String,
    author_name: String,
    created: i64,
}

#[derive(Serialize)]
struct Card {
    title: String,
    column: String,
    /// Whether it is still given to whoever asks.
    given: bool,
}

/// The lines that wait in one place.
#[derive(Serialize)]
struct Place {
    place: String,
    /// What the place is called, for a heading.
    called: String,
    lines: Vec<Waits>,
}

/// Whether a line of the box, as its owner is shown it, waits for them: not read, not put away, and not of an
/// archived channel, where it waits for nobody. The one place what waits is chosen.
fn waits(shown: &Shown) -> bool {
    let line = &shown.line;
    let archived = shown.said.as_ref().is_some_and(|said| said.channel_archived);
    line.read.is_none() && line.away.is_none() && !archived
}

/// What waits for `who`: every line grouped by place, or with `line` that one line alone where it waits, and
/// nothing where it does not (read, put away, passed over, or somebody else's).
pub async fn waiting(studio: &Studio, agents: &Agents, who: &Principal, line: Option<&str>) -> Result<Value> {
    external(agents, who).await?;
    let mut said = Said::default();
    if let Some(id) = line {
        let shown = match studio.channels.inbox_line(who, id).await {
            Ok(shown) => Some(shown).filter(waits),
            Err(err) if err.kind == ErrorKind::NotFound => None,
            Err(err) => return Err(err),
        };
        let Some(shown) = shown else { return Ok(json!({ "line": null })) };
        let place = shown.line.place.clone();
        let line = said.beside(studio, who, shown).await?;
        let called = called(&line);
        return Ok(json!({ "line": line, "place": place, "called": called }));
    }
    let (lines, unread) = studio.channels.inbox_of(who, false).await?;
    // Listed the latest first; read here the oldest first, so that a place comes where its oldest line does.
    let lines: Vec<Shown> = lines.into_iter().rev().filter(waits).collect();
    let more = unread as usize > lines.len();
    let mut places: Vec<Place> = Vec::new();
    let mut at: HashMap<String, usize> = HashMap::new();
    for shown in lines {
        let place = shown.line.place.clone();
        let line = said.beside(studio, who, shown).await?;
        match at.get(&place) {
            Some(&index) => places[index].lines.push(line),
            None => {
                at.insert(place.clone(), places.len());
                places.push(Place { place, called: called(&line), lines: vec![line] });
            }
        }
    }
    Ok(json!({ "places": places, "more": more }))
}

/// Refuses whoever is not an external agent asking with its own credential.
async fn external(agents: &Agents, who: &Principal) -> Result<()> {
    let slot = match (&who.kind, &who.key) {
        (PrincipalKind::Agent, None) => agents.find(&who.id).await?,
        _ => None,
    };
    if slot.is_some_and(|slot| slot.external()) {
        return Ok(());
    }
    Err(Error::invalid(format!(
        "only an external agent is answered what waits for it, asking with its own credential: a person follows \
         their own inbox with `{cli} inbox --follow`, and an agent this factory starts is asked by its turns",
        cli = brand::CLI
    )))
}

/// What a place is called, from a line of it: a channel by its name or title, a card or another record by its id and
/// title (the same whichever kind of line comes first), and anything else by its id.
fn called(line: &Waits) -> String {
    let shown = &line.shown;
    if let Some(said) = &shown.said {
        return match (&said.channel_title, said.conversation) {
            (Some(subject), true) => format!("conversation `{subject}`"),
            (Some(title), false) => format!("`{title}`"),
            (None, _) => format!("#{}", said.channel_name),
        };
    }
    if let Some(card) = &line.card {
        return format!("{} · {}", shown.line.place, card.title);
    }
    if let Some(on) = &shown.on_record {
        return match &on.title {
            Some(title) => format!("{} · {title}", on.record),
            None => on.record.clone(),
        };
    }
    match shown.line.place.as_str() {
        "" => "the factory".to_string(),
        place => place.to_string(),
    }
}

/// What is read beside the lines, each board's columns once.
#[derive(Default)]
struct Said {
    columns: HashMap<String, Vec<String>>,
}

impl Said {
    /// `shown` with what happened where it was said since, as `who` may read it now.
    async fn beside(&mut self, studio: &Studio, who: &Principal, shown: Shown) -> Result<Waits> {
        let line = &shown.line;
        let (mut said_since, mut now, mut settled) = (None, None, None);
        match line.kind {
            Kind::Named | Kind::Message => {
                let message =
                    if line.kind == Kind::Named { Some(&line.about) } else { line.said_by.as_ref() };
                if let Some(message) = message {
                    said_since = since(studio, who, &line.place, message).await;
                }
            }
            // A card that is gone is passed over before this is asked; one that went since is said nothing of.
            Kind::Given => {
                if let Ok(card) = studio.board.get(&line.place).await {
                    if !self.columns.contains_key(&card.project) {
                        let columns = studio.board.columns(&card.project).await.unwrap_or_default();
                        self.columns.insert(card.project.clone(), columns);
                    }
                    let last = self.columns[&card.project].last().is_some_and(|last| *last == card.status);
                    let given = card.assignee.as_deref() == Some(who.actor().as_str());
                    settled = Some(!given || last);
                    now = Some(Card { title: card.title.clone(), column: card.status.clone(), given });
                }
            }
            _ => {}
        }
        Ok(Waits { shown, since: said_since, card: now, settled })
    }
}

/// What was said in the thread of `message`, of the channel `channel`, after it, as `who` may read it now: nothing
/// where it may not.
async fn since(studio: &Studio, who: &Principal, channel: &str, message: &str) -> Option<Since> {
    let channels = &studio.channels;
    let reader = channels.may_read(channel, who).await.ok()?;
    let thread = channels.thread(&reader, message).await.ok()?;
    let after = thread.iter().position(|one| one.id == message).map_or(&[][..], |at| &thread[at + 1..]);
    let last = after.last().map(|last| Last {
        author: last.author.clone(),
        author_name: last.author_name.clone(),
        created: last.created,
    });
    Some(Since { said: after.len(), last })
}
