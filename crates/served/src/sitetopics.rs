//! What a project's site draws of the factory's topics (`design::topical`),
//! read as whoever draws the site may read it: each page of the site that
//! says `topic` or `wiki`, its topics read, each at its address; and what
//! such a page shows beside it, handed over as files: a topic's pictures
//! (`assets/_topics/…`) and the pages of projects run among its words
//! (`_frames/<project>/<path>`, with the files a page names from beside it).
//!
//! A topic the reader may not read, or that is not there, is placed all the
//! same, and its page says so: the page of the site is there whatever
//! happens to what it draws, and the publish says why it says nothing.

use std::collections::BTreeMap;

use design::publish::Design;
use design::topical::{self, Drawer, Placed, Topic, Topics};
use kernel::Principal;
use kernel::place::FACTORY;
use kernel::topics::{Line, PARENT, TOPICS, Tree};
use serde_json::Value;
use studio::Studio;

use crate::ways::listed;

/// The kinds of picture a page shows without running anything (`DRAWN_PICTURES` in `ui/src/pictures.ts`).
const PICTURES: &[&str] =
    &["image/png", "image/jpeg", "image/gif", "image/webp", "image/avif", "image/svg+xml"];

/// The topic `id` as a site draws it, where `who` may read it.
async fn topic_of(studio: &Studio, id: &str, who: &Principal) -> Option<Topic> {
    let record = studio.records.get(id, who).await.ok()?;
    let text = |field: &str| record.data.get(field).and_then(Value::as_str).unwrap_or_default().to_string();
    let attached = studio.records.attachments(id, who).await.unwrap_or_default();
    let pictures = attached
        .into_iter()
        .filter(|one| PICTURES.contains(&one.media.as_str()))
        .map(|one| (one.id, one.name))
        .collect();
    let project = Some(text("project")).filter(|project| !project.is_empty());
    Some(Topic {
        id: id.to_string(),
        title: text("title"),
        body: text("body"),
        summary: text("summary"),
        project,
        pictures,
        cover: text(kernel::topics::COVER),
        cover_position: record.data.get(kernel::topics::COVER_POSITION).and_then(Value::as_f64),
        settings: kernel::topics::page::Settings::read(&record.data),
    })
}

/// The pages of the wiki under `top`, each its id, the page it is under and its title, its top first and each before the pages under it.
async fn wiki_of(studio: &Studio, top: &str, who: &Principal) -> Vec<(String, Option<String>, String)> {
    let Ok(table) = studio.collections.get(FACTORY, TOPICS).await else { return Vec::new() };
    if who.require("records:read").is_err() || table.may_read(who).is_err() {
        return Vec::new();
    }
    let Ok(cells) = studio.collections.cells(&table, &["title", PARENT]).await else { return Vec::new() };
    let said = |cells: &serde_json::Map<String, Value>, field: &str| {
        cells.get(field).and_then(Value::as_str).filter(|said| !said.is_empty()).map(str::to_string)
    };
    let lines: Vec<Line> = cells
        .iter()
        .map(|(id, position, cells)| Line {
            id: id.clone(),
            parent: said(cells, PARENT),
            position: *position,
            space: None,
        })
        .collect();
    let titles: BTreeMap<&str, String> =
        cells.iter().map(|(id, _, cells)| (id.as_str(), said(cells, "title").unwrap_or_default())).collect();
    let tree = Tree::read(&lines);
    tree.subtree(top)
        .into_iter()
        .map(|id| {
            (id.to_string(), tree.above(id).map(str::to_string), titles.get(id).cloned().unwrap_or_default())
        })
        .collect()
}

/// What `design`'s pages draw of the topics, as `who` may read them, drawn by `drawer`.
pub async fn topics(studio: &Studio, design: &Design, who: &Principal, drawer: &Drawer) -> Topics {
    let mut topics = Topics { drawer: Some(drawer.clone()), ..Topics::default() };
    for page in &design.site.pages {
        let placed: Vec<Placed> = match (&page.topic, &page.wiki) {
            (Some(topic), _) => {
                let read = topic_of(studio, topic, who).await;
                let title = read.as_ref().map(|one| one.title.clone()).unwrap_or_default();
                if let Some(read) = read {
                    topics.read.insert(topic.clone(), read);
                }
                vec![Placed {
                    address: page.route.clone(),
                    route: page.route.clone(),
                    topic: topic.clone(),
                    parent: None,
                    title,
                }]
            }
            (None, Some(wiki)) => {
                let lines = wiki_of(studio, wiki, who).await;
                let lines = if lines.is_empty() { vec![(wiki.clone(), None, String::new())] } else { lines };
                topical::wiki_placed(&page.route, &lines)
            }
            (None, None) => continue,
        };
        for one in &placed {
            if !topics.read.contains_key(&one.topic)
                && let Some(topic) = topic_of(studio, &one.topic, who).await
            {
                topics.read.insert(one.topic.clone(), topic);
            }
        }
        topics.placed.extend(placed);
    }
    topics
}

/// The bytes of a picture attached to a topic, where `who` may read the topic.
pub async fn attached(studio: &Studio, id: &str, who: &Principal) -> Option<Vec<u8>> {
    let (attachment, file) = studio.records.attachment(id, who).await.ok()?;
    if !PICTURES.contains(&attachment.media.as_str()) {
        return None;
    }
    tokio::fs::read(file).await.ok()
}

/// A file of `project` a page run among a topic's words is made of, where `who` may read it there.
pub async fn framed(studio: &Studio, project: &str, path: &str, who: &Principal) -> Option<Vec<u8>> {
    listed(path).ok()?;
    who.require("projects:read").ok()?;
    studio.projects.may_read_path(project, path, who).await.ok()?;
    studio.projects.read_bytes(project, path).await.ok()
}

/// What a page names from beside it (`src="sim.js"`, `href="style.css"`), each from the top of its project:
/// what a page run among a topic's words is written out with, so that it runs where it is put.
pub fn named_beside(page: &str, html: &str) -> Vec<String> {
    let folder = page.rsplit_once('/').map_or("", |(folder, _)| folder);
    let mut found: Vec<String> = Vec::new();
    for mark in ["src=\"", "href=\"", "src='", "href='"] {
        let close = if mark.ends_with('"') { '"' } else { '\'' };
        for (at, _) in html.match_indices(mark) {
            let rest = &html[at + mark.len()..];
            let Some(said) = rest.split(close).next() else { continue };
            let said = said.split(['?', '#']).next().unwrap_or_default();
            let elsewhere =
                said.is_empty() || said.starts_with('/') || said.contains(':') || said.contains('\\');
            if elsewhere || said.split('/').any(|part| part == "..") {
                continue;
            }
            let path = if folder.is_empty() { said.to_string() } else { format!("{folder}/{said}") };
            let path = kernel::addressed::unwritten(&path);
            if path != page && !found.contains(&path) {
                found.push(path);
            }
        }
    }
    found
}
