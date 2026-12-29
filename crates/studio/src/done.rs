//! What the factory's bot did to records lately: the lines of records'
//! histories a behaviour's step wrote, which are the bot's doing
//! (`kernel::worded`), for whoever reads about the bot. Nothing is kept
//! for it: it is read from the histories as they are, and each line is
//! held to what its reader may read as that record's history is.

use kernel::{Principal, Result};
use serde::Serialize;
use serde_json::Value;

use crate::Collections;
use crate::history::{Line, as_called};

/// A line of a record's history that says what the bot did, with which
/// record it is of and where that is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Done {
    pub record: String,
    pub project: String,
    /// The table the record is of.
    pub collection: String,
    #[serde(flatten)]
    pub line: Line,
}

/// How many lines of a journal are read at a time, looking for those a
/// reader may read.
const PAGE: usize = 200;

/// The lines of a history a behaviour's step wrote, newest first.
const THROUGH: &str = "SELECT record, seq, ts, topic, actor, who, said, data FROM record_history \
                       WHERE instr(data, '\"through\"') > 0 AND coalesce(json_extract(data, '$.through'), '') <> '' \
                       ORDER BY ts DESC, seq DESC LIMIT ?1 OFFSET ?2";

impl Collections {
    /// What the bot did to records lately: the lines of every record's
    /// history a behaviour's step wrote, newest first and `most` at most,
    /// each worded as the bot is called now, and only of a record `by`
    /// may read the history of (`Collection::may_read`): a line of a
    /// table that is not there any more, or kept from them, is passed
    /// over. No index goes by who did a thing, so each journal's
    /// histories are looked through, a page at a time; it is asked only
    /// where somebody reads about the bot.
    pub async fn done_through(&self, by: &Principal, most: usize) -> Result<Vec<Done>> {
        let tables = self.list(None).await?;
        let mut done: Vec<Done> = Vec::new();
        for journal in self.factory().every_records() {
            let mut skip = 0;
            let mut found = 0;
            loop {
                let page: Vec<(String, Line)> = journal
                    .db()
                    .call(move |connection| {
                        connection
                            .prepare(THROUGH)?
                            .query_map((PAGE as i64, skip as i64), |row| {
                                let line = Line {
                                    seq: row.get::<_, i64>(1)? as u64,
                                    ts: row.get(2)?,
                                    topic: row.get(3)?,
                                    actor: row.get(4)?,
                                    who: row.get(5)?,
                                    said: row.get(6)?,
                                    data: serde_json::from_str(&row.get::<_, String>(7)?)
                                        .unwrap_or(Value::Null),
                                };
                                Ok((row.get(0)?, line))
                            })?
                            .collect()
                    })
                    .await?;
                let ended = page.len() < PAGE;
                skip += page.len();
                for (record, mut line) in page {
                    let Some(table) = tables.iter().find(|table| table.owns(&record)) else { continue };
                    if table.may_read(by).is_err() {
                        continue;
                    }
                    // Said as the bot is called in the table's project: its conductor there.
                    let bot = self.bot_in(&table.project);
                    (line.who, line.said) = as_called(&line.who, &line.said, &line.data, &bot);
                    let (project, collection) = (table.project.clone(), table.name.clone());
                    done.push(Done { record, project, collection, line });
                    found += 1;
                }
                if ended || found >= most {
                    break;
                }
            }
        }
        done.sort_by_key(|one| std::cmp::Reverse(one.line.ts));
        done.truncate(most);
        Ok(done)
    }
}

/// What the bot did to a card, by the lines of its history (`history`,
/// as `Collections::history` reads them): `moved` where a behaviour's step
/// moved it, `assigned` where one gave it to somebody (a board's rule
/// among them). A step that did what an agent decided is that agent's
/// doing, and not counted.
pub fn on_card(history: &[Line]) -> Vec<&'static str> {
    let bots = history.iter().filter(|line| {
        kernel::worded::through(&line.data).is_some() && kernel::worded::decided(&line.data).is_none()
    });
    let mut did = Vec::new();
    for line in bots {
        let changed = line.data.get("changed").and_then(Value::as_array);
        let assigned = line.topic == "board.item.updated"
            && changed.is_some_and(|names| names.iter().any(|name| name == "assignee"));
        for (mark, so) in [("moved", line.topic == "board.item.moved"), ("assigned", assigned)] {
            if so && !did.contains(&mark) {
                did.push(mark);
            }
        }
    }
    did
}

