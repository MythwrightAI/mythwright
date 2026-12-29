//! A workspace's tree as plain values (card 865, G3; design §6): how its projects, its own pages and channels,
//! folders of its own and links to any resource are arranged in the side panel, above each group's outline.
//!
//! What a tree holds, by key:
//! - **implied nodes**, never kept unless moved: each group of the workspace (`project:<id>`), and its own pages
//!   (`page:<id>`) and channels (`channel:<id>`), in the order the panel draws them, handed in by whoever reads it;
//! - **its own folders**, `w1`, `w2`, … never given twice in a workspace;
//! - **links**, by address (`link:<address>`, G1's forms), which put a resource of anywhere where it is shown here,
//!   leaving it where it is and who may read it as it was.
//!
//! It is changed by operations and never written back whole ([`Op`], [`apply`]): a reader is handed less than is kept
//! (what they may not follow is left out), and a tree written back from what they saw would lose what they did not. Each
//! operation is handed `seen`, the implied nodes the page drew at the top that the tree does not name, in their order:
//! they are named first, at the end of the top, so that a place said by what was seen is the place meant.
//!
//! What is drawn ([`drawn`]) is the tree's nodes that are there now (an implied node that still is, a link, every
//! folder), with what is implied and not yet in it at the end of the top: a group moved to another workspace, or in
//! the Trash, is not drawn here and is kept where it was, and back in its place as it comes back. The cases are one
//! table with the client's (`crates/resources/tests/cases/treecases.json`, the classic client's `src/tree.ts`).

use serde_json::{Map, Value, json};

use crate::addresses::Address;

/// The most letters a folder's name has.
pub const LONGEST_NAME: usize = 60;
/// How many folders deep a tree goes at most.
pub const DEEPEST: usize = 12;
/// The most nodes one tree holds.
pub const MOST_NODES: usize = 2000;
/// The most folders one tree holds.
pub const MOST_FOLDERS: usize = 500;

/// One node of a tree.
#[derive(Clone, Debug, PartialEq)]
pub enum Node {
    /// A group, a page or a channel of the workspace, or a link, by its key.
    Thing { key: String },
    /// A folder of the tree's own.
    Folder { id: String, name: String, items: Vec<Node> },
}

impl Node {
    /// What an operation names it by: a thing's key, or a folder's id.
    pub fn named(&self) -> &str {
        match self {
            Node::Thing { key } => key,
            Node::Folder { id, .. } => id,
        }
    }

    pub fn to_value(&self) -> Value {
        match self {
            Node::Thing { key } => json!({ "thing": key }),
            Node::Folder { id, name, items } => {
                json!({ "folder": id, "name": name, "items": items.iter().map(Node::to_value).collect::<Vec<_>>() })
            }
        }
    }
}

/// A workspace's tree, as it is kept.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tree {
    /// How many times it was written.
    pub nth: i64,
    /// The number the next folder made is given.
    pub next: u64,
    pub items: Vec<Node>,
}

impl Tree {
    pub fn to_value(&self) -> Value {
        json!({ "nth": self.nth, "next": self.next, "items": self.items.iter().map(Node::to_value).collect::<Vec<_>>() })
    }

    /// Every thing's key it names, wherever it is.
    pub fn things(&self) -> Vec<String> {
        let mut found = Vec::new();
        walk(&self.items, &mut |node| {
            if let Node::Thing { key } = node {
                found.push(key.clone());
            }
        });
        found
    }

    /// The tree with every thing `keep` says no to left out, every folder left in: what is handed to a reader.
    pub fn kept_to(&self, keep: &dyn Fn(&str) -> bool) -> Tree {
        fn kept(items: &[Node], keep: &dyn Fn(&str) -> bool) -> Vec<Node> {
            items
                .iter()
                .filter_map(|node| match node {
                    Node::Thing { key } => keep(key).then(|| node.clone()),
                    Node::Folder { id, name, items } => {
                        Some(Node::Folder { id: id.clone(), name: name.clone(), items: kept(items, keep) })
                    }
                })
                .collect()
        }
        Tree { items: kept(&self.items, keep), ..self.clone() }
    }
}

fn walk(items: &[Node], visit: &mut dyn FnMut(&Node)) {
    for node in items {
        visit(node);
        if let Node::Folder { items, .. } = node {
            walk(items, visit);
        }
    }
}

/// Whether `named` is a folder's id.
pub fn is_folder(named: &str) -> bool {
    named.len() > 1 && named.starts_with('w') && named[1..].bytes().all(|b| b.is_ascii_digit())
}

