//! A topic of the factory's as a page of a project's site: a page of
//! `design/site.json` that says `topic` (one page) or `wiki` (a page and
//! every page under it, each at an address of its own under the route,
//! [`wiki_placed`]), drawn in a template: a component of the project's
//! library with a slot for the words ([`page`]).
//!
//! **One renderer.** The topic itself is drawn by the client's renderer of
//! a topic's blocks (the classic client's `src/prosedrawn.ts`), the code that draws it in the
//! factory, built with the site's entry to it (the classic client's `src/topicsite.ts`) into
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

use crate::laidout;
use crate::render::{self, Context, Drawn, Library, escape_attr, escape_text};
use crate::site::{Page, Site};

/// The client's renderer of a topic, as the client's build makes it.
pub const SCRIPT: &str = include_str!("../drawn/topic.js");
/// The function of it that draws one.
pub const FUNCTION: &str = "drawTopic";

/// What draws a topic: handed what the script is asked (`Asked` in
/// the classic client's `src/topicsite.ts`), it gives back what it drew (`Drawn` there).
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
    /// Where its file is from the top of its project, where it is a library's document (card 735): its pictures kept
    /// beside the file are files of the project, put out as the pages run among its words are (`_frames`).
    pub document: Option<String>,
    /// Its cover as its row keeps it (`kernel::topics::cover`), and how far down a picture its band shows.
    pub cover: String,
    pub cover_position: Option<f64>,
    /// How its page is drawn, as its author says (`kernel::topics::page`).
    pub settings: kernel::topics::page::Settings,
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
    /// The models its model blocks draw: each its project and path (card 910, C8).
    pub models: Vec<(String, String)>,
    /// What is not right, each a sentence.
    pub notes: Vec<String>,
    /// Its cover as its page's hero, drawn; nothing where it shows none.
    pub hero: String,
    /// The components and forms among its words, each by the id of the element it is drawn into.
    pub embeds: Vec<(String, Value)>,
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
    let (cover, beside) = laidout::cover_asked(topic, prefix);
    let (look, wrong) = laidout::look(&placed.address, &topic.settings, asking.library);
    paged.notes.extend(wrong);
    match beside {
        Some(laidout::Beside::Attached(id, path)) => paged.pictures.push((id, path)),
        Some(laidout::Beside::Framed(project, path)) => paged.frames.push((project, path)),
        None => {}
    }
    let asked = json!({
        "id": topic.id, "title": topic.title, "body": topic.body, "summary": topic.summary,
        "project": topic.project, "links": links, "pictures": pictures, "document": topic.document,
        "frames": format!("{prefix}_frames/"), "pages": pages, "root": prefix,
        "cover": cover, "coverPosition": topic.cover_position,
        "hero": topic.settings.hero.as_deref().unwrap_or("band"),
        "library": style_library(asking.library),
        "look": look,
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
            for model in drawn["models"].as_array().into_iter().flatten() {
                if let (Some(project), Some(path)) = (model["project"].as_str(), model["path"].as_str()) {
                    paged.models.push((project.to_string(), path.to_string()));
                }
            }
            paged.notes.extend(
                drawn["wrong"].as_array().into_iter().flatten().filter_map(Value::as_str).map(|wrong| {
                    let mut letters = wrong.chars();
                    let first: String =
                        letters.next().map(|first| first.to_lowercase().collect()).unwrap_or_default();
                    format!("On `{}`, {first}{}", placed.address, letters.as_str())
                }),
            );
            paged.hero = drawn["hero"].as_str().unwrap_or_default().to_string();
            paged.embeds = laidout::embeds_of(&drawn);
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
    let address = &asking.placed.address;
    let topic = asking.topics.read.get(&asking.placed.topic);
    let settings = topic.map(|topic| topic.settings.clone()).unwrap_or_default();
    // The route's own template, where it says one, before the one the topic's page settings choose.
    let (said, by) = match (&asking.page.template, &settings.template) {
        (Some(name), _) => (Some(name), ""),
        (None, Some(name)) => (Some(name), " (its page settings)"),
        (None, None) => (None, ""),
    };
    let template = said.and_then(|name| {
        let component = asking.library.components.get(name)?;
        (!slots_of(component).is_empty()).then_some((name, component))
    });
    if let (Some(name), None) = (said, template) {
        paged.notes.push(format!(
            "The page `{address}` is drawn in `{name}`{by}, which is no template of the project, a component with a slot: it is drawn with none."
        ));
    }
    let hero = std::mem::take(&mut paged.hero);
    let Some((name, component)) = template else {
        let above = if wiki { tree(asking) } else { String::new() };
        paged.drawn.html = format!("{hero}{above}{words}");
        laidout::embedded(
            &mut paged.drawn,
            &paged.embeds,
            asking.library,
            asking.context,
            &asking.placed.topic,
        );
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
    // Its cover goes across the page where the template has room for it, and over the words where it has none.
    let words = match (hero.is_empty(), has("hero")) {
        (false, true) => {
            given.push(json!({ "id": "page-hero", "kind": "frame", "slot": "hero" }));
            held.insert("page-hero".to_string(), hero);
            words
        }
        _ => format!("{hero}{words}"),
    };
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
    let laid = laidout::laid(address, name, component, &content, &settings, asking.library);
    paged.notes.extend(laid.notes);
    let mut root = json!({
        "id": "page", "kind": "instance",
        "props": { "component": name, "props": props, "overrides": laid.overrides },
        "children": given,
    });
    if !laid.style.is_empty() {
        root["style"] = Value::Object(laid.style);
    }
    let context = Context { held: Some(&held), ..asking.context };
    paged.drawn = render::draw(&root, &Map::new(), asking.library, context);
    laidout::embedded(&mut paged.drawn, &paged.embeds, asking.library, asking.context, &asking.placed.topic);
    paged.templated = true;
    paged
}

/// The forms among the words of `topic` as its page on the site draws them: what a form sent from the live preview
/// (`_forms/<topic>/<form>`) is held to.
pub fn forms_of(topics: &Topics, library: &Library, topic: &str) -> Vec<render::Form> {
    let Some(read) = topics.read.get(topic) else { return Vec::new() };
    let Some(drawer) = &topics.drawer else { return Vec::new() };
    let asked = json!({ "id": read.id, "title": read.title, "body": read.body, "summary": read.summary, "project": read.project });
    let Ok(drawn) = drawer(&asked) else { return Vec::new() };
    let mut drawn_forms = Drawn::default();
    for (id, node) in laidout::embeds_of(&drawn) {
        drawn_forms.html = format!("<div class=\"laid-embed\" data-embed=\"{id}\"></div>");
        laidout::embedded(&mut drawn_forms, &[(id, node)], library, Context::default(), topic);
    }
    drawn_forms.forms
}

/// What a page's blocks' keys are held to of a library (`kernel::topics::styled`, the client's `blockstyles.ts`): each
/// token's type by its path, and its widths, narrowest first; nothing where the library has no tokens that read.
pub fn style_library(library: &Library) -> Value {
    let Some(tokens) = &library.tokens else { return Value::Null };
    let kinds: Map<String, Value> =
        tokens.tokens.values().map(|token| (token.path.clone(), json!(token.kind.word()))).collect();
    let widths: Vec<&str> = library.breakpoints.iter().map(|one| one.name.as_str()).collect();
    json!({ "tokens": kinds, "breakpoints": widths })
}

/// The sheet a site lays its pages' blocks' keys out by at each of the library's widths (the shipped library's where it
/// has no tokens): `kernel::topics::styled::sheet`, the text the client writes in the factory.
pub fn keys_sheet(library: &Library) -> String {
    let widths: Vec<(String, u32)> = match &library.tokens {
        Some(_) => library.breakpoints.iter().map(|one| (one.name.clone(), one.width)).collect(),
        None => SHIPPED_WIDTHS.iter().map(|(name, width)| (name.to_string(), *width)).collect(),
    };
    kernel::topics::styled::sheet(&widths)
}

/// The widths the library that ships has, narrowest first (`starter/tokens.json`, held to it by a test).
pub const SHIPPED_WIDTHS: &[(&str, u32)] = &[("phone", 390), ("tablet", 768), ("desktop", 1280)];

/// What lays a topic out on a site, beside the tokens: the client's
/// classes for its blocks, in the tokens' variables (each with what it
/// falls back to where the project's tokens have none).
pub const SHEET: &str = include_str!("topical.css");
