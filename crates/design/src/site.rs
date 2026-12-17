//! A project's site (`design/site.json`): its pages, each a route (`/`,
//! `/pricing`, `/blog/:slug`) and the screen it draws, with its title,
//! description and social picture, and what it draws of a table
//! ([`crate::bound`]); or a page that draws a page of the factory's
//! (`page`), or a wiki (a page and every page under it, each at its own
//! address under the route), in a template ([`crate::topical`]); the site's navigation,
//! and the screen drawn where no page is. [`checked`] refuses one in a
//! sentence, and [`matched`] finds the page an address is, both as the
//! client does (the classic client's `src/designsite.ts`), case for case
//! (`designsitecases.json`).
//!
//! ```json
//! { "title": "Shop", "lang": "en", "url": "https://shop.example",
//!   "pages": [{ "route": "/", "screen": "home", "title": "Shop" },
//!             { "route": "/blog/:slug", "screen": "post", "title": "{{title}}",
//!               "data": { "table": "posts", "by": "slug" } },
//!             { "route": "/about", "page": "@-topics-82", "template": "article-page" },
//!             { "route": "/docs", "wiki": "@-topics-80", "template": "article-page" }],
//!   "nav": [{ "label": "Home", "to": "/" }],
//!   "notFound": "missing" }
//! ```

use serde_json::{Map, Value};

use crate::bound::{self, Data};
use crate::tokens::listed;
use crate::values;

/// Where the site is said.
pub const FILE: &str = "design/site.json";

/// What a site's file says, and each page.
pub const SAID: &[&str] = &["title", "lang", "url", "pages", "nav", "notFound"];
pub const PAGE_SAID: &[&str] =
    &["route", "screen", "page", "wiki", "template", "title", "description", "image", "data"];
/// What a page of a site said for the page of the factory it draws before topics were called pages: read as `page`,
/// and the file written with `page` once it is read so ([`renamed`]).
pub const WAS_PAGE: &str = "topic";
/// The most pages a site has, and links its navigation.
pub const MOST_PAGES: usize = 500;
pub const MOST_LINKS: usize = 50;
/// The most letters a route has.
pub const LONGEST_ROUTE: usize = 200;

/// One page of a site.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Page {
    pub route: String,
    /// The screen it draws: none (empty) where it draws a page or a wiki.
    pub screen: String,
    /// The page of the factory it draws, by its id.
    pub topic: Option<String>,
    /// The wiki it draws: the page at the route, and every page under it at its own address below.
    pub wiki: Option<String>,
    /// The component a page or a wiki is drawn in, its words in the component's slot.
    pub template: Option<String>,
    pub title: Option<String>,
    pub description: Option<String>,
    pub image: Option<String>,
    pub data: Option<Data>,
}

impl Page {
    /// The name of its route's param, where it has one.
    pub fn param(&self) -> Option<&str> {
        self.route.split('/').find_map(|part| part.strip_prefix(':'))
    }

    /// What of the factory's pages it draws: `page` or `wiki`, and its id.
    pub fn words(&self) -> Option<(&'static str, &str)> {
        match (&self.topic, &self.wiki) {
            (Some(topic), _) => Some(("page", topic)),
            (None, Some(wiki)) => Some(("wiki", wiki)),
            (None, None) => None,
        }
    }
}

/// Whether `id` is a page of the factory's: a page of a wiki, `@-topics-` and its number; or, since a library's
/// documents are pages (card 735), a page of a project's library, by what its documents' ids begin with: the library
/// (`shop-docs`), a folder of it or a document (`shop-docs:guides:install`).
pub fn is_topic(id: &str) -> bool {
    let start = format!("{}-{}-", kernel::place::FACTORY, kernel::topics::TOPICS);
    if let Some(n) = id.strip_prefix(&start) {
        return !n.is_empty() && n.len() <= 18 && n.bytes().all(|b| b.is_ascii_digit());
    }
    let mut parts = id.split(':');
    let library = parts.next().unwrap_or_default();
    let named = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_';
    let sound = |part: &str| !part.is_empty() && part != "." && part != ".." && !part.contains(['/', '\\']);
    id.len() <= 512
        && library.contains('-')
        && !library.starts_with('-')
        && library.bytes().all(named)
        && parts.all(sound)
}

