//! Finding: what was typed read as what it asks, asked of the index,
//! ranked as the settings say, held to what whoever asks may read (a
//! page at a time, so that somebody who may read little still gets as
//! many as there are, up to the limit), tried again with words near
//! those that found nothing, and measured.

use std::sync::Arc;

use kernel::{Principal, Result, Source as Said};
use serde::Serialize;
use serde_json::{Value, json};

use crate::index::{Asking, Filters, Found, Word};
use crate::query::{self, Query};
use crate::sources::Source;
use crate::tuning::Tuning;
use crate::{Hit, MARK_END, MARK_START, Search, near, ranked};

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

impl Search {
    /// Searches what is written in things as `who` may read it (as the
    /// daemon, everything, where nobody is named), the best first.
    pub async fn find(&self, seeking: Seeking, who: Option<&Principal>) -> Result<Finding> {
        let started = std::time::Instant::now();
        let mut query = query::read(&seeking.text);
        query.kinds.extend(seeking.kinds.iter().map(|kind| query::kind(kind)));
        query.projects.extend(seeking.projects.iter().cloned());
        let limit = seeking.limit.clamp(1, MOST);
        if !query.asks() {
            return Ok(Finding { hits: Vec::new(), instead: None, query });
        }
        let tuning = self.tuning();
        let now = self.journal().now_ms();
        let here = seeking.here.as_deref();
        let (mut hits, mut any) =
            self.page(&self.asking(&query, &tuning, now), who, limit, &tuning, here).await?;
        let mut instead = None;
        if !any
            && seeking.correct
            && tuning.typos
            && !query.words.is_empty()
            && let Some(near) = self.corrected(&query, &tuning).await?
        {
            (hits, any) = self.page(&self.asking(&near, &tuning, now), who, limit, &tuning, here).await?;
            if any {
                instead = Some(near.said());
            }
        }
        let took = started.elapsed().as_secs_f64() * 1000.0;
        let tried = if instead.is_some() { "yes" } else { "no" };
        self.journal().measure("search.searched", &[("near", tried)], took, true);
        self.journal().emit_ephemeral(
            "search.searched",
            Said::actor(who.map_or_else(|| "system".to_string(), Principal::actor)),
            json!({ "took_ms": took.round() as u64, "found": hits.len(), "near": instead.is_some(),
                    "words": query.words.len() + query.phrases.len() }),
        );
        Ok(Finding { hits, instead, query })
    }

    /// Searches everything the index holds, as the daemon: `kind` and
    /// `project` narrow it where given.
    pub async fn query(
        &self,
        text: &str,
        kind: Option<&str>,
        project: Option<&str>,
        limit: usize,
    ) -> Result<Vec<Hit>> {
        let seeking = Seeking {
            text: text.to_string(),
            kinds: kind.map(str::to_string).into_iter().collect(),
            projects: project.map(str::to_string).into_iter().collect(),
            limit,
            correct: true,
            ..Seeking::default()
        };
        Ok(self.find(seeking, None).await?.hits)
    }

    fn asking(&self, query: &Query, tuning: &Tuning, now: i64) -> Asking {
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

    /// As many as `limit` of what answers `asking` that `who` may read, a
    /// page of the index at a time and no further than `most_read` says;
    /// and whether the index found anything at all.
    async fn page(
        &self,
        asking: &Asking,
        who: Option<&Principal>,
        limit: usize,
        tuning: &Tuning,
        here: Option<&str>,
    ) -> Result<(Vec<Hit>, bool)> {
        let index = self.index();
        let most = tuning.most_read.max(limit);
        // Enough to rank well, and for a reader who may read most of it, one page.
        let chunk = (limit * 4).clamp(50, 400);
        let (mut hits, mut any, mut offset) = (Vec::new(), false, 0);
        let now = self.journal().now_ms();
        while hits.len() < limit && offset < most {
            let mut asking = asking.clone();
            asking.offset = offset;
            asking.limit = chunk.min(most - offset);
            let found = index.find(asking.clone()).await?;
            let count = found.len();
            any |= count > 0;
            let ranked: Vec<Hit> =
                ranked::ranked(found, tuning, here, now).into_iter().map(finished).collect();
            let may = match who {
                Some(who) => self.readable(who, &ranked).await?,
                None => vec![true; ranked.len()],
            };
            hits.extend(
                ranked
                    .into_iter()
                    .zip(may)
                    .filter(|(_, may)| *may)
                    .map(|(hit, _)| hit)
                    .take(limit - hits.len()),
            );
            if count < asking.limit {
                break;
            }
            offset += count;
        }
        Ok((hits, any))
    }

    /// Of `hits`, which `who` may be shown, each asked of the source it came from.
    pub async fn readable(&self, who: &Principal, hits: &[Hit]) -> Result<Vec<bool>> {
        let sources = self.sources();
        let mut may = vec![false; hits.len()];
        let mut asked: Vec<(Arc<dyn Source>, Vec<usize>)> = Vec::new();
        for (at, hit) in hits.iter().enumerate() {
            // Its source is the one whose references it begins as.
            let Some(source) = sources.iter().find(|source| hit.reference.starts_with(source.prefix()))
            else {
                continue;
            };
            match asked.iter_mut().find(|(one, _)| Arc::ptr_eq(one, source)) {
                Some((_, ats)) => ats.push(at),
                None => asked.push((source.clone(), vec![at])),
            }
        }
        for (source, ats) in asked {
            let theirs: Vec<Hit> = ats.iter().map(|at| hits[*at].clone()).collect();
            for (at, reads) in ats.into_iter().zip(source.readable(who, &theirs).await?) {
                may[at] = reads;
            }
        }
        // Whatever a hit is, one of a project whoever asks does not open is not there for them (decision 0012, D2 to D5).
        for (at, hit) in hits.iter().enumerate() {
            if hit.project.as_deref().is_some_and(|project| !who.opens(project)) {
                may[at] = false;
            }
        }
        Ok(may)
    }

    /// `query` with each word that finds nothing put as the index's word
    /// nearest it, where one is near enough: nothing where none was.
    async fn corrected(&self, query: &Query, tuning: &Tuning) -> Result<Option<Query>> {
        let index = self.index();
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
            if !index.find(alone).await?.is_empty() {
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
}

/// What the index found as it is handed on: where it is, and of a
/// document the heading nearest what matched.
fn finished(found: Found) -> Hit {
    let Found { mut hit, text, .. } = found;
    if let Some(text) = text
        && let Some((line, heading)) = kernel::sought::heading_at(&text, &hit.snippet, (MARK_START, MARK_END))
    {
        hit.link["line"] = json!(line);
        hit.link["heading"] = json!(heading);
    }
    hit.place = hit.link.get("where").and_then(Value::as_str).map(str::to_string);
    hit
}
