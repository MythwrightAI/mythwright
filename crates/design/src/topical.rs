//! A topic of the factory's as a page of a project's site: a page of
//! `design/site.json` that says `topic` (one page) or `wiki` (a page and
//! every page under it, each at an address of its own under the route,
//! [`wiki_placed`]), drawn in a template: a component of the project's
//! library with a slot for the words ([`page`]).
//!
//! **One renderer.** The topic itself is drawn by the client's renderer of
//! a topic's blocks (`ui/src/prosedrawn.ts`), the code that draws it in the
//! factory, built with the site's entry to it (`ui/src/topicsite.ts`) into
//! one script, [`SCRIPT`], kept beside this crate by the client's build. A
//! site is drawn here, in the daemon (published as files by a pipeline or
//! the command line, with no browser anywhere), so the daemon runs that
//! script in its JavaScript engine: what draws it is handed in as a
//! [`Drawer`] (`modules::warm`, which this crate is under). A second
//! renderer of the same blocks here, held to the first by cases, was the
//! other way, and the way the screens went (`render`, twice); it was not
//! taken because a topic's blocks are many and still growing (boxes,
//! footnotes, pictures, pages run among the words), and every one would
//! have had to be written twice.
//!
//! **The template** gives the page its header, navigation, footer and
//! theme (the tokens): its slot `content` (or its first) holds the topic,
//! `nav` the site's navigation and `pages` a wiki's tree, each where it
//! has one (the tree goes over the words where it has no `pages`); its
//! props `site` and `title` are given the site's title and the page's. A
//! page with no template is the topic under the site's navigation.
//!
//! **What plays keeps playing.** A page of a project run among a topic's
//! words is a frame of its own (`sandbox`, no origin of the page's) on the
//! site as it is in the factory; the page around it holds no script. Its
//! file is the site's under `_frames/<project>/<path>`, and a picture of the
//! topic's under `assets/_topics/<attachment>/<name>`.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::sync::Arc;

use serde_json::{Map, Value, json};

use crate::render::{self, Context, Drawn, Library, escape_attr, escape_text};
use crate::site::{Page, Site};

/// The client's renderer of a topic, as the client's build makes it.
pub const SCRIPT: &str = include_str!("../drawn/topic.js");
/// The function of it that draws one.
pub const FUNCTION: &str = "drawTopic";

/// What draws a topic: handed what the script is asked (`Asked` in
/// `ui/src/topicsite.ts`), it gives back what it drew (`Drawn` there).
pub type Drawer = Arc<dyn Fn(&Value) -> Result<Value, String> + Send + Sync>;

/// A topic as a site draws it, read as whoever draws the site may read it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Topic {
    pub id: String,
    pub title: String,
    pub body: String,
    pub summary: String,
    /// The project it is a page of, where it is one's.
    pub project: Option<String>,
    /// Its pictures, each its attachment's id and the name it came with.
    pub pictures: Vec<(String, String)>,
}

/// A topic at its address on the site: the route of the page of the site it
/// is drawn by, the page it is under there, and its title.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placed {
    pub address: String,
    pub route: String,
    pub topic: String,
    pub parent: Option<String>,
    pub title: String,
}

/// What a site's pages draw of the topics: each topic read, each where it
/// is, and what draws them.
#[derive(Clone, Default)]
pub struct Topics {
    pub read: BTreeMap<String, Topic>,
    pub placed: Vec<Placed>,
    pub drawer: Option<Drawer>,
}

impl fmt::Debug for Topics {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Topics").field("read", &self.read).field("placed", &self.placed).finish()
    }
}

impl Topics {
    /// The topic at `address`.
    pub fn at(&self, address: &str) -> Option<&Placed> {
        self.placed.iter().find(|placed| placed.address == address)
    }
}

/// Where a page of a wiki is put: its parent's address and its slug.
fn under(address: &str, slug: &str) -> String {
    if address == "/" { format!("/{slug}") } else { format!("{address}/{slug}") }
}

/// A wiki's pages at their addresses under `route`: `lines` are its pages
/// (each its id, the page it is under and its title), its top page first and
/// each before the pages under it. The top page is at the route; each other
/// at its parent's address and its title's slug, numbered where a page
/// beside it has it already (`setup`, `setup-2`).
pub fn wiki_placed(route: &str, lines: &[(String, Option<String>, String)]) -> Vec<Placed> {
    let mut placed: Vec<Placed> = Vec::new();
    let mut taken: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (at, (id, parent, title)) in lines.iter().enumerate() {
        let above = (at > 0)
            .then(|| parent.as_ref().and_then(|parent| placed.iter().find(|one| one.topic == *parent)));
        let address = match above {
            None => route.to_string(),
            Some(None) => continue,
            Some(Some(above)) => {
                let first = kernel::topics::visual::slug(title);
                let beside = taken.entry(above.address.clone()).or_default();
                let mut slug = first.clone();
                for n in 2.. {
                    if !beside.contains(&slug) {
                        break;
                    }
                    slug = format!("{first}-{n}");
                }
                beside.insert(slug.clone());
                under(&above.address, &slug)
            }
        };
        let parent = if at == 0 { None } else { parent.clone() };
        placed.push(Placed {
            address,
            route: route.to_string(),
            topic: id.clone(),
            parent,
            title: title.clone(),
        });
    }
    placed
}

