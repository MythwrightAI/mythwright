//! A page's bookmarks as plain text, held to the cases the client reads too (`ui/src/bookmarkcases.json`), and what a
//! fetched page says of itself.

use kernel::bookmarks::{self, Read};
use serde_json::Value;

#[test]
fn which_paragraph_is_a_bookmark_is_read_as_the_client_reads_it() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../ui/src/bookmarkcases.json");
    let cases: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    for case in cases["held"].as_array().unwrap() {
        let found: Vec<Value> = bookmarks::held(case["body"].as_str().unwrap())
            .into_iter()
            .map(|one| serde_json::json!([one.url, one.words, one.summary]))
            .collect();
        assert_eq!(Value::Array(found), case["marks"], "{}", case["says"]);
    }
}

#[test]
fn a_page_says_its_headline_summary_site_and_picture_by_its_metas_and_its_title() {
    let page = r#"<!doctype html><html><head>
        <title>Plain title | Example</title>
        <meta name="description" content="The plain one.">
        <meta property="og:title" content="Queues &amp; backpressure">
        <meta property='og:description' content="What a queue &#8220;says&#8221;   when it is full.">
        <meta property="og:site_name" content="Example Blog">
        <meta property="og:image" content="/images/queue.png">
        </head><body><meta property="og:title" content="not the head"></body></html>"#;
    assert_eq!(
        bookmarks::read(page, "https://blog.example.org/queues"),
        Read {
            title: Some("Queues & backpressure".into()),
            summary: Some("What a queue \u{201c}says\u{201d} when it is full.".into()),
            site: Some("Example Blog".into()),
            picture: Some("https://blog.example.org/images/queue.png".into()),
        }
    );
    // Where it has no metas, its title alone; a picture with no scheme is taken over the page's.
    let plain = "<html><head><title>\n  Just a title\n</title><meta name=twitter:image content=//cdn.example/a.jpg></head>";
    let read = bookmarks::read(plain, "http://example.net/2");
    assert_eq!(
        (read.title.as_deref(), read.picture.as_deref()),
        (Some("Just a title"), Some("http://cdn.example/a.jpg"))
    );
    assert_eq!(read.summary, None);
    // A picture that is no address over http or https is none.
    let odd = r#"<head><meta property="og:image" content="javascript:alert(1)"></head>"#;
    assert_eq!(bookmarks::read(odd, "https://example.com/").picture, None);
}

#[test]
fn what_is_fetched_for_an_address_is_kept_by_a_name_of_its_own() {
    let one = bookmarks::key_of("https://example.com/a");
    assert_eq!(one.len(), 32);
    assert!(one.chars().all(|letter| letter.is_ascii_hexdigit()));
    assert_eq!(one, bookmarks::key_of("https://example.com/a"));
    assert_ne!(one, bookmarks::key_of("https://example.com/b"));
}
