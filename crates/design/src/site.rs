//! A project's site (`design/site.json`): its pages, each a route (`/`,
//! `/pricing`, `/blog/:slug`) and the screen it draws, with its title,
//! description and social picture, and what it draws of a table
//! ([`crate::bound`]); the site's navigation, and the screen drawn where
//! no page is. [`checked`] refuses one in a sentence, and [`matched`]
//! finds the page an address is, both as the client does
//! (`ui/src/designsite.ts`), case for case (`designsitecases.json`).
//!
//! ```json
//! { "title": "Shop", "lang": "en", "url": "https://shop.example",
//!   "pages": [{ "route": "/", "screen": "home", "title": "Shop" },
//!             { "route": "/blog/:slug", "screen": "post", "title": "{{title}}",
//!               "data": { "table": "posts", "by": "slug" } }],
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
pub const PAGE_SAID: &[&str] = &["route", "screen", "title", "description", "image", "data"];
/// The most pages a site has, and links its navigation.
pub const MOST_PAGES: usize = 500;
pub const MOST_LINKS: usize = 50;
/// The most letters a route has.
pub const LONGEST_ROUTE: usize = 200;

/// One page of a site.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Page {
    pub route: String,
    pub screen: String,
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

/// The site `text` holds, each page's screen one of `screens` where they
/// are known, or why it cannot be read.
pub fn read(text: &str, screens: Option<&[String]>) -> Result<Site, String> {
    let value: Value = serde_json::from_str(text).map_err(|err| format!("The site is not JSON: {err}."))?;
    checked(&value, screens)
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
pub fn checked(value: &Value, screens: Option<&[String]>) -> Result<Site, String> {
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
        let drawn = screen(&who, page.get("screen").unwrap_or(&Value::Null))?;
        let data = page.get("data").map(|data| bound::data_checked(&who, "data", data, true)).transpose()?;
        let param = route.split('/').find_map(|part| part.strip_prefix(':'));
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

/// The page of `pages` the address `path` is, and its param's value where
/// its route has one: a route of fixed parts before one with a param, then
/// in the order they are said. A `/` at the end is no part.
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
    fixed.chain(with).find_map(|page| fits(page).map(|param| (page, param)))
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
