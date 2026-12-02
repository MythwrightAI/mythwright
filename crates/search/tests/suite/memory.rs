//! An index kept in memory, written here to show that another index drops
//! in where FTS5 is: it meets `search::Index` and nothing more, and the
//! same cases are run against it. It splits words as the search's query
//! does, finds a beginning of a word, a phrase as written and a part of
//! a word where it is asked to keep parts, and scores by how often each
//! word is said, what something is called counting as the asking says.
//! The studio's suite takes it in by this file's path.

use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex};

use search::index::{Asking, Entry, Found, Gone, Index, PARTS};
use search::{Asked, Hit};
use serde_json::Value;

#[derive(Default)]
pub struct Memory {
    entries: Mutex<BTreeMap<String, Entry>>,
    analysis: Mutex<Vec<String>>,
}

pub const NAME: &str = "memory";

impl Memory {
    pub fn made() -> Arc<dyn Index> {
        Arc::new(Memory::default())
    }

    pub fn making() -> search::index::Making {
        Arc::new(|_db| Box::pin(async { Ok(Memory::made()) }))
    }
}

fn words(text: &str) -> Vec<String> {
    search::query::words(&text.to_lowercase())
}

/// How often `word` is said among `said`, as a whole word or (`prefix`) a beginning.
fn said(word: &str, prefix: bool, said: &[String]) -> usize {
    let word = word.to_lowercase();
    said.iter().filter(|one| if prefix { one.starts_with(&word) } else { **one == word }).count()
}

fn holds(entry: &Entry, asking: &Asking) -> bool {
    let filters = &asking.filters;
    let lower = |all: &[String]| all.iter().map(|one| one.to_lowercase()).collect::<Vec<_>>();
    let field = |name: &str, value: &str| {
        let value = value.to_lowercase();
        let fits = |said: &Value| {
            let said = match said {
                Value::String(text) => text.to_lowercase(),
                other => other.to_string(),
            };
            match value.strip_suffix('*') {
                Some(begins) => said.starts_with(begins),
                None => said == value,
            }
        };
        match entry.fields.get(name) {
            Some(Value::Array(all)) => all.iter().any(fits),
            Some(one) => fits(one),
            None => false,
        }
    };
    (filters.kinds.is_empty() || filters.kinds.contains(&entry.kind))
        && (filters.projects.is_empty()
            || entry.project.as_ref().is_some_and(|one| filters.projects.contains(one)))
        && (filters.by.is_empty() || lower(&filters.by).iter().any(|by| entry.by.contains(by)))
        && lower(&filters.labels).iter().all(|label| entry.labels.contains(label))
        && filters.after.is_none_or(|after| entry.updated >= after)
        && filters.before.is_none_or(|before| entry.updated < before)
        && filters.fields.iter().all(|(name, value)| field(name, value))
}

impl Memory {
    fn score(&self, entry: &Entry, asking: &Asking, parts: bool) -> Option<f64> {
        let (title, body) = (words(&entry.title), words(&entry.body));
        let whole = format!("{}\n{}", entry.title, entry.body).to_lowercase();
        let mut score = 0.0;
        let mut by_parts = false;
        for word in &asking.words {
            let (in_title, in_body) =
                (said(&word.text, word.prefix, &title), said(&word.text, word.prefix, &body));
            if in_title + in_body > 0 {
                score += in_title as f64 * asking.title + in_body as f64 * asking.body;
            } else if parts && whole.contains(&word.text.to_lowercase()) {
                by_parts = true;
                score += asking.body;
            } else {
                return None;
            }
        }
        for phrase in &asking.phrases {
            let phrase = words(phrase).join(" ");
            if !words(&whole).join(" ").contains(&phrase) {
                return None;
            }
            score += asking.body;
        }
        let spaced = format!(" {} ", words(&whole).join(" "));
        if asking.without.iter().any(|out| spaced.contains(&format!(" {} ", words(out).join(" ")))) {
            return None;
        }
        if !asking.has_words() {
            return Some(1.0);
        }
        Some(if by_parts { score * asking.parts_weight } else { score })
    }
}

impl Index for Memory {
    fn name(&self) -> &'static str {
        NAME
    }

    fn put(&self, entries: Vec<Entry>) -> Asked<'_, ()> {
        let mut held = self.entries.lock().unwrap();
        for entry in entries {
            held.insert(entry.reference.clone(), entry);
        }
        Box::pin(async { Ok(()) })
    }

    fn take_out(&self, gone: Vec<Gone>) -> Asked<'_, ()> {
        let mut held = self.entries.lock().unwrap();
        for one in gone {
            match one {
                Gone::One(reference) => {
                    held.remove(&reference);
                }
                Gone::Under(prefix) => held.retain(|reference, _| !reference.starts_with(&prefix)),
            }
        }
        Box::pin(async { Ok(()) })
    }

    fn find(&self, asking: Asking) -> Asked<'_, Vec<Found>> {
        let parts = asking.parts && self.analysis.lock().unwrap().iter().any(|one| one == PARTS);
        let held = self.entries.lock().unwrap();
        let mut found: Vec<Found> = held
            .values()
            .filter(|entry| holds(entry, &asking))
            .filter_map(|entry| {
                let score = self.score(entry, &asking, parts)?;
                let mut asked: Vec<String> = asking.words.iter().map(|word| word.text.clone()).collect();
                asked.extend(asking.phrases.iter().cloned());
                Some(Found {
                    hit: Hit {
                        reference: entry.reference.clone(),
                        kind: entry.kind.clone(),
                        project: entry.project.clone(),
                        title: entry.title.clone(),
                        snippet: search::fts::passage(&entry.body, &asked),
                        place: None,
                        link: entry.link.clone(),
                    },
                    score,
                    updated: entry.updated,
                    text: (entry.kind == "document").then(|| entry.body.clone()),
                })
            })
            .collect();
        if asking.has_words() {
            found.sort_by(|one, other| other.score.total_cmp(&one.score));
        } else {
            found.sort_by_key(|one| std::cmp::Reverse(one.updated));
        }
        let page = found.into_iter().skip(asking.offset).take(asking.limit).collect();
        Box::pin(async { Ok(page) })
    }

    fn stamps(&self) -> Asked<'_, HashMap<String, String>> {
        let held = self.entries.lock().unwrap();
        let stamps = held.values().map(|entry| (entry.reference.clone(), entry.stamp.clone())).collect();
        Box::pin(async { Ok(stamps) })
    }

    fn count(&self) -> Asked<'_, usize> {
        let count = self.entries.lock().unwrap().len();
        Box::pin(async move { Ok(count) })
    }

    fn words_from(&self, first: char, most: usize) -> Asked<'_, Vec<(String, u64)>> {
        let first: String = first.to_lowercase().collect();
        let mut counted: BTreeMap<String, u64> = BTreeMap::new();
        for entry in self.entries.lock().unwrap().values() {
            let mut said = words(&format!("{} {}", entry.title, entry.body));
            said.sort();
            said.dedup();
            for word in said.into_iter().filter(|word| word.starts_with(&first)) {
                *counted.entry(word).or_default() += 1;
            }
        }
        let listed = counted.into_iter().take(most).collect();
        Box::pin(async { Ok(listed) })
    }

    fn analyse(&self, analysis: Vec<String>) -> Asked<'_, ()> {
        *self.analysis.lock().unwrap() = analysis;
        Box::pin(async { Ok(()) })
    }

    fn clear(&self) -> Asked<'_, ()> {
        self.entries.lock().unwrap().clear();
        Box::pin(async { Ok(()) })
    }
}