/// The address a link's key names, where it is a link.
pub fn link_of(key: &str) -> Option<&str> {
    key.strip_prefix("link:")
}

/// Whether `key` is an implied node's: a group's, a page's or a channel's address.
pub fn is_implied(key: &str) -> bool {
    ["project:", "page:", "channel:"].iter().any(|kind| key.len() > kind.len() && key.starts_with(kind))
}

/// Why `key` is no thing of a tree, if it is not.
pub fn unfit_key(key: &str) -> Option<String> {
    if let Some(address) = link_of(key) {
        return Address::parse(address).err().map(|wrong| wrong.message);
    }
    if is_implied(key) && Address::parse(key).is_ok() {
        return None;
    }
    Some(format!(
        "`{key}` is no thing of a workspace's tree: a thing is a group (`project:<id>`), a page (`page:<id>`) or a \
         channel (`channel:<id>`) of the workspace, or a link to any resource (`link:<address>`)."
    ))
}

/// What a folder is called, trimmed, or why `name` is not that.
pub fn named_folder(name: &Value) -> Result<String, String> {
    let name = name.as_str().unwrap_or_default().trim().to_string();
    if name.is_empty() {
        return Err("A folder is called something: say what this one is called.".to_string());
    }
    let letters = name.chars().count();
    if letters > LONGEST_NAME {
        return Err(format!("A folder's name is {LONGEST_NAME} letters at most, and this one is {letters}."));
    }
    if name.chars().any(char::is_control) {
        return Err("A folder's name is one line of words.".to_string());
    }
    Ok(name)
}

/// The tree `said` is, as it is kept, or why it is not one.
pub fn checked(said: &Value) -> Result<Tree, String> {
    let Some(said) = said.as_object() else {
        return Err("A tree is a mapping of its `items`, each a thing or a folder.".to_string());
    };
    let count = |name: &str| said.get(name).and_then(Value::as_u64).unwrap_or(0);
    let mut seen = (Vec::new(), Vec::new(), 0usize);
    let items = read(said.get("items"), 0, &mut seen)?;
    let past = seen.1.iter().map(|id: &String| id[1..].parse::<u64>().unwrap_or(0) + 1).max().unwrap_or(1);
    let tree = Tree { nth: count("nth") as i64, next: count("next").max(past).max(1), items };
    held(&tree)?;
    Ok(tree)
}

/// The nodes of `items`, counting things and folders (`seen`: things, folders, deepest).
fn read(
    items: Option<&Value>,
    depth: usize,
    seen: &mut (Vec<String>, Vec<String>, usize),
) -> Result<Vec<Node>, String> {
    let items = match items {
        None | Some(Value::Null) => return Ok(Vec::new()),
        Some(Value::Array(items)) => items,
        Some(_) => return Err("`items` is a list, each a thing or a folder.".to_string()),
    };
    seen.2 = seen.2.max(depth);
    let mut nodes = Vec::new();
    for item in items {
        let item: &Map<String, Value> =
            item.as_object().ok_or("Each item of a tree is a thing or a folder.")?;
        match (item.get("thing").and_then(Value::as_str), item.get("folder").and_then(Value::as_str)) {
            (Some(key), None) => {
                if let Some(wrong) = unfit_key(key) {
                    return Err(wrong);
                }
                if seen.0.iter().any(|one| one == key) {
                    return Err(format!("`{key}` is in the tree twice: each thing is in one place."));
                }
                seen.0.push(key.to_string());
                nodes.push(Node::Thing { key: key.to_string() });
            }
            (None, Some(id)) if is_folder(id) => {
                if seen.1.iter().any(|one| one == id) {
                    return Err(format!("Two folders are `{id}`: each folder has an id of its own."));
                }
                seen.1.push(id.to_string());
                let name = named_folder(item.get("name").unwrap_or(&Value::Null))?;
                let items = read(item.get("items"), depth + 1, seen)?;
                nodes.push(Node::Folder { id: id.to_string(), name, items });
            }
            _ => {
                return Err("An item of a tree is a thing (`thing`) or a folder (`folder`, `w1`, `w2`, …)."
                    .to_string());
            }
        }
    }
    Ok(nodes)
}