/// A link of the site's navigation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    pub label: String,
    pub to: String,
}

/// A site, checked.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Site {
    pub title: Option<String>,
    pub lang: String,
    pub url: Option<String>,
    pub pages: Vec<Page>,
    pub nav: Vec<Link>,
    pub not_found: Option<String>,
}

/// What a site's pages are checked against, where it is known: the
/// project's screens, and its components, each its name and whether it has
/// a slot (what a template is).
#[derive(Clone, Copy, Default)]
pub struct Against<'a> {
    pub screens: Option<&'a [String]>,
    pub components: Option<&'a [(String, bool)]>,
}

/// Each component of these (each its name and what its file holds), and
/// whether it has a slot: what a page's `template` is checked against.
pub fn slotted(components: &[(String, String)]) -> Vec<(String, bool)> {
    components
        .iter()
        .map(|(name, text)| {
            let value: Value = serde_json::from_str(text).unwrap_or_default();
            let mut slots = Vec::new();
            crate::instance::slots_in(value.get("root").unwrap_or(&Value::Null), &mut slots);
            (name.clone(), !slots.is_empty())
        })
        .collect()
}

/// `text` with each of its pages that says the page of the factory it draws as it was said before topics were called
/// pages (`"topic":`) saying it as `"page":`, everything else as it was written; nothing where none says so, or where
/// it is no site that reads.
pub fn renamed(text: &str) -> Option<String> {
    let value: Value = serde_json::from_str(text).ok()?;
    let pages = value.get("pages")?.as_array()?;
    let was = |page: &Value| page.get(WAS_PAGE).is_some() && page.get("page").is_none();
    if !pages.iter().any(was) {
        return None;
    }
    let mut wanted = value.clone();
    for page in wanted["pages"].as_array_mut()?.iter_mut().filter(|page| was(page)) {
        let page = page.as_object_mut()?;
        let said = page.remove(WAS_PAGE)?;
        page.insert("page".into(), said);
    }
    // Each `"topic":` that is a key put as `"page":` where it is, which keeps the file as it was written; and the
    // whole written afresh where that comes to anything else.
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find("\"topic\"") {
        let after = rest[at + 7..].trim_start();
        let key = after.starts_with(':') && !rest[..at].ends_with('\\');
        out.push_str(&rest[..at]);
        out.push_str(if key { "\"page\"" } else { "\"topic\"" });
        rest = &rest[at + 7..];
    }
    out.push_str(rest);
    match serde_json::from_str::<Value>(&out) {
        Ok(read) if read == wanted => Some(out),
        _ => serde_json::to_string_pretty(&wanted).ok().map(|text| text + "\n"),
    }
}

/// The site `text` holds, checked against what is known, or why it cannot be read.
pub fn read(text: &str, against: Against) -> Result<Site, String> {
    let value: Value = serde_json::from_str(text).map_err(|err| format!("The site is not JSON: {err}."))?;
    checked(&value, against)
}

/// Whether a part of a route that is no param is one an address holds as it is.
fn is_part(part: &str) -> bool {
    !part.is_empty()
        && part != "."
        && part != ".."
        && part.chars().all(|c| c.is_ascii_alphanumeric() || "-_.~".contains(c))
}

/// Why `route` is no route, where it is not one: `/`, or parts each after
/// a `/`, each letters, digits, `-`, `_`, `.` and `~`, or `:` and a param's
/// name, a param once.
pub fn route_wrong(route: &str) -> Option<String> {
    let form = "a route is `/`, or parts after `/` of letters, digits, `-`, `_`, `.` and `~`, or `:` and the name of a param, like `/blog/:slug`";
    if route == "/" {
        return None;
    }
    if !route.starts_with('/') || route.ends_with('/') || route.len() > LONGEST_ROUTE {
        return Some(format!("`{route}` is no route: {form}."));
    }
    let mut params: Vec<&str> = Vec::new();
    for part in route[1..].split('/') {
        match part.strip_prefix(':') {
            Some(param) if values::is_name(param) => {
                if params.contains(&param) {
                    return Some(format!(
                        "`{route}` says the param `{param}` twice: a param is one part of a route."
                    ));
                }
                params.push(param);
            }
            Some(param) => {
                return Some(format!(
                    "`{route}` has the param `:{param}`, which is no param's name: a param is `:` and letters, digits, `-` and `_`."
                ));
            }
            None if is_part(part) => {}
            None => return Some(format!("`{route}` is no route: {form}.")),
        }
    }
    (params.len() > 1).then(|| {
        format!("`{route}` has {} params: a page draws one record, picked by one param.", params.len())
    })
}

