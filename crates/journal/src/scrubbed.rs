//! Words taken out of a database written over where SQLite's own
//! overwriting (`secure_delete`, [`crate::db`]) leaves them.
//!
//! `secure_delete` writes zeros over a row deleted or made shorter, and
//! over a page let go of. It does not write over what a page keeps of a
//! row it no longer holds: as a table grows, a full page is rebuilt with
//! some of its rows moved to the page beside it, and the bytes those rows
//! had on it are left as they were, in its unused middle, between the
//! list of where its rows begin and where they now begin (`rebuildPage`
//! in SQLite's `btree.c`, as of 3.54). When the row is later cleared
//! where it is now, that old copy of it is still in the file. A removal
//! of words (`served::removed`) has these copies written over once it has
//! cleared every row that held them, and before it is owed no more.
//!
//! Only what no row uses is written: the middle of a page of a table or
//! an index, and the free blocks within it, and only on a page where it
//! holds a piece of the words. What a row holds stays, whoever said it.
//! A page is written through SQLite (`sqlite_dbpage`, built in by
//! `LIBSQLITE3_FLAGS` in `.cargo/config.toml`), in the transaction the
//! database's thread has open, so it is kept as any other write is.
//!
//! What a page is, is read from its first byte, which tells a page of a
//! table or an index from any other while no page number in the file
//! begins with one of those bytes: below [`MOST_PAGES`] pages (64 GB at
//! the pages a journal is made with now). A file with more, or kept with
//! pages that say where others are (`auto_vacuum`), is not written; that
//! is said in what it answers ([`Scrubbed::passed`]).

use std::collections::HashMap;

use kernel::Result;
use rusqlite::{Connection, OptionalExtension, params};

use crate::db::Db;

/// How many pages are read in one piece of work on the database's thread.
const PIECE: u32 = 2048;

/// The most pages a file may have to be written over: past it, a page
/// that is not a table's or an index's may begin with a byte that says it
/// is one (the first byte of the number of the page it leads to).
pub const MOST_PAGES: u32 = 1 << 25;

/// How long a piece of the words looked for is: a text this long or
/// longer is looked for by pieces this long, half of one apart, so that
/// any part of it at least one and a half of this long is found where it
/// was left; a shorter one is looked for whole.
const LOOKED_FOR: usize = 24;

/// What writing over came to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Scrubbed {
    /// How many pages were read.
    pub read: u64,
    /// How many were written over.
    pub written: u64,
    /// Whether the file was passed over: too big to be read so
    /// ([`MOST_PAGES`]), or kept with `auto_vacuum`.
    pub passed: bool,
}

/// Writes over every piece of `words` that `db` keeps where no row is, a
/// piece of the file at a time.
pub async fn scrub(db: &Db, words: &[String]) -> Result<Scrubbed> {
    let looked = Looked::for_words(words);
    let mut done = Scrubbed::default();
    if looked.is_empty() {
        return Ok(done);
    }
    let mut from = 1u32;
    loop {
        let asked = looked.clone();
        let (piece, count) = db.call(move |connection| piece(connection, from, &asked)).await?;
        done.read += piece.read;
        done.written += piece.written;
        if piece.passed {
            done.passed = true;
            return Ok(done);
        }
        from = from.saturating_add(PIECE);
        if from > count {
            return Ok(done);
        }
        // Each piece given its turn: nothing else waits behind the whole file.
        tokio::task::yield_now().await;
    }
}

