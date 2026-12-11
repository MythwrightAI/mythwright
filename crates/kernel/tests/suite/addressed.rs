//! Links as a page that is served writes them (`kernel::addressed`).

use kernel::addressed::{carried, saying, sent_on};

#[test]
fn a_link_that_leads_somewhere_on_the_same_host_says_what_the_page_was_asked_with_and_no_other_does() {
    let cases: &[(&str, &str, &str)] = &[
        ("guide.md", "by=ab12", "guide.md?by=ab12"),
        ("./", "by=ab12", "./?by=ab12"),
        ("../../", "by=ab12", "../../?by=ab12"),
        ("more/usage.md#steps", "by=ab12", "more/usage.md?by=ab12#steps"),
        ("art/mark.png", "by=ab12", "art/mark.png?by=ab12"),
        ("/library/shop/docs/", "by=ab12", "/library/shop/docs/?by=ab12"),
        ("page.md?size=2", "by=ab12", "page.md?size=2&by=ab12"),
        ("page.md?", "by=ab12", "page.md?by=ab12"),
        ("page.md?#top", "by=ab12", "page.md?by=ab12#top"),
        // Elsewhere, within the page, to nothing: as they were.
        ("https://example.com/a", "by=ab12", "https://example.com/a"),
        ("mailto:ada@example.com", "by=ab12", "mailto:ada@example.com"),
        ("//example.com/a", "by=ab12", "//example.com/a"),
        ("#contents", "by=ab12", "#contents"),
        ("", "by=ab12", ""),
        // Where nothing is said, nothing is added.
        ("guide.md", "", "guide.md"),
    ];
    for (dest, said, wanted) in cases {
        assert_eq!(saying(dest, said), *wanted, "{dest} with {said}");
    }
}

#[test]
fn what_was_asked_after_the_question_mark_goes_on_as_it_came_without_what_is_left() {
    let cases: &[(&str, &str)] = &[
        ("frame=40", "frame=40"),
        ("q=a%26b&at=%23here&say=a+b&x=%2B%20", "q=a%26b&at=%23here&say=a+b&x=%2B%20"),
        ("frame=40&by=ab12", "frame=40"),
        ("by=ab12&frame=40&by", "frame=40"),
        ("bye=1&by_=2", "bye=1&by_=2"),
        ("flag&frame=40", "flag&frame=40"),
        ("a&&b&", "a&b"),
        ("by=ab12", ""),
        ("", ""),
    ];
    for (query, wanted) in cases {
        assert_eq!(carried(query, "by"), *wanted, "{query}");
    }
    // Where nothing is to be left, everything goes on, `by` and a part with no name too.
    assert_eq!(carried("by=ab12&=x&&step=3", ""), "by=ab12&=x&step=3");
}

#[test]
fn an_address_sent_on_to_has_what_was_kept_after_a_question_mark_and_no_question_mark_for_nothing() {
    let cases: &[(Option<&str>, &str)] = &[
        (Some("frame=40&by=ab12"), "/pages/in/w/web/index.html?frame=40"),
        (Some("say=a+b%26c"), "/pages/in/w/web/index.html?say=a+b%26c"),
        (Some("by=ab12"), "/pages/in/w/web/index.html"),
        (Some(""), "/pages/in/w/web/index.html"),
        (None, "/pages/in/w/web/index.html"),
    ];
    for (query, wanted) in cases {
        assert_eq!(sent_on("/pages/in/w/web/index.html", *query, "by"), *wanted, "{query:?}");
    }
}
