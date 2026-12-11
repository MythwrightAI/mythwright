//! A project's site written out as plain files (`site/`, or a folder of
//! one's choosing), and the same pages drawn one at a time for its live
//! preview: each page its screen drawn by [`crate::render`] with what it
//! is for, in HTML that needs nothing else, beside one style sheet of the
//! tokens (`site.css`), the pictures it shows (`assets/`), a sitemap and
//! `robots.txt`. No framework, and no script but the one a page needs: a
//! form's sentences, and a tap that goes somewhere ([`SCRIPT`]).
//!
//! A page is `<route>/index.html`, so that it is at its address wherever
//! the folder is served from; every link and picture is written from where
//! the page is (`../site.css`), so that the folder is the site wherever it
//! is put. What would not be right for whoever reads it is said, never
//! refused: a heading that skips a level, a picture with nothing said of
//! it, a form sent nowhere, a record whose field is no part of an address
//! ([`Published::notes`]).
//!
//! A page that draws a topic or a wiki of the factory's is drawn in its
//! template by [`crate::topical`], the topic by the client's own renderer
//! of it; the pictures it shows and the pages of projects run among its
//! words are written beside it (`assets/_topics/`, `_frames/`).
//!
//! Which records and topics there are is the caller's to ask, as the
//! reader: this draws what it is handed and nothing else.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Map, Value};

use crate::bound::{self, Data};
use crate::render::{self, Context, Drawn, Library, Sending, escape_attr, escape_text};
use crate::site::{self, Page, Site};
use crate::topical::{self, Paged, Placed, Topics};

/// A project's design as a site is drawn from it.
#[derive(Clone, Debug, Default)]
pub struct Design {
    pub library: Library,
    /// Each screen, as its file holds it, by its name.
    pub screens: BTreeMap<String, Value>,
    pub site: Site,
    /// What its pages draw of the factory's topics, and what draws them.
    pub topics: Topics,
}

impl Design {
    /// The design of these files: the tokens' text, each component's and
    /// screen's name and text, and the site's text, or why the site cannot be read.
    pub fn of(
        tokens: Option<&str>,
        components: &[(String, String)],
        screens: &[(String, String)],
        site: &str,
    ) -> Result<Design, String> {
        let names: Vec<String> = screens.iter().map(|(name, _)| name.clone()).collect();
        let slotted = site::slotted(components);
        let site = site::read(site, site::Against { screens: Some(&names), components: Some(&slotted) })?;
        let screens = screens
            .iter()
            .filter_map(|(name, text)| Some((name.clone(), serde_json::from_str(text).ok()?)))
            .collect();
        Ok(Design { library: Library::of(tokens, components), screens, site, topics: Topics::default() })
    }

    /// Every table the site draws from: its pages' and each repeated node's.
    pub fn tables(&self) -> BTreeSet<String> {
        fn walk(node: &Value, into: &mut BTreeSet<String>) {
            if let Some(Ok(data)) =
                node.get("repeat").map(|said| bound::data_checked("", "repeat", said, false))
            {
                into.insert(data.table);
            }
            for child in node.get("children").and_then(Value::as_array).into_iter().flatten() {
                walk(child, into);
            }
        }
        let mut tables: BTreeSet<String> = self
            .site
            .pages
            .iter()
            .filter_map(|page| page.data.as_ref().map(|data| data.table.clone()))
            .collect();
        for screen in self.screens.values().chain(self.library.components.values()) {
            if let Some(root) = screen.get("root") {
                walk(root, &mut tables);
            }
        }
        tables
    }

    /// The forms a screen holds, as it is drawn.
    pub fn forms_of(&self, screen: &str) -> Vec<render::Form> {
        let Some(root) = self.screens.get(screen).and_then(|screen| screen.get("root")) else {
            return Vec::new();
        };
        render::draw(root, &Map::new(), &self.library, Context::default()).forms
    }
}

/// The records of each table, as the reader may read them.
pub type Tables = BTreeMap<String, Vec<Map<String, Value>>>;

/// What a file written is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Body {
    Text(String),
    /// A file of the project, from its top, copied as it is.
    Copied(String),
    /// What is attached to a topic, by the attachment's id, copied as it is.
    Attached(String),
    /// A file of a project (this one or another), from its top, copied as it is: a page run among a topic's words.
    Framed {
        project: String,
        path: String,
    },
    /// A model of a project (this one or another), from its top, copied as it is, and the files a glTF names beside
    /// it: what a model block draws on the site, in a frame of the program's own viewer (card 910, C8).
    Modelled {
        project: String,
        path: String,
    },
}

