//! Where turns are kept and what is known of them in memory: which turn of all a row is (`NTH`), how many each agent
//! was given (`Given`), the journals that hold each agent's turns and the count their numbers are given from
//! (`Filed`), and what every file holds of turns as agents are opened (`read`).

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicI64, Ordering};

use journal::{Journal, keeps};
use kernel::Result;
use rusqlite::Connection;

/// Which turn of all a row is, as the database is asked it: the number
/// it was given, and for one from before where it came in its file.
pub const NTH: &str = "coalesce(nth, rowid)";

/// How many turns each agent was given, and which was the last.
pub type Given = HashMap<String, (i64, i64)>;

/// What is known in memory of where turns are kept, and the count their
/// numbers are given from.
#[derive(Default)]
pub struct Filed {
    /// The number the last turn was given.
    pub nth: AtomicI64,
    /// For each agent, the journals whose files hold a turn of it.
    pub held: Mutex<HashMap<String, Vec<Journal>>>,
    /// The journal that keeps each turn this daemon queued or found in
    /// hand, until the turn has ended.
    pub at: Mutex<HashMap<String, Journal>>,
}

impl Filed {
    /// The next number, for a turn being queued. Asked in the write
    /// that queues it.
    pub fn next(&self) -> i64 {
        self.nth.fetch_add(1, Ordering::SeqCst) + 1
    }

    /// Says that `journal` holds a turn of `slot`.
    pub fn holds(&self, slot: &str, journal: &Journal) {
        let mut held = self.held.lock().expect("agents lock");
        let of = held.entry(slot.to_string()).or_default();
        if of.iter().all(|one| one.name() != journal.name()) {
            of.push(journal.clone());
        }
    }
}

/// What one file holds of turns: those left in hand, those waiting in an
/// agent's queue that a step asked for in a word of its own (which may
/// be let go of, `agents::letgo`), and for each agent
/// how many it was given there and which row is the newest, with the
/// number that row has. Read from the index of turns by agent and
/// status, an agent at a time: no turn is read but those in hand and
/// the newest of each agent. Asked for by status alone, the turns in
/// hand were found by reading every turn there ever was, which no index
/// begins with: twenty seconds of a start, on 1.6 GB of turns read from
/// the disk.
type Held = (Vec<InHand>, Vec<String>, Vec<(String, i64, i64)>);

/// A turn left in hand: its id, whose it is, and the channel kept to its
/// members that it is of, where it is of one (`agents::kept`).
pub type InHand = (String, String, Option<String>);

pub fn held(connection: &mut Connection) -> rusqlite::Result<Held> {
    let counted = connection
        .prepare("SELECT slot, COUNT(*), MAX(rowid) FROM turns GROUP BY slot")?
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
        .collect::<rusqlite::Result<Vec<(String, i64, i64)>>>()?;
    let mut in_hand = connection
        .prepare("SELECT id, kept FROM turns WHERE slot = ?1 AND status IN ('running', 'answered')")?;
    let mut queued = connection
        .prepare("SELECT id FROM turns WHERE slot = ?1 AND status = 'queued' AND asked_by IS NOT NULL")?;
    let (mut left, mut waiting, mut given) = (Vec::new(), Vec::new(), Vec::new());
    for (slot, count, newest) in counted {
        for found in in_hand.query_map([&slot], |row| Ok((row.get(0)?, row.get(1)?)))? {
            let (id, kept) = found?;
            left.push((id, slot.clone(), kept));
        }
        for found in queued.query_map([&slot], |row| row.get::<_, String>(0))? {
            waiting.push(found?);
        }
        let nth =
            connection.query_row(&format!("SELECT {NTH} FROM turns WHERE rowid = ?1"), [newest], |row| {
                row.get(0)
            })?;
        given.push((slot, count, nth));
    }
    Ok((left, waiting, given))
}

/// Counts again what was given to each agent whose name another had
/// before it, an agent that was taken away (`agents::removed`): only the
/// turns numbered above the last its name had when it was made are its
/// own. Such a name's turns are read for it, and no other's: there are
/// as many such names as agents that were taken away and made again.
pub async fn own(factory: &Journal, journals: &[Journal], given: &mut Given) -> Result<()> {
    let made_again: Vec<(String, i64)> = factory
        .db()
        .call(|connection| {
            let mut statement = connection.prepare("SELECT name, since FROM slots WHERE since > 0")?;
            let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
            rows.collect()
        })
        .await?;
    for (name, since) in made_again {
        let (mut all, mut last) = (0, 0);
        for journal in journals {
            let lookup = name.clone();
            let (count, newest): (i64, i64) = journal
                .db()
                .call(move |connection| {
                    connection.query_row(
                        &format!(
                            "SELECT COUNT(*), coalesce(MAX({NTH}), 0) FROM turns WHERE slot = ?1 AND {NTH} > ?2"
                        ),
                        rusqlite::params![lookup, since],
                        |row| Ok((row.get(0)?, row.get(1)?)),
                    )
                })
                .await?;
            (all, last) = (all + count, last.max(newest));
        }
        match all {
            0 => given.remove(&name),
            _ => given.insert(name, (all, last)),
        };
    }
    Ok(())
}

/// Every journal of `factory`'s that keeps turns, its own first.
pub fn every(factory: &Journal) -> Vec<Journal> {
    factory.every_keeping(keeps::TURNS)
}

/// Reads what every file holds of turns, as agents are opened: the
/// turns an earlier daemon left in hand (none of them asked for yet),
/// those it left waiting that a step asked for in a word of its own,
/// what each agent was given, and where turns are kept, with the count
/// set above every number there is.
pub async fn read(factory: &Journal) -> Result<(Vec<InHand>, Vec<String>, Given, Filed)> {
    let (mut left_in_hand, mut left_waiting) = (Vec::new(), Vec::new());
    let (mut given, filed) = (Given::new(), Filed::default());
    for journal in every(factory) {
        let (left, waiting, counted) = journal.db().call(held).await?;
        for one in left {
            filed.at.lock().expect("agents lock").insert(one.0.clone(), journal.clone());
            left_in_hand.push(one);
        }
        for id in waiting {
            filed.at.lock().expect("agents lock").insert(id.clone(), journal.clone());
            left_waiting.push(id);
        }
        for (slot, count, nth) in counted {
            filed.holds(&slot, &journal);
            filed.nth.fetch_max(nth, Ordering::SeqCst);
            let (all, last) = given.entry(slot).or_insert((0, 0));
            (*all, *last) = (*all + count, (*last).max(nth));
        }
    }
    own(factory, &every(factory), &mut given).await?;
    Ok((left_in_hand, left_waiting, given, filed))
}
