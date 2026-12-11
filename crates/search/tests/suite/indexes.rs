//! What an index is asked, held the same of every index: FTS5, which
//! ships, and one kept in memory, written for this suite, which shows
//! that another drops in.

use std::sync::Arc;

use search::index::{Asking, Entry, Filters, Gone, Index, PARTS, WORDS, Word};
use serde_json::json;

use crate::memory::Memory;

const DAY: i64 = 86_400_000;

fn entry(reference: &str, kind: &str, project: &str, title: &str, body: &str) -> Entry {
    Entry {
        reference: reference.into(),
        stamp: "1".into(),
        kind: kind.into(),
        project: Some(project.into()),
        title: title.into(),
        body: body.into(),
        link: json!({ "id": reference }),
        updated: 10 * DAY,
        ..Entry::default()
    }
}

fn words(text: &str) -> Asking {
    let said: Vec<&str> = text.split(' ').filter(|one| !one.is_empty()).collect();
    let last = said.len().saturating_sub(1);
    Asking {
        words: said
            .iter()
            .enumerate()
            .map(|(at, one)| Word { text: one.to_string(), prefix: at == last })
            .collect(),
        phrases: Vec::new(),
        without: Vec::new(),
        filters: Filters::default(),
        title: 6.0,
        body: 1.0,
        parts: true,
        parts_weight: 0.5,
        offset: 0,
        limit: 20,
    }
}

fn whole(text: &str) -> Asking {
    let mut asking = words(text);
    asking.words.iter_mut().for_each(|word| word.prefix = false);
    asking
}

async fn found(index: &Arc<dyn Index>, asking: Asking) -> Vec<String> {
    index.find(asking).await.unwrap().into_iter().map(|found| found.hit.reference).collect()
}

async fn sorted(index: &Arc<dyn Index>, asking: Asking) -> Vec<String> {
    let mut all = found(index, asking).await;
    all.sort();
    all
}

