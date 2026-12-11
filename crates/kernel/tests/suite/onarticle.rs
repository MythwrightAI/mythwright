//! Words of an article commented on (card 1272): the part of the page that links to it they are said to be in, the
//! address that part names among the page's words, and the article as plain words for whoever is asked about it.

use kernel::onarticle::{addresses, key_of_part, linked_as, part_of, words_of};
use serde_json::json;

#[test]
fn an_articles_part_is_its_key_and_names_only_a_key() {
    let part = part_of("https://example.com/queues");
    assert_eq!(part.len(), "article:".len() + 32);
    assert_eq!(key_of_part(&part), Some(&part["article:".len()..]));
    for not in ["article:", "article:XYZ", "references", "article:0123456789ABCDEF0123456789abcdef"] {
        assert_eq!(key_of_part(not), None, "{not}");
    }
    // Within what an anchor's part may say.
    assert!(kernel::anchor::read(Some(&json!({ "quote": "a", "part": part }))).is_ok());
}

#[test]
fn the_address_a_part_names_is_found_among_a_pages_words_and_none_where_the_page_does_not_say_it() {
    let body = "Read [the queues](https://example.com/queues) and <http://example.org/b?x=1>, then \"https://x.io/c\".";
    assert_eq!(addresses(body), ["https://example.com/queues", "http://example.org/b?x=1", "https://x.io/c"]);
    let part = part_of("http://example.org/b?x=1");
    assert_eq!(linked_as([body], &part).as_deref(), Some("http://example.org/b?x=1"));
    assert_eq!(linked_as(["no links here", body], &part).as_deref(), Some("http://example.org/b?x=1"));
    assert_eq!(linked_as(["no links here"], &part), None);
    assert_eq!(linked_as([body], "references"), None);
    assert!(addresses("an httpd and http:/ nothing").is_empty());
}

#[test]
fn an_article_kept_reads_as_plain_words_a_line_a_block() {
    let blocks = json!([
        { "is": "heading", "level": 2, "spans": [{ "text": "Queues" }] },
        { "is": "paragraph", "spans": [{ "text": "The slowest " }, { "text": "server", "href": "https://a/b" }, { "text": " sets the pace." }] },
        { "is": "item", "depth": 1, "ordered": false, "spans": [{ "text": "one" }] },
        { "is": "quote", "spans": [{ "text": "said" }] },
        { "is": "code", "text": "let x = 1;" },
        { "is": "paragraph", "spans": [] }
    ]);
    assert_eq!(
        words_of(&blocks),
        "## Queues\n\nThe slowest server sets the pace.\n\n  - one\n\n> said\n\n```\nlet x = 1;\n```"
    );
    assert_eq!(words_of(&json!(null)), "");
}
