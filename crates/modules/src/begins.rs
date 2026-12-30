//! What the text of a script writes out of what it begins: each step that
//! begins a blueprint, with the names and what it hands as far as the text
//! says them, and the words that stand elsewhere in it.
//!
//! Nothing is run here, and nothing is refused by it: it is for a list of
//! what a person is to look at (`conducting::stopped`). So only what is
//! written out is found. A name put together as the text runs (`"soup@" +
//! version`), or read from somewhere, is not, and what is read says that
//! something is left open there ([`Worth::Open`]).
//!
//! A step is read in the two ways the texts that ship write one: a mapping
//! that says `do`, and a call that is handed the action and then what it is
//! done with (`steps.need("work", "call", { … })`). A name given once to a
//! word (`var SOUP = "soup@2"`) is read where the word is used. What is done
//! around a step (`on_success`, `watch`) is read as steps are. What the text
//! says of itself (`meta`) is not read in it: whoever asks has that already,
//! and asks [`of_itself`] what it begins.

use std::cell::Cell;
use std::collections::HashMap;

use behaviour::Meta;
use serde_json::{Map, Value};

/// The actions that begin a blueprint by a name they are handed, or hand
/// one on that is asked for (`runner::Engine::may_name`, `may_begin_for`,
/// `may_hand_said`). An action that begins one is added here with how it
/// says it ([`begun`]).
pub const BEGINS: &[&str] = &[
    "call",
    "start",
    "instance.start",
    "project.set_up",
    "project.begin",
    "interview.start",
    "compare.start",
];
/// What asks for a pipeline's run, whose settings are asked for as a
/// step's are.
const ASKED: &str = "pipeline.asked";
/// The actions that read the rows of a table named `collection`.
const READS: &[&str] = &["rows.read", "record.list"];
/// Where a step says the rules it is watched by, and what each of those fires on.
const WATCHES: &str = "watch";
const FIRES: &[&str] = &["after", "every", "log"];
/// The deepest brackets are read in a text, and the deepest a word given
/// once is followed.
const MOST_DEEP: usize = 120;
/// The most places of a text are read for what they come to: a few words
/// given to one another over and over would else be read for ever.
const MOST_READ: usize = 200_000;

/// What a place of a text comes to, as far as it is written out.
#[derive(Clone, Debug, PartialEq)]
pub enum Worth {
    /// A word, a flag, or something that names nothing (a number).
    Said(Value),
    /// Only known as it runs; with the words written out in it, one of
    /// which it may be (`first ? "a@1" : "b@1"`).
    Open(Vec<String>),
    List(Vec<Worth>),
    /// `open`, where something more is said over it as it runs.
    Map {
        cells: Vec<(String, Worth)>,
        open: bool,
    },
}

impl Worth {
    fn unknown() -> Worth {
        Worth::Open(Vec::new())
    }

    /// What `value` comes to, where it is written out: a word with a hole in
    /// it (`${params.soup}`) is filled by the runner, as it runs.
    fn of(value: &Value) -> Worth {
        match value {
            Value::String(word) if word.contains("${") => Worth::unknown(),
            Value::Array(all) => Worth::List(all.iter().map(Worth::of).collect()),
            Value::Object(all) => {
                let cells = all.iter().map(|(name, value)| (name.clone(), Worth::of(value))).collect();
                Worth::Map { cells, open: false }
            }
            value => Worth::Said(value.clone()),
        }
    }

    /// The blueprint that is named in it: as `behaviour`, by a text from before that was said `blueprint`,
    /// which goes first where both are.
    fn blueprint(&self) -> Option<Worth> {
        let written = |name: &str| match self {
            Worth::Map { cells, .. } => cells.iter().rev().find(|(called, _)| called == name),
            _ => None,
        };
        let said = |name: &str| written(name).filter(|(_, worth)| *worth != Worth::Said(Value::Null));
        said("blueprint")
            .or_else(|| said("behaviour"))
            .map_or_else(|| self.cell("blueprint"), |(_, worth)| Some(worth.clone()))
    }

    /// What is said under `name`: open, where all of it is; nothing, where
    /// it is written out and leaves that out.
    pub fn cell(&self, name: &str) -> Option<Worth> {
        match self {
            Worth::Map { cells, open } => match cells.iter().rev().find(|(called, _)| called == name) {
                Some((_, worth)) => Some(worth.clone()),
                None => open.then(Worth::unknown),
            },
            Worth::Open(_) => Some(Worth::unknown()),
            _ => None,
        }
    }