/// Everything asked of an index, of `index`.
async fn holds_to_the_interface(index: Arc<dyn Index>) {
    index.analyse(vec![WORDS.into(), PARTS.into()]).await.unwrap();
    let mut card = entry("item:shop-1", "card", "shop", "Checkout page", "Build the page customers pay on.");
    card.labels = vec!["ui".into(), "money".into()];
    card.by = vec!["user:ada".into(), "ada".into()];
    card.fields = json!({ "status": "doing", "size": 3, "done": false }).as_object().unwrap().clone();
    let mut note = entry(
        "file:shop/notes.md",
        "file",
        "shop",
        "notes.md",
        "The checkout charges the card and then reserves stock.",
    );
    note.updated = 2 * DAY;
    note.fields = json!({ "path": "docs/notes.md" }).as_object().unwrap().clone();
    let said =
        entry("msg:general/m1", "message", "depot", "#general · Nell", "Lunch at the depot? 東京都に住む");
    index.put(vec![card.clone(), note.clone(), said]).await.unwrap();
    assert_eq!(index.count().await.unwrap(), 3);

    // Words, the last a beginning; what is called by them before what says them.
    assert_eq!(found(&index, words("checkout")).await, ["item:shop-1", "file:shop/notes.md"]);
    assert_eq!(sorted(&index, words("chec")).await, ["file:shop/notes.md", "item:shop-1"]);
    let mut chec = whole("chec");
    chec.parts = false;
    assert!(found(&index, chec).await.is_empty(), "a whole word is not a beginning");
    assert_eq!(found(&index, words("checkout stock")).await, ["file:shop/notes.md"], "every word");
    // A phrase as written, and what is left out.
    let mut phrase = whole("");
    phrase.phrases = vec!["reserves stock".into()];
    assert_eq!(found(&index, phrase.clone()).await, ["file:shop/notes.md"]);
    phrase.phrases = vec!["stock reserves".into()];
    assert!(found(&index, phrase).await.is_empty());
    let mut without = whole("checkout");
    without.without = vec!["stock".into()];
    assert_eq!(found(&index, without).await, ["item:shop-1"]);

    // Parts of words, and words with no spaces between them.
    assert_eq!(found(&index, whole("eckou")).await.len(), 2, "a part of a word");
    assert_eq!(found(&index, whole("京都")).await, ["msg:general/m1"]);
    assert_eq!(found(&index, whole("東京都")).await, ["msg:general/m1"]);
    let mut no_parts = whole("eckou");
    no_parts.parts = false;
    assert!(found(&index, no_parts).await.is_empty(), "not where parts are not asked for");

    // Each filter.
    let filtered = |change: &dyn Fn(&mut Filters)| {
        let mut asking = whole("");
        change(&mut asking.filters);
        asking
    };
    assert_eq!(found(&index, filtered(&|f| f.kinds = vec!["card".into()])).await, ["item:shop-1"]);
    assert_eq!(found(&index, filtered(&|f| f.projects = vec!["depot".into()])).await, ["msg:general/m1"]);
    assert_eq!(found(&index, filtered(&|f| f.by = vec!["ada".into()])).await, ["item:shop-1"]);
    assert_eq!(
        found(&index, filtered(&|f| f.labels = vec!["ui".into(), "money".into()])).await,
        ["item:shop-1"]
    );
    assert!(found(&index, filtered(&|f| f.labels = vec!["ui".into(), "nope".into()])).await.is_empty());
    assert_eq!(found(&index, filtered(&|f| f.before = Some(5 * DAY))).await, ["file:shop/notes.md"]);
    assert_eq!(
        sorted(&index, filtered(&|f| f.after = Some(5 * DAY))).await,
        ["item:shop-1", "msg:general/m1"]
    );
    for (field, value, finds) in [
        ("status", "doing", true),
        ("status", "Doing", true),
        ("status", "do*", true),
        ("status", "done", false),
        ("size", "3", true),
        ("done", "false", true),
        ("nothing", "x", false),
    ] {
        let asking = filtered(&|f| f.fields = vec![(field.into(), value.into())]);
        assert_eq!(!found(&index, asking).await.is_empty(), finds, "{field}:{value}");
    }
    let mut path = whole("checkout");
    path.filters.fields = vec![("path".into(), "docs/*".into())];
    assert_eq!(found(&index, path).await, ["file:shop/notes.md"]);
    // Filters alone list what they hold, the latest first.
    assert_eq!(
        found(&index, filtered(&|f| f.projects = vec!["shop".into()])).await,
        ["item:shop-1", "file:shop/notes.md"]
    );

    // A limit and where to begin.
    let mut first = words("checkout");
    first.limit = 1;
    assert_eq!(found(&index, first.clone()).await, ["item:shop-1"]);
    first.offset = 1;
    assert_eq!(found(&index, first).await, ["file:shop/notes.md"]);

    // The words it holds, for a word typed wrong.
    let held = index.words_from('c', 100).await.unwrap();
    assert!(held.iter().any(|(word, entries)| word == "checkout" && *entries == 2), "{held:?}");
    assert!(held.iter().all(|(word, _)| word.starts_with('c')));

    // Put again as it is, only its stamp changes; changed, it is found by what it says now.
    card.stamp = "2".into();
    index.put(vec![card.clone()]).await.unwrap();
    assert_eq!(index.stamps().await.unwrap()["item:shop-1"], "2");
    card.body = "Build the page customers pay with.".into();
    index.put(vec![card]).await.unwrap();
    assert!(found(&index, whole("on")).await.iter().all(|one| one != "item:shop-1"));
    assert_eq!(found(&index, whole("with")).await, ["item:shop-1"]);

    // Taken out one at a time and by how they begin.
    index.take_out(vec![Gone::One("item:shop-1".into())]).await.unwrap();
    assert_eq!(found(&index, words("checkout")).await, ["file:shop/notes.md"]);
    index.take_out(vec![Gone::Under("msg:general/".into())]).await.unwrap();
    assert_eq!(index.count().await.unwrap(), 1);
    index.clear().await.unwrap();
    assert_eq!(index.count().await.unwrap(), 0);
    assert!(index.stamps().await.unwrap().is_empty());
}

#[tokio::test]
async fn fts5_holds_to_what_an_index_is_asked() {
    let index = search::fts::Fts::open(journal::Db::memory().unwrap()).await.unwrap();
    assert_eq!(index.name(), "fts5");
    holds_to_the_interface(index).await;
}

#[tokio::test]
async fn an_index_kept_in_memory_holds_to_it_too() {
    let index = (Memory::making())(journal::Db::memory().unwrap()).await.unwrap();
    assert_eq!(index.name(), "memory");
    holds_to_the_interface(index).await;
}

