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
use kernel::topics::{HOME, Line, PARENT, TOPICS, Tree, branch};
use serde_json::Value;
use studio::Studio;

use crate::ways::listed;

/// The kinds of picture a page shows without running anything (`DRAWN_PICTURES` in the classic client's `src/pictures.ts`).
const PICTURES: &[&str] =
    &["image/png", "image/jpeg", "image/gif", "image/webp", "image/avif", "image/svg+xml"];

/// The topic `id` as a site draws it, where `who` may read it.
async fn topic_of(studio: &Studio, id: &str, who: &Principal) -> Option<Topic> {
    let record = studio.records.get(id, who).await.ok()?;
    // A branch of a page is on no route of a site (card 1221, P7): a route that names one draws it as not there. Here is
    // where a site would serve a branch in its page's place to some of its readers, once experiments are designed
    // (card 1172): the route keeps naming the page, and what is drawn at it is chosen per reader.
    if kernel::topics::branch::of(&record.data).is_some() {
        return None;
    }
    let text = |field: &str| record.data.get(field).and_then(Value::as_str).unwrap_or_default().to_string();
    let attached = studio.records.attachments(id, who).await.unwrap_or_default();
    let pictures = attached
        .into_iter()
        .filter(|one| PICTURES.contains(&one.media.as_str()))
        .map(|one| (one.id, one.name))
        .collect();
    // A library's document (card 735) is its project's, which its row does not say.
    let project = Some(text("project"))
        .filter(|project| !project.is_empty())
        .or_else(|| (record.project != FACTORY).then(|| record.project.clone()));
    // Where its file is, where it is a library's document: what its pictures are written from.
    let document = match studio.collections.record(id).await {
        Ok((library, _)) if library.store == studio::Store::Documents => {
            studio::documents::path_of(&library, id).map(|path| studio::documents::file_of(&library, &path))
        }
        _ => None,
    };
    if let (Some(file), Some(project)) = (&document, &project)
        && !published_to(studio, project, file, who).await
    {
        return None;
    }
    Some(Topic {
        id: id.to_string(),
        title: text("title"),
        body: text("body"),
        summary: text("summary"),
        project,
        pictures,
        document,
        cover: text(kernel::topics::COVER),
        cover_position: record.data.get(kernel::topics::COVER_POSITION).and_then(Value::as_f64),
        settings: kernel::topics::page::Settings::read(&record.data),
    })
}

/// Whether the library's document at `file` of `project` may be drawn for `who`: for anybody who may read it, but
/// whoever reads a published site, who reads only a document that says `public: true` (or has its mark), as every
/// other way a library is published reads it (`pages::site::build`; card 1404).
async fn published_to(studio: &Studio, project: &str, file: &str, who: &Principal) -> bool {
    if who.id != Principal::public().id {
        return true;
    }
    let Ok(text) = studio.projects.read(project, file).await else { return false };
    studio::documents::setting(&text, studio::documents::MARKED)
        .is_some_and(|said| said.eq_ignore_ascii_case("true"))
}

/// The topic `id` as a site draws it, where every one of `readers` may read it.
async fn read_by_all(studio: &Studio, id: &str, readers: &[&Principal]) -> Option<Topic> {
    let mut read = None;
    for who in readers {
        let topic = topic_of(studio, id, who).await?;
        read.get_or_insert(topic);
    }
    read
}