    /// Whether something of it is known only as it runs.
    pub fn is_open(&self) -> bool {
        match self {
            Worth::Said(_) => false,
            Worth::Open(_) => true,
            Worth::List(all) => all.iter().any(Worth::is_open),
            Worth::Map { cells, open } => *open || cells.iter().any(|(_, worth)| worth.is_open()),
        }
    }

    /// It as a value: what is open says each word it may be, or nothing.
    pub fn value(&self) -> Value {
        match self {
            Worth::Said(value) => value.clone(),
            Worth::Open(words) if words.is_empty() => Value::Null,
            Worth::Open(words) => Value::from(words.clone()),
            Worth::List(all) => all.iter().map(Worth::value).collect(),
            Worth::Map { .. } => Value::Object(self.fields()),
        }
    }

    /// The cells of it as values; none where it is no mapping.
    pub fn fields(&self) -> Map<String, Value> {
        match self {
            Worth::Map { cells, .. } => {
                cells.iter().map(|(name, worth)| (name.clone(), worth.value())).collect()
            }
            _ => Map::new(),
        }
    }

    /// Each of a list; what is open is one that is open.
    fn items(&self) -> Vec<Worth> {
        match self {
            Worth::List(all) => all.clone(),
            Worth::Open(words) => vec![Worth::Open(words.clone())],
            _ => Vec::new(),
        }
    }

    /// `item` said over it, as a step done for each of a list is told.
    fn under(&self, item: &Worth) -> Worth {
        match (self, item) {
            (Worth::Map { cells, open }, Worth::Map { cells: over, open: more }) => {
                Worth::Map { cells: cells.iter().chain(over).cloned().collect(), open: *open || *more }
            }
            (Worth::Map { cells, .. }, Worth::Open(_)) => Worth::Map { cells: cells.clone(), open: true },
            _ => Worth::unknown(),
        }
    }

    /// Every word written out in it.
    fn every(&self, found: &mut Vec<String>) {
        match self {
            Worth::Said(Value::String(word)) => found.push(word.clone()),
            Worth::Said(_) => {}
            Worth::Open(words) => found.extend(words.iter().cloned()),
            Worth::List(all) => all.iter().for_each(|one| one.every(found)),
            Worth::Map { cells, .. } => cells.iter().for_each(|(_, one)| one.every(found)),
        }
    }

    /// One of it, which one being known only as it runs.
    fn one_of(&self) -> Worth {
        let mut words = Vec::new();
        self.every(&mut words);
        Worth::Open(words)
    }

    /// The words that are written out in what is open of it.
    fn loose(&self, found: &mut Vec<String>) {
        match self {
            Worth::Said(_) => {}
            Worth::Open(words) => found.extend(words.iter().cloned()),
            Worth::List(all) => all.iter().for_each(|one| one.loose(found)),
            Worth::Map { cells, .. } => cells.iter().for_each(|(_, one)| one.loose(found)),
        }
    }
}

/// In which project a step begins what it names, where that is not its own.
#[derive(Clone, Debug, PartialEq)]
pub enum Elsewhere {
    /// The one of this id.
    Project(Worth),
    /// The one that is called this, or is made and called so.
    Called(Worth),
}

/// One blueprint a step begins, or hands settings to.
#[derive(Clone, Debug, PartialEq)]
pub struct Begins {
    pub name: Worth,
    /// What it is handed.
    pub with: Worth,
    /// Whether the name itself is asked for; else only what it is handed.
    pub asked: bool,
    pub elsewhere: Option<Elsewhere>,
}

/// What a text writes out.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Written {
    pub begins: Vec<Begins>,
    /// The words that stand alone where nothing says what is done with
    /// them: handed to a function of the text's own, say. A step that is
    /// [`Written::open`] may begin one.
    pub loose: Vec<String>,
    /// The tables it reads the rows of, by name.
    pub reads: Vec<String>,
}

impl Written {
    /// Whether it begins something whose name is known only as it runs.
    pub fn open(&self) -> bool {
        self.begins.iter().any(|one| one.asked && one.name.is_open())
    }
}