/// Where a site keeps the models its model blocks draw, each under its project (card 910, C8).
pub const MODELS: &str = "assets/_files/";

/// A file of the site, from the top of where it is written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Written {
    pub path: String,
    pub body: Body,
}

/// A site written out: its files, and what is not right in it, each a sentence.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Published {
    pub files: Vec<Written>,
    pub notes: Vec<String>,
}

/// What every page starts from, as the client's renderer has it (`RESET`).
pub const RESET: &str = "*, *::before, *::after { box-sizing: border-box; margin: 0; padding: 0; }
ul, ol { list-style: none; }
:where(button, input, textarea) { font: inherit; color: inherit; background: none; border: 0; }
a { color: inherit; text-decoration: none; }
img { display: block; max-width: 100%; }
:where([data-field]) { display: flex; flex-direction: column; gap: 4px; }
:where([data-field]:has(> input[type=\"checkbox\"])) { flex-direction: row; flex-wrap: wrap; align-items: center; gap: 6px; }
:where([data-field] > input:not([type=\"checkbox\"]), [data-field] > select, [data-field] > textarea) { padding: 6px 8px; border: 1px solid var(--color-border, currentColor); border-radius: var(--radius-sm, 4px); background: var(--color-surface, Canvas); }
:where(button[type=\"submit\"]) { align-self: flex-start; padding: 8px 14px; border-radius: var(--radius-md, 6px); background: var(--color-accent, CanvasText); color: var(--color-on-accent, Canvas); cursor: pointer; }
:where([data-says]) { flex-basis: 100%; color: var(--color-danger, #b91c1c); }
:where([data-says]:empty) { display: none; }";

/// What a site's pages are laid out by beside the tokens: none of it a
/// token's but by the variables it falls back from.
const SHEET: &str = "html, body { min-height: 100%; }
body { background: var(--color-surface, Canvas); color: var(--color-text, CanvasText); }
.site-nav { display: flex; flex-wrap: wrap; gap: var(--space-4, 16px); padding: var(--space-3, 12px) var(--space-4, 16px); }
.site-nav a[aria-current] { text-decoration: underline; }
[data-go] { cursor: pointer; }";

/// The one script a page may carry: a form's fields held to what they say,
/// each refused in its sentence under it (`crate::forms`), and a tap that
/// goes somewhere. Only where a page has a form or such a tap.
pub const SCRIPT: &str = r#"(function () {
  var number = /^[+-]?(\d+\.?\d*|\.\d+)([eE][+-]?\d+)?$/;
  function email(text) {
    var at = text.indexOf('@'), place = text.slice(at + 1);
    return at > 0 && place.indexOf('@') < 0 && place.indexOf('.') > 0 && place.slice(-1) !== '.' && !/\s/.test(text);
  }
  function letters(n) { return n === 1 ? '1 letter' : n + ' letters'; }
  function wrong(control, label) {
    if (control.type === 'checkbox') return control.required && !control.checked ? 'Tick ' + label + '.' : '';
    var value = control.value;
    if (!value.trim()) return control.required ? 'Fill in ' + label + '.' : '';
    if (control.tagName === 'SELECT') return '';
    var count = Array.from(value).length, least = control.getAttribute('minlength'), most = control.getAttribute('maxlength');
    var kind = control.getAttribute('type'), pattern = control.getAttribute('pattern');
    if (kind === 'email' && !email(value.trim())) return label + ' is no email address: write it like name@example.com.';
    if (kind === 'number' && !number.test(value.trim())) return label + ' is a number.';
    if (least !== null && count < +least) return label + ' is ' + letters(+least) + ' at least.';
    if (most !== null && count > +most) return label + ' is ' + letters(+most) + ' at most.';
    if (pattern !== null && !new RegExp('^(?:' + pattern + ')$', 'u').test(value)) return label + ' is not written as it is asked for.';
    return '';
  }
  document.querySelectorAll('form[data-form]').forEach(function (form) {
    form.noValidate = true;
    form.addEventListener('submit', function (event) {
      var first = null;
      form.querySelectorAll('[data-field]').forEach(function (field) {
        var control = field.querySelector('input, select, textarea'), says = field.querySelector('[data-says]');
        var why = wrong(control, field.querySelector('[data-label]').textContent);
        says.textContent = why;
        control.setAttribute('aria-invalid', why ? 'true' : 'false');
        if (why && !first) first = control;
      });
      if (first) { event.preventDefault(); first.focus(); }
    });
  });
  function go(event) {
    var to = event.target.closest && event.target.closest('[data-go]');
    if (to && (event.type === 'click' || event.key === 'Enter')) { event.preventDefault(); location.href = to.getAttribute('data-go'); }
  }
  document.addEventListener('click', go);
  document.addEventListener('keydown', go);
})();"#;

/// The site's style sheet: the reset, the tokens and what lays the pages out.
pub fn css(design: &Design) -> String {
    let tokens = design.library.tokens.as_ref().map(render::tokens_css).unwrap_or_default();
    let topics = match design.site.pages.iter().any(|page| page.words().is_some()) {
        true => format!("{}{}", topical::SHEET, topical::keys_sheet(&design.library)),
        false => String::new(),
    };
    format!("{RESET}\n{tokens}{SHEET}\n{topics}")
}

/// What leads from the page at `address` to the top of the site.
pub fn prefix_of(address: &str) -> String {
    "../".repeat(address.split('/').filter(|part| !part.is_empty()).count())
}

/// Where the page at `address` is written.
pub fn file_of(address: &str) -> String {
    let path = address.trim_matches('/');
    if path.is_empty() { "index.html".into() } else { format!("{path}/index.html") }
}

/// One page drawn: what it is, and the record or the topic it shows.
struct Drawing<'a> {
    page: Option<&'a Page>,
    screen: &'a str,
    address: &'a str,
    record: Option<&'a Map<String, Value>>,
    placed: Option<&'a Placed>,
}

/// Each heading level that skips one, as `h1` then `h3`: the levels, in order.
fn skipped(html: &str) -> Option<(u8, u8)> {
    let mut last = 0u8;
    let bytes = html.as_bytes();
    for at in 0..bytes.len().saturating_sub(3) {
        if bytes[at] == b'<'
            && bytes[at + 1] == b'h'
            && (b'1'..=b'6').contains(&bytes[at + 2])
            && matches!(bytes[at + 3], b' ' | b'>')
        {
            let level = bytes[at + 2] - b'0';
            if level > last + 1 {
                return Some((last, level));
            }
            last = level;
        }
    }
    None
}

impl Design {
    fn title_of(&self, drawing: &Drawing) -> String {
        // A page of a wiki under its top is called what it is called; the top as its page of the site says.
        if let Some(placed) = drawing.placed.filter(|placed| placed.address != placed.route) {
            return placed.title.clone();
        }
        let said =
            drawing.page.and_then(|page| page.title.clone()).map(|title| bound::fill(&title, drawing.record));
        let screen =
            self.screens.get(drawing.screen).and_then(|screen| screen.get("title")).and_then(Value::as_str);
        said.or_else(|| screen.map(str::to_string))
            .or_else(|| drawing.placed.map(|placed| placed.title.clone()))
            .or_else(|| self.site.title.clone())
            .unwrap_or_else(|| drawing.screen.to_string())
    }

    fn nav(&self, prefix: &str, address: &str) -> String {
        if self.site.nav.is_empty() {
            return String::new();
        }
        let context = Context { prefix, sending: Sending::Published, ..Context::default() };
        let links: String = self
            .site
            .nav
            .iter()
            .map(|link| {
                let href = render::link(&context, &link.to);
                let current = if link.to == address { " aria-current=\"page\"" } else { "" };
                format!("<a href=\"{}\"{current}>{}</a>", escape_attr(&href), escape_text(&link.label))
            })
            .collect();
        format!("<nav class=\"site-nav\" aria-label=\"Site\">{links}</nav>")
    }

    /// One page as its HTML, and what was drawn of it.
    fn page_html(
        &self,
        drawing: &Drawing,
        tables: &Tables,
        sending: Sending,
        sent: Option<&str>,
    ) -> (String, Paged) {
        let prefix = prefix_of(drawing.address);
        let context = Context {
            record: drawing.record,
            tables: Some(tables),
            site: Some(&self.site),
            prefix: &prefix,
            sending,
            sent,
            held: None,
            first: 0,
        };
        let root = self
            .screens
            .get(drawing.screen)
            .and_then(|screen| screen.get("root"))
            .cloned()
            .unwrap_or(Value::Null);
        let nav = self.nav(&prefix, drawing.address);
        let paged = match (drawing.page, drawing.placed) {
            (Some(page), Some(placed)) => topical::page(&topical::Asking {
                site: &self.site,
                library: &self.library,
                page,
                placed,
                topics: &self.topics,
                context,
                nav: nav.clone(),
            }),
            _ => {
                Paged { drawn: render::draw(&root, &Map::new(), &self.library, context), ..Paged::default() }
            }
        };
        let drawn = &paged.drawn;
        let title = self.title_of(drawing);
        let mut head = vec![
            "<meta charset=\"utf-8\">".to_string(),
            "<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">".to_string(),
            format!("<title>{}</title>", escape_text(&title)),
        ];
        let description = drawing
            .page
            .filter(|page| drawing.placed.is_none_or(|placed| placed.address == page.route))
            .and_then(|page| page.description.as_deref())
            .map(|said| bound::fill(said, drawing.record))
            .or_else(|| self.summary_of(drawing));
        if let Some(description) = &description {
            head.push(format!("<meta name=\"description\" content=\"{}\">", escape_attr(description)));
        }
        head.push(format!("<meta property=\"og:title\" content=\"{}\">", escape_attr(&title)));
        if let Some(description) = &description {
            head.push(format!("<meta property=\"og:description\" content=\"{}\">", escape_attr(description)));
        }
        if let Some(image) =
            drawing.page.and_then(|page| page.image.as_deref()).map(|said| bound::fill(said, drawing.record))
        {
            let elsewhere = image.starts_with("https://") || image.starts_with("http://");
            let at = match (&self.site.url, elsewhere) {
                (_, true) => image.clone(),
                (Some(url), false) => {
                    format!("{url}/assets/{}", kernel::addressed::written(image.trim_start_matches('/')))
                }
                (None, false) => {
                    format!("{prefix}assets/{}", kernel::addressed::written(image.trim_start_matches('/')))
                }
            };
            head.push(format!("<meta property=\"og:image\" content=\"{}\">", escape_attr(&at)));
        }
        if let Some(url) = &self.site.url {
            head.push(format!(
                "<link rel=\"canonical\" href=\"{}\">",
                escape_attr(&format!("{url}{}", drawing.address))
            ));
        }
        head.push(format!("<link rel=\"stylesheet\" href=\"{prefix}site.css\">"));
        if !drawn.css.is_empty() {
            head.push(format!("<style>\n{}\n</style>", drawn.css));
        }
        // A template says where its words are (its own `main`, or none); a screen is the page's main.
        let main = paged.templated
            || root.get("props").and_then(|props| props.get("tag")).and_then(Value::as_str) == Some("main");
        let body = if main { drawn.html.clone() } else { format!("<main>{}</main>", drawn.html) };
        let script = if drawn.goes || !drawn.forms.is_empty() {
            format!("\n<script>\n{SCRIPT}\n</script>")
        } else {
            String::new()
        };
        let html = format!(
            "<!doctype html>\n<html lang=\"{}\">\n<head>\n{}\n</head>\n<body>\n{}{body}{script}\n</body>\n</html>\n",
            escape_attr(&self.site.lang),
            head.join("\n"),
            if paged.nav_in { String::new() } else { nav }
        );
        (html, paged)
    }

    /// What a topic's page says of itself where its page of the site says nothing: its summary's first line.
    fn summary_of(&self, drawing: &Drawing) -> Option<String> {
        let topic = self.topics.read.get(&drawing.placed?.topic)?;
        let line = topic.summary.lines().map(str::trim).find(|line| !line.is_empty())?;
        Some(line.chars().take(300).collect())
    }

    /// The records a page is drawn for: one with no data drawn once, one
    /// picked by its param once for each record, one with data and no param its first.
    fn drawings<'a>(
        &'a self,
        page: &'a Page,
        tables: &'a Tables,
        notes: &mut Vec<String>,
    ) -> Vec<(String, Option<&'a Map<String, Value>>)> {
        let Some(data) = &page.data else { return vec![(page.route.clone(), None)] };
        let records: &[Map<String, Value>] = tables.get(&data.table).map(Vec::as_slice).unwrap_or_default();
        let Some(by) = &data.by else {
            return vec![(page.route.clone(), bound::picked(data, records, None))];
        };
        let mut out = Vec::new();
        for record in bound::chosen(&Data { limit: data.limit, ..data.clone() }, records) {
            let value = bound::text_of(record.get(by));
            let fine = !value.is_empty()
                && value != "."
                && value != ".."
                && value.chars().all(|c| c.is_ascii_alphanumeric() || "-_.~".contains(c));
            if !fine {
                notes.push(format!(
                    "A record of `{}` was not published at `{}`: its `{by}` is `{value}`, which is no part of an address. Give it one of letters, digits, `-` and `_`.",
                    data.table, page.route
                ));
                continue;
            }
            out.push((site::address(&page.route, Some(&value)), Some(record)));
        }
        out
    }
}

/// A page of the site to be drawn: its address, and the record or the topic it shows.
type ToDraw<'a> = (String, Option<&'a Map<String, Value>>, Option<&'a Placed>);

/// The site written out: every page (each record of a page picked by its
/// param), the page drawn where no page is, the style sheet, the pictures,
/// the sitemap and `robots.txt`; and what is not right, said.
pub fn publish(design: &Design, tables: &Tables) -> Published {
    let mut out = Published::default();
    let mut assets: Vec<String> = Vec::new();
    let mut addresses: Vec<String> = Vec::new();
    let mut said_forms: BTreeSet<String> = BTreeSet::new();
    let mut beside: Vec<Written> = Vec::new();
    for page in &design.site.pages {
        // A page of a wiki is at its own address under the route: where another page is there already, that one is.
        let placed: Vec<(String, Option<&Placed>)> = match page.words() {
            None => Vec::new(),
            Some(_) => design
                .topics
                .placed
                .iter()
                .filter(|placed| placed.route == page.route)
                .filter(|placed| {
                    let taken = placed.address != page.route
                        && design.site.pages.iter().any(|other| site::matched(std::slice::from_ref(other), &placed.address).is_some_and(|(found, _)| found.wiki.is_none()));
                    if taken {
                        out.notes.push(format!(
                            "The page of the wiki at `{}` is not published: the site has a page of its own there.",
                            placed.address
                        ));
                    }
                    !taken
                })
                .map(|placed| (placed.address.clone(), Some(placed)))
                .collect(),
        };
        let drawings: Vec<ToDraw<'_>> = match page.words() {
            None => design
                .drawings(page, tables, &mut out.notes)
                .into_iter()
                .map(|(at, record)| (at, record, None))
                .collect(),
            Some(_) => placed.into_iter().map(|(at, placed)| (at, None, placed)).collect(),
        };
        for (address, record, placed) in drawings {
            let drawing =
                Drawing { page: Some(page), screen: &page.screen, address: &address, record, placed };
            let (html, paged) = design.page_html(&drawing, tables, Sending::Published, None);
            let drawn = paged.drawn;
            notes_of(&address, &html, &drawn, &mut said_forms, &mut out.notes);
            out.notes.extend(paged.notes);
            for (id, path) in paged.pictures {
                if !beside.iter().any(|one| one.path == path) {
                    beside.push(Written { path, body: Body::Attached(id) });
                }
            }
            for (project, path) in paged.frames {
                let at = format!("_frames/{project}/{path}");
                if !beside.iter().any(|one| one.path == at) {
                    beside.push(Written { path: at, body: Body::Framed { project, path } });
                }
            }
            for (project, path) in paged.models {
                let at = format!("{MODELS}{project}/{path}");
                if !beside.iter().any(|one| one.path == at) {
                    beside.push(Written { path: at, body: Body::Modelled { project, path } });
                }
            }
            if let Some(image) = page
                .image
                .as_deref()
                .map(|said| bound::fill(said, record))
                .filter(|image| !image.starts_with("http"))
            {
                drawn_asset(&mut assets, image.trim_start_matches('/'));
            }
            for asset in drawn.assets {
                drawn_asset(&mut assets, &asset);
            }
            out.files.push(Written { path: file_of(&address), body: Body::Text(html) });
            addresses.push(address);
        }
    }
    if let Some(screen) = &design.site.not_found {
        let drawing = Drawing { page: None, screen, address: "/", record: None, placed: None };
        let (html, paged) = design.page_html(&drawing, tables, Sending::Published, None);
        paged.drawn.assets.iter().for_each(|asset| drawn_asset(&mut assets, asset));
        out.files.push(Written { path: "404.html".into(), body: Body::Text(html) });
    }
    out.files.push(Written { path: "site.css".into(), body: Body::Text(css(design)) });
    for asset in assets {
        out.files.push(Written { path: format!("assets/{asset}"), body: Body::Copied(asset) });
    }
    out.files.extend(beside);
    let url = design.site.url.clone().unwrap_or_default();
    if url.is_empty() {
        out.notes.push("The site says no `url`, so its sitemap names each page by its path alone: say the `https://` address it is published at.".into());
    }
    let locs: String = addresses
        .iter()
        .map(|address| format!("  <url><loc>{}</loc></url>\n", escape_text(&format!("{url}{address}"))))
        .collect();
    let sitemap = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n{locs}</urlset>\n"
    );
    out.files.push(Written { path: "sitemap.xml".into(), body: Body::Text(sitemap) });
    let robots = match url.is_empty() {
        true => "User-agent: *\nAllow: /\n".to_string(),
        false => format!("User-agent: *\nAllow: /\nSitemap: {url}/sitemap.xml\n"),
    };
    out.files.push(Written { path: "robots.txt".into(), body: Body::Text(robots) });
    out
}

fn drawn_asset(assets: &mut Vec<String>, path: &str) {
    if !path.is_empty() && !assets.iter().any(|one| one == path) {
        assets.push(path.to_string());
    }
}

/// What is not right on the page at `address`, said once.
fn notes_of(address: &str, html: &str, drawn: &Drawn, forms: &mut BTreeSet<String>, notes: &mut Vec<String>) {
    if let Some((was, level)) = skipped(html) {
        let after = if was == 0 { "first".to_string() } else { format!("after `h{was}`") };
        notes.push(format!(
            "On `{address}`, the heading `h{level}` comes {after}: a page's headings go down one level at a time, from `h1`."
        ));
    }
    for id in &drawn.unsaid {
        notes.push(format!("On `{address}`, the picture `{id}` says no `alt`: say what it shows, or nothing where it is only for looks."));
    }
    for form in drawn.forms.iter().filter(|form| form.url.is_none()) {
        if forms.insert(form.name.clone()) {
            notes.push(format!(
                "The form `{}` has no `url`: published, it is sent nowhere. Give it the `https://` address it is sent to.",
                form.name
            ));
        }
    }
}

/// What the live preview answers for `address`: its status and page. A
/// form is sent to the factory (`_forms/<screen>/<form>`), and `sent`
/// names the form just sent, which says so.
pub fn live(design: &Design, tables: &Tables, address: &str, sent: Option<&str>) -> (u16, String) {
    let found = site::matched(&design.site.pages, address);
    let address = address.trim_end_matches('/').to_string();
    let address = if address.is_empty() { "/".to_string() } else { address };
    let drawn = found.and_then(|(page, param)| {
        // A page of the topics is where a topic is placed, and nothing is anywhere else under a wiki.
        if page.words().is_some() {
            return design
                .topics
                .at(&address)
                .filter(|placed| placed.route == page.route)
                .map(|placed| (page, None, Some(placed)));
        }
        let record = match &page.data {
            None => None,
            Some(data) => {
                let records: &[Map<String, Value>] =
                    tables.get(&data.table).map(Vec::as_slice).unwrap_or_default();
                let record = bound::picked(data, records, param.as_deref());
                // A page picked by a param that names no record the reader may read is none.
                if record.is_none() && param.is_some() {
                    return None;
                }
                record
            }
        };
        Some((page, record, None))
    });
    match drawn {
        Some((page, record, placed)) => {
            let drawing =
                Drawing { page: Some(page), screen: &page.screen, address: &address, record, placed };
            let sending = Sending::Live { screen: &page.screen, back: &address };
            (200, design.page_html(&drawing, tables, sending, sent).0)
        }
        None => match &design.site.not_found {
            Some(screen) => {
                let drawing = Drawing { page: None, screen, address: &address, record: None, placed: None };
                (404, design.page_html(&drawing, tables, Sending::Live { screen, back: &address }, None).0)
            }
            None => (
                404,
                format!(
                    "<!doctype html>\n<html lang=\"{}\">\n<head>\n<meta charset=\"utf-8\">\n<title>Not found</title>\n</head>\n<body>\n<main><h1>There is no page at {}.</h1></main>\n</body>\n</html>\n",
                    escape_attr(&design.site.lang),
                    escape_text(&address)
                ),
            ),
        },
    }
}
