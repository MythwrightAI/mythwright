//! Finding as the factory does it: the engine asked ([`sifted::finding`],
//! offered here under the names it always had), held to what whoever asks
//! may read (each hit asked of the source it came from, and of the
//! projects they open), and each search said and measured.

use std::sync::Arc;

use kernel::{Principal, Result, Source as Said};
use serde_json::json;
pub use sifted::finding::*;

use crate::sources::Source;
use crate::{Asked, Hit, Search};

/// Whoever asks, as the engine is told it: what they may read is asked of
/// the search's sources.
struct Who<'a> {
    search: &'a Search,
    who: &'a Principal,
}

impl Reader for Who<'_> {
    fn readable<'a>(&'a self, hits: &'a [Hit]) -> Asked<'a, Vec<bool>> {
        Box::pin(self.search.readable(self.who, hits))
    }
}

impl Search {
    /// Searches what is written in things as `who` may read it (as the
    /// daemon, everything, where nobody is named), the best first.
    pub async fn find(&self, seeking: Seeking, who: Option<&Principal>) -> Result<Finding> {
        let started = std::time::Instant::now();
        let who_asks = who.map(|who| Who { search: self, who });
        let reader = who_asks.as_ref().map(|who| who as &dyn Reader);
        let (index, tuning) = (self.index(), self.tuning());
        let clock = self.journal().clock().as_ref();
        let finding = sifted::finding::find(index.as_ref(), &seeking, &tuning, clock, reader).await?;
        if !finding.query.asks() {
            return Ok(finding);
        }
        let took = started.elapsed().as_secs_f64() * 1000.0;
        let tried = if finding.instead.is_some() { "yes" } else { "no" };
        self.journal().measure("search.searched", &[("near", tried)], took, true);
        let query = &finding.query;
        self.journal().emit_ephemeral(
            "search.searched",
            Said::actor(who.map_or_else(|| "system".to_string(), Principal::actor)),
            json!({ "took_ms": took.round() as u64, "found": finding.hits.len(), "near": finding.instead.is_some(),
                    "words": query.words.len() + query.phrases.len() }),
        );
        Ok(finding)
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
}