/// What the script `source` writes out, where `acts` says whether a word is
/// an action; or why it cannot be read.
pub fn written(source: &str, acts: &dyn Fn(&str) -> bool) -> Result<Written, String> {
    let mut reading = Reading { text: source.chars().collect(), at: 0 };
    let nodes = reading.nodes(None, 0)?;
    let mut given = HashMap::new();
    given_once(&nodes, &mut given);
    let given: HashMap<String, Node> = given.into_iter().filter_map(|(word, to)| Some((word, to?))).collect();
    let text = Text { given, acts, read: Cell::new(0) };
    let mut found = Written::default();
    text.walk(&nodes, false, 0, &mut found);
    if text.read.get() > MOST_READ {
        return Err("it says too much by the words it gives to other words".into());
    }
    found.loose.sort();
    found.loose.dedup();
    Ok(found)
}

/// What a blueprint says of itself that it begins: by what is done as a run
/// of it goes well, fails or ends, as it is carried over, and as its
/// instance stops, is held and goes on. `call` and `start` are steps of a
/// run, and none of these does them.
pub fn of_itself(meta: &Meta) -> Vec<Begins> {
    let runs = [&meta.on_success, &meta.on_fail, &meta.on_finish, &meta.on_update].into_iter().flatten();
    let runs = runs.filter_map(|entry| Some((entry.get("do")?.as_str()?, Worth::of(entry.get("with")?))));
    let stops = [&meta.stops, &meta.held, &meta.goes_on].into_iter().flatten();
    let stops = stops.map(|stop| (stop.does.as_str(), Worth::of(&Value::Object(stop.with.clone()))));
    runs.chain(stops)
        .filter(|(does, _)| !matches!(*does, "call" | "start"))
        .flat_map(|(does, with)| begun(does, &with))
        .collect()
}

/// A piece of a text.
#[derive(Clone, Debug, PartialEq)]
enum Node {
    /// A word in quotes, whole.
    Quoted(String),
    /// A name, or a word of the language.
    Word(String),
    Sign(&'static str),
    /// What names nothing: a number, a pattern.
    Other,
    /// A text put together as it runs (`` `a${b}` ``).
    Mixed,
    Group(char, Vec<Node>),
}

/// The signs of more than one character, the longest first.
const SIGNS: &[&str] = &[
    "===", "!==", "**=", "...", "&&=", "||=", "??=", ">>>", "=>", "==", "!=", "<=", ">=", "&&", "||", "??",
    "?.", "++", "--", "+=", "-=", "*=", "/=", "%=", "|=", "&=", "^=", "<<", ">>", "**",
];
const ONES: &[&str] = &[
    "+", "-", "*", "/", "%", "=", "<", ">", "!", "&", "|", "^", "~", "?", ":", ";", ",", ".", "@", "#", "\\",
];
/// The words after which a `/` begins a pattern.
const BEFORE_A_PATTERN: &[&str] = &["return", "typeof", "case", "in", "of", "void", "delete", "else", "do"];

struct Reading {
    text: Vec<char>,
    at: usize,
}

impl Reading {
    fn is(&self, sign: &str) -> bool {
        sign.chars().enumerate().all(|(nth, one)| self.text.get(self.at + nth) == Some(&one))
    }

    /// What there is up to the bracket that closes (`close`), or to the end.
    fn nodes(&mut self, close: Option<char>, deep: usize) -> Result<Vec<Node>, String> {
        if deep > MOST_DEEP {
            return Err(format!("its brackets are more than {MOST_DEEP} deep"));
        }
        let mut found = Vec::new();
        while let Some(&one) = self.text.get(self.at) {
            if one.is_whitespace() {
                self.at += 1;
            } else if self.is("//") {
                while self.text.get(self.at).is_some_and(|one| *one != '\n') {
                    self.at += 1;
                }
            } else if self.is("/*") {
                self.at += 2;
                while self.at < self.text.len() && !self.is("*/") {
                    self.at += 1;
                }
                self.at += 2;
            } else if Some(one) == close {
                self.at += 1;
                return Ok(found);
            } else if let Some(end) = closes(one) {
                self.at += 1;
                found.push(Node::Group(one, self.nodes(Some(end), deep + 1)?));
            } else if matches!(one, ')' | ']' | '}') {
                return Err("its brackets do not match".into());
            } else if one == '"' || one == '\'' {
                found.push(self.quoted(one)?);
            } else if one == '`' {
                found.push(self.template(deep)?);
            } else if one.is_alphabetic() || one == '_' || one == '$' {
                let from = self.at;
                while self.text.get(self.at).is_some_and(|one| one.is_alphanumeric() || "_$".contains(*one)) {
                    self.at += 1;
                }
                found.push(Node::Word(self.text[from..self.at].iter().collect()));
            } else if one.is_ascii_digit() {
                while self.text.get(self.at).is_some_and(|one| one.is_alphanumeric() || "_.".contains(*one)) {
                    self.at += 1;
                }
                found.push(Node::Other);
            } else if one == '/' && pattern_after(found.last()) {
                self.pattern()?;
                found.push(Node::Other);
            } else if let Some(sign) = SIGNS.iter().chain(ONES).find(|sign| self.is(sign)) {
                self.at += sign.len();
                found.push(Node::Sign(sign));
            } else {
                return Err(format!("`{one}` is nothing a script says there"));
            }
        }
        match close {
            Some(_) => Err("a bracket is never closed".into()),
            None => Ok(found),
        }
    }

