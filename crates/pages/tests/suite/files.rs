use pages::document::{ENDING, MARK, head, is_document, marking, parts, setting, stem};
use pages::made::{body, escape, links, title};
use pages::mockup::{is_name, titled};
use pages::site::way_up;

#[test]
fn a_document_is_its_block_of_settings_its_heading_and_the_rest() {
    let text = "---\npublic: true\ntags: [a, b]\n---\n\n# Install\n\nRun it.\n";
    let read = parts(text);
    assert_eq!(read.head, vec!["public: true".to_string(), "tags: [a, b]".to_string()]);
    assert_eq!(read.heading.as_deref(), Some("Install"));
    assert_eq!(read.body, "Run it.");
    assert_eq!(setting(text, "public").as_deref(), Some("true"));
    assert_eq!(setting(text, "order"), None);
    assert_eq!(head("# Only a heading\n"), Vec::<String>::new());
}

#[test]
fn a_document_that_begins_with_a_comment_is_called_by_the_heading_after_it() {
    let guide = "<!-- public -->\n\n# What is the shop\n\nA factory.\n";
    let read = parts(guide);
    assert_eq!(read.heading.as_deref(), Some("What is the shop"));
    assert_eq!(read.lead, vec![MARK.to_string()]);
    assert!(read.marked());
    assert_eq!(read.body, "A factory.");
    // Any comment, of as many lines as it has, and several, before or after the block.
    let noted = "<!--\n  Written by hand.\n-->\n<!-- and kept -->\n---\ntags: [a]\n---\n<!-- under it -->\n\n# Notes\n\nWords.\n";
    let read = parts(noted);
    assert_eq!(read.heading.as_deref(), Some("Notes"));
    assert_eq!(read.lead, ["<!--", "  Written by hand.", "-->", "<!-- and kept -->"]);
    assert_eq!(read.head, ["tags: [a]"]);
    assert_eq!(read.between, ["<!-- under it -->"]);
    assert!(!read.marked());
    // What follows a comment on its own line is no comment of its own, and the heading is not first.
    let inline = "<!-- a --> words\n# Not a title\n";
    assert_eq!(parts(inline).heading, None);
    assert!(parts(inline).lead.is_empty());
}

#[test]
fn the_mark_on_a_first_line_says_public_where_the_block_says_nothing_of_it() {
    assert_eq!(setting("<!-- public -->\n\n# A guide\n", "public").as_deref(), Some("true"));
    assert_eq!(setting("<!-- public -->\n\n# A guide\n", "tags"), None);
    assert_eq!(setting("# A guide\n", "public"), None);
    // The block says what it says, mark or none.
    assert_eq!(
        setting("<!-- public -->\n---\npublic: false\n---\n# A guide\n", "public").as_deref(),
        Some("false")
    );
}

#[test]
fn marking_a_file_public_adds_or_takes_away_its_first_line_and_nothing_else() {
    let plain = "# A guide\n\nWords,  as they were.\n\n\n";
    let marked = marking(plain, true);
    assert_eq!(marked, format!("{MARK}\n\n{plain}"));
    assert_eq!(marking(&marked, true), marked, "marked already, it is as it is");
    assert_eq!(marking(&marked, false), plain);
    assert_eq!(marking(plain, false), plain);
    assert_eq!(marking("", true), format!("{MARK}\n"));
    assert_eq!(marking("\n# Spaced\n", true), format!("{MARK}\n\n# Spaced\n"));
    assert_eq!(marking("<!-- public -->\r\n\r\n# Windows\r\n", false), "# Windows\r\n");
}

#[test]
fn a_document_is_a_markdown_file_whose_name_can_be_written_in_an_id() {
    assert_eq!(ENDING, ".md");
    assert!(is_document("guides/install.md"));
    assert!(!is_document("guides/install.txt"));
    assert!(!is_document(".md"));
    assert!(!is_document("a:b.md"));
    assert_eq!(stem("guides/install.md"), "install");
}

#[test]
fn a_mockup_is_called_what_its_page_says_and_is_a_folder_with_a_plain_name() {
    assert_eq!(
        titled("<html><head><TITLE> Pricing\n  page </title></head></html>").as_deref(),
        Some("Pricing page")
    );
    assert_eq!(titled("<html><title></title></html>"), None);
    assert!(is_name("pricing"));
    assert!(!is_name(".hidden"));
    assert!(!is_name("a/b"));
    assert!(!is_name(""));
}

#[test]
fn a_page_says_what_it_is_called_and_escapes_what_it_writes() {
    assert_eq!(title("# Hello *there*\n\nmore").as_deref(), Some("Hello there"));
    assert_eq!(escape("<a & \"b\">"), "&lt;a &amp; &quot;b&quot;&gt;");
    assert!(way_up("Shop docs", "../index.html").contains("href=\"../index.html\""));
}

#[test]
fn a_documents_links_are_where_each_leads_once_in_the_order_written_and_never_a_pictures_or_codes() {
    let text = "# Install\n\nSee [usage](usage.md#steps), [the start](../overview.md) and [it again](usage.md#steps).\n\n\
                ![mark](mark.png) `[not](code.md)`\n\n```\n[nor](block.md)\n```\n\n[a page](topic:@-topics-3) and <https://example.com>.\n";
    assert_eq!(links(text), ["usage.md#steps", "../overview.md", "topic:@-topics-3", "https://example.com"]);
    assert!(links("Nothing links here.").is_empty());
}

#[test]
fn a_tabs_block_is_written_out_as_every_tab_one_after_another_under_its_heading() {
    let text = "# Thursday\n\n````tabs\n## Notes\nA quiet day, see [the plan](plan.md).\n## News\n```text\n## not a heading\n```\n\
                ## Markets\nUp.\n````\nAfter it.\n";
    let page = body(text);
    let order: Vec<Option<usize>> = [
        "<h2>Notes</h2>",
        "A quiet day",
        "<h2>News</h2>",
        "## not a heading",
        "<h2>Markets</h2>",
        "<p>After it.</p>",
    ]
    .iter()
    .map(|said| page.find(said))
    .collect();
    assert!(order.iter().all(Option::is_some), "every part written: {page}");
    assert!(order.windows(2).all(|two| two[0] < two[1]), "in the order written: {page}");
    assert!(!page.contains("language-tabs"), "none of it as its code: {page}");
    assert_eq!(links(text), ["plan.md"], "a tab's links are the document's");
    assert_eq!(body("No tabs.\n"), "<p>No tabs.</p>\n");
}