/// Writes over every piece of `words` the pages of the table or index
/// `name` keep where no row is, in the work `connection` is doing: for the
/// write that forgets the last row that held them, since a page rebuilt
/// between [`scrub`] and that write may have kept a copy of it. Read by
/// what the database says each page is (`dbstat`), so it holds for a file
/// of any size. How many pages were written over.
pub fn scrub_table(connection: &Connection, name: &str, words: &[String]) -> rusqlite::Result<u64> {
    let looked = Looked::for_words(words);
    if looked.is_empty() {
        return Ok(0);
    }
    let pages: Vec<u32> = connection
        .prepare("SELECT pageno FROM dbstat WHERE name = ?1 AND pagetype IN ('internal', 'leaf')")?
        .query_map([name], |row| row.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    let usable = usable(connection)?;
    let mut written = 0;
    for page in pages {
        written += u64::from(over_page(connection, page, usable, &looked)?);
    }
    Ok(written)
}

/// The pieces of `words` looked for, each as it is said and as JSON says
/// it inside a string: those shorter than [`LOOKED_FOR`] whole, and the
/// rest by pieces of that length, found by a hash rolled along what is
/// read, so that a long text costs a page no more than a short one.
#[derive(Clone, Default)]
struct Looked {
    short: Vec<Vec<u8>>,
    long: HashMap<u64, Vec<Vec<u8>>>,
}

/// What the hash of a piece is rolled by.
const ROLLED: u64 = 1_099_511_628_211;

fn hashed(piece: &[u8]) -> u64 {
    piece.iter().fold(0u64, |hash, byte| hash.wrapping_mul(ROLLED).wrapping_add(u64::from(*byte)))
}

impl Looked {
    fn for_words(words: &[String]) -> Looked {
        let mut looked = Looked::default();
        for word in words.iter().filter(|word| !word.is_empty()) {
            let quoted = serde_json::to_string(word).unwrap_or_default();
            let inside = quoted.get(1..quoted.len().saturating_sub(1)).unwrap_or_default();
            for text in [word.as_bytes(), inside.as_bytes()] {
                if text.is_empty() {
                    continue;
                }
                if text.len() < LOOKED_FOR {
                    if !looked.short.iter().any(|short| short == text) {
                        looked.short.push(text.to_vec());
                    }
                    continue;
                }
                let mut at = 0;
                while at < text.len() {
                    let end = (at + LOOKED_FOR).min(text.len());
                    let piece = &text[end - LOOKED_FOR..end];
                    let same = looked.long.entry(hashed(piece)).or_default();
                    if !same.iter().any(|one| one == piece) {
                        same.push(piece.to_vec());
                    }
                    at += LOOKED_FOR / 2;
                }
            }
        }
        looked
    }

    fn is_empty(&self) -> bool {
        self.short.is_empty() && self.long.is_empty()
    }

    fn found_in(&self, bytes: &[u8]) -> bool {
        if bytes.iter().all(|byte| *byte == 0) {
            return false;
        }
        let short = self
            .short
            .iter()
            .any(|piece| bytes.len() >= piece.len() && bytes.windows(piece.len()).any(|at| at == piece));
        if short || self.long.is_empty() || bytes.len() < LOOKED_FOR {
            return short;
        }
        // The hash of the window ending at each byte, rolled on by taking the byte that leaves it out.
        let leaving = (1..LOOKED_FOR).fold(1u64, |power, _| power.wrapping_mul(ROLLED));
        let mut hash = hashed(&bytes[..LOOKED_FOR]);
        for end in LOOKED_FOR..=bytes.len() {
            if end > LOOKED_FOR {
                let gone = u64::from(bytes[end - LOOKED_FOR - 1]);
                hash = hash
                    .wrapping_sub(gone.wrapping_mul(leaving))
                    .wrapping_mul(ROLLED)
                    .wrapping_add(u64::from(bytes[end - 1]));
            }
            let window = &bytes[end - LOOKED_FOR..end];
            if self.long.get(&hash).is_some_and(|same| same.iter().any(|piece| piece == window)) {
                return true;
            }
        }
        false
    }
}

/// Whether the file keeps nothing but tables, indexes and free pages: no
/// pages that say where others are.
fn plain(connection: &Connection) -> rusqlite::Result<bool> {
    let vacuumed: i64 = connection.query_row("PRAGMA auto_vacuum", [], |row| row.get(0))?;
    Ok(vacuumed == 0)
}

/// One piece of [`scrub`]: the pages from `from`, and how many the file has.
fn piece(connection: &mut Connection, from: u32, looked: &Looked) -> rusqlite::Result<(Scrubbed, u32)> {
    let count: u32 = connection.query_row("PRAGMA page_count", [], |row| row.get(0))?;
    if count >= MOST_PAGES || !plain(connection)? {
        return Ok((Scrubbed { passed: true, ..Scrubbed::default() }, count));
    }
    let usable = usable(connection)?;
    let mut done = Scrubbed::default();
    for page in from..from.saturating_add(PIECE).min(count.saturating_add(1)) {
        done.read += 1;
        done.written += u64::from(over_page(connection, page, usable, looked)?);
    }
    Ok((done, count))
}

/// Writes over what page `page` keeps of `looked` where no row is:
/// whether it was written.
fn over_page(connection: &Connection, page: u32, usable: usize, looked: &Looked) -> rusqlite::Result<bool> {
    let read: Option<Vec<u8>> = connection
        .prepare_cached("SELECT data FROM sqlite_dbpage WHERE pgno = ?1")?
        .query_row([page], |row| row.get(0))
        .optional()?;
    let Some(mut data) = read else { return Ok(false) };
    if !over(&mut data, page == 1, usable, looked) {
        return Ok(false);
    }
    connection
        .prepare_cached("UPDATE sqlite_dbpage SET data = ?2 WHERE pgno = ?1")?
        .execute(params![page, data])?;
    Ok(true)
}

/// How much of each page is used: all of it but what is kept at its end
/// for an extension, which the first page says.
fn usable(connection: &Connection) -> rusqlite::Result<usize> {
    let first: Vec<u8> = connection
        .prepare_cached("SELECT data FROM sqlite_dbpage WHERE pgno = 1")?
        .query_row([], |row| row.get(0))?;
    Ok(first.len().saturating_sub(usize::from(first.get(20).copied().unwrap_or_default())))
}

/// Writes zeros over what `page` keeps where no row is, where that holds
/// a piece of `looked`: whether it did. A page that is not a table's or
/// an index's, or does not read as one, is left as it is.
fn over(page: &mut [u8], first: bool, usable: usize, looked: &Looked) -> bool {
    let head = if first { 100 } else { 0 };
    let Some(free) = unused(page, head, usable) else { return false };
    if !free.iter().any(|(from, to)| looked.found_in(&page[*from..*to])) {
        return false;
    }
    for (from, to) in free {
        page[from..to].fill(0);
    }
    true
}

/// The stretches of a page of a table or an index that no row uses: its
/// middle, and each free block but the four bytes that link it. Nothing
/// where it does not read as such a page.
fn unused(page: &[u8], head: usize, usable: usize) -> Option<Vec<(usize, usize)>> {
    let two = |at: usize| -> Option<usize> {
        Some(usize::from(u16::from_be_bytes([*page.get(at)?, *page.get(at + 1)?])))
    };
    let header = match page.get(head)? {
        0x02 | 0x05 => 12,
        0x0a | 0x0d => 8,
        _ => return None,
    };
    let cells = two(head + 3)?;
    let begins = match two(head + 5)? {
        0 => 65_536,
        at => at,
    };
    let listed = head + header + 2 * cells;
    if usable > page.len() || listed > begins || begins > usable {
        return None;
    }
    let mut free = vec![(listed, begins)];
    let mut block = two(head + 1)?;
    let mut past = begins;
    while block != 0 {
        let size = two(block + 2)?;
        // Free blocks come in order, apart, after where rows begin and inside the page: otherwise it is not read as one.
        if block < past || size < 4 || block + size > usable {
            return None;
        }
        free.push((block + 4, block + size));
        past = block + size;
        block = two(block)?;
    }
    Some(free)
}