/// A route as it is compared with another: each param the same.
fn shape(route: &str) -> String {
    route.split('/').map(|part| if part.starts_with(':') { ":" } else { part }).collect::<Vec<_>>().join("/")
}

fn text_of(who: &str, map: &Map<String, Value>, key: &str) -> Result<Option<String>, String> {
    match map.get(key) {
        None => Ok(None),
        Some(Value::String(text)) => Ok(Some(text.clone())),
        Some(_) => Err(format!("{who}'s `{key}` is text.")),
    }
}

/// The site `value` is, checked, or the first reason it is not one.
pub fn checked(value: &Value, against: Against) -> Result<Site, String> {
    let screens = against.screens;
    let map = value.as_object().ok_or_else(|| {
        "The site is a mapping with its `pages`, and its `title`, `lang`, `url`, `nav` and `notFound`, and this is not one."
            .to_string()
    })?;
    let mut keys: Vec<&String> = map.keys().collect();
    keys.sort();
    if let Some(other) = keys.iter().find(|key| !SAID.contains(&key.as_str())) {
        return Err(format!(
            "The site says `{other}`, which a site does not: it says {}.",
            listed(SAID, "and")
        ));
    }
    let screen = |who: &str, said: &Value| -> Result<String, String> {
        let name = values::shown(said);
        if !said.is_string() || !crate::component::is_name(&name) {
            return Err(format!("{who} draws `{name}`, which is no screen's name."));
        }
        if screens.is_some_and(|screens| !screens.contains(&name)) {
            return Err(format!("{who} draws `{name}`, which is no screen of the project."));
        }
        Ok(name)
    };
    let mut site = Site {
        title: text_of("The site", map, "title")?,
        lang: text_of("The site", map, "lang")?.unwrap_or_else(|| "en".into()),
        url: text_of("The site", map, "url")?,
        ..Site::default()
    };
    let lang_fine = |lang: &str| {
        !lang.is_empty() && lang.len() <= 35 && lang.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
    };
    if !lang_fine(&site.lang) {
        return Err(format!(
            "The site's `lang` is `{}`, which is no language: write its tag, like `en` or `pt-BR`.",
            site.lang
        ));
    }
    if let Some(url) = &site.url
        && (!crate::forms::is_address(url) || url.ends_with('/'))
    {
        return Err(format!(
            "The site's `url` is `{url}`: it is the `https://` address it is published at, with no `/` at its end."
        ));
    }
    let pages = match map.get("pages") {
        None => &Vec::new(),
        Some(Value::Array(pages)) => pages,
        Some(_) => return Err("The site's `pages` is a list, each with its `route` and `screen`.".into()),
    };
    if pages.len() > MOST_PAGES {
        return Err(format!("The site has more than {MOST_PAGES} pages."));
    }
    for (at, one) in pages.iter().enumerate() {
        let n = at + 1;
        let page = one.as_object().ok_or_else(|| {
            format!(
                "Page {n} of the site is {}, and a page is a mapping with its `route` and `screen`.",
                values::kind_of(one)
            )
        })?;
        let route = match page.get("route") {
            Some(Value::String(route)) => route.clone(),
            _ => {
                return Err(format!(
                    "Page {n} of the site has no `route`: say its address, like `/pricing`."
                ));
            }
        };
        let who = format!("The page `{route}`");
        if let Some(why) = route_wrong(&route) {
            return Err(why);
        }
        let renamed = (!page.contains_key("page")).then(|| page.get(WAS_PAGE).cloned()).flatten();
        let mut page = page.clone();
        if let Some(said) = renamed {
            page.remove(WAS_PAGE);
            page.insert("page".into(), said);
        }
        let page = &page;
        let mut keys: Vec<&String> = page.keys().collect();
        keys.sort();
        if let Some(other) = keys.iter().find(|key| !PAGE_SAID.contains(&key.as_str())) {
            return Err(format!(
                "{who} says `{other}`, which a page does not: it says {}.",
                listed(PAGE_SAID, "and")
            ));
        }
        if let Some(was) = site.pages.iter().find(|was| shape(&was.route) == shape(&route)) {
            return Err(match was.route == route {
                true => format!("Two pages are `{route}`: a route is one page's."),
                false => format!("`{}` and `{route}` are one route: a route is one page's.", was.route),
            });
        }
        let said: Vec<&str> =
            ["screen", "page", "wiki"].into_iter().filter(|key| page.contains_key(*key)).collect();
        if let [one, other, ..] = said.as_slice() {
            return Err(format!(
                "{who} says `{one}` and `{other}`: a page draws one screen, one page of the factory or one wiki."
            ));
        }
        let (topic, wiki) = (topic_of(&who, page, "page")?, topic_of(&who, page, "wiki")?);
        let words = if topic.is_some() { Some("page") } else { wiki.as_ref().map(|_| "wiki") };
        let drawn = match words {
            Some(_) => String::new(),
            None => screen(&who, page.get("screen").unwrap_or(&Value::Null))?,
        };
        let template = match (page.get("template"), words) {
            (None, _) => None,
            (Some(_), None) => {
                return Err(format!(
                    "{who} draws the screen `{drawn}`, which is drawn as it is: a `template` is for a page that draws a page of the factory or a wiki."
                ));
            }
            (Some(said), Some(_)) => Some(template_of(&who, said, against.components)?),
        };
        let param = route.split('/').find_map(|part| part.strip_prefix(':'));
        if let Some(kind) = words {
            if page.contains_key("data") {
                return Err(format!(
                    "{who} draws a {kind}, which draws no record of a table: it says no `data`."
                ));
            }
            if param.is_some() {
                return Err(format!(
                    "{who} draws a {kind}, which is no record's page: its route has no param."
                ));
            }
        }
        let data = page.get("data").map(|data| bound::data_checked(&who, "data", data, true)).transpose()?;
        match (param, data.as_ref().and_then(|data| data.by.as_deref())) {
            (Some(param), None) => {
                return Err(format!(
                    "{who} has the param `{param}`, and draws no record by it: say the table in `data`, and the field `by` that the param is."
                ));
            }
            (None, Some(by)) => {
                return Err(format!(
                    "{who} picks its record by `{by}`, and its route has no param to pick it by: write one, like `{route}/:{by}`."
                ));
            }
            _ => {}
        }
        site.pages.push(Page {
            route,
            screen: drawn,
            topic,
            wiki,
            template,
            title: text_of(&who, page, "title")?,
            description: text_of(&who, page, "description")?,
            image: text_of(&who, page, "image")?,
            data,
        });
    }
    match map.get("nav") {
        None => {}
        Some(Value::Array(links)) if links.len() <= MOST_LINKS => {
            for (at, one) in links.iter().enumerate() {
                let n = at + 1;
                let link = one.as_object().filter(|link| {
                    link.len() == 2
                        && link
                            .get("label")
                            .and_then(Value::as_str)
                            .is_some_and(|label| !label.trim().is_empty())
                        && link.get("to").is_some_and(Value::is_string)
                });
                let Some(link) = link else {
                    return Err(format!(
                        "Link {n} of the site's `nav` is a mapping of its `label` and where it goes `to`, and nothing else."
                    ));
                };
                let (label, to) = (values::shown(&link["label"]), values::shown(&link["to"]));
                let routed = site.pages.iter().any(|page| page.route == to && page.param().is_none());
                if !routed && !crate::prototype::is_link(&to) {
                    return Err(format!(
                        "The link `{label}` goes to `{to}`, which is no page of the site: it goes to a route with no param, or an `https://` address."
                    ));
                }
                site.nav.push(Link { label, to });
            }
        }
        Some(_) => {
            return Err(format!(
                "The site's `nav` is a list of at most {MOST_LINKS} links, each its `label` and where it goes `to`."
            ));
        }
    }
    if let Some(said) = map.get("notFound") {
        site.not_found = Some(screen("The site's `notFound`", said)?);
    }
    Ok(site)
}

