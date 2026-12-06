//! An article read out of a page fetched from the web (card 966): the element that holds its paragraphs, and nothing of
//! the page around it; what a page that keeps it for subscribers, or draws it with scripts, lets be read.

use kernel::article::{Block, Said, Span, read};
use kernel::html::Tree;

/// The words of each block, as `kind: words`, links written `[words](href)`.
fn said(blocks: &[Block]) -> Vec<String> {
    let words = |spans: &[Span]| {
        spans
            .iter()
            .map(|span| match &span.href {
                Some(href) => format!("[{}]({href})", span.text),
                None => span.text.clone(),
            })
            .collect::<String>()
    };
    blocks
        .iter()
        .map(|block| match block {
            Block::Heading { level, spans } => format!("h{level}: {}", words(spans)),
            Block::Paragraph { spans } => format!("p: {}", words(spans)),
            Block::Item { depth, ordered, spans } => {
                format!("{}{}: {}", if *ordered { "ol" } else { "ul" }, depth, words(spans))
            }
            Block::Quote { spans } => format!("quote: {}", words(spans)),
            Block::Code { text } => format!("code: {text}"),
        })
        .collect()
}

const NEWS: &str = r#"<!doctype html>
<html><head><title>Queues &amp; tails</title><style>p { color: red }</style>
<script>window.track = "p: not a paragraph";</script></head>
<body>
<header class="masthead"><nav><a href="/">Home</a> <a href="/world">World</a></nav></header>
<div class="layout">
  <aside class="sidebar"><p>Most read: something else entirely, which nobody came for today.</p></aside>
  <article class="story">
    <h1>Queues &amp; their tails</h1>
    <div class="share-tools"><a href="https://social.example/share">Share this, with everyone you know, now</a></div>
    <p>The slowest server sets the pace of a queue, and the tail is where it shows. See
       <a href="/notes/tails">the notes on tails</a>, or <a href="data/table.html">the table</a>.</p>
    <p>Second paragraph, with a <em>leaning</em> word,
       and lines that run on.
    <h2>What to measure</h2>
    <ul><li>The ninety-ninth percentile<li>The longest wait <ul><li>by hour</ul></ul>
    <ol><li>First, measure.</li><li>Then, change one thing.</li></ol>
    <blockquote><p>A queue is a promise to wait.</p></blockquote>
    <pre><code>p99 = sorted[n * 0.99]
print(p99)</code></pre>
    <p>Closing words of the article, long enough to count as one of its paragraphs, which they are.</p>
    <section class="comments"><p>A comment that should not be read as part of the article at all, ever.</p></section>
  </article>
</div>
<footer><p>Copyright, and the address of the paper, which is long enough to be a paragraph.</p></footer>
<script src="/app.js"></script>
</body></html>"#;

#[test]
fn an_article_is_read_out_of_its_page_with_nothing_of_the_page_round_it() {
    let read = read(NEWS, "https://news.example/2026/12/queues.html");
    assert_eq!(read.said, Said::Read);
    assert_eq!(
        said(&read.blocks),
        [
            "h2: Queues & their tails",
            "p: The slowest server sets the pace of a queue, and the tail is where it shows. See \
             [the notes on tails](https://news.example/notes/tails), or \
             [the table](https://news.example/2026/12/data/table.html).",
            "p: Second paragraph, with a leaning word, and lines that run on.",
            "h2: What to measure",
            "ul0: The ninety-ninth percentile",
            "ul0: The longest wait",
            "ul1: by hour",
            "ol0: First, measure.",
            "ol0: Then, change one thing.",
            "quote: A queue is a promise to wait.",
            "code: p99 = sorted[n * 0.99]\nprint(p99)",
            "p: Closing words of the article, long enough to count as one of its paragraphs, which they are.",
        ]
    );
}

#[test]
fn a_page_with_no_article_element_is_read_from_what_holds_its_paragraphs() {
    let page = r#"<html><body><div id="menu"><a href="/a">A link of the menu, one of many on the page</a></div>
        <div id="main"><div class="text">
        <p>One paragraph of the text, which is long enough, and has commas, too.</p>
        <p>Another paragraph of it, long enough again, with a comma, to be counted.</p>
        Words that stand loose in the text, outside any paragraph &mdash; as old pages write them.
        </div></div>
        <div class="links"><p><a href="/x">Only a link, long enough to be counted as words</a></p></div>
        </body></html>"#;
    let read = read(page, "http://old.example/page");
    assert_eq!(
        said(&read.blocks),
        [
            "p: One paragraph of the text, which is long enough, and has commas, too.",
            "p: Another paragraph of it, long enough again, with a comma, to be counted.",
            "p: Words that stand loose in the text, outside any paragraph — as old pages write them.",
        ]
    );
}

#[test]
fn a_page_that_keeps_its_article_for_subscribers_says_so_with_what_it_shows_anybody() {
    let page = r#"<html><head><script type="application/ld+json">
        {"@type": "NewsArticle", "isAccessibleForFree": false}</script></head>
        <body><article><h1>Behind the wall</h1><p>The first lines of it, which anybody may read, and then no more.</p>
        <div class="paywall-prompt">Subscribe to read on</div></article></body></html>"#;
    let read = read(page, "https://kept.example/a");
    assert_eq!(read.said, Said::Kept);
    assert_eq!(said(&read.blocks)[1], "p: The first lines of it, which anybody may read, and then no more.");
}

#[test]
fn a_page_drawn_by_its_own_scripts_says_so_and_an_empty_one_says_it_has_nothing() {
    let app = r#"<html><head><script src="/bundle.js"></script></head><body><div id="root"></div>
        <noscript>You need to enable JavaScript to run this app.</noscript></body></html>"#;
    let read_app = read(app, "https://app.example/");
    assert_eq!((read_app.said, read_app.blocks.len()), (Said::Scripted, 0));
    let empty = read("<html><body></body></html>", "https://empty.example/");
    assert_eq!(empty.said, Said::Empty);
    assert_eq!(read("not a page at all", "https://text.example/").said, Said::Empty);
}

#[test]
fn a_page_badly_made_is_read_as_a_browser_reads_it() {
    // Tags left open and closed out of order, an end tag of nothing, attributes unquoted, a `<` in words.
    let tree = Tree::of("<div class=a><p>one<p>two</b> 1 < 2<span title='x>y'>three</div><p>four");
    let tags: Vec<&str> = tree.nodes.iter().map(|node| node.tag.as_str()).collect();
    assert_eq!(tags, ["#root", "div", "p", "", "p", "", "span", "", "p", ""]);
    assert_eq!(tree.nodes[5].text, "two 1 < 2");
    assert_eq!(tree.nodes[6].attr("title"), Some("x>y"));
    assert_eq!(tree.nodes[0].kids, [1, 8], "the last paragraph is outside the closed div");
}
