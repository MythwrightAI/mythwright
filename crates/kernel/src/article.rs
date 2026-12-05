//! An article read out of a page fetched from the web (card 966), to be read in the drawer as plain words: its
//! headings, paragraphs, lists, quotes and code, with the links among its words, and nothing of the page around it
//! (its menus, its footer, what it shares and sells, its scripts and styles). Pure, from the page's text as it came
//! (`html::Tree`): what fetches it is the daemon's. Our own and small, as readers' views go: the element that holds
//! the most paragraphs of words, less the links among them, is the article, and what is plainly not part of it (by
//! its element, or by what its class or id say) is left out.
//!
//! **What it says of itself.** A page that keeps its article from whoever is not its subscriber (it says so in what
//! it tells search engines, or in its classes), or that draws it with its own scripts and has nothing to read
//! without them, is said to be so (`Said`), with what words there were: the drawer says why it has little, and
//! offers the browser.

use serde::Serialize;

use crate::html::{Node, Tree};

/// A run of an article's words: a link where it is one, over `http` or `https`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Span {
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub href: Option<String>,
}

/// One block of an article.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "is", rename_all = "lowercase")]
pub enum Block {
    /// A heading, at a level from 2 (the article's own title is said apart from it) to 4.
    Heading {
        level: u8,
        spans: Vec<Span>,
    },
    Paragraph {
        spans: Vec<Span>,
    },
    /// An item of a list: how deep, and whether its list is numbered.
    Item {
        depth: u8,
        ordered: bool,
        spans: Vec<Span>,
    },
    Quote {
        spans: Vec<Span>,
    },
    Code {
        text: String,
    },
}

/// What the page let be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Said {
    /// The article, as the page holds it.
    Read,
    /// The page keeps its article for its subscribers: what is read is what it shows anybody.
    Kept,
    /// The page draws its article with its own scripts, and has little or nothing to read without them.
    Scripted,
    /// Nothing to read was found in it.
    Empty,
}

/// An article as it is read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Article {
    pub said: Said,
    pub blocks: Vec<Block>,
    /// How many letters of words it has.
    pub letters: usize,
}

/// The fewest letters of words an article is taken to have where its page let it be read.
const ENOUGH: usize = 400;
/// The most blocks and letters kept of an article.
const MOST_BLOCKS: usize = 3_000;
const MOST_LETTERS: usize = 400_000;

/// Elements never part of what is read, and all that is under them.
const NEVER: &[&str] = &[
    "script", "style", "noscript", "template", "svg", "math", "iframe", "object", "embed", "canvas",
    "button", "select", "textarea", "input", "nav", "footer", "aside", "form", "dialog", "head", "title",
    "video", "audio", "picture", "img", "figure", "table", "header", "menu",
];
/// What a class or an id says of an element that is plainly not part of an article.
const AROUND: &[&str] = &[
    "comment",
    "sidebar",
    "footer",
    "navbar",
    "nav-",
    "-nav",
    "menu",
    "share",
    "social",
    "related",
    "promo",
    "advert",
    "ad-slot",
    "ads-",
    "cookie",
    "subscribe",
    "newsletter",
    "popup",
    "modal",
    "breadcrumb",
    "masthead",
    "banner",
    "sponsor",
    "recommend",
    "toolbar",
    "byline",
    "skip-link",
    "visually-hidden",
    "sr-only",
];
/// What a page says of itself where its article is for its subscribers.
const KEPT_SAYS: &[&str] = &["\"isaccessibleforfree\":false", "\"isaccessibleforfree\":\"false\"", "paywall"];
/// Inline elements whose words run on with the words round them.
const INLINE: &[&str] = &[
    "a", "abbr", "b", "bdi", "bdo", "cite", "code", "data", "del", "dfn", "em", "font", "i", "ins", "kbd",
    "mark", "q", "s", "samp", "small", "span", "strong", "sub", "sup", "time", "u", "var", "label", "big",
    "tt", "nobr",
];