/// What drawing a topic's page needs beside the topic.
pub struct Asking<'a> {
    pub site: &'a Site,
    pub library: &'a Library,
    pub page: &'a Page,
    pub placed: &'a Placed,
    pub topics: &'a Topics,
    /// The page's context: what leads to the top of the site, and the rest.
    pub context: Context<'a>,
    /// The site's navigation, drawn.
    pub nav: String,
}

/// What a topic's page came to.
#[derive(Debug, Default)]
pub struct Paged {
    /// What the template drew (or the topic alone), its rules, and the project's files it shows.
    pub drawn: Drawn,
    /// Whether the site's navigation is drawn in the template, and not over it.
    pub nav_in: bool,
    /// Whether it is drawn in a template, which says what its `main` is.
    pub templated: bool,
    /// The topic's pictures it shows: each attachment's id and where the site keeps it.
    pub pictures: Vec<(String, String)>,
    /// The pages of projects run among its words: each its project and path.
    pub frames: Vec<(String, String)>,
    /// What is not right, each a sentence.
    pub notes: Vec<String>,
}

/// Where the site keeps a picture of a topic's.
pub fn picture_path(attachment: &str, name: &str) -> String {
    let name: String =
        name.chars().map(|c| if c.is_ascii_alphanumeric() || "-_.".contains(c) { c } else { '-' }).collect();
    format!("assets/_topics/{attachment}/{}", name.trim_start_matches('.'))
}

/// The slots of a component, by name, in the order they come.
fn slots_of(component: &Value) -> Vec<String> {
    let mut slots = Vec::new();
    crate::instance::slots_in(component.get("root").unwrap_or(&Value::Null), &mut slots);
    slots
}

/// Whether a component says a prop called `name`.
fn says_prop(component: &Value, name: &str) -> bool {
    component.get("props").and_then(Value::as_array).into_iter().flatten().any(|prop| prop["name"] == name)
}

/// A wiki's tree as the site's navigation of its section: every page of
/// it, each under the page it is under, the one shown marked.
fn tree(asking: &Asking) -> String {
    let pages: Vec<&Placed> =
        asking.topics.placed.iter().filter(|one| one.route == asking.placed.route).collect();
    fn branch(pages: &[&Placed], parent: Option<&str>, asking: &Asking, top: bool) -> String {
        let items: String = pages
            .iter()
            .filter(|one| {
                if top {
                    one.address == one.route
                } else {
                    one.parent.as_deref() == parent && one.address != one.route
                }
            })
            .map(|one| {
                let current =
                    if one.address == asking.placed.address { " aria-current=\"page\"" } else { "" };
                let href = render::link(&asking.context, &one.address);
                let inner = branch(pages, Some(&one.topic), asking, false);
                format!(
                    "<li><a href=\"{}\"{current}>{}</a>{inner}</li>",
                    escape_attr(&href),
                    escape_text(&one.title)
                )
            })
            .collect();
        if items.is_empty() { String::new() } else { format!("<ul>{items}</ul>") }
    }
    let top =
        pages.iter().find(|one| one.address == one.route).map(|one| one.title.clone()).unwrap_or_default();
    format!(
        "<nav class=\"site-pages\" aria-label=\"{}\">{}</nav>",
        escape_attr(&format!("Pages of {top}")),
        branch(&pages, None, asking, true)
    )
}

