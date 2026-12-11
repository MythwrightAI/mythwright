//! The engine driven alone: entries seeded into FTS5 on a connection of
//! its own, queries asked as the search box asks them, ranked with the
//! default settings and no reader, no daemon and no journal. A few queries
//! of the measuring set (card 1299): a beginning, a phrase, a word typed
//! wrong and a kind; each one's time is printed (`--nocapture`), the seed
//! of the search's budget.

use std::sync::Arc;
use std::time::Instant;

use kernel::ManualClock;
use serde_json::json;
use sifted::finding::{self, Finding, Seeking};
use sifted::held::Held;
use sifted::index::{Entry, Index};
use sifted::{Hit, Tuning};

const DAY: i64 = 86_400_000;
/// How many entries are seeded beside the few each query is about.
const FILLER: usize = 2_000;

/// Words the filler is made of: none begins `se` or holds `search`, so
/// what the queries find is what was planted for them, among many that
/// are not.
const WORDS: &[&str] = &[
    "alpha", "board", "card", "deploy", "merge", "review", "ticket", "build", "pipeline", "agent", "channel",
    "lunch", "budget", "invoice", "customer", "stock", "checkout", "page", "table", "record", "worker",
    "branch", "commit", "release", "train", "garden", "window", "letter", "number", "quiet", "rapid",
];
const KINDS: &[&str] = &["card", "document", "topic", "message", "file", "record"];

fn entry(reference: &str, kind: &str, project: &str, title: &str, body: &str, updated: i64) -> Entry {
    Entry {
        reference: reference.into(),
        stamp: "1".into(),
        kind: kind.into(),
        project: Some(project.into()),
        title: title.into(),
        body: body.into(),
        link: json!({ "id": reference }),
        updated,
        ..Entry::default()
    }
}

/// The same entries every run: filler of every kind, and those planted.
fn seeded(now: i64) -> Vec<Entry> {
    let word = |at: usize| WORDS[at % WORDS.len()];
    let mut all: Vec<Entry> = (0..FILLER)
        .map(|at| {
            let kind = KINDS[at % KINDS.len()];
            let title = format!("{} {} {}", word(at * 7), word(at * 3 + 1), word(at + 5));
            let body: Vec<&str> = (0..40).map(|one| word(at * 11 + one * 13)).collect();
            let project = ["alpha", "beta", "gamma"][at % 3];
            entry(
                &format!("{kind}:{project}/{at}"),
                kind,
                project,
                &title,
                &body.join(" "),
                now - (at as i64 % 90) * DAY,
            )
        })
        .collect();
    let at = now - 2 * DAY;
    all.extend([
        entry(
            "file:alpha/docs/search.md",
            "document",
            "alpha",
            "Search architecture",
            "# Search architecture\n\nHow it is kept.\n\n## The words index\n\nThe search index keeps every word.",
            at,
        ),
        entry(
            "file:alpha/docs/indexing.md",
            "document",
            "alpha",
            "Indexing notes",
            "The index is made again at start. A search asks it for words.",
            at,
        ),
        entry("item:alpha-7", "card", "alpha", "Search is slow on short prefixes", "Two letters take a second.", at),
        entry("msg:general/m9", "message", "alpha", "#general · Ada", "the search box feels sluggish today", at),
        entry("row:t1", "topic", "beta", "Search feels sluggish", "What the box waits for.", at),
        entry("file:beta/docs/research.md", "document", "beta", "Research budget", "What research costs.", at),
    ]);
    all
}

/// An index seeded with every entry, as the defaults split them, and how long that took.
async fn held(now: i64) -> (Arc<Held>, f64) {
    let started = Instant::now();
    let index = Held::memory().unwrap();
    index.analyse(Tuning::default().analysis).await.unwrap();
    index.put(seeded(now)).await.unwrap();
    (index, started.elapsed().as_secs_f64() * 1000.0)
}

/// What `text` finds, as the search box asks it (30 at most, words typed
/// wrong tried again), and how long it took in milliseconds.
async fn asked(index: &Held, clock: &ManualClock, text: &str) -> (Finding, f64) {
    let seeking = Seeking { text: text.into(), limit: 30, correct: true, ..Seeking::default() };
    let started = Instant::now();
    let finding = finding::find(index, &seeking, &Tuning::default(), clock, None).await.unwrap();
    (finding, started.elapsed().as_secs_f64() * 1000.0)
}

fn references(hits: &[Hit]) -> Vec<&str> {
    hits.iter().map(|hit| hit.reference.as_str()).collect()
}

#[tokio::test]
async fn the_engine_finds_ranks_and_corrects_with_seeded_entries_and_no_factory() {
    let clock = ManualClock::new();
    let (index, seeding) = held(kernel::Clock::now_ms(&clock)).await;
    assert_eq!(index.count().await.unwrap(), FILLER + 6);
    let mut took: Vec<(&str, f64)> = vec![("(seeding)", seeding)];

    // A beginning of two letters: what is called by a word it begins comes first.
    let (se, ms) = asked(&index, &clock, "se").await;
    took.push(("se", ms));
    assert!(se.hits[0].title.starts_with("Search"), "{:?}", references(&se.hits));
    assert_eq!(se.hits.len(), 5, "every one that says a word beginning so: {:?}", references(&se.hits));

    // Three letters are looked for among parts of words too: `research`
    // is found, after every one called by a word that begins so.
    let (sea, ms) = asked(&index, &clock, "sea").await;
    took.push(("sea", ms));
    let found = references(&sea.hits);
    let research =
        found.iter().position(|one| *one == "file:beta/docs/research.md").expect("found by a part");
    let called = sea.hits.iter().filter(|hit| hit.title.starts_with("Search")).count();
    assert_eq!(called, 3);
    assert!(research >= called, "{found:?}");

    // A phrase, as written: not where its words are apart.
    let (phrase, ms) = asked(&index, &clock, "\"search index\"").await;
    took.push(("\"search index\"", ms));
    assert_eq!(references(&phrase.hits), ["file:alpha/docs/search.md"]);
    assert_eq!(phrase.hits[0].link["heading"], "The words index", "the heading over what matched");

    // A word typed wrong is tried as the index's nearest, and says so.
    let (typo, ms) = asked(&index, &clock, "serach").await;
    took.push(("serach", ms));
    let (search, ms) = asked(&index, &clock, "search ").await;
    took.push(("search ", ms));
    assert_eq!(typo.instead.as_deref(), Some("search"));
    assert_eq!(references(&typo.hits), references(&search.hits));
    let called: Vec<bool> = search.hits.iter().map(|hit| hit.title.starts_with("Search")).collect();
    assert_eq!(
        called[..4],
        [true, true, true, false],
        "called by it before saying it: {:?}",
        references(&search.hits)
    );

    // Held to a kind.
    let (cards, ms) = asked(&index, &clock, "kind:card search").await;
    took.push(("kind:card search", ms));
    assert_eq!(references(&cards.hits), ["item:alpha-7"]);
    let (documents, ms) = asked(&index, &clock, "kind:document search").await;
    took.push(("kind:document search", ms));
    assert_eq!(
        references(&documents.hits),
        ["file:alpha/docs/search.md", "file:alpha/docs/indexing.md", "file:beta/docs/research.md"],
        "by its word, then by a part of one"
    );

    // A filler word every kind says, for a page of 30 out of many.
    let (many, ms) = asked(&index, &clock, "budget").await;
    took.push(("budget", ms));
    assert_eq!(many.hits.len(), 30);

    for (text, ms) in &took {
        eprintln!("sifting {text:<24} {ms:>8.2} ms");
    }
}