/// Holds a tree to its caps.
fn held(tree: &Tree) -> Result<(), String> {
    let (mut nodes, mut folders) = (0usize, 0usize);
    fn deepest(items: &[Node]) -> usize {
        items
            .iter()
            .map(|node| if let Node::Folder { items, .. } = node { 1 + deepest(items) } else { 0 })
            .max()
            .unwrap_or(0)
    }
    walk(&tree.items, &mut |node| {
        nodes += 1;
        folders += usize::from(matches!(node, Node::Folder { .. }));
    });
    if folders > MOST_FOLDERS {
        return Err(format!(
            "A tree holds {MOST_FOLDERS} folders at most, and this one would hold {folders}."
        ));
    }
    if nodes > MOST_NODES {
        return Err(format!(
            "A tree holds {MOST_NODES} things and folders at most, and this one would hold {nodes}."
        ));
    }
    if deepest(&tree.items) > DEEPEST {
        return Err(format!("A tree goes {DEEPEST} folders deep at most."));
    }
    Ok(())
}

/// Where something is put: into a folder (or the top), before a node of that folder (or at its end).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct At {
    pub into: Option<String>,
    pub before: Option<String>,
}

/// A change of a tree.
#[derive(Clone, Debug, PartialEq)]
pub enum Op {
    /// A folder made, answered with its id.
    Folder { name: String, at: At },
    /// A folder called something else.
    Name { folder: String, name: String },
    /// Things and folders put somewhere, in the order said.
    Move { nodes: Vec<String>, at: At },
    /// A link to a resource put somewhere.
    Link { address: String, at: At },
    /// A link taken out: what it links to stays as it is.
    Unlink { link: String },
}

impl Op {
    /// The operation `said` is, or why it is none.
    pub fn read(said: &Value) -> Result<Op, String> {
        let text = |name: &str| said.get(name).and_then(Value::as_str).map(str::to_string);
        let at = At { into: text("into"), before: text("before") };
        let needs = |name: &str| text(name).ok_or_else(|| format!("This operation says `{name}`."));
        Ok(match said.get("op").and_then(Value::as_str) {
            Some("folder") => {
                Op::Folder { name: named_folder(said.get("name").unwrap_or(&Value::Null))?, at }
            }
            Some("name") => Op::Name {
                folder: needs("folder")?,
                name: named_folder(said.get("name").unwrap_or(&Value::Null))?,
            },
            Some("move") => {
                let nodes: Vec<String> = said
                    .get("nodes")
                    .and_then(Value::as_array)
                    .map(|all| all.iter().filter_map(Value::as_str).map(str::to_string).collect())
                    .unwrap_or_default();
                if nodes.is_empty() {
                    return Err("A move says which nodes, in `nodes`.".to_string());
                }
                Op::Move { nodes, at }
            }
            Some("link") => Op::Link { address: needs("address")?, at },
            Some("unlink") => Op::Unlink { link: needs("link")? },
            _ => return Err(
                "A tree is changed by one of `folder`, `name`, `move`, `link` and `unlink`, said as `op`."
                    .to_string(),
            ),
        })
    }
}

/// What an operation came to: the tree, whether it changed what is kept, and what is answered (a folder's id).
#[derive(Clone, Debug, PartialEq)]
pub struct Applied {
    pub tree: Tree,
    pub changed: bool,
    pub done: Value,
}

/// Takes the node `named` out of `items`, wherever it is.
fn take(items: &mut Vec<Node>, named: &str) -> Option<Node> {
    if let Some(at) = items.iter().position(|node| node.named() == named) {
        return Some(items.remove(at));
    }
    items.iter_mut().find_map(|node| match node {
        Node::Folder { items, .. } => take(items, named),
        Node::Thing { .. } => None,
    })
}

/// The items of the folder `into` (the top where none), to put into.
fn items_of<'a>(items: &'a mut Vec<Node>, into: Option<&str>) -> Option<&'a mut Vec<Node>> {
    let Some(into) = into else { return Some(items) };
    for node in items.iter_mut() {
        if let Node::Folder { id, items, .. } = node {
            if id == into {
                return Some(items);
            }
            if let Some(found) = items_of(items, Some(into)) {
                return Some(found);
            }
        }
    }
    None
}

/// Whether `named` is somewhere in `items`.
fn holds(items: &[Node], named: &str) -> bool {
    let mut found = false;
    walk(items, &mut |node| found |= node.named() == named);
    found
}

/// Puts `nodes` at `at` in `tree`.
fn put(tree: &mut Tree, nodes: Vec<Node>, at: &At) -> Result<(), String> {
    let into = items_of(&mut tree.items, at.into.as_deref())
        .ok_or_else(|| format!("`{}` is no folder of this tree.", at.into.as_deref().unwrap_or_default()))?;
    let place = match &at.before {
        None => into.len(),
        Some(before) => into
            .iter()
            .position(|node| node.named() == before)
            .ok_or_else(|| format!("`{before}` is not in the folder it is to be put before."))?,
    };
    for (nth, node) in nodes.into_iter().enumerate() {
        into.insert(place + nth, node);
    }
    Ok(())
}

