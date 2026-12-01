//! A workspace's things and what links them, as a graph to be drawn:
//! its wikis' pages, its projects' documents, cards and records, and the
//! links between them, read as they are now and kept nowhere.
//!
//! A page links to another, or to a document, by what it says
//! (`[words](topic:<id>)`, `kernel::topics::linked`); a document by what
//! it says too, to a page the same way and to another document of its
//! library by where that is (`usage.md`, `../overview.md`,
//! `kernel::graph::led_to`); a card or any record by a field that names
//! another (`part_of`, `fixes`, a relation: `Field::named`). Each is read
//! once, of the cells it is read from and nothing else: a page's title,
//! post, summary and place; a card's or record's title and the fields that
//! name; a document whole, as a library is read.
//!
//! **It holds only what the reader may read**, asked of each thing as every
//! route asks it: the pages where they may read records, each table where
//! they may read its records (a board's with `board:read`, a table kept
//! private only with what it is kept under, `Collection::may_read`), and a
//! document only where its file is not in a folder kept from them. An edge
//! to anything left out is left out with it (`kernel::graph::joined`).
//!
//! How long a reading took is measured (`topics.graph`). Two thousand pages
//! of about 4 KB, each linking to two others, and a thousand cards, two in
//! three part of another (three thousand things, 4,660 links, 554 KB as
//! JSON), were read in about 80 ms by a debug build on the machine this was
//! written on: what listing the pages and reading the cards takes, so
//! nothing is kept for it and no table step is added.

use std::time::Instant;

use kernel::graph::{Asked, Edge, Graph, LINK, Node, joined, led_to};
use kernel::topics::{Place, TOPICS, links_in};
use kernel::{Error, Principal, Result};
use serde_json::{Map, Value, json};
use studio::collections::Field;
use studio::documents::{folder, path_of};
use studio::{Collection, Store, Workspace};

use crate::{FACTORY, Topics};

/// The cells of a page a graph is read from.
const PAGE: &[&str] = &["title", "body", "summary", "workspace", "project"];

fn text<'a>(cells: &'a Map<String, Value>, field: &str) -> &'a str {
    cells.get(field).and_then(Value::as_str).unwrap_or_default()
}

impl Topics {
    /// The graph of the workspace `named` (its id or its name), narrowed to
    /// what `asked` asks for, as `by` may read it: `{workspace, nodes,
    /// edges}`.
    pub async fn graph(&self, named: &str, asked: &Asked, by: &Principal) -> Result<Value> {
        if !by.can("records:read") && !by.can("board:read") {
            return Err(Error::denied(format!(
                "reading a workspace's graph takes `records:read` or `board:read`, which {} holds neither of",
                by.name
            )));
        }
        let started = Instant::now();
        let space = self.studio.workspaces.get(named).await?;
        let mut found = Graph::default();
        if asked.wants("topic") {
            self.pages_of(&space, asked, by, &mut found).await?;
        }
        for project in space.projects.iter().filter(|project| asked.holds(Some(project))) {
            let tables = self.studio.collections.list(Some(project)).await?;
            for table in &tables {
                // A table drawn beside another is reached from that one's page, and is no thing of its own here.
                let beside = table.shown.beside.as_deref();
                if beside
                    .is_some_and(|other| tables.iter().any(|one| one.name == other && one.name != table.name))
                    || table.may_read(by).is_err()
                {
                    continue;
                }
                match table.store {
                    Store::Documents if asked.wants("document") => {
                        self.documents_of(table, by, &mut found).await?
                    }
                    Store::Documents | Store::Mockups => {}
                    _ => {
                        let kind = if table.name == studio::board::BOARD { "card" } else { "record" };
                        if asked.wants(kind) {
                            self.records_of(table, kind, &mut found).await?;
                        }
                    }
                }
            }
        }
        let graph = joined(found.nodes, found.edges);
        self.journal.measure("topics.graph", &[], started.elapsed().as_secs_f64() * 1000.0, true);
        Ok(json!({ "workspace": space.id, "nodes": graph.nodes, "edges": graph.edges }))
    }