/// Whoever a line of a card's history is of: the agent or the person who
/// did it, with the name they had then, and nothing where it is the
/// factory's doing (a behaviour's step, the daemon), which is its bot's.
/// What an agent decided is the agent's; that one worked on the card is
/// said by its round, and is the agent's too. Who a commit is by is what
/// git says, which is no word of who anybody is.
fn doer(line: &Line) -> Option<(String, String)> {
    if let Some(agent) = kernel::worded::decided(&line.data) {
        return Some((format!("agent:{agent}"), agent.to_string()));
    }
    if let Some(agent) =
        line.data.get("agent").and_then(Value::as_str).filter(|_| WORKED.contains(&&*line.topic))
    {
        return Some((format!("agent:{agent}"), agent.to_string()));
    }
    let by = line.data.get("by").and_then(Value::as_str).filter(|_| line.topic == crate::records::COMMENTED);
    let actor = by
        .or(line.actor.as_deref())
        .filter(|_| by.is_some() || kernel::worded::through(&line.data).is_none());
    let actor = actor.filter(|actor| actor.starts_with("user:") || actor.starts_with("agent:"))?;
    Some((actor.to_string(), line.who.clone()))
}

/// The lines a card's round says of the agent that had it.
const WORKED: [&str; 3] = ["card.worked", "card.planned", "card.went_on"];

/// Who has had a part in a card, of the lines of its history: whoever
/// added it, and everybody who did any of the rest, each once, by their
/// name as they were last said; nothing for the factory's bot.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Parts {
    /// Who added it: nothing where its history does not say.
    pub author: Option<Option<String>>,
    /// Everybody in it, in the order they first did something.
    pub all: Vec<(Option<String>, String)>,
}

/// The agents a record's history says are on it, each an actor: one that did something with it, and with who put it
/// there, one a card was given to last or that was said to do something on its Members. Whoever reads the record reads
/// their names there, but a name somebody put there may be that of an agent they are not shown: what asks after it asks
/// whether whoever put it there was (`agents::seenon`, `talk::commented`).
///
/// An agent did something itself only where the journal says so of it, and no step said it. A line may say an agent's
/// name and be anybody's: a step says whose decision a move was (`decided`) or whose question it asks, and whoever may
/// say an event says which agent worked a card (`card.worked`). Such a line puts the agent there as whoever said it,
/// for a step whoever it runs as.
pub fn there(history: &[Line]) -> Vec<(String, Option<String>)> {
    let did = history.iter().filter_map(|line| {
        let (agent, _) = doer(line)?;
        let itself = line.actor.as_ref() == Some(&agent) && kernel::worded::through(&line.data).is_none();
        Some((agent, (!itself).then(|| line.actor.clone().unwrap_or_default())))
    });
    let gives = |line: &&Line| {
        line.data["changed"].as_array().is_some_and(|changed| changed.iter().any(|one| one == "assignee"))
    };
    let given = history.iter().rev().find(gives).map(|line| (line, "assignee"));
    let put = history.iter().map(|line| (line, "member")).chain(given).filter_map(|(line, key)| {
        Some((line.data[key].as_str()?.to_string(), Some(line.actor.clone().unwrap_or_default())))
    });
    // Each once, however many rounds say it: whoever asks looks up who put each there.
    let mut there: Vec<(String, Option<String>)> = Vec::new();
    for one in did.chain(put).filter(|(actor, _)| actor.starts_with("agent:")) {
        if !there.contains(&one) {
            there.push(one);
        }
    }
    there
}

/// Who has had a part in a card, as its history says.
pub fn parts(history: &[Line]) -> Parts {
    let mut parts = Parts::default();
    for line in history {
        let (actor, name) = doer(line).map_or((None, String::new()), |(actor, name)| (Some(actor), name));
        let given_back = line.data.get("restored").and_then(Value::as_bool) == Some(true);
        if parts.author.is_none() && line.topic == "board.item.created" && !given_back {
            parts.author = Some(actor.clone());
        }
        match parts.all.iter_mut().find(|(one, _)| *one == actor) {
            Some((_, was)) => *was = name,
            None => parts.all.push((actor, name)),
        }
    }
    parts
}