/// What `op` makes of `kept` (nothing kept, a tree never arranged), with the implied nodes the page `seen` named first.
pub fn apply(kept: Option<&Tree>, seen: &[String], op: &Op) -> Result<Applied, String> {
    let was = kept.cloned().unwrap_or(Tree { nth: 0, next: 1, items: Vec::new() });
    let mut tree = was.clone();
    for key in seen {
        if !is_implied(key) {
            return Err(format!("`{key}` is nothing a page draws of a workspace by itself."));
        }
        if !holds(&tree.items, key) {
            tree.items.push(Node::Thing { key: key.clone() });
        }
    }
    let mut done = Value::Null;
    match op {
        Op::Folder { name, at } => {
            let id = format!("w{}", tree.next);
            tree.next += 1;
            put(&mut tree, vec![Node::Folder { id: id.clone(), name: name.clone(), items: Vec::new() }], at)?;
            done = json!({ "folder": id });
        }
        Op::Name { folder, name } => {
            let mut found = false;
            fn rename(items: &mut [Node], folder: &str, name: &str, found: &mut bool) {
                for node in items {
                    if let Node::Folder { id, name: called, items } = node {
                        if id == folder {
                            *called = name.to_string();
                            *found = true;
                        }
                        rename(items, folder, name, found);
                    }
                }
            }
            rename(&mut tree.items, folder, name, &mut found);
            if !found {
                return Err(format!("`{folder}` is no folder of this tree."));
            }
        }
        Op::Move { nodes, at } => {
            if let Some(into) = &at.into
                && nodes.iter().any(|one| one == into)
            {
                return Err("A folder is not put into itself.".to_string());
            }
            let mut taken = Vec::new();
            for named in nodes {
                let node =
                    take(&mut tree.items, named).ok_or_else(|| format!("`{named}` is not in this tree."))?;
                if let (Node::Folder { items, .. }, Some(into)) = (&node, &at.into)
                    && holds(items, into)
                {
                    return Err("A folder is not put into a folder inside it.".to_string());
                }
                taken.push(node);
            }
            put(&mut tree, taken, at)?;
        }
        Op::Link { address, at } => {
            Address::parse(address).map_err(|wrong| wrong.message)?;
            let key = format!("link:{address}");
            if holds(&tree.items, &key) {
                return Err(format!("`{address}` is linked in this tree already: move that link."));
            }
            put(&mut tree, vec![Node::Thing { key }], at)?;
        }
        Op::Unlink { link } => {
            if link_of(link).is_none() {
                return Err(format!(
                    "`{link}` is no link: what is not a link is taken out of a tree by nothing."
                ));
            }
            take(&mut tree.items, link).ok_or_else(|| format!("`{link}` is not in this tree."))?;
        }
    }
    held(&tree)?;
    let changed = tree.items != was.items || tree.next != was.next;
    Ok(Applied { tree, changed, done })
}

/// `items`, as they are drawn, without each folder that holds no thing at any depth: what whoever does not open the
/// workspace is handed, whom a folder's name alone would tell of what they may not see.
pub fn without_empty(items: Vec<Node>) -> Vec<Node> {
    items
        .into_iter()
        .filter_map(|node| match node {
            Node::Folder { id, name, items } => {
                let items = without_empty(items);
                (!items.is_empty()).then_some(Node::Folder { id, name, items })
            }
            thing => Some(thing),
        })
        .collect()
}

/// What the panel draws of a tree handed to a reader: its nodes that are there now (an implied node that still is,
/// every link and folder), and the implied nodes it does not name after them at the top, in the order handed.
pub fn drawn(tree: &Tree, implied: &[String]) -> Vec<Node> {
    fn there(items: &[Node], implied: &[String]) -> Vec<Node> {
        items
            .iter()
            .filter_map(|node| match node {
                Node::Thing { key } => {
                    (link_of(key).is_some() || implied.contains(key)).then(|| node.clone())
                }
                Node::Folder { id, name, items } => {
                    Some(Node::Folder { id: id.clone(), name: name.clone(), items: there(items, implied) })
                }
            })
            .collect()
    }
    let mut items = there(&tree.items, implied);
    let named = tree.things();
    items.extend(
        implied.iter().filter(|key| !named.contains(key)).map(|key| Node::Thing { key: key.clone() }),
    );
    items
}