    /// The pages of the workspace's wikis and of its projects', each with its links.
    async fn pages_of(
        &self,
        space: &Workspace,
        asked: &Asked,
        by: &Principal,
        found: &mut Graph,
    ) -> Result<()> {
        let Ok(table) = self.studio.collections.get(FACTORY, TOPICS).await else { return Ok(()) };
        if table.may_read(by).is_err() {
            return Ok(());
        }
        for (id, _, cells) in self.studio.collections.cells(&table, PAGE).await? {
            let project = match Place::of(&cells) {
                Some(Place::Workspace(workspace)) if workspace == space.id => None,
                Some(Place::Project(project)) if space.projects.contains(&project) => Some(project),
                _ => continue,
            };
            if !asked.holds(project.as_deref()) {
                continue;
            }
            for said in ["body", "summary"] {
                let links = links_in(text(&cells, said));
                found.edges.extend(links.iter().map(|link| Edge::new(&id, &link.topic, LINK)));
            }
            found.nodes.push(Node::new(&id, "topic", text(&cells, "title"), project.as_deref()));
        }
        Ok(())
    }

    /// The documents of a library, but those in a folder kept from `by`, each with its links and what its fields name.
    async fn documents_of(&self, library: &Collection, by: &Principal, found: &mut Graph) -> Result<()> {
        let project = &library.project;
        let within = |place: &str| match folder(library) {
            "" => place.to_string(),
            folder => format!("{folder}/{place}"),
        };
        let naming = naming(library);
        let mut read: Vec<&str> = vec!["title", "body"];
        read.extend(naming.iter().map(|field| field.name.as_str()));
        let documents: Vec<(String, String, Map<String, Value>)> = self
            .studio
            .collections
            .cells(library, &read)
            .await?
            .into_iter()
            .filter_map(|(id, _, cells)| Some((path_of(library, &id)?, id, cells)))
            .filter(|(place, ..)| !self.studio.projects.is_kept_from(project, &within(place), by))
            .collect();
        for (place, id, cells) in &documents {
            for dest in studio::pages::links(text(cells, "body")) {
                let to = match kernel::topics::link_of(&dest) {
                    Some(link) => Some(link.topic),
                    None => led_to(place, &dest)
                        .and_then(|target| documents.iter().find(|(other, ..)| *other == target))
                        .map(|(_, other, _)| other.clone()),
                };
                found.edges.extend(to.map(|to| Edge::new(id, &to, LINK)));
            }
            named_by(&naming, id, cells, found);
            let mut node = Node::new(id, "document", text(cells, "title"), Some(project));
            node.table = Some(library.name.clone());
            node.path = Some(within(place));
            found.nodes.push(node);
        }
        Ok(())
    }

    /// The cards of a board, or the records of another table, each with what its fields name.
    async fn records_of(&self, table: &Collection, kind: &str, found: &mut Graph) -> Result<()> {
        // What a record is known by: the field called `title`, else its first text, as the client takes it.
        let title = table
            .fields
            .iter()
            .find(|field| field.name == "title")
            .or_else(|| table.fields.iter().find(|field| field.kind == "text"));
        let naming = naming(table);
        let mut read: Vec<&str> = naming.iter().map(|field| field.name.as_str()).collect();
        read.extend(title.map(|field| field.name.as_str()));
        for (id, _, cells) in self.studio.collections.cells(table, &read).await? {
            named_by(&naming, &id, &cells, found);
            let said = title.map(|field| text(&cells, &field.name)).unwrap_or_default();
            let mut node = Node::new(&id, kind, said, Some(&table.project));
            node.table = Some(table.name.clone());
            found.nodes.push(node);
        }
        Ok(())
    }
}

/// The fields of a table that name records of another (or of itself).
fn naming(table: &Collection) -> Vec<&Field> {
    table.fields.iter().filter(|field| field.points_at().is_some()).collect()
}

/// An edge from the record `id` to each record its fields that name say, by the field.
fn named_by(naming: &[&Field], id: &str, cells: &Map<String, Value>, found: &mut Graph) {
    for field in naming {
        let named = cells.get(&field.name).map(|value| field.named(value)).unwrap_or_default();
        found.edges.extend(named.into_iter().map(|to| Edge::new(id, to, &field.name)));
    }
}