/// The article of the page at `url`, from its text as it came.
pub fn read(html: &str, url: &str) -> Article {
    let tree = Tree::of(html);
    let left = |at: usize| left_out(&tree.nodes[at]);
    let root = chosen(&tree, &left);
    let mut reading = Reading { tree: &tree, url, blocks: Vec::new(), letters: 0, left: &left };
    if let Some(root) = root {
        reading.container(root, 0);
    }
    let (blocks, letters) = (reading.blocks, reading.letters);
    let squeezed: String =
        html.chars().filter(|one| !one.is_whitespace()).collect::<String>().to_ascii_lowercase();
    let kept = KEPT_SAYS.iter().any(|says| squeezed.contains(says));
    let scripts = tree.nodes.iter().filter(|node| node.tag == "script").count();
    let said = match () {
        _ if kept => Said::Kept,
        _ if letters >= ENOUGH => Said::Read,
        _ if scripts > 0 => Said::Scripted,
        _ if letters == 0 => Said::Empty,
        _ => Said::Read,
    };
    Article { said, blocks, letters }
}

/// Whether an element and all under it are left out of what is read.
fn left_out(node: &Node) -> bool {
    if node.tag.is_empty() {
        return false;
    }
    if NEVER.contains(&node.tag.as_str())
        || node.attr("hidden").is_some()
        || node.attr("aria-hidden") == Some("true")
    {
        return true;
    }
    if matches!(node.attr("role"), Some("navigation" | "complementary" | "banner" | "contentinfo" | "dialog"))
    {
        return true;
    }
    let named = format!("{} {}", node.attr("class").unwrap_or(""), node.attr("id").unwrap_or(""))
        .to_ascii_lowercase();
    // An article's own body may say it is one beside a word of these (`article-body share-free`): it stays.
    !named.contains("article") && !named.contains("content") && AROUND.iter().any(|word| named.contains(word))
}

/// The element that holds the article: each paragraph of words counts towards what holds it, and half as much
/// towards what holds that, less the share of its words that are links; the most counted is the article.
fn chosen(tree: &Tree, left: &dyn Fn(usize) -> bool) -> Option<usize> {
    let mut parent = vec![usize::MAX; tree.nodes.len()];
    let mut out = vec![false; tree.nodes.len()];
    for (at, node) in tree.nodes.iter().enumerate() {
        for kid in &node.kids {
            parent[*kid] = at;
            out[*kid] = out[at] || left(*kid);
        }
    }
    let mut score = vec![0f64; tree.nodes.len()];
    for (at, node) in tree.nodes.iter().enumerate() {
        if out[at] || !matches!(node.tag.as_str(), "p" | "pre" | "blockquote" | "li") {
            continue;
        }
        let words = words_under(tree, at, &out);
        let letters = words.chars().count();
        if letters < 25 {
            continue;
        }
        let worth = 1.0 + words.matches(',').count() as f64 + (letters as f64 / 100.0).min(3.0);
        let up = parent[at];
        if up != usize::MAX {
            score[up] += worth;
            let further = parent[up];
            if further != usize::MAX {
                score[further] += worth / 2.0;
            }
        }
    }
    let best = (0..tree.nodes.len())
        .filter(|at| score[*at] > 0.0)
        .map(|at| (at, score[at] * (1.0 - linked_share(tree, at, &out))))
        .max_by(|one, other| one.1.total_cmp(&other.1))
        .map(|(at, _)| at);
    // An `<article>` that holds the best is the article whole, its headings with it.
    best.map(|best| {
        let mut up = best;
        while up != usize::MAX {
            if tree.nodes[up].tag == "article" {
                return up;
            }
            up = parent[up];
        }
        best
    })
}