/// The page or wiki a page says, where it says one: its id, checked.
fn topic_of(who: &str, page: &Map<String, Value>, key: &str) -> Result<Option<String>, String> {
    let Some(said) = page.get(key) else { return Ok(None) };
    match said.as_str().filter(|id| is_topic(id)) {
        Some(id) => Ok(Some(id.to_string())),
        None if key == "page" => Err(format!(
            "{who} draws the page `{}`, which is no page's id: a page of the factory is named by its id, like `@-topics-12`, or a library's document like `shop-docs:guides:install`.",
            values::shown(said)
        )),
        None => Err(format!(
            "{who} draws the wiki `{}`, which is no page's id: a wiki is named by the id of its top page, like `@-topics-12`, or a library's like `shop-docs`.",
            values::shown(said)
        )),
    }
}

/// The template a page says, checked against the components where they are known.
fn template_of(who: &str, said: &Value, components: Option<&[(String, bool)]>) -> Result<String, String> {
    let name = values::shown(said);
    if !said.is_string() || !crate::component::is_name(&name) {
        return Err(format!("{who} is drawn in `{name}`, which is no component's name."));
    }
    match components.map(|all| all.iter().find(|(one, _)| *one == name)) {
        Some(None) => Err(format!("{who} is drawn in `{name}`, which is no component of the project.")),
        Some(Some((_, false))) => Err(format!(
            "{who} is drawn in `{name}`, which has no slot for the page's words: give the component a slot, or choose another."
        )),
        _ => Ok(name),
    }
}

