//! A workspace's things as a graph, as plain values: what is asked for,
//! the nodes and edges found, put together, and where a link in a
//! document of a library leads among its documents.
//!
//! A node is a page of a wiki (`topic`), a document of a library
//! (`document`), a card (`card`) or a record of any other table
//! (`record`). An edge is a link written in what a page or a document says
//! (`via: "link"`), or a field of a card or a record that names another
//! (`via`: the field's name, `part_of`, `fixes`, `week`). What is found is
//! read by `topics::graph` as the reader may read it; what is here is what
//! that comes to: an edge only between two nodes handed out, once, never
//! from a node to itself, and each node's count of edges in and out of it
//! among those.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use crate::addressed::{folder_of, joined as under, scheme, unwritten};

/// The kinds of node, in the order they are listed.
pub const KINDS: [&str; 4] = ["topic", "document", "card", "record"];

/// What an edge from a link written in words is said to be by.
pub const LINK: &str = "link";

/// What is asked for: the projects (none, every project of the workspace
/// and what is the workspace's own) and the kinds (none, every kind).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Asked {
    pub projects: Vec<String>,
    pub kinds: Vec<String>,
}

impl Asked {
    /// What a query says: `project` and `kind`, each said once for each of
    /// several or once with commas between, each named once however often
    /// it was said. A kind that is none is refused in a sentence; anything
    /// else said is no part of it.
    pub fn read(said: &[(String, String)]) -> Result<Asked, String> {
        let mut asked = Asked::default();
        for (word, value) in said {
            let into = match word.as_str() {
                "project" => &mut asked.projects,
                "kind" => &mut asked.kinds,
                _ => continue,
            };
            for one in value.split(',').map(str::trim).filter(|one| !one.is_empty()) {
                if word == "kind" && !KINDS.contains(&one) {
                    return Err(format!(
                        "`{one}` is no kind of thing a graph holds: it is one of {}",
                        KINDS.join(", ")
                    ));
                }
                if !into.iter().any(|had| had == one) {
                    into.push(one.to_string());
                }
            }
        }
        Ok(asked)
    }

    /// Whether things of `kind` are asked for.
    pub fn wants(&self, kind: &str) -> bool {
        self.kinds.is_empty() || self.kinds.iter().any(|one| one == kind)
    }

    /// Whether what is of `project` (nothing: the workspace's own) is asked for.
    pub fn holds(&self, project: Option<&str>) -> bool {
        self.projects.is_empty()
            || project.is_some_and(|project| self.projects.iter().any(|one| one == project))
    }
}

/// A thing of the graph: what it is, what it is called and where it is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Node {
    pub id: String,
    pub kind: String,
    pub title: String,
    /// The project it is of; nothing for a page that is its workspace's own.
    pub project: Option<String>,
    /// The table it is a record of (a card's `board`, a library's name); nothing for a page of a wiki.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub table: Option<String>,
    /// Of a document, where its file is in its project.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    pub links_in: usize,
    pub links_out: usize,
}

impl Node {
    pub fn new(id: &str, kind: &str, title: &str, project: Option<&str>) -> Node {
        let title = title.trim();
        Node {
            id: id.to_string(),
            kind: kind.to_string(),
            title: if title.is_empty() { id.to_string() } else { title.to_string() },
            project: project.map(str::to_string),
            table: None,
            path: None,
            links_in: 0,
            links_out: 0,
        }
    }
}

/// What links one thing to another, and by what.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Edge {
    pub from: String,
    pub to: String,
    pub via: String,
}

impl Edge {
    pub fn new(from: &str, to: &str, via: &str) -> Edge {
        Edge { from: from.to_string(), to: to.to_string(), via: via.to_string() }
    }
}

/// Nodes and the edges between them.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Graph {
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
}

/// The graph the nodes and the edges found come to: each node once (the
/// first found of an id), by kind in [`KINDS`]'s order and then by id;
/// each edge once, only between two of them and never from one to itself,
/// in order; and each node's count of the edges into and out of it.
pub fn joined(nodes: Vec<Node>, edges: Vec<Edge>) -> Graph {
    let mut seen = BTreeSet::new();
    let mut nodes: Vec<Node> = nodes.into_iter().filter(|node| seen.insert(node.id.clone())).collect();
    let rank = |kind: &str| KINDS.iter().position(|one| *one == kind).unwrap_or(KINDS.len());
    nodes.sort_by(|one, other| (rank(&one.kind), &one.id).cmp(&(rank(&other.kind), &other.id)));
    let edges: BTreeSet<Edge> = edges
        .into_iter()
        .filter(|edge| edge.from != edge.to && seen.contains(&edge.from) && seen.contains(&edge.to))
        .collect();
    let mut ins: BTreeMap<&str, usize> = BTreeMap::new();
    let mut outs: BTreeMap<&str, usize> = BTreeMap::new();
    for edge in &edges {
        *outs.entry(&edge.from).or_default() += 1;
        *ins.entry(&edge.to).or_default() += 1;
    }
    for node in &mut nodes {
        node.links_in = ins.get(node.id.as_str()).copied().unwrap_or_default();
        node.links_out = outs.get(node.id.as_str()).copied().unwrap_or_default();
    }
    Graph { nodes, edges: edges.into_iter().collect() }
}

/// Where a link written in the document at `page` (where it is in its
/// library, `guides/install.md`) leads among the library's documents: the
/// document's place there, its `#part` or `?asked` left off. Nothing for a
/// link that says where on the network it leads (or is a page's link,
/// `topic:`), one written from the top of an address, one to a part of the
/// same page, one that leads out of the library, or one to anything that
/// is no document (`.md`).
pub fn led_to(page: &str, dest: &str) -> Option<String> {
    let dest = dest.trim();
    if dest.is_empty() || dest.starts_with(['#', '?', '/']) || scheme(dest).is_some() {
        return None;
    }
    let end = dest.find(['#', '?']).unwrap_or(dest.len());
    let target = under(folder_of(page), &unwritten(&dest[..end]))?;
    (target.ends_with(".md") && target.len() > ".md".len()).then_some(target)
}