    fn quoted(&mut self, quote: char) -> Result<Node, String> {
        self.at += 1;
        let mut word = String::new();
        while let Some(&one) = self.text.get(self.at) {
            self.at += 1;
            match one {
                one if one == quote => return Ok(Node::Quoted(word)),
                '\\' => self.escaped(&mut word),
                '\n' => break,
                one => word.push(one),
            }
        }
        Err("a word in quotes is never closed".into())
    }

    /// What follows a `\`: one that is written by its number is read too,
    /// so that a name is one however it is written.
    fn escaped(&mut self, word: &mut String) {
        let Some(&one) = self.text.get(self.at) else { return };
        self.at += 1;
        let digits = match one {
            'x' => 2,
            'u' => 4,
            'n' | 'r' | 't' | 'b' | 'f' | 'v' | '0' => return word.push(' '),
            '\n' => return,
            one => return word.push(one),
        };
        let mut said: String = self.text[self.at..].iter().take(digits).collect();
        let mut long = said.chars().count();
        if one == 'u' && self.text.get(self.at) == Some(&'{') {
            said = self.text[self.at + 1..].iter().take_while(|one| **one != '}').take(8).collect();
            long = said.chars().count() + 2;
        }
        if let Some(one) = u32::from_str_radix(&said, 16).ok().and_then(char::from_u32) {
            word.push(one);
            self.at = (self.at + long).min(self.text.len());
        }
    }

    fn template(&mut self, deep: usize) -> Result<Node, String> {
        self.at += 1;
        let (mut word, mut mixed) = (String::new(), false);
        while let Some(&one) = self.text.get(self.at) {
            self.at += 1;
            match one {
                '`' if mixed => return Ok(Node::Mixed),
                '`' => return Ok(Node::Quoted(word)),
                '\\' => self.escaped(&mut word),
                '$' if self.text.get(self.at) == Some(&'{') => {
                    self.at += 1;
                    self.nodes(Some('}'), deep + 1)?;
                    mixed = true;
                }
                one => word.push(one),
            }
        }
        Err("a text between backticks is never closed".into())
    }

