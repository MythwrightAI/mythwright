//! A page fetched from the web read as a tree of its elements, as forgiving as a browser of what is not well made,
//! for what reads an article out of it (`article`, card 966). Nothing of it is run: what a script or a style holds is
//! left out, and the tree is only read. Not a whole parser of HTML: it closes what a browser closes by itself (a
//! paragraph as a block begins, an item as the next begins, the open elements an end tag passes over) and leaves the
//! rest as it was written, which is near enough for reading what a page says.

/// One element of the tree, or a run of its text (`tag` empty).
#[derive(Clone, Debug, Default)]
pub struct Node {
    pub tag: String,
    pub attrs: Vec<(String, String)>,
    pub text: String,
    pub kids: Vec<usize>,
}

impl Node {
    /// What an attribute says, by its name in lowercase.
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs.iter().find(|(key, _)| key == name).map(|(_, value)| value.as_str())
    }
}

/// The tree: its nodes, the first of them its root, which holds the page.
#[derive(Clone, Debug)]
pub struct Tree {
    pub nodes: Vec<Node>,
}

/// The most nodes a page is read into: past it, the rest of the page is left unread.
const MOST: usize = 200_000;

/// Elements that hold nothing, and are never closed.
const VOID: &[&str] = &[
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source", "track",
    "wbr",
];
/// Elements whose text is read as it is until their end tag, and never as elements.
const RAW: &[&str] = &["script", "style", "textarea", "title", "xmp", "noembed", "noframes"];
/// Elements that end a paragraph open where they begin.
const BLOCKS: &[&str] = &[
    "address",
    "article",
    "aside",
    "blockquote",
    "details",
    "div",
    "dl",
    "fieldset",
    "figcaption",
    "figure",
    "footer",
    "form",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "header",
    "hr",
    "main",
    "nav",
    "ol",
    "p",
    "pre",
    "section",
    "table",
    "ul",
];

impl Tree {
    /// The tree of `html`.
    pub fn of(html: &str) -> Tree {
        let mut tree = Tree { nodes: vec![Node { tag: "#root".into(), ..Node::default() }] };
        let mut open: Vec<usize> = vec![0];
        let mut rest = html;
        while !rest.is_empty() && tree.nodes.len() < MOST {
            let Some(at) = rest.find('<') else {
                tree.text(&open, rest);
                break;
            };
            if at > 0 {
                tree.text(&open, &rest[..at]);
                rest = &rest[at..];
                continue;
            }
            if let Some(after) = rest.strip_prefix("<!--") {
                rest = after.find("-->").map_or("", |end| &after[end + 3..]);
                continue;
            }
            if rest.starts_with("<!") || rest.starts_with("<?") {
                rest = rest.find('>').map_or("", |end| &rest[end + 1..]);
                continue;
            }
            if let Some(after) = rest.strip_prefix("</") {
                let Some(end) = after.find('>') else { break };
                let name = after[..end].trim().split(|one: char| one.is_whitespace()).next().unwrap_or("");
                tree.close(&mut open, &name.to_ascii_lowercase());
                rest = &after[end + 1..];
                continue;
            }
            let starts_tag = rest[1..].chars().next().is_some_and(|one| one.is_ascii_alphabetic());
            if !starts_tag {
                tree.text(&open, "<");
                rest = &rest[1..];
                continue;
            }
            let Some((tag, attrs, after)) = start_tag(&rest[1..]) else {
                tree.text(&open, rest);
                break;
            };
            rest = after;
            if RAW.contains(&tag.as_str()) {
                let lower = rest.to_ascii_lowercase();
                let end = lower.find(&format!("</{tag}")).unwrap_or(rest.len());
                let node = tree.add(&open, Node { tag: tag.clone(), attrs, ..Node::default() });
                let inside = &rest[..end];
                let text = tree.nodes.len();
                tree.nodes[node].kids.push(text);
                tree.nodes.push(Node {
                    text: if tag == "title" { entities(inside) } else { inside.to_string() },
                    ..Node::default()
                });
                rest = &rest[end..];
                rest = rest.find('>').map_or("", |close| &rest[close + 1..]);
                continue;
            }
            tree.start(&mut open, tag, attrs);
        }
        tree
    }

    fn add(&mut self, open: &[usize], node: Node) -> usize {
        let at = self.nodes.len();
        self.nodes.push(node);
        let parent = *open.last().unwrap_or(&0);
        self.nodes[parent].kids.push(at);
        at
    }

    fn text(&mut self, open: &[usize], text: &str) {
        let parent = *open.last().unwrap_or(&0);
        let said = entities(text);
        // A run that follows a run is one run.
        if let Some(&last) = self.nodes[parent].kids.last()
            && self.nodes[last].tag.is_empty()
        {
            self.nodes[last].text.push_str(&said);
            return;
        }
        self.add(open, Node { text: said, ..Node::default() });
    }

