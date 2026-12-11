//! What the index ranks and what it reads of it (card 1300): a page is
//! ranked and held to the reader with nothing of what each says read, and
//! only what is kept is read. Between the two the index may be written;
//! what was taken out is left out, and what changed is read as it says now.

use serde_json::json;
use sifted::held::Held;
use sifted::index::{Asking, Entry, Filters, Gone, Index, Word};
use sifted::{MARK_END, MARK_START};

fn entry(reference: &str, kind: &str, body: &str) -> Entry {
    Entry {
        reference: reference.into(),
        stamp: "1".into(),
        kind: kind.into(),
        title: format!("Notes {reference}"),
        body: body.into(),
        link: json!({ "id": reference }),
        updated: 1,
        ..Entry::default()
    }
}

fn asking(word: &str) -> Asking {
    Asking {
        words: vec![Word { text: word.into(), prefix: false }],
        phrases: Vec::new(),
        without: Vec::new(),
        filters: Filters::default(),
        title: 6.0,
        body: 1.0,
        parts: false,
        parts_weight: 0.5,
        offset: 0,
        limit: 10,
    }
}

async fn held() -> std::sync::Arc<Held> {
    let held = Held::memory().unwrap();
    held.put(vec![
        entry("a", "card", "the lighthouse keeper writes"),
        entry("b", "document", "# Shore\n\nA lighthouse on the shore"),
        entry("c", "message", "nothing of it here"),
    ])
    .await
    .unwrap();
    held
}

#[tokio::test]
async fn what_is_ranked_says_nothing_of_itself_until_it_is_read() {
    let index = held().await;
    let ranked = index.rank(asking("lighthouse")).await.unwrap();
    let references: Vec<&str> = ranked.iter().map(|one| one.found.hit.reference.as_str()).collect();
    assert_eq!(references.len(), 2, "{references:?}");
    assert!(ranked.iter().all(|one| one.found.hit.snippet.is_empty() && one.found.text.is_none()));
    let read = index.read(asking("lighthouse"), ranked).await.unwrap();
    assert_eq!(read, index.find(asking("lighthouse")).await.unwrap(), "read is what find says");
    let marked = format!("{MARK_START}lighthouse{MARK_END}");
    assert!(read.iter().all(|one| one.hit.snippet.contains(&marked)), "{read:?}");
    let document = read.iter().find(|one| one.hit.kind == "document").unwrap();
    assert_eq!(document.text.as_deref(), Some("# Shore\n\nA lighthouse on the shore"));
}

#[tokio::test]
async fn what_is_taken_out_between_ranking_and_reading_is_left_out() {
    let index = held().await;
    let ranked = index.rank(asking("lighthouse")).await.unwrap();
    index.take_out(vec![Gone::One("a".into())]).await.unwrap();
    let read = index.read(asking("lighthouse"), ranked).await.unwrap();
    let references: Vec<&str> = read.iter().map(|one| one.hit.reference.as_str()).collect();
    assert_eq!(references, ["b"]);
}

#[tokio::test]
async fn what_changed_between_ranking_and_reading_is_read_as_it_says_now() {
    let index = held().await;
    let ranked = index.rank(asking("lighthouse")).await.unwrap();
    let mut changed = entry("a", "card", "the keeper moved inland");
    changed.stamp = "2".into();
    index.put(vec![changed]).await.unwrap();
    let read = index.read(asking("lighthouse"), ranked).await.unwrap();
    let a = read.iter().find(|one| one.hit.reference == "a").unwrap();
    assert_eq!(a.hit.snippet, "the keeper moved inland", "a passage of what it says now");
}
