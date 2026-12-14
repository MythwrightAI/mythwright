//! Finding: what was typed read as what it asks, asked of the index,
//! ranked as the settings say, held to what whoever asks may read (a
//! page at a time, so that somebody who may read little still gets as
//! many as there are, up to the limit), and tried again with words near
//! those that found nothing. Who may read what is the factory's, asked
//! back of it ([`Reader`]); measuring each search is the factory's too.

use kernel::{Clock, Result};
use serde::Serialize;
use serde_json::{Value, json};

use crate::index::{Asking, Filters, Found, Index, Unread, Word};
use crate::query::{self, Query};
use crate::tuning::Tuning;
use crate::{Asked, Hit, MARK_END, MARK_START, near, ranked};

/// The most of the index's words looked at for one typed wrong.
const MOST_NEAR: usize = 20_000;
/// The most a search hands back.
pub const MOST: usize = 200;

/// What is asked of the search.
#[derive(Clone, Debug, Default)]
pub struct Seeking {
    /// What was typed, filters and all.
    pub text: String,
    /// Held to these kinds and projects beside what the text says.
    pub kinds: Vec<String>,
    pub projects: Vec<String>,
    /// The project being looked at, which counts for more.
    pub here: Option<String>,
    pub limit: usize,
    /// Whether words that find nothing are tried as words near them, where
    /// the settings say so: not where something else answered already.
    pub correct: bool,
}

/// What a search found.
#[derive(Clone, Debug, Serialize)]
pub struct Finding {
    pub hits: Vec<Hit>,
    /// What was searched instead of what was typed, where some of its
    /// words found nothing and were tried as words near them.
    pub instead: Option<String>,
    /// What was asked, as it was read.
    #[serde(skip)]
    pub query: Query,
}

/// Whoever asks, as finding is told it: which of what is found they may
/// be shown. Nobody asking is the daemon, which may be shown everything.
pub trait Reader: Send + Sync {
    /// Of `hits`, which may be shown, in their order. Each is shown as it
    /// is ranked, before what it says is read: its snippet is empty, and a
    /// document's link has no heading yet.
    fn readable<'a>(&'a self, hits: &'a [Hit]) -> Asked<'a, Vec<bool>>;
}

/// Searches `index` for what `seeking` asks, as `reader` may read it (as
/// the daemon, everything, where there is none), the best first, ranked as
/// `tuning` says at the time `clock` tells.
pub async fn find(
    index: &dyn Index,
    seeking: &Seeking,
    tuning: &Tuning,
    clock: &dyn Clock,
    reader: Option<&dyn Reader>,
) -> Result<Finding> {
    let mut query = query::read(&seeking.text);
    query.kinds.extend(seeking.kinds.iter().map(|kind| query::kind(kind)));
    query.projects.extend(seeking.projects.iter().cloned());
    let limit = seeking.limit.clamp(1, MOST);
    if !query.asks() {
        return Ok(Finding { hits: Vec::new(), instead: None, query });
    }
    let now = clock.now_ms();
    let here = seeking.here.as_deref();
    let paging = Paging { index, reader, limit, tuning, here, clock };
    let (mut hits, mut any) = paging.page(&asking(&query, tuning, now)).await?;
    let mut instead = None;
    if !any
        && seeking.correct
        && tuning.typos
        && !query.words.is_empty()
        && let Some(near) = corrected(index, &query, tuning).await?
    {
        (hits, any) = paging.page(&asking(&near, tuning, now)).await?;
        if any {
            instead = Some(near.said());
        }
    }
    Ok(Finding { hits, instead, query })
}

/// What `query` asks of an index, under `tuning`, where it is now `now`.
pub fn asking(query: &Query, tuning: &Tuning, now: i64) -> Asking {
    let last = query.words.len().saturating_sub(1);
    Asking {
        words: query
            .words
            .iter()
            .enumerate()
            .map(|(at, text)| Word { text: text.clone(), prefix: at == last && query.unfinished })
            .collect(),
        phrases: query.phrases.clone(),
        without: query.without.clone(),
        filters: Filters {
            kinds: query.kinds.clone(),
            projects: query.projects.clone(),
            by: query.by.clone(),
            labels: query.labels.clone(),
            after: query.after.map(|when| when.at(now)),
            before: query.before.map(|when| when.at(now)),
            fields: query.fields.clone(),
        },
        title: tuning.title,
        body: tuning.body,
        parts: tuning.parts(),
        parts_weight: tuning.parts,
        offset: 0,
        limit: 0,
    }
}