    fn pattern(&mut self) -> Result<(), String> {
        self.at += 1;
        let mut listed = false;
        while let Some(&one) = self.text.get(self.at) {
            self.at += 1;
            match one {
                '\\' => self.at += 1,
                '[' => listed = true,
                ']' => listed = false,
                '\n' => break,
                '/' if !listed => {
                    while self.text.get(self.at).is_some_and(|one| one.is_alphabetic()) {
                        self.at += 1;
                    }
                    return Ok(());
                }
                _ => {}
            }
        }
        Err("a pattern is never closed".into())
    }
}

fn closes(one: char) -> Option<char> {
    match one {
        '(' => Some(')'),
        '[' => Some(']'),
        '{' => Some('}'),
        _ => None,
    }
}

/// Whether a `/` after `last` begins a pattern, and does not divide.
fn pattern_after(last: Option<&Node>) -> bool {
    match last {
        None | Some(Node::Group('{', _)) => true,
        Some(Node::Sign(sign)) => !matches!(*sign, "++" | "--"),
        Some(Node::Word(word)) => BEFORE_A_PATTERN.contains(&word.as_str()),
        _ => false,
    }
}

fn is_sign(node: Option<&Node>, signs: &[&str]) -> bool {
    matches!(node, Some(Node::Sign(sign)) if signs.contains(sign))
}

fn before(nodes: &[Node], at: usize) -> Option<&Node> {
    at.checked_sub(1).and_then(|at| nodes.get(at))
}

/// What says a word another value.
const GIVES: &[&str] =
    &["=", "+=", "-=", "*=", "/=", "%=", "|=", "&=", "^=", "**=", "&&=", "||=", "??=", "++", "--"];

/// What puts more in a list that was written out.
const ADDS: &[&str] = &["push", "unshift", "splice", "fill"];

/// What each word is given, where it is given one thing written out, once;
/// nothing for one that may be anything else.
fn given_once(nodes: &[Node], given: &mut HashMap<String, Option<Node>>) {
    for (at, node) in nodes.iter().enumerate() {
        match node {
            Node::Group(kind, within) => {
                // What a function is handed is another thing each time.
                let last = before(nodes, at);
                let named = matches!(last, Some(Node::Word(_)))
                    && matches!(before(nodes, at - 1), Some(Node::Word(word)) if word == "function");
                let hands = matches!(last, Some(Node::Word(word)) if word == "function" || word == "catch")
                    || named
                    || is_sign(nodes.get(at + 1), &["=>"]);
                if *kind == '(' && hands {
                    let words = within.iter().filter_map(|one| match one {
                        Node::Word(word) => Some(word.clone()),
                        _ => None,
                    });
                    given.extend(words.map(|word| (word, None)));
                }
                given_once(within, given);
            }
            Node::Word(word) if !is_sign(before(nodes, at), &[".", "?."]) => {
                let added = is_sign(nodes.get(at + 1), &["."])
                    && matches!(nodes.get(at + 2), Some(Node::Word(does)) if ADDS.contains(&does.as_str()));
                if added || is_sign(nodes.get(at + 1), &["=>"]) || is_sign(before(nodes, at), &["++", "--"]) {
                    given.insert(word.clone(), None);
                    continue;
                }
                let mut next = at + 1;
                while is_sign(nodes.get(next), &["."]) && matches!(nodes.get(next + 1), Some(Node::Word(_)))
                    || matches!(nodes.get(next), Some(Node::Group('[', _)))
                {
                    next += if is_sign(nodes.get(next), &["."]) { 2 } else { 1 };
                }
                if !is_sign(nodes.get(next), GIVES) {
                    continue;
                }
                let whole = next == at + 1
                    && is_sign(nodes.get(next), &["="])
                    && !given.contains_key(word)
                    && (nodes
                        .get(at + 3)
                        .is_none_or(|after| !matches!(after, Node::Sign(_) | Node::Group(..)))
                        || is_sign(nodes.get(at + 3), &[";", ","]));
                let to = nodes.get(at + 2).filter(|to| {
                    whole && matches!(to, Node::Quoted(_) | Node::Group('{', _) | Node::Group('[', _))
                });
                given.insert(word.clone(), to.cloned());
            }
            _ => {}
        }
    }
}

/// What a word is held against, or put together with: it is then no name.
const COMPARES: &[&str] = &["===", "!==", "==", "!=", "+", "+=", "<", ">", "<=", ">=", "."];
/// What looks a word up in another, and begins nothing.
const LOOKS: &[&str] =
    &["indexOf", "includes", "startsWith", "endsWith", "split", "replace", "test", "match"];

/// The parts of `nodes` between its commas.
fn parts(nodes: &[Node]) -> impl Iterator<Item = &[Node]> {
    nodes.split(|node| is_sign(Some(node), &[","])).filter(|part| !part.is_empty())
}

/// Whether the word at `at` stands for itself: held against nothing, put
/// together with nothing, and no key of a mapping (`keyed`, in one).
fn alone(nodes: &[Node], at: usize, keyed: bool) -> bool {
    let (last, next) = (before(nodes, at), nodes.get(at + 1));
    let key = keyed && is_sign(next, &[":"]) && (last.is_none() || is_sign(last, &[","]));
    let case = matches!(last, Some(Node::Word(word)) if word == "case");
    !key && !case && !is_sign(last, COMPARES) && !is_sign(next, COMPARES)
}

/// Whether the group at `at` is handed to what only looks a word up, or is
/// a list one is looked up in.
fn looked_up(nodes: &[Node], at: usize) -> bool {
    let looks =
        |node: Option<&Node>| matches!(node, Some(Node::Word(word)) if LOOKS.contains(&word.as_str()));
    let dot = |node: Option<&Node>| is_sign(node, &[".", "?."]);
    (at >= 2 && looks(before(nodes, at)) && dot(before(nodes, at - 1)))
        || (matches!(nodes[at], Node::Group('[', _)) && dot(nodes.get(at + 1)) && looks(nodes.get(at + 2)))
}

struct Text<'a> {
    given: HashMap<String, Node>,
    acts: &'a dyn Fn(&str) -> bool,
    /// How many places were read for what they come to ([`MOST_READ`]).
    read: Cell<usize>,
}

