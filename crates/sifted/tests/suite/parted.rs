//! Parts of words as a fallback (card 1302): FTS5 asks its index of every
//! run of three letters only where the words find fewer than are wanted,
//! or where what is asked is written with no spaces. On the measuring set
//! nothing any query finds changed, and a word of three letters or more is
//! asked in a half to a third of the time (`docs/build-times.md`, *What a
//! search costs*); this holds the rule itself.

use serde_json::json;
use sifted::held::Held;
use sifted::index::{Asking, Entry, Filters, Index, PARTS, WORDS, Word};

fn entry(reference: &str, body: &str) -> Entry {
    Entry {
        reference: reference.into(),
        stamp: "1".into(),
        kind: "card".into(),
        title: format!("Card {reference}"),
        body: body.into(),
        link: json!({ "id": reference }),
        updated: 1,
        ..Entry::default()
    }
}

fn asking(word: &str, prefix: bool, limit: usize) -> Asking {
    Asking {
        words: vec![Word { text: word.into(), prefix }],
        phrases: Vec::new(),
        without: Vec::new(),
        filters: Filters::default(),
        title: 6.0,
        body: 1.0,
        parts: true,
        parts_weight: 0.5,
        offset: 0,
        limit,
    }
}

async fn ranked(held: &Held, asking: Asking) -> Vec<String> {
    let mut all: Vec<String> =
        held.rank(asking).await.unwrap().into_iter().map(|one| one.found.hit.reference).collect();
    all.sort();
    all
}

#[tokio::test]
async fn parts_of_words_are_looked_in_only_where_the_words_find_fewer_than_are_wanted() {
    let held = Held::memory().unwrap();
    held.analyse(vec![WORDS.into(), PARTS.into()]).await.unwrap();
    // Beside what is looked for, cards that say none of it, so that what is
    // looked for is rare enough to count.
    let filler = (0..12).map(|at| entry(&format!("f{at}"), "lunch at the depot on friday"));
    held.put(filler.collect()).await.unwrap();
    held.put(vec![
        entry("a1", "the archive of the shop"),
        entry("a2", "an archived order"),
        entry("a3", "archives kept a year"),
        entry("r", "research on the till"),
        entry("j", "全文検索エンジン"),
        entry("k1", "検索 を 速く"),
        entry("k2", "検索 の 話"),
    ])
    .await
    .unwrap();

    // `arch` as a word's beginning: the words find three. Where three are
    // wanted, they are all, and `research`, which says it only within a
    // word, is not looked for, however much a part of a word is made to
    // count (looked for, it would come first).
    let mut heavy = asking("arch", true, 3);
    heavy.parts_weight = 1000.0;
    assert_eq!(ranked(&held, heavy.clone()).await, ["a1", "a2", "a3"]);
    heavy.limit = 4;
    let first = held.rank(heavy).await.unwrap();
    assert_eq!(first.first().map(|one| one.found.hit.reference.as_str()), Some("r"));
    // Where more are wanted than the words find, parts of words fill in.
    assert_eq!(ranked(&held, asking("arch", true, 4)).await, ["a1", "a2", "a3", "r"]);
    // A part of a word the words find nothing of is found by its parts.
    assert_eq!(ranked(&held, asking("earch", false, 1)).await, ["r"]);
    // Asked not to look in parts, nothing is looked in them.
    let mut no_parts = asking("earch", false, 1);
    no_parts.parts = false;
    assert!(ranked(&held, no_parts).await.is_empty());

    // Words written with no spaces are looked for among parts even where
    // the words fill what is wanted: the words index does not split them,
    // so `検索` within `全文検索エンジン` is found only so.
    let found = ranked(&held, asking("検索", false, 2)).await;
    assert_eq!(found.len(), 2, "{found:?}");
    assert_eq!(ranked(&held, asking("検索", false, 3)).await, ["j", "k1", "k2"]);
    assert_eq!(ranked(&held, asking("全文", false, 1)).await, ["j"]);
}