/// The topic drawn by its renderer: its article, and what it shows.
fn article(asking: &Asking, paged: &mut Paged) -> String {
    let placed = asking.placed;
    let Some(topic) = asking.topics.read.get(&placed.topic) else {
        paged.notes.push(format!(
            "The page `{}` draws the topic `{}`, which is not there, or not yours to read: it says so.",
            placed.address, placed.topic
        ));
        return "<article class=\"topic-article\"><div class=\"topic-article-main topic-parts\"><p class=\"topic-missing\">There is nothing here.</p></div></article>".into();
    };
    let prefix = asking.context.prefix;
    let mut links = Map::new();
    for one in &asking.topics.placed {
        links.entry(one.topic.clone()).or_insert_with(|| json!(render::link(&asking.context, &one.address)));
    }
    let pictures: Map<String, Value> = topic
        .pictures
        .iter()
        .map(|(id, name)| (id.clone(), json!(format!("{prefix}{}", picture_path(id, name)))))
        .collect();
    let pages: Vec<Value> = asking
        .topics
        .placed
        .iter()
        .filter(|one| one.route == placed.route && one.parent.as_deref() == Some(placed.topic.as_str()))
        .map(|one| json!({ "title": one.title, "href": render::link(&asking.context, &one.address) }))
        .collect();
    let asked = json!({
        "id": topic.id, "title": topic.title, "body": topic.body, "summary": topic.summary,
        "project": topic.project, "links": links, "pictures": pictures,
        "frames": format!("{prefix}_frames/"), "pages": pages,
    });
    let drawn = match &asking.topics.drawer {
        Some(drawer) => drawer(&asked),
        None => Err("nothing here draws a topic".to_string()),
    };
    match drawn {
        Ok(drawn) => {
            for id in drawn["pictures"].as_array().into_iter().flatten().filter_map(Value::as_str) {
                if let Some((id, name)) = topic.pictures.iter().find(|(one, _)| one == id) {
                    paged.pictures.push((id.clone(), picture_path(id, name)));
                }
            }
            for frame in drawn["frames"].as_array().into_iter().flatten() {
                if let (Some(project), Some(path)) = (frame["project"].as_str(), frame["path"].as_str()) {
                    paged.frames.push((project.to_string(), path.to_string()));
                }
            }
            drawn["html"].as_str().unwrap_or_default().to_string()
        }
        Err(why) => {
            paged.notes.push(format!("The page `{}` could not be drawn: {why}", placed.address));
            format!(
                "<article class=\"topic-article\"><div class=\"topic-article-main topic-parts\"><h1 class=\"topic-title\">{}</h1><p class=\"topic-missing\">This page could not be drawn.</p></div></article>",
                escape_text(&topic.title)
            )
        }
    }
}

/// A topic's page: the topic drawn by its renderer, in the page's template
/// where it says one that the library has, with the site's navigation and
/// a wiki's tree each in its slot.
pub fn page(asking: &Asking) -> Paged {
    let mut paged = Paged::default();
    let words = article(asking, &mut paged);
    let wiki = asking.page.wiki.is_some();
    let template = asking
        .page
        .template
        .as_ref()
        .and_then(|name| asking.library.components.get(name).map(|component| (name, component)));
    if let (Some(name), None) = (&asking.page.template, template) {
        paged.notes.push(format!(
            "The page `{}` is drawn in `{name}`, which is no component of the project: it is drawn with none.",
            asking.placed.address
        ));
    }
    let Some((name, component)) = template else {
        let above = if wiki { tree(asking) } else { String::new() };
        paged.drawn.html = format!("{above}{words}");
        return paged;
    };
    let slots = slots_of(component);
    let content = slots.iter().find(|slot| *slot == "content").or(slots.first()).cloned().unwrap_or_default();
    let mut held = BTreeMap::new();
    let mut given = vec![json!({ "id": "topic-words", "kind": "frame", "slot": content })];
    let has = |slot: &str| slot != content && slots.iter().any(|one| one == slot);
    paged.nav_in = has("nav") && !asking.nav.is_empty();
    if paged.nav_in {
        given.push(json!({ "id": "site-nav", "kind": "frame", "slot": "nav" }));
        held.insert("site-nav".to_string(), asking.nav.clone());
    }
    match (wiki, has("pages")) {
        (true, true) => {
            given.push(json!({ "id": "wiki-pages", "kind": "frame", "slot": "pages" }));
            held.insert("wiki-pages".to_string(), tree(asking));
            held.insert("topic-words".to_string(), words);
        }
        (true, false) => {
            held.insert("topic-words".to_string(), format!("{}{words}", tree(asking)));
        }
        _ => {
            held.insert("topic-words".to_string(), words);
        }
    }
    let mut props = Map::new();
    if let (true, Some(title)) = (says_prop(component, "site"), &asking.site.title) {
        props.insert("site".into(), json!(title));
    }
    if says_prop(component, "title") {
        props.insert("title".into(), json!(asking.placed.title));
    }
    let root = json!({ "id": "page", "kind": "instance", "props": { "component": name, "props": props }, "children": given });
    let context = Context { held: Some(&held), ..asking.context };
    paged.drawn = render::draw(&root, &Map::new(), asking.library, context);
    paged.templated = true;
    paged
}

/// What lays a topic out on a site, beside the tokens: the client's
/// classes for its blocks, in the tokens' variables (each with what it
/// falls back to where the project's tokens have none).
pub const SHEET: &str = include_str!("topical.css");