/// The words under an element, with what is left out left out (`out`: true of everything under what is left out).
fn words_under(tree: &Tree, at: usize, out: &[bool]) -> String {
    let mut said = String::new();
    for one in tree.under(at) {
        if out[one] {
            continue;
        }
        let node = &tree.nodes[one];
        if node.tag.is_empty() {
            said.push_str(&node.text);
        }
    }
    said.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The share of an element's words that are the words of links.
fn linked_share(tree: &Tree, at: usize, out: &[bool]) -> f64 {
    let all = words_under(tree, at, out).chars().count();
    if all == 0 {
        return 0.0;
    }
    let linked: usize = tree
        .under(at)
        .into_iter()
        .filter(|one| tree.nodes[*one].tag == "a" && !out[*one])
        .map(|one| words_under(tree, one, out).chars().count())
        .sum();
    (linked as f64 / all as f64).min(1.0)
}

/// What reads the article's blocks out of the element chosen.
struct Reading<'a> {
    tree: &'a Tree,
    url: &'a str,
    blocks: Vec<Block>,
    letters: usize,
    left: &'a dyn Fn(usize) -> bool,
}

impl Reading<'_> {
    fn full(&self) -> bool {
        self.blocks.len() >= MOST_BLOCKS || self.letters >= MOST_LETTERS
    }

    fn push(&mut self, block: Block) {
        let letters = match &block {
            Block::Code { text } => text.chars().count(),
            Block::Heading { spans, .. }
            | Block::Paragraph { spans }
            | Block::Item { spans, .. }
            | Block::Quote { spans } => spans.iter().map(|span| span.text.chars().count()).sum(),
        };
        if letters == 0 {
            return;
        }
        self.letters += letters;
        self.blocks.push(block);
    }

    /// The blocks of an element that holds blocks: its loose words between them a paragraph each.
    fn container(&mut self, at: usize, depth: u8) {
        let mut loose: Vec<usize> = Vec::new();
        for &kid in &self.tree.nodes[at].kids {
            if self.full() {
                return;
            }
            let node = &self.tree.nodes[kid];
            if (self.left)(kid) {
                continue;
            }
            if node.tag.is_empty() || INLINE.contains(&node.tag.as_str()) {
                loose.push(kid);
                continue;
            }
            if node.tag == "br" {
                if !loose.is_empty() {
                    loose.push(kid);
                }
                continue;
            }
            self.loose(&mut loose);
            self.block(kid, depth);
        }
        self.loose(&mut loose);
    }

    fn loose(&mut self, loose: &mut Vec<usize>) {
        if loose.is_empty() {
            return;
        }
        let spans = self.spans_of(loose);
        loose.clear();
        self.push(Block::Paragraph { spans });
    }

    fn block(&mut self, at: usize, depth: u8) {
        let tag = self.tree.nodes[at].tag.clone();
        match tag.as_str() {
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                let level = match tag.as_str() {
                    "h1" | "h2" => 2,
                    "h3" => 3,
                    _ => 4,
                };
                let spans = self.spans_of(&self.tree.nodes[at].kids.clone());
                self.push(Block::Heading { level, spans });
            }
            "p" => {
                let spans = self.spans_of(&self.tree.nodes[at].kids.clone());
                self.push(Block::Paragraph { spans });
            }
            "pre" => {
                let text: String =
                    self.tree.under(at).iter().map(|one| self.tree.nodes[*one].text.as_str()).collect();
                let text = text.trim_matches('\n').to_string();
                self.push(Block::Code { text });
            }
            "blockquote" => {
                let before = self.blocks.len();
                self.container(at, depth);
                for block in &mut self.blocks[before..] {
                    if let Block::Paragraph { spans } = block {
                        *block = Block::Quote { spans: std::mem::take(spans) };
                    }
                }
            }
            "ul" | "ol" => {
                let ordered = tag == "ol";
                for &kid in &self.tree.nodes[at].kids.clone() {
                    if self.tree.nodes[kid].tag != "li" || (self.left)(kid) {
                        continue;
                    }
                    // An item's own words, then any list inside it, deeper.
                    let kids = self.tree.nodes[kid].kids.clone();
                    let (inner, words): (Vec<usize>, Vec<usize>) = kids
                        .into_iter()
                        .partition(|one| matches!(self.tree.nodes[*one].tag.as_str(), "ul" | "ol"));
                    let spans = self.spans_of(&words);
                    self.push(Block::Item { depth, ordered, spans });
                    for list in inner {
                        self.block(list, depth.saturating_add(1).min(4));
                    }
                }
            }
            "hr" | "br" => {}
            _ => self.container(at, depth),
        }
    }

    /// The spans of a run of nodes: words, with links where they are links, spaces made one.
    fn spans_of(&self, nodes: &[usize]) -> Vec<Span> {
        let mut spans: Vec<Span> = Vec::new();
        for &at in nodes {
            self.inline(at, None, &mut spans);
        }
        tidy(spans)
    }

    fn inline(&self, at: usize, href: Option<&str>, spans: &mut Vec<Span>) {
        if (self.left)(at) {
            return;
        }
        let node = &self.tree.nodes[at];
        if node.tag.is_empty() {
            push_text(spans, &node.text, href);
            return;
        }
        if node.tag == "br" {
            push_text(spans, " ", href);
            return;
        }
        let linked =
            (node.tag == "a").then(|| node.attr("href").and_then(|to| whole(to, self.url))).flatten();
        let href = linked.as_deref().or(href);
        // A block inside words (a `div` in a `p`, as pages write) is words with a space either side.
        let block = !INLINE.contains(&node.tag.as_str());
        if block {
            push_text(spans, " ", href);
        }
        for &kid in &node.kids {
            self.inline(kid, href, spans);
        }
        if block {
            push_text(spans, " ", href);
        }
    }
}

