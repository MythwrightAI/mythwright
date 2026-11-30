//! Whoever follows a board, a table, a library, a channel or a project is
//! told of what changes in it, and whoever is told hourly or daily is told
//! once the hour or the day is over ([`crate::following`]).
//!
//! **What changed** is heard here, from every journal, by what is said of
//! it (`kernel::following::thing_change`): a row added, changed, taken
//! away or said something on, a message, a project renamed or moved. A
//! change of nothing anybody follows costs no reading. Each that somebody
//! follows is told in one write, which keeps where this has heard to:
//! stopped anywhere, a change is told once. A page of a wiki is told by
//! whoever keeps its history, as it always was (`talk::followed`).
//!
//! **A digest** is due once the period its first change came in is over
//! (`kernel::following::due`): the next whole hour, or the next time of
//! day the follower said in the zone they keep (`people::clocked`; UTC
//! where they keep none). What keeps the time sleeps until the first that
//! is due, on the daemon's clock, and is woken as a change comes to wait;
//! nothing is looked for on a timer. Started again, whatever is due is
//! told then, once.
//!
//! **Who may.** A follower is told of a change only where they may hear
//! what was said of it, as the event stream would tell them, and read
//! what they follow, both as they hold things then: asked in the write
//! that tells.

//!
//! **What things are called** (a table, a page, a channel, a project),
//! whose a key's doing is and the zone a follower keeps are asked of the
//! factory beside its channels ([`Named`]), and who may hear what is
//! handed in ([`May`]). It came out of the daemon (`api`) when that crate
//! was at its ceiling; the daemon starts both for the life of the node.

use std::sync::Arc;

use journal::{Journal, Places};
use kernel::BoxFut;
use kernel::following::{Often, thing_change, worded};
use serde_json::Value;

use crate::Channels;
use crate::following::{Follow, May, Pended, Told};

/// Where what tells followers has heard to, in the factory's own journal.
const PLACE: (&str, &str) = ("following", "heard");
/// What is heard: what changes something that can be followed.
const HEARD: &str = "record.created,record.updated,record.removed,record.commented,channel.message,project.renamed,project.placed";

/// What telling followers asks of the factory beside its channels.
pub trait Named: Send + Sync {
    /// Which kind of table `name` of `project` is: `board`, `library` or
    /// `table`; nothing where there is none.
    fn table_kind<'a>(&'a self, project: &'a str, name: &'a str) -> BoxFut<'a, Option<&'static str>>;
    /// What the thing `kind` and `thing` name is called, as a line says it.
    fn title_of<'a>(&'a self, kind: &'a str, thing: &'a str) -> BoxFut<'a, String>;
    /// Whose doing what `from` did was where `from` is a key: its maker's,
    /// as an actor; nothing where it is anybody else.
    fn holder<'a>(&'a self, from: &'a str) -> BoxFut<'a, Option<String>>;
    /// The zone `who` keeps their day in, where they keep one.
    fn zone_of<'a>(&'a self, who: &'a str) -> BoxFut<'a, Option<String>>;
}

/// Tells whoever follows what changes, for the life of the node.
pub async fn tell(journal: Journal, channels: Channels, may: Arc<May>, factory: Arc<dyn Named>) {
    let kept = journal.kv_get(PLACE.0, PLACE.1).await.ok().flatten();
    let from = kept.and_then(|kept| Places::from_kept(&kept)).unwrap_or_else(|| journal.now());
    let mut heard = journal.follow_every(from, HEARD);
    let mut since = 0;
    while let Ok(event) = heard.next().await {
        let place = heard.places().kept();
        let follows = channels.follows();
        let change = thing_change(&event.topic, &event.data);
        let things: Vec<(&str, String)> = change
            .as_ref()
            .map(|change| {
                change.things.iter().filter(|(kind, thing)| follows.anybody(kind, thing)).cloned().collect()
            })
            .unwrap_or_default();
        let Some(change) = change.filter(|_| !things.is_empty()) else {
            // Where it has heard to is kept now and then besides.
            since += 1;
            if since >= 500 {
                let _ = journal.kv_set(PLACE.0, PLACE.1, &place).await;
                since = 0;
            }
            continue;
        };
        let kind = match &change.table {
            Some((project, name)) => factory.table_kind(project, name).await.unwrap_or("table"),
            None => "project",
        };
        let (noun, verb) = worded(kind, change.noun, change.verb);
        let mut named = Vec::new();
        for (thing_kind, thing) in things {
            let called = match thing_kind {
                "table" => factory.title_of(kind, &thing).await,
                other => factory.title_of(other, &thing).await,
            };
            named.push((thing_kind.to_string(), thing, called));
        }
        let record = ["id", "message"]
            .iter()
            .find_map(|key| event.data.get(*key).and_then(Value::as_str))
            .unwrap_or_default()
            .to_string();
        let from = event.source.actor.clone().unwrap_or_default();
        // Whose doing it was: a key's is its maker's, who is told nothing of it.
        let by = factory.holder(&from).await.unwrap_or_else(|| from.clone());
        let pended = Pended {
            seq: event.seq,
            record,
            noun: noun.to_string(),
            verb: verb.to_string(),
            topic: event.topic.clone(),
            takes: event.source.takes.clone(),
            from: from.clone(),
            at: event.ts,
        };
        let told = Told { things: named, pended, by, ts: event.ts };
        let _ = channels.tell_things(told, may.clone(), Some((PLACE.0, PLACE.1, place))).await;
        since = 0;
    }
}

/// The first moment after `ms` that is `at` (`HH:MM`) in `zone`, or in UTC
/// where that is no zone this machine knows.
fn daily(at: &str, zone: Option<&str>, ms: i64) -> Option<i64> {
    let read = zone
        .and_then(|zone| behaviour::at::read(&format!("{at} {zone}")).ok())
        .or_else(|| behaviour::at::read(&format!("{at} UTC")).ok())?;
    read.next_after(ms)
}

/// When `follow`'s digest of what waits since `first` is due.
async fn due(factory: &dyn Named, follow: &Follow, first: i64) -> Option<i64> {
    let zone = match follow.often {
        Often::Daily => factory.zone_of(&follow.who).await,
        _ => None,
    };
    kernel::following::due(follow.often, first, |ms| daily(&follow.at, zone.as_deref(), ms))
}

/// Tells each digest as it is due, for the life of the node.
pub async fn digests(journal: Journal, channels: Channels, may: Arc<May>, factory: Arc<dyn Named>) {
    let wakes = channels.follows().wakes();
    let clock = journal.clock().clone();
    loop {
        let woken = wakes.notified();
        tokio::pin!(woken);
        woken.as_mut().enable();
        let (mut next, mut again) = (None::<i64>, false);
        for (follow, first) in channels.waiting().await.unwrap_or_default() {
            let Some(at) = due(factory.as_ref(), &follow, first).await else { continue };
            if at <= clock.now_ms() {
                // What came after its period waits for the next, which is asked of again.
                let title = factory.title_of(&follow.kind, &follow.thing).await;
                again |= channels.digest(follow, at, title, may.clone()).await.is_ok();
            } else {
                next = Some(next.map_or(at, |next| next.min(at)));
            }
        }
        if again {
            continue;
        }
        match next {
            Some(at) => {
                tokio::select! {
                    () = clock.sleep_until(at) => {}
                    () = &mut woken => {}
                }
            }
            None => woken.await,
        }
    }
}