/// The pages of the wiki under `top`, each its id, the page it is under and its title, its top first and each before the
/// pages under it: of those every one of `readers` opens by its place (decision 0012, D5), and of no other its title. The
/// tree is read of these alone, as the tree of pages is for the same reader (`topics::Topics::list`): a page under one
/// left out is a wiki of its own there, and so none of this one's; a `top` left out is as one that is not there.
async fn wiki_of(
    studio: &Studio,
    top: &str,
    readers: &[&Principal],
) -> Vec<(String, Option<String>, String)> {
    if !top.starts_with(&format!("{FACTORY}-")) {
        return shelf_of(studio, top, readers).await;
    }
    let Ok(table) = studio.collections.get(FACTORY, TOPICS).await else { return Vec::new() };
    if readers.iter().any(|who| who.require("records:read").is_err() || table.may_read(who).is_err()) {
        return Vec::new();
    }
    // `workspace` and `project` say its place, which it is opened by.
    let named = ["title", PARENT, HOME, branch::OF, "workspace", "project"];
    let Ok(mut cells) = studio.collections.cells(&table, &named).await else {
        return Vec::new();
    };
    cells.retain(|(_, _, cells)| readers.iter().all(|who| table.opens_row(cells, who)));
    let said = |cells: &serde_json::Map<String, Value>, field: &str| {
        cells.get(field).and_then(Value::as_str).filter(|said| !said.is_empty()).map(str::to_string)
    };
    let lines: Vec<Line> = cells
        .iter()
        .map(|(id, position, cells)| Line {
            id: id.clone(),
            parent: said(cells, PARENT),
            position: *position,
            owner: None,
            home: branch::line_home(said(cells, HOME), said(cells, branch::OF).as_deref()),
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

/// What `design`'s pages draw of the topics, as every one of `readers` may read them, drawn by `drawer`: whoever reads
/// its live site, or both whoever publishes it and whoever reads what is published.
pub async fn topics(studio: &Studio, design: &Design, readers: &[&Principal], drawer: &Drawer) -> Topics {
    let mut topics = Topics { drawer: Some(drawer.clone()), ..Topics::default() };
    for page in &design.site.pages {
        let placed: Vec<Placed> = match (&page.topic, &page.wiki) {
            (Some(topic), _) => {
                let read = read_by_all(studio, topic, readers).await;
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
                let lines = wiki_of(studio, wiki, readers).await;
                let lines = if lines.is_empty() { vec![(wiki.clone(), None, String::new())] } else { lines };
                topical::wiki_placed(&page.route, &lines)
            }
            (None, None) => continue,
        };
        for one in &placed {
            if !topics.read.contains_key(&one.topic)
                && let Some(topic) = read_by_all(studio, &one.topic, readers).await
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

/// A file of `project` a page run among a topic's words is made of, where `who` opens the project and may read it
/// there: whoever holds a site's way in names any project and path, whatever the site draws.
pub async fn framed(studio: &Studio, project: &str, path: &str, who: &Principal) -> Option<Vec<u8>> {
    listed(path).ok()?;
    who.require("projects:read").ok()?;
    studio.projects.dir_for(project, who).ok()?;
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

/// The pages of a project's library under `top` (the library, a folder of it or a document; card 735), as the tree of
/// pages reads them (`topics::shelf`): a folder the page of what is in it unless a document is called what it is, each
/// document under its folder's page, those beside one another by name; each its id, the page it is under and its
/// title, its top first and each before the pages under it. Nothing one of `readers` may not read, and where one is
/// whoever reads a published site nothing that is not marked public ([`published_to`]).
async fn shelf_of(
    studio: &Studio,
    top: &str,
    readers: &[&Principal],
) -> Vec<(String, Option<String>, String)> {
    let wiki = top.split(':').next().unwrap_or_default();
    if readers.iter().any(|who| who.require("records:read").is_err()) {
        return Vec::new();
    }
    let Ok(all) = studio.collections.list(None).await else { return Vec::new() };
    let Some(library) = all.into_iter().find(|one| {
        one.store == studio::Store::Documents
            && format!("{}-{}", one.project, one.name) == wiki
            && readers.iter().all(|who| one.may_read(who).is_ok())
    }) else {
        return Vec::new();
    };
    let Ok(records) = studio.collections.records(&library).await else { return Vec::new() };
    let page_at = |dir: &str| {
        if dir.is_empty() { wiki.to_string() } else { format!("{wiki}:{}", dir.replace('/', ":")) }
    };
    let up = |path: &str| path.rsplit_once('/').map_or(String::new(), |(dir, _)| dir.to_string());
    // Each page by where it is in the library (its file's place, with no ending), with its title.
    let mut pages: BTreeMap<String, String> = BTreeMap::new();
    for record in &records {
        let Some(path) = studio::documents::path_of(&library, &record.id) else { continue };
        let file = studio::documents::file_of(&library, &path);
        let mut shown = true;
        for who in readers {
            shown = shown
                && !studio.projects.is_kept_from(&library.project, &file, who)
                && published_to(studio, &library.project, &file, who).await;
        }
        if !shown {
            continue;
        }
        let stem = path.strip_suffix(studio::documents::ENDING).unwrap_or(&path).to_string();
        let title = record.data.get("title").and_then(Value::as_str).unwrap_or(&stem).to_string();
        let mut dir = up(&stem);
        while !dir.is_empty() {
            pages.entry(dir.clone()).or_insert_with(|| dir.rsplit('/').next().unwrap_or(&dir).to_string());
            dir = up(&dir);
        }
        pages.insert(stem, title);
    }
    // Called by its name, a capital first and spaces for dashes, as the tree of pages calls it.
    let spaced = library.name.replace(['-', '_'], " ");
    let mut letters = spaced.chars();
    let called: String =
        letters.next().map(|first| first.to_uppercase().chain(letters).collect()).unwrap_or_default();
    let mut lines = vec![(wiki.to_string(), None, called)];
    let mut ordered: Vec<(&String, &String)> = pages.iter().collect();
    ordered.sort_by(|(a, _), (b, _)| a.to_lowercase().cmp(&b.to_lowercase()).then(a.cmp(b)));
    // Depth first from the library, each before the pages under it.
    fn walk(
        at: &str,
        ordered: &[(&String, &String)],
        page_at: &dyn Fn(&str) -> String,
        up: &dyn Fn(&str) -> String,
        lines: &mut Vec<(String, Option<String>, String)>,
    ) {
        for (place, title) in ordered.iter().filter(|(place, _)| up(place) == at) {
            lines.push((page_at(place), Some(page_at(at)), (*title).clone()));
            walk(place, ordered, page_at, up, lines);
        }
    }
    walk("", &ordered, &page_at, &up, &mut lines);
    // From `top` down: the library whole, or the pages under one of its pages.
    let Some(from) = lines.iter().position(|(id, _, _)| id == top) else { return Vec::new() };
    let mut kept: Vec<(String, Option<String>, String)> = vec![lines[from].clone()];
    for line in &lines[from + 1..] {
        if line.1.as_ref().is_some_and(|parent| kept.iter().any(|(id, _, _)| id == parent)) {
            kept.push(line.clone());
        }
    }
    kept
}
