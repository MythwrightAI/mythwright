//! The engine driven alone with a factory's worth of seeded entries
//! (`corpus`), no daemon and no journal: the measuring set of card 1299,
//! twenty queries in six groups and two asked again by a reader who may
//! read less, each held to what it is to find first. Every later change
//! to search is judged by it: a change that moves what a query finds first
//! changes this file, and says why.
//!
//! What each query takes is measured by `timed` (`cargo xtask search-costs`),
//! on this same set; here only what each finds is held, in every gate.

use std::sync::Arc;

use kernel::ManualClock;
use sifted::finding::{self, Seeking};
use sifted::held::Held;
use sifted::index::Index;
use sifted::{Asked as Answered, Hit, Reader, Tuning};

use crate::corpus::{self, Factory, HERE, PRIVATE, UNOPENED, golden};

/// What the search box asks for at most.
pub const LIMIT: usize = 30;

/// One query of the set.
pub struct Query {
    pub id: &'static str,
    /// `short`, `words`, `parts`, `kinds`, `named`, `typos`, or `restricted`
    /// for one asked again by the reader who may read less.
    pub group: &'static str,
    pub text: &'static str,
    /// The project being looked at.
    pub here: Option<&'static str>,
    /// What it finds first; nothing where it is to find nothing.
    pub top: Option<&'static str>,
    /// Whether that is what it found first when the set was written,
    /// rather than what was planted for it: held all the same, so that a
    /// change to it is seen and said.
    pub today: bool,
    /// What was planted for it, and how far down it may be at most.
    pub planted: Option<(&'static str, usize)>,
}

/// A query that finds first what was planted for it.
const fn query(id: &'static str, group: &'static str, text: &'static str, top: &'static str) -> Query {
    Query { id, group, text, here: None, top: Some(top), today: false, planted: Some((top, 1)) }
}

/// A query whose first is what it found when the set was written; what was
/// planted for it, where anything was, no further down than `most`.
const fn today(
    id: &'static str,
    group: &'static str,
    text: &'static str,
    top: &'static str,
    planted: Option<(&'static str, usize)>,
) -> Query {
    Query { id, group, text, here: None, top: Some(top), today: true, planted }
}

/// The set, as the analyst wrote it (#codebase-review, 2026-12-10).
pub const SET: &[Query] = &[
    // Short beginnings, a letter to three, and three letters finished.
    today("Q1", "short", "a", "row:topic-199/r755", None),
    today("Q2", "short", "se", "row:topic-182/r938", Some((golden::TOPIC_REPLY, 12))),
    today("Q3", "short", "sea", "row:topic-248/r552", Some((golden::TOPIC_REPLY, 3))),
    query("Q4", "short", "sea ", golden::SEA),
    // The words index: a word said everywhere, two, a phrase, a word left out, a rare one.
    query("Q5", "words", "search", golden::TOPIC_REPLY),
    today("Q6", "words", "search index", "row:topic-17/r797", Some((golden::INDEX, 19))),
    query("Q7", "words", "\"search index\"", golden::INDEX),
    query("Q8", "words", "search -trigram", golden::TOPIC_REPLY),
    query("Q9", "words", "rareidentifier99", golden::RARE_CARD),
    // Parts of words, and words with no spaces between them.
    today("Q10", "parts", "arch", "row:topic-359/r13", None),
    query("Q11", "parts", "5vocab", golden::VOCAB),
    query("Q12", "parts", "検索", golden::CJK),
    // Each kind, and the project being looked at with a label and a time.
    query("Q13", "kinds", "kind:document search", golden::INDEX),
    query("Q14", "kinds", "kind:topic search", golden::TOPIC_REPLY),
    query("Q15", "kinds", "kind:file search", golden::FILE),
    query("Q16", "kinds", "kind:card search", golden::CARD),
    query("Q17", "kinds", "kind:message search", golden::PRIVATE_MESSAGE),
    Query {
        here: Some(HERE),
        ..today("Q18", "kinds", "search label:urgent after:7d", "item:atlas-756", Some((golden::URGENT, 30)))
    },
    // By name, as the search's route asks: what is called so, then what says it.
    query("Q19", "named", "shop", "project:shop"),
    // A word typed wrong, and one nothing says.
    query("Q20", "typos", "serach", golden::TOPIC_REPLY),
    Query { top: None, planted: None, ..query("Q20z", "typos", "zzxqwkj", "") },
    // Asked again by a reader who opens neither quarry nor meadow and is not in #leads.
    query("Q5r", "restricted", "search", golden::TOPIC_REPLY),
    query("Q17r", "restricted", "kind:message search", golden::MESSAGE),
];

/// A reader who opens neither of two projects and is not in the private channel.
pub struct Restricted;

impl Reader for Restricted {
    fn readable<'a>(&'a self, hits: &'a [Hit]) -> Answered<'a, Vec<bool>> {
        let may = hits
            .iter()
            .map(|hit| {
                !hit.project.as_deref().is_some_and(|project| UNOPENED.contains(&project))
                    && !hit.reference.starts_with(&format!("msg:{PRIVATE}/"))
            })
            .collect();
        Box::pin(std::future::ready(Ok(may)))
    }
}

/// An index of `factory`'s entries, split as the defaults split them, on `held`.
pub async fn seeded(held: Arc<Held>, factory: &Factory) -> Arc<Held> {
    held.analyse(Tuning::default().analysis).await.unwrap();
    for some in factory.entries.chunks(500) {
        held.put(some.to_vec()).await.unwrap();
    }
    held
}

/// What a query finds, as the search's route asks it: what is called so
/// first where a word is typed and no kind is asked (a third of the page at
/// most), then what the index finds for the rest, words typed wrong tried
/// again only where nothing was called so.
pub async fn ask(
    index: &dyn Index,
    factory: &Factory,
    clock: &ManualClock,
    query: &Query,
) -> (Vec<Hit>, Option<String>) {
    let mut hits = Vec::new();
    if query.group == "named" {
        let read = sifted::query::read(query.text);
        hits = sifted::named::found(&read.words.join(" "), factory.named.clone(), LIMIT.div_ceil(3));
    }
    let seeking = Seeking {
        text: query.text.into(),
        here: query.here.map(str::to_string),
        limit: LIMIT - hits.len(),
        correct: hits.is_empty(),
        ..Seeking::default()
    };
    let reader = (query.group == "restricted").then_some(&Restricted as &dyn Reader);
    let finding = finding::find(index, &seeking, &Tuning::default(), clock, reader).await.unwrap();
    hits.extend(finding.hits);
    (hits, finding.instead)
}

pub fn references(hits: &[Hit]) -> Vec<&str> {
    hits.iter().map(|hit| hit.reference.as_str()).collect()
}

/// Where `reference` is among `hits`, from 1.
fn rank(hits: &[Hit], reference: &str) -> Option<usize> {
    hits.iter().position(|hit| hit.reference == reference).map(|at| at + 1)
}

/// Each query of the set finds first what it is to, and nothing where it
/// is to find nothing. Problems, a sentence each.
pub async fn tops(index: &dyn Index, factory: &Factory, clock: &ManualClock) -> Vec<String> {
    let mut problems = Vec::new();
    for query in SET {
        let (hits, _) = ask(index, factory, clock, query).await;
        let first = hits.first().map(|hit| hit.reference.as_str());
        if let Some((planted, most)) = query.planted {
            let at = rank(&hits, planted);
            if at.is_none_or(|at| at > most) {
                problems.push(format!(
                    "{} `{}` found {planted}, planted for it, at {at:?} where it is to be at {most} at most: {:?}",
                    query.id,
                    query.text,
                    references(&hits[..hits.len().min(5)])
                ));
            }
        }
        if first != query.top {
            problems.push(format!(
                "{} `{}` found first {first:?} where it is to find {:?}{}: {:?}",
                query.id,
                query.text,
                query.top,
                if query.today { " (what it found when the set was written)" } else { "" },
                references(&hits[..hits.len().min(5)])
            ));
        }
    }
    problems
}

#[tokio::test]
async fn each_query_of_the_measuring_set_finds_first_what_it_is_to() {
    let clock = ManualClock::new();
    let factory = corpus::factory(kernel::Clock::now_ms(&clock));
    let index = seeded(Held::memory().unwrap(), &factory).await;
    assert_eq!(index.count().await.unwrap(), factory.entries.len());
    assert!(factory.entries.len() > 7_000, "a factory's worth: {}", factory.entries.len());
    let problems = tops(index.as_ref(), &factory, &clock).await;
    assert!(problems.is_empty(), "{}", problems.join("\n"));

    let asked = |id: &str| SET.iter().find(|query| query.id == id).unwrap();
    let by_id = |id: &'static str| ask(index.as_ref(), &factory, &clock, asked(id));

    // A letter, and two: a whole page from a beginning that many words have.
    assert_eq!(by_id("Q1").await.0.len(), LIMIT);
    assert_eq!(by_id("Q2").await.0.len(), LIMIT);
    // Found by a part of a word: something marked where a word does not begin.
    let by_part = |hit: &Hit| {
        hit.snippet.char_indices().any(|(at, c)| {
            c == sifted::MARK_START && hit.snippet[..at].chars().last().is_some_and(char::is_alphanumeric)
        })
    };
    // Three letters are looked for among parts of words too, but where the
    // words index fills the page, what only a part of a word says is
    // weighed below every one of it: none is on the page.
    let (sea, _) = by_id("Q3").await;
    assert!(!sea.iter().any(by_part), "{:?}", references(&sea));
    // A phrase, as written: never where its words are apart.
    let (phrase, _) = by_id("Q7").await;
    assert_eq!(rank(&phrase, golden::APART), None, "{:?}", references(&phrase));
    let documents = query("Q6", "words", "kind:document search index", "");
    let (apart, _) = ask(index.as_ref(), &factory, &clock, &documents).await;
    assert!(rank(&apart, golden::APART).is_some(), "both words, apart: {:?}", references(&apart));
    // A word left out leaves out what says it.
    let (without, _) = by_id("Q8").await;
    assert_eq!(rank(&without, golden::TRIGRAM), None, "{:?}", references(&without));
    // A word said twice in the whole factory.
    let (rare, _) = by_id("Q9").await;
    assert_eq!(references(&rare), [golden::RARE_CARD, golden::RARE_FILE]);
    // A beginning the words index has a page of, asked of parts of words
    // too: what only a part says (`search`, `research`) is weighed below
    // every one of it, so none is on the page. Asking parts only where the
    // words find too little (card 1302) leaves this page as it is.
    let (arch, _) = by_id("Q10").await;
    assert_eq!(arch.len(), LIMIT);
    assert!(!arch.iter().any(by_part), "{:?}", references(&arch));
    // A part of a word the words index has nothing for is found by its parts.
    let (part, _) = by_id("Q11").await;
    assert_eq!(references(&part), [golden::VOCAB]);
    assert!(by_part(&part[0]), "{}", part[0].snippet);
    // Words with no spaces between them, a document and a message.
    let (cjk, _) = by_id("Q12").await;
    assert_eq!(rank(&cjk, golden::CJK_MESSAGE), Some(2), "{:?}", references(&cjk));
    // A document is opened at the heading over what matched.
    let (documents, _) = by_id("Q13").await;
    assert_eq!(rank(&documents, golden::SEARCH), Some(2), "{:?}", references(&documents));
    let at = |hit: &Hit| (hit.link["line"].clone(), hit.link["heading"].clone());
    assert_eq!(at(&documents[0]), (1.into(), "The search index".into()), "{}", documents[0].link);
    assert_eq!(at(&documents[1]), (5.into(), "How a search is asked".into()), "{}", documents[1].link);
    assert!(documents.iter().all(|hit| hit.kind == "document"));
    // What was said on a topic is found as itself, and the topic beside it.
    let (topics, _) = by_id("Q14").await;
    assert!(rank(&topics, golden::TOPIC).is_some_and(|at| at <= 10), "{:?}", references(&topics));
    let (files, _) = by_id("Q15").await;
    assert!(files.iter().all(|hit| hit.kind == "file"));
    // A card far down by its words is on the page by the project looked at.
    let (urgent, _) = by_id("Q18").await;
    assert!(urgent.iter().all(|hit| hit.kind == "card"), "{:?}", references(&urgent));
    // Without it, it is well past the page: a pool of the index's best
    // twice the page (60) would never have it to rank; three times would.
    let seeking = Seeking { text: "search label:urgent after:7d".into(), limit: 200, ..Seeking::default() };
    let elsewhere = finding::find(index.as_ref(), &seeking, &Tuning::default(), &clock, None).await.unwrap();
    let far = rank(&elsewhere.hits, golden::URGENT);
    assert_eq!((far, elsewhere.hits.len()), (Some(74), 118), "74th of 118, where it is third with it");
    // By name: the project, then its channel, then whatever else is called
    // so, a third of the page at most; then what says it.
    let (named, _) = by_id("Q19").await;
    assert_eq!(&references(&named)[..2], ["project:shop", "channel:shop"]);
    assert_eq!(named.iter().filter(|hit| hit.kind == "project" || hit.kind == "channel").count(), 3);
    assert_eq!(named.len(), LIMIT);
    assert!(
        named[10..].iter().all(|hit| hit.kind == "message" && hit.title.starts_with("#shop")),
        "then what is said in its channels, which are called by it: {:?}",
        references(&named)
    );
    // A word typed wrong is tried as the index's nearest, and says so.
    let (typo, instead) = by_id("Q20").await;
    assert_eq!(instead.as_deref(), Some("search"));
    let whole = Query { here: None, ..query("Q20", "typos", "search ", "") };
    let (search, _) = ask(index.as_ref(), &factory, &clock, &whole).await;
    assert_eq!(references(&typo), references(&search), "what the word it was tried as finds");
    let (nothing, instead) = by_id("Q20z").await;
    assert!(nothing.is_empty() && instead.is_none(), "{:?} {instead:?}", references(&nothing));
    // The reader who may read less is shown a whole page of what they may.
    let (narrow, _) = by_id("Q5r").await;
    assert_eq!(narrow.len(), LIMIT);
    assert!(narrow.iter().all(|hit| !hit.project.as_deref().is_some_and(|p| UNOPENED.contains(&p))));
}