    fn start(&mut self, open: &mut Vec<usize>, tag: String, attrs: Vec<(String, String)>) {
        let top = |open: &Vec<usize>, nodes: &Vec<Node>| nodes[*open.last().unwrap_or(&0)].tag.clone();
        // What a browser closes by itself as this begins.
        if BLOCKS.contains(&tag.as_str()) && top(open, &self.nodes) == "p" {
            open.pop();
        }
        if tag == "li" || tag == "dt" || tag == "dd" {
            let list = open.iter().rposition(|at| matches!(self.nodes[*at].tag.as_str(), "ul" | "ol" | "dl"));
            let item = open.iter().rposition(|at| matches!(self.nodes[*at].tag.as_str(), "li" | "dt" | "dd"));
            if let Some(item) = item
                && list.is_none_or(|list| item > list)
            {
                open.truncate(item);
            }
        }
        if tag == "p" && top(open, &self.nodes) == "p" {
            open.pop();
        }
        let void = VOID.contains(&tag.as_str());
        let node = self.add(open, Node { tag, attrs, ..Node::default() });
        if !void && open.len() < 512 {
            open.push(node);
        }
    }

    fn close(&mut self, open: &mut Vec<usize>, tag: &str) {
        // Closed with whatever was left open inside it; an end tag of nothing open is passed over.
        if let Some(at) = open.iter().rposition(|node| self.nodes[*node].tag == tag)
            && at > 0
        {
            open.truncate(at);
        }
    }

    /// Every element under `at`, and itself, in the order they stand.
    pub fn under(&self, at: usize) -> Vec<usize> {
        let mut found = Vec::new();
        let mut stack = vec![at];
        while let Some(one) = stack.pop() {
            found.push(one);
            stack.extend(self.nodes[one].kids.iter().rev());
        }
        found
    }
}

/// An element's attributes, each its name in lowercase and what it says.
type Attrs = Vec<(String, String)>;

/// A start tag read from after its `<`: its name, its attributes, and what follows its `>`.
fn start_tag(text: &str) -> Option<(String, Attrs, &str)> {
    let name_end =
        text.find(|one: char| one.is_whitespace() || one == '>' || one == '/').unwrap_or(text.len());
    let tag = text[..name_end].to_ascii_lowercase();
    let mut rest = &text[name_end..];
    let mut attrs = Vec::new();
    loop {
        rest = rest.trim_start_matches(|one: char| one.is_whitespace() || one == '/');
        if rest.is_empty() {
            return None;
        }
        if let Some(after) = rest.strip_prefix('>') {
            return Some((tag, attrs, after));
        }
        let key_end = rest
            .find(|one: char| one.is_whitespace() || one == '=' || one == '>' || one == '/')
            .unwrap_or(rest.len());
        let key = rest[..key_end].to_ascii_lowercase();
        rest = rest[key_end..].trim_start();
        let mut value = String::new();
        if let Some(after) = rest.strip_prefix('=') {
            let after = after.trim_start();
            match after.chars().next() {
                Some(quote @ ('"' | '\'')) => {
                    let inside = &after[1..];
                    let end = inside.find(quote).unwrap_or(inside.len());
                    value = entities(&inside[..end]);
                    rest = inside.get(end + 1..).unwrap_or("");
                }
                _ => {
                    let end =
                        after.find(|one: char| one.is_whitespace() || one == '>').unwrap_or(after.len());
                    value = entities(&after[..end]);
                    rest = &after[end..];
                }
            }
        }
        if key.is_empty() {
            // Something that is no attribute at all: passed over a letter at a time.
            rest = rest.get(1..).unwrap_or("");
            continue;
        }
        attrs.push((key, value));
    }
}

/// The named and numbered entities a page's words use.
pub fn entities(text: &str) -> String {
    if !text.contains('&') {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let said =
            rest.find(';').filter(|end| *end <= 10).and_then(|end| Some((end, entity(&rest[1..end])?)));
        match said {
            Some((end, one)) => {
                out.push_str(one.as_str());
                rest = &rest[end + 1..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

fn entity(named: &str) -> Option<String> {
    let one = match named {
        "amp" => '&',
        "lt" => '<',
        "gt" => '>',
        "quot" => '"',
        "apos" => '\'',
        "nbsp" => ' ',
        "mdash" => '—',
        "ndash" => '–',
        "hellip" => '…',
        "lsquo" => '‘',
        "rsquo" => '’',
        "ldquo" => '“',
        "rdquo" => '”',
        "copy" => '©',
        "middot" => '·',
        _ => {
            let number = match named.strip_prefix("#x").or_else(|| named.strip_prefix("#X")) {
                Some(hex) => u32::from_str_radix(hex, 16).ok()?,
                None => named.strip_prefix('#')?.parse().ok()?,
            };
            char::from_u32(number)?
        }
    };
    Some(one.to_string())
}
