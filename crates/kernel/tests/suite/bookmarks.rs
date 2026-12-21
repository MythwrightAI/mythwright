//! A page's bookmarks as plain text, held to the cases the client reads too (`crates/kernel/tests/cases/bookmarkcases.json`), and what a
//! fetched page says of itself.

use kernel::bookmarks::{self, Read};
use serde_json::Value;

#[test]
fn which_paragraph_is_a_bookmark_is_read_as_the_client_reads_it() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/cases/bookmarkcases.json");
    let cases: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    for case in cases["held"].as_array().unwrap() {
        let found: Vec<Value> = bookmarks::held(case["body"].as_str().unwrap())
            .into_iter()
            .map(|one| serde_json::json!([one.url, one.words, one.summary]))
            .collect();
        assert_eq!(Value::Array(found), case["marks"], "{}", case["says"]);
    }
}

/// The cases the client reads too.
fn cases() -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/cases/bookmarkcases.json");
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn a_mention_of_a_page_outside_is_read_among_words_as_the_client_reads_it() {
    for case in cases()["mentions"].as_array().unwrap() {
        let found: Vec<Value> = bookmarks::mentions(case["body"].as_str().unwrap())
            .into_iter()
            .map(|one| serde_json::json!([one.url, one.words]))
            .collect();
        assert_eq!(Value::Array(found), case["marks"], "{}", case["says"]);
    }
}

#[test]
fn an_embed_is_a_block_of_the_language_embed_holding_only_an_address() {
    for case in cases()["embeds"].as_array().unwrap() {
        let found: Vec<Value> =
            bookmarks::embeds(case["body"].as_str().unwrap()).into_iter().map(Value::from).collect();
        assert_eq!(Value::Array(found), case["urls"], "{}", case["says"]);
    }
}

#[test]
fn what_is_fetched_of_a_page_is_each_bookmark_mention_and_embed_once_in_the_order_they_first_stand() {
    let body = "[Queues](https://example.com/q)\n\nAlso @[Pools](https://example.com/p) and @[Queues](https://example.com/q).\n\n\
                ```embed\nhttps://example.com/f\n```\n\nA [link](https://example.com/l) in words.\n";
    assert_eq!(
        bookmarks::fetched(body),
        ["https://example.com/q", "https://example.com/p", "https://example.com/f"]
    );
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
            published: None,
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

#[test]
fn the_day_an_article_was_written_is_read_where_its_page_says_it_and_nothing_where_it_says_none() {
    let cases: [(&str, Option<&str>); 9] = [
        (
            r#"<head><meta property="article:published_time" content="2026-12-05T09:30:00+01:00"></head>"#,
            Some("2026-12-05"),
        ),
        (
            r#"<head><meta property="og:article:published_time" content="2026-11-30"></head>"#,
            Some("2026-11-30"),
        ),
        (
            r#"<head><meta itemprop="datePublished" content="2025-01-31T23:59:59Z"></head>"#,
            Some("2025-01-31"),
        ),
        (r#"<head><meta name="date" content="2024-02-29"></head>"#, Some("2024-02-29")),
        // Linked data, in the head or the body, where no meta says it.
        (
            r#"<head></head><body><script type="application/ld+json">{"@type":"NewsArticle","datePublished" : "2026-12-04T18:00:00-05:00"}</script>"#,
            Some("2026-12-04"),
        ),
        // A meta stands over linked data.
        (
            r#"<head><meta property="article:published_time" content="2026-12-01"><script>{"datePublished":"2020-01-01"}</script></head>"#,
            Some("2026-12-01"),
        ),
        // What is no day is none, and the next that is one is read.
        (
            r#"<script>{"datePublished":"yesterday","x":{"datePublished":"2026-10-10"}}</script>"#,
            Some("2026-10-10"),
        ),
        (r#"<head><meta property="article:published_time" content="2026-13-05"></head>"#, None),
        ("<head><title>Says no day</title></head>", None),
    ];
    for (page, day) in cases {
        assert_eq!(bookmarks::read(page, "https://example.com/a").published.as_deref(), day, "{page}");
    }
    for (said, day) in [
        ("2026-12-05", Some("2026-12-05")),
        (" 2026-12-05 10:00 ", Some("2026-12-05")),
        ("2026-12-05x", None),
        ("26-12-05", None),
        ("2026-00-05", None),
        ("2026-12-32", None),
        ("", None),
    ] {
        assert_eq!(bookmarks::day_of(said).as_deref(), day, "{said:?}");
    }
}

#[test]
fn a_page_may_be_framed_unless_its_frame_options_or_its_frame_ancestors_refuse() {
    use kernel::sites::framed;
    let cases: [(&[&str], &[&str], bool); 12] = [
        (&[], &[], true),
        (&["DENY"], &[], false),
        (&["sameorigin"], &[], false),
        (&["ALLOW-FROM https://example.com"], &[], false),
        (&["deny, sameorigin"], &[], false),
        // A value browsers do not know is no refusal.
        (&["ALLOWALL"], &[], true),
        (&[], &["default-src 'self'; frame-ancestors 'self'"], false),
        (&[], &["frame-ancestors 'none'"], false),
        (&[], &["frame-ancestors https://partner.example"], false),
        (&[], &["script-src 'self'; frame-ancestors *"], true),
        // The policy's frame-ancestors stands over the frame options, as browsers hold it.
        (&["DENY"], &["Frame-Ancestors *"], true),
        // Every policy that says frame-ancestors must let it be framed.
        (&[], &["frame-ancestors *", "frame-ancestors 'self'"], false),
    ];
    for (options, policies, may) in cases {
        assert_eq!(framed(options, policies), may, "{options:?} {policies:?}");
    }
}

#[test]
fn the_page_that_frames_a_site_frames_its_address_alone_with_nothing_said_of_it_made_into_markup() {
    use kernel::sites::{FRAMED_MAY, FRAMING_POLICY, framing};
    let page = framing("https://example.com/a?b=1&c=\"><script>alert(1)</script>");
    assert!(
        page.contains(
            r#"src="https://example.com/a?b=1&amp;c=&quot;&gt;&lt;script&gt;alert(1)&lt;/script&gt;""#
        ),
        "{page}"
    );
    assert!(!page.contains("<script"), "{page}");
    assert!(
        page.contains(&format!(r#"sandbox="{FRAMED_MAY}""#))
            && page.contains(r#"referrerpolicy="no-referrer""#)
    );
    assert!(
        !FRAMED_MAY.contains("allow-top-navigation"),
        "a framed page may send the factory's page elsewhere"
    );
    assert!(
        FRAMING_POLICY.contains("default-src 'none'") && FRAMING_POLICY.contains("frame-ancestors 'self'")
    );
    assert!(!FRAMING_POLICY.contains("script-src"), "the page that frames may run a script");
}