#[tokio::test]
async fn fts5_keeps_parts_of_words_only_while_asked_and_splits_words_to_their_stems_where_asked() {
    let index = search::fts::Fts::open(journal::Db::memory().unwrap()).await.unwrap();
    index.analyse(vec![WORDS.into()]).await.unwrap();
    index
        .put(vec![entry("file:p/a.md", "file", "p", "a.md", "The checkout is charging the cards.")])
        .await
        .unwrap();
    assert!(found(&index, whole("eckou")).await.is_empty(), "no parts are kept");
    assert!(found(&index, whole("charge")).await.is_empty(), "nor stems");
    index.analyse(vec![WORDS.into(), PARTS.into()]).await.unwrap();
    assert_eq!(found(&index, whole("eckou")).await, ["file:p/a.md"], "what it held is split again");
    index.analyse(vec!["stems".into(), PARTS.into()]).await.unwrap();
    assert_eq!(found(&index, whole("charge")).await, ["file:p/a.md"]);
    assert_eq!(found(&index, whole("card")).await, ["file:p/a.md"]);
    // And what is put after is split the same.
    index.put(vec![entry("file:p/b.md", "file", "p", "b.md", "Two carts")]).await.unwrap();
    assert_eq!(found(&index, whole("cart")).await, ["file:p/b.md"]);
    index.analyse(vec![WORDS.into()]).await.unwrap();
    assert!(found(&index, whole("cart")).await.is_empty());
    assert_eq!(found(&index, whole("carts")).await, ["file:p/b.md"]);
}

/// What the words index was made as, as its database says it.
async fn words_made_as(db: &journal::Db) -> String {
    db.call(|connection| {
        connection.query_row("SELECT sql FROM sqlite_master WHERE name = 'words'", [], |row| row.get(0))
    })
    .await
    .unwrap()
}

#[tokio::test]
async fn an_index_made_before_its_words_kept_their_beginnings_is_carried_whole_as_it_is_opened() {
    // A search database as a program before card 1303 left it: its steps
    // run, entries put in, parts of words kept and words split to stems.
    let db = journal::Db::memory().unwrap();
    db.migrate("search", &search::fts::SCHEMA[..3]).await.unwrap();
    let entries = vec![
        entry("file:p/a.md", "file", "p", "a.md", "The checkout is charging the cards."),
        entry("item:p-1", "card", "p", "Search box", "Answers at every keystroke."),
    ];
    db.call(move |connection| {
        let within = journal::whole(connection)?;
        within.execute_batch("INSERT INTO analysis (name) VALUES ('parts')")?;
        search::fts::put(&within, &entries)?;
        within.commit()
    })
    .await
    .unwrap();
    assert!(!words_made_as(&db).await.contains("prefix"), "made before: {}", words_made_as(&db).await);

    // Opened by this program, as the factory's search opens it, and split
    // again as the factory's settings say (`Search::open`).
    let index = search::fts::Fts::open(db.clone()).await.unwrap();
    assert!(words_made_as(&db).await.contains("prefix = '1 2 3'"), "{}", words_made_as(&db).await);
    assert_eq!(index.count().await.unwrap(), 2, "nothing it held is lost");
    assert_eq!(found(&index, words("s")).await, ["item:p-1"], "a letter's beginning, from what it held");
    assert_eq!(found(&index, words("ch")).await, ["file:p/a.md"]);
    assert_eq!(found(&index, whole("eckou")).await, ["file:p/a.md"], "parts of words still kept");
    index.analyse(vec!["stems".into(), PARTS.into()]).await.unwrap();
    assert!(words_made_as(&db).await.contains("prefix = '1 2 3'"), "split to stems, beginnings kept");
    assert_eq!(found(&index, whole("charge")).await, ["file:p/a.md"], "split to stems again");
    assert_eq!(found(&index, words("ke")).await, ["item:p-1"]);
    // What is put and taken out after is kept in it as before.
    index.put(vec![entry("file:p/b.md", "file", "p", "b.md", "Kestrel notes")]).await.unwrap();
    assert_eq!(sorted(&index, words("ke")).await, ["file:p/b.md", "item:p-1"]);
    index.take_out(vec![Gone::One("item:p-1".into())]).await.unwrap();
    assert_eq!(found(&index, words("ke")).await, ["file:p/b.md"]);
}
