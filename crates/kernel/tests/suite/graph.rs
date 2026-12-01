//! A workspace's things as a graph (`kernel::graph`): what is asked for,
//! what the nodes and edges found come to, and where a document's link
//! leads among its library's documents.

use kernel::graph::{Asked, Edge, Node, joined, led_to};

fn said(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs.iter().map(|(word, value)| (word.to_string(), value.to_string())).collect()
}

#[test]
fn what_is_asked_is_each_project_and_kind_once_however_it_was_said_and_a_kind_that_is_none_is_refused() {
    let asked = Asked::read(&said(&[
        ("project", "shop"),
        ("project", "mill,shop"),
        ("kind", "card, topic"),
        ("kind", "card"),
        ("limit", "3"),
    ]))
    .unwrap();
    assert_eq!(asked.projects, ["shop", "mill"]);
    assert_eq!(asked.kinds, ["card", "topic"]);
    assert!(asked.wants("card") && asked.wants("topic") && !asked.wants("record"));
    assert!(asked.holds(Some("mill")) && !asked.holds(Some("yard")));
    assert!(!asked.holds(None), "what is the workspace's own is no project asked for");

    let everything = Asked::read(&[]).unwrap();
    assert!(KINDS_ALL.iter().all(|kind| everything.wants(kind)));
    assert!(everything.holds(None) && everything.holds(Some("yard")));

    let refused = Asked::read(&said(&[("kind", "card,channel")])).unwrap_err();
    assert_eq!(
        refused,
        "`channel` is no kind of thing a graph holds: it is one of topic, document, card, record"
    );
}

const KINDS_ALL: [&str; 4] = kernel::graph::KINDS;

fn node(id: &str, kind: &str) -> Node {
    Node::new(id, kind, &format!("  {id} "), Some("shop"))
}

#[test]
fn edges_are_kept_once_between_two_nodes_handed_out_and_each_node_counts_its_own() {
    let nodes = vec![
        node("shop-2", "card"),
        node("@-topics-1", "topic"),
        node("shop-1", "card"),
        node("shop-docs:a", "document"),
        node("shop-days-1", "record"),
        // Found twice (a page linked from two places): the first is kept.
        Node::new("@-topics-1", "topic", "again", None),
    ];
    let edges = vec![
        Edge::new("shop-2", "shop-1", "part_of"),
        Edge::new("shop-2", "shop-1", "part_of"),
        Edge::new("shop-2", "shop-1", "fixes"),
        Edge::new("@-topics-1", "shop-docs:a", "link"),
        Edge::new("shop-docs:a", "@-topics-1", "link"),
        // To itself, and to something not handed out (kept from the reader, or gone).
        Edge::new("shop-1", "shop-1", "part_of"),
        Edge::new("shop-days-1", "shop-days-9", "week"),
        Edge::new("shop-private-1", "shop-1", "card"),
    ];
    let graph = joined(nodes, edges);
    let ids: Vec<&str> = graph.nodes.iter().map(|node| node.id.as_str()).collect();
    assert_eq!(ids, ["@-topics-1", "shop-docs:a", "shop-1", "shop-2", "shop-days-1"], "by kind, then id");
    assert_eq!(graph.nodes[0].title, "@-topics-1", "trimmed, and the first found");
    assert_eq!(
        graph.edges,
        [
            Edge::new("@-topics-1", "shop-docs:a", "link"),
            Edge::new("shop-2", "shop-1", "fixes"),
            Edge::new("shop-2", "shop-1", "part_of"),
            Edge::new("shop-docs:a", "@-topics-1", "link"),
        ]
    );
    let counts: Vec<(usize, usize)> =
        graph.nodes.iter().map(|node| (node.links_in, node.links_out)).collect();
    assert_eq!(counts, [(1, 1), (1, 1), (2, 0), (0, 2), (0, 0)]);
    assert_eq!(
        Node::new("shop-9", "card", "   ", None).title,
        "shop-9",
        "a node with no title is called by its id"
    );
}

#[test]
fn a_link_in_a_document_leads_to_the_document_its_path_names_from_the_folder_it_is_in() {
    let cases: &[(&str, &str, Option<&str>)] = &[
        ("guides/install.md", "usage.md", Some("guides/usage.md")),
        ("guides/install.md", "./usage.md#steps", Some("guides/usage.md")),
        ("guides/install.md", "../overview.md?x=1", Some("overview.md")),
        ("overview.md", "guides/first%20steps.md", Some("guides/first steps.md")),
        // Leading out of the library, elsewhere, within the page, from the top, or to no document.
        ("overview.md", "../README.md", None),
        ("overview.md", "https://example.com/a.md", None),
        ("overview.md", "topic:@-topics-3", None),
        ("overview.md", "mailto:ada@example.com", None),
        ("overview.md", "#contents", None),
        ("overview.md", "/library/shop/docs/a.md", None),
        ("overview.md", "pictures/mark.png", None),
        ("overview.md", ".md", None),
        ("overview.md", "", None),
    ];
    for (page, dest, wanted) in cases {
        assert_eq!(led_to(page, dest).as_deref(), *wanted, "{dest} from {page}");
    }
}