impl Text<'_> {
    /// What the word at `at` of `nodes` was given once, where it stands for that.
    fn stands_for(&self, nodes: &[Node], at: usize) -> Option<&Node> {
        let Node::Word(word) = &nodes[at] else { return None };
        self.given.get(word).filter(|_| !is_sign(before(nodes, at), &[".", "?."]))
    }

    /// Whether `at` is what the text says of itself, or a name a word is
    /// given, which is read where the word is used.
    fn is_given(&self, nodes: &[Node], at: usize) -> bool {
        if at < 2 || !is_sign(nodes.get(at - 1), &["="]) {
            return false;
        }
        let Node::Word(word) = &nodes[at - 2] else { return false };
        word == "meta"
            || (matches!(self.given.get(word), Some(Node::Quoted(_)))
                && !is_sign(before(nodes, at - 2), &[".", "?."]))
    }

    /// What is read from `at` on of what a word was given once
    /// (`NAMES.soup`, `NAMES["soup"]`, `NAMES[nth]`), and where that ends.
    fn path(&self, nodes: &[Node], at: usize, deep: usize) -> Option<(Worth, usize)> {
        let given = self.stands_for(nodes, at).filter(|to| matches!(to, Node::Group(..)))?;
        let mut worth = self.worth(std::slice::from_ref(given), deep + 1);
        let mut end = at + 1;
        loop {
            let cell = match (nodes.get(end), nodes.get(end + 1)) {
                (Some(Node::Sign("." | "?.")), Some(Node::Word(cell))) => {
                    end += 2;
                    Some(cell)
                }
                (Some(Node::Group('[', within)), _) => {
                    end += 1;
                    match within.as_slice() {
                        [Node::Quoted(cell)] => Some(cell),
                        _ => None,
                    }
                }
                _ => return (end > at + 1).then_some((worth, end)),
            };
            worth = match (&worth, cell) {
                (Worth::Map { .. }, Some(cell)) => worth.cell(cell).unwrap_or_else(Worth::unknown),
                _ => worth.one_of(),
            };
        }
    }

    /// What `nodes` come to, as one thing.
    fn worth(&self, nodes: &[Node], deep: usize) -> Worth {
        self.read.set(self.read.get() + 1);
        if deep > MOST_DEEP || self.read.get() > MOST_READ {
            return Worth::unknown();
        }
        if let Some((worth, end)) = self.path(nodes, 0, deep)
            && end == nodes.len()
        {
            return worth;
        }
        match nodes {
            [Node::Quoted(word)] => Worth::of(&Value::from(word.as_str())),
            [Node::Other] => Worth::Said(Value::Null),
            [Node::Word(word)] => match word.as_str() {
                "true" => Worth::Said(Value::Bool(true)),
                "false" => Worth::Said(Value::Bool(false)),
                "null" | "undefined" => Worth::Said(Value::Null),
                _ => match self.stands_for(nodes, 0) {
                    Some(to) => self.worth(std::slice::from_ref(to), deep + 1),
                    None => Worth::unknown(),
                },
            },
            [Node::Group('[', within)] => {
                let one = |part: &[Node]| match is_sign(part.first(), &["..."]) {
                    true => Worth::unknown(),
                    false => self.worth(part, deep + 1),
                };
                Worth::List(parts(within).map(one).collect())
            }
            [Node::Group('{', within)] => self.map(within, deep + 1),
            [Node::Group('(', within)] => self.worth(within, deep + 1),
            _ => {
                let mut words = Vec::new();
                self.words(nodes, deep + 1, &mut words);
                Worth::Open(words)
            }
        }
    }

    /// The words that stand alone in `nodes`, which come to one of them or to something else.
    fn words(&self, nodes: &[Node], deep: usize, found: &mut Vec<String>) {
        if deep > MOST_DEEP {
            return;
        }
        for (at, node) in nodes.iter().enumerate() {
            if let Some((worth, _)) = self.path(nodes, at, deep) {
                worth.every(found);
                continue;
            }
            if !alone(nodes, at, false) {
                continue;
            }
            match node {
                Node::Quoted(word) => found.push(word.clone()),
                Node::Group('(' | '[', within) if !looked_up(nodes, at) => {
                    self.words(within, deep + 1, found)
                }
                _ => {
                    if let Some(to @ Node::Quoted(_)) = self.stands_for(nodes, at) {
                        self.words(std::slice::from_ref(to), deep + 1, found);
                    }
                }
            }
        }
    }

    fn map(&self, within: &[Node], deep: usize) -> Worth {
        let (mut cells, mut open) = (Vec::new(), false);
        for part in parts(within) {
            match part {
                [Node::Quoted(name) | Node::Word(name), Node::Sign(":"), rest @ ..] => {
                    cells.push((name.clone(), self.worth(rest, deep)));
                }
                [Node::Word(name)] => cells.push((name.clone(), self.worth(part, deep))),
                [Node::Sign("..."), ..] | [Node::Group('[', _), ..] => open = true,
                _ => {}
            }
        }
        Worth::Map { cells, open }
    }

    /// Reads each step in `nodes` (`keyed`, those of a mapping), and keeps the words that are of none.
    fn walk(&self, nodes: &[Node], keyed: bool, deep: usize, found: &mut Written) {
        if deep > MOST_DEEP {
            return;
        }
        for (at, node) in nodes.iter().enumerate() {
            if self.is_given(nodes, at) {
                continue;
            }
            match node {
                Node::Quoted(word) if alone(nodes, at, keyed) => found.loose.push(word.clone()),
                Node::Word(_) if alone(nodes, at, keyed) => {
                    if let Some(Node::Quoted(word)) = self.stands_for(nodes, at) {
                        found.loose.push(word.clone());
                    }
                }
                Node::Group('{', within) => {
                    if !self.mapped(within, deep, found) {
                        self.walk(within, true, deep + 1, found);
                    }
                }
                Node::Group('(', within) => {
                    if !looked_up(nodes, at) && !self.handed(within, deep, found) {
                        self.walk(within, false, deep + 1, found);
                    }
                }
                Node::Group(_, within) if !looked_up(nodes, at) => self.walk(within, false, deep + 1, found),
                _ => {}
            }
        }
    }

    /// Whether `within` is a step, a mapping that says `do`, and read as one.
    fn mapped(&self, within: &[Node], deep: usize, found: &mut Written) -> bool {
        let says = |word: &str| {
            parts(within).any(|part| matches!(part, [Node::Word(name) | Node::Quoted(name), Node::Sign(":"), ..] if name == word))
        };
        // A rule a step is watched by may say an event in place of an action.
        let emits = !says("do") && says("emit") && FIRES.iter().any(|one| says(one));
        if !says("do") && !emits {
            return false;
        }
        let step = self.map(within, deep + 1);
        if emits {
            self.step("emit", &step.cell("emit").unwrap_or_else(Worth::unknown), found);
            return true;
        }
        let does = step.cell("do").unwrap_or_else(Worth::unknown);
        let Worth::Said(Value::String(does)) = &does else {
            // Which action it is, is known only as it runs: it may begin what stands in it.
            if does.is_open() && step.cell("key").is_some() {
                let (name, with) = (Worth::unknown(), Worth::unknown());
                found.begins.push(Begins { name, with, asked: true, elsewhere: None });
            }
            return false;
        };
        let with = step.cell("with").unwrap_or_else(Worth::unknown);
        if does == "each" || !self.does(does) {
            return false;
        }
        match step.cell("each") {
            None => self.step(does, &with, found),
            Some(each) => each.items().iter().for_each(|item| self.step(does, &with.under(item), found)),
        }
        if BEGINS.contains(&does.as_str()) {
            let put_together = |part: &&[Node]| match part {
                [Node::Word(name) | Node::Quoted(name), Node::Sign(":"), rest @ ..] => {
                    (name == "with" || name == "each") && matches!(self.worth(rest, deep + 1), Worth::Open(_))
                }
                _ => false,
            };
            parts(within).filter(put_together).for_each(|part| self.walk(&part[2..], false, deep + 1, found));
        }
        // What is done around it, and as a rule that watches it says, are steps of their own.
        for part in parts(within) {
            if let [Node::Word(name) | Node::Quoted(name), Node::Sign(":"), rest @ ..] = part
                && (name == WATCHES || behaviour::around::AROUND.contains(&name.as_str()))
            {
                self.walk(rest, false, deep + 1, found);
            }
        }
        true
    }

    /// Whether what a call is handed (`within`) is an action and what it is done with, and read as a step.
    fn handed(&self, within: &[Node], deep: usize, found: &mut Written) -> bool {
        let handed: Vec<&[Node]> = parts(within).collect();
        let at = handed.windows(2).position(|two| match two {
            [[Node::Quoted(does)], with] => {
                self.does(does) && matches!(self.worth(with, deep + 1), Worth::Map { .. } | Worth::Open(_))
            }
            _ => false,
        });
        let Some(at) = at else { return false };
        if let [Node::Quoted(does)] = handed[at] {
            let with = self.worth(handed[at + 1], deep + 1);
            self.step(does, &with, found);
            // What is put together as it runs may have a step of its own in it.
            if BEGINS.contains(&does.as_str()) && matches!(with, Worth::Open(_)) {
                self.walk(handed[at + 1], false, deep + 1, found);
            }
        }
        for more in handed.iter().skip(at + 2) {
            self.walk(more, false, deep + 1, found);
        }
        true
    }

    fn does(&self, word: &str) -> bool {
        BEGINS.contains(&word) || behaviour::OWN.contains(&word) || (self.acts)(word)
    }

    /// The step that does `does` with `with`.
    fn step(&self, does: &str, with: &Worth, found: &mut Written) {
        if READS.contains(&does)
            && let Some(Worth::Said(Value::String(table))) = with.cell("collection")
        {
            found.reads.push(table);
        }
        let begins = begun(does, with);
        if !begins.is_empty() {
            with.loose(&mut found.loose);
        }
        found.begins.extend(begins);
    }
}