/// What a search is held to as the index is read a page at a time.
struct Paging<'a> {
    index: &'a dyn Index,
    reader: Option<&'a dyn Reader>,
    limit: usize,
    tuning: &'a Tuning,
    here: Option<&'a str>,
    clock: &'a dyn Clock,
}

impl Paging<'_> {
    /// As many as `limit` of what answers `asking` that the reader may
    /// read, a page of the index at a time and no further than `most_read`
    /// says; and whether the index found anything at all. Each page is
    /// ranked and held to the reader with nothing of what each says read,
    /// and only what is kept is read (card 1300).
    async fn page(&self, asking: &Asking) -> Result<(Vec<Hit>, bool)> {
        let (limit, tuning) = (self.limit, self.tuning);
        let most = tuning.most_read.max(limit);
        // The index's best, wider than the page: ranking here may lift one
        // up to 2.7 times (its kind, the project looked at, how lately it
        // changed) over one the index put higher, so a pool as narrow as the
        // page would lose what is to be on it (Q18's card is 74th of the
        // index's best without the project looked at, third with it). And
        // for a reader who may read most of it, one page.
        let pool = (limit * 4).clamp(50, 400);
        let (mut kept, mut any, mut offset): (Vec<Unread>, bool, usize) = (Vec::new(), false, 0);
        let now = self.clock.now_ms();
        while kept.len() < limit && offset < most {
            let mut asking = asking.clone();
            asking.offset = offset;
            asking.limit = pool.min(most - offset);
            let unread = self.index.rank(asking.clone()).await?;
            let count = unread.len();
            any |= count > 0;
            let mut ranked =
                ranked::ranked_by(unread, |one| &one.found, tuning, self.here, now).into_iter().map(placed);
            // The reader is asked of as many as are still wanted at a time,
            // the best first, not of the whole pool.
            while kept.len() < limit {
                let some: Vec<Unread> = ranked.by_ref().take(limit - kept.len()).collect();
                if some.is_empty() {
                    break;
                }
                let may = match self.reader {
                    Some(reader) => {
                        let hits: Vec<Hit> = some.iter().map(|one| one.found.hit.clone()).collect();
                        reader.readable(&hits).await?
                    }
                    None => vec![true; some.len()],
                };
                kept.extend(some.into_iter().zip(may).filter(|(_, may)| *may).map(|(one, _)| one));
            }
            if count < asking.limit {
                break;
            }
            offset += count;
        }
        let read = self.index.read(asking.clone(), kept).await?;
        Ok((read.into_iter().map(headed).collect(), any))
    }
}

/// `query` with each word that finds nothing put as the index's word
/// nearest it, where one is near enough: nothing where none was.
async fn corrected(index: &dyn Index, query: &Query, tuning: &Tuning) -> Result<Option<Query>> {
    let mut near = query.clone();
    let mut changed = false;
    let last = query.words.len().saturating_sub(1);
    for (at, word) in query.words.iter().enumerate() {
        let prefix = at == last && query.unfinished;
        let alone = Asking {
            words: vec![Word { text: word.clone(), prefix }],
            phrases: Vec::new(),
            without: Vec::new(),
            filters: Filters::default(),
            title: 1.0,
            body: 1.0,
            parts: false,
            parts_weight: 0.0,
            offset: 0,
            limit: 1,
        };
        if !index.rank(alone).await?.is_empty() {
            continue;
        }
        let edits = near::edits(word.chars().count(), tuning.one_edit_from, tuning.two_edits_from);
        let Some(first) = word.chars().next().filter(|_| edits > 0) else { continue };
        let held = index.words_from(first, MOST_NEAR).await?;
        if let Some(nearest) = near::nearest(word, prefix, &held, edits) {
            near.words[at] = nearest;
            // What it is tried as is a whole word.
            near.unfinished &= !prefix;
            changed = true;
        }
    }
    Ok(changed.then_some(near))
}

/// What the index ranked as a reader is shown it: where it is.
fn placed(mut one: Unread) -> Unread {
    let hit = &mut one.found.hit;
    hit.place = hit.link.get("where").and_then(Value::as_str).map(str::to_string);
    one
}

/// What the index read as it is handed on: of a document the heading
/// nearest what matched.
fn headed(found: Found) -> Hit {
    let Found { mut hit, text, .. } = found;
    if let Some(text) = text
        && let Some((line, heading)) = kernel::sought::heading_at(&text, &hit.snippet, (MARK_START, MARK_END))
    {
        hit.link["line"] = json!(line);
        hit.link["heading"] = json!(heading);
    }
    hit
}