/// The page of `pages` the address `path` is, and its param's value where
/// its route has one: a route of fixed parts before one with a param, then
/// in the order they are said, and then a wiki whose route the address is
/// under, its param what is under it (`intro/setup`). A `/` at the end is
/// no part.
pub fn matched<'a>(pages: &'a [Page], path: &str) -> Option<(&'a Page, Option<String>)> {
    let trimmed = path.trim_end_matches('/');
    let parts: Vec<&str> = if trimmed.is_empty() { Vec::new() } else { trimmed[1..].split('/').collect() };
    if !path.starts_with('/') || parts.iter().any(|part| part.is_empty()) {
        return None;
    }
    let fits = |page: &Page| -> Option<Option<String>> {
        let route: Vec<&str> =
            if page.route == "/" { Vec::new() } else { page.route[1..].split('/').collect() };
        if route.len() != parts.len() {
            return None;
        }
        let mut param = None;
        for (want, part) in route.iter().zip(&parts) {
            match want.strip_prefix(':') {
                Some(_) => param = Some(kernel::addressed::unwritten(part)),
                None if want == part => {}
                None => return None,
            }
        }
        Some(param)
    };
    let fixed = pages.iter().filter(|page| page.param().is_none());
    let with = pages.iter().filter(|page| page.param().is_some());
    if let Some(found) = fixed.chain(with).find_map(|page| fits(page).map(|param| (page, param))) {
        return Some(found);
    }
    pages.iter().filter(|page| page.wiki.is_some()).find_map(|page| {
        let route: Vec<&str> =
            if page.route == "/" { Vec::new() } else { page.route[1..].split('/').collect() };
        if parts.len() <= route.len() || !route.iter().zip(&parts).all(|(want, part)| want == part) {
            return None;
        }
        let rest: Vec<String> =
            parts[route.len()..].iter().map(|part| kernel::addressed::unwritten(part)).collect();
        Some((page, Some(rest.join("/"))))
    })
}

/// The route a screen is published at: the first page with no param that draws it.
pub fn route_of<'a>(site: &'a Site, screen: &str) -> Option<&'a str> {
    site.pages
        .iter()
        .find(|page| page.screen == screen && page.param().is_none())
        .map(|page| page.route.as_str())
}

/// The address of `route` with its param `value`, where it has one.
pub fn address(route: &str, value: Option<&str>) -> String {
    route
        .split('/')
        .map(|part| match (part.strip_prefix(':'), value) {
            (Some(_), Some(value)) => value.to_string(),
            _ => part.to_string(),
        })
        .collect::<Vec<_>>()
        .join("/")
}