/// What the action `does`, done with `with`, begins.
fn begun(does: &str, with: &Worth) -> Vec<Begins> {
    let of = |worth: &Worth, cell: &str| worth.cell(cell);
    let named = |from: &Worth, name: &str, hands: &str, elsewhere: Option<Elsewhere>| {
        let hands = of(from, hands).unwrap_or(Worth::Map { cells: Vec::new(), open: false });
        of(from, name).map(|name| Begins { name, with: hands, asked: true, elsewhere })
    };
    let rows = |cell: &str, elsewhere: Option<Elsewhere>| -> Vec<Begins> {
        let rows = of(with, cell).map(|rows| rows.items()).unwrap_or_default();
        rows.iter().filter_map(|row| named(row, "blueprint", "with", elsewhere.clone())).collect()
    };
    match does {
        "call" | "start" => {
            let hands = of(with, "with").unwrap_or(Worth::Map { cells: Vec::new(), open: false });
            let one = |name| Begins { name, with: hands, asked: true, elsewhere: None };
            with.blueprint().map(one).into_iter().collect()
        }
        "instance.start" => named(with, "blueprint", "params", None).into_iter().collect(),
        "interview.start" => {
            let elsewhere = of(with, "project").map(Elsewhere::Project);
            named(with, "blueprint", "params", elsewhere).into_iter().collect()
        }
        "project.set_up" => rows("rows", None),
        "project.begin" => rows("set_up", of(with, "name").map(Elsewhere::Called)),
        "compare.start" => ways(with),
        "emit" if of(with, "topic") == Some(Worth::Said(Value::from(ASKED))) => {
            let hands = of(with, "with").unwrap_or(Worth::Map { cells: Vec::new(), open: false });
            let handed = |name| Begins { name, with: hands, asked: false, elsewhere: None };
            of(with, "pipeline").map(handed).into_iter().collect()
        }
        _ => Vec::new(),
    }
}

/// What each way of a comparison starts: a blueprint of its own or the one compared, at the version it says.
fn ways(with: &Worth) -> Vec<Begins> {
    let ways = with.cell("ways").map(|ways| ways.items()).unwrap_or_default();
    let one = |way: &Worth| {
        let name = way.blueprint().or_else(|| with.cell("of"))?;
        let name = match (&name, way.cell("version")) {
            (Worth::Said(Value::String(name)), Some(Worth::Said(Value::String(version)))) => {
                Worth::Said(Value::from(behaviour::named(name, &version)))
            }
            (_, Some(Worth::Open(_))) => Worth::unknown(),
            _ => name,
        };
        let hands = way.cell("with").unwrap_or(Worth::Map { cells: Vec::new(), open: false });
        Some(Begins { name, with: hands, asked: true, elsewhere: None })
    };
    ways.iter().filter_map(one).collect()
}