fn push_text(spans: &mut Vec<Span>, text: &str, href: Option<&str>) {
    if let Some(last) = spans.last_mut()
        && last.href.as_deref() == href
    {
        last.text.push_str(text);
        return;
    }
    spans.push(Span { text: text.to_string(), href: href.map(str::to_string) });
}

/// Spans with their spaces made single and the ends of the run trimmed; a link with no words is its words alone.
fn tidy(spans: Vec<Span>) -> Vec<Span> {
    let mut out: Vec<Span> = Vec::new();
    let mut spaced = true;
    for span in spans {
        let mut text = String::with_capacity(span.text.len());
        for one in span.text.chars() {
            if one.is_whitespace() {
                if !spaced {
                    text.push(' ');
                }
                spaced = true;
            } else {
                text.push(one);
                spaced = false;
            }
        }
        if text.is_empty() {
            continue;
        }
        match out.last_mut() {
            Some(last) if last.href == span.href => last.text.push_str(&text),
            _ => out.push(Span { text, href: span.href }),
        }
    }
    if let Some(last) = out.last_mut() {
        let trimmed = last.text.trim_end().len();
        last.text.truncate(trimmed);
        if last.text.is_empty() {
            out.pop();
        }
    }
    // A space that ends a link belongs after it.
    for at in 0..out.len() {
        if out[at].href.is_some() && out[at].text.ends_with(' ') && at + 1 < out.len() {
            out[at].text.pop();
            out[at + 1].text.insert(0, ' ');
        }
    }
    out
}

/// A link's address made whole from the page at `url`, where it leads over `http` or `https`.
fn whole(said: &str, url: &str) -> Option<String> {
    let said = said.trim();
    if said.starts_with("https://") || said.starts_with("http://") {
        return Some(said.to_string());
    }
    let (scheme, after) = url.split_once("://")?;
    let site = after.split(['/', '?', '#']).next()?;
    if let Some(rest) = said.strip_prefix("//") {
        return Some(format!("{scheme}://{rest}"));
    }
    if said.starts_with('/') {
        return Some(format!("{scheme}://{site}{said}"));
    }
    if said.is_empty() || said.starts_with('#') || said.contains(':') {
        return None;
    }
    // Beside the page: in the folder its address names.
    let path = after[site.len()..].split(['?', '#']).next().unwrap_or("");
    let folder = path.rfind('/').map_or("/", |end| &path[..=end]);
    Some(format!("{scheme}://{site}{folder}{said}"))
}
