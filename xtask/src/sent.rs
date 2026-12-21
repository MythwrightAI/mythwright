//! Which routes a source file sends, read from its literals (`lexed`), for the `headless` gate.
//!
//! A route is sent where a path is the path argument of a request: in the client `call(method, path)`,
//! `gathered(path)`, `upload(path, …)`, `uploading(path, …)` (all under `/api`), `fetch(path)`,
//! `new EventSource(path)`, `shown(path)` and a request's or a window's `.open` (as written); in `mw`, the
//! client's `.get(path)`, `.post(path, …)`, `.call(method, path, …)` and their kin, and the command line's
//! catalogue's `Request::asking(Verb::…, path, …)`. A path is a literal that
//! begins with `/`, or a Rust `format!` of one.
//!
//! A path bound to a name (`let at = |door| format!(…)`, `const at = (p) => \`…\``, `fn at(…) -> String`) is
//! sent wherever that name is the path argument of a request, with its parameters given what it is called
//! with there; and where a hole of another path names it, it is that part of the path. The client's files
//! hand such names to each other by `import`, which the caller follows (`imports`). A hole that is a choice
//! of two literals (`${field ? \`/${field}\` : ''}`) is either. A part of a path left a hole matches a route's
//! word where the hole quotes that word, or where its name is bound to it, matched as it, called with it or
//! typed as it in that file (`{doing}` with `doing @ ("use" | "update")`); otherwise only a route's own hole.
//!
//! The method is the request's: quoted in its first argument (`call(on ? 'PUT' : 'DELETE', …)`), or a
//! `Method::…` there or in what its name is bound to; where it is not written, the only method the route
//! has. A route of the client whose method cannot be read is said as unread, never guessed.

use std::collections::{BTreeMap, BTreeSet};

use crate::lexed::{Language, Literal, Part, lexed};
pub use crate::shaped::{Routes, imports};
use crate::shaped::{
    Segment, assigns, bound_name, fits, formatted_parts, function_named, is_name, joined, methods_named,
    opens_an_expression, parameters, split_top, verbs_named, word_byte, word_like,
};

pub const METHODS: &[&str] = &["GET", "POST", "PUT", "PATCH", "DELETE"];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    /// The web client, in TypeScript.
    Client,
    /// The command line, in Rust.
    Command,
}

/// A route a file sends, and the line it is sent on.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Sending {
    pub method: String,
    pub route: String,
    pub line: usize,
}

/// A path bound to a name: the names of the parameters it is made with, and its parts.
#[derive(Clone, Debug)]
pub struct Bound {
    pub parameters: Vec<String>,
    pub parts: Vec<Part>,
}

/// The paths bound to each name.
pub type Bindings = BTreeMap<String, Vec<Bound>>;

#[derive(Default, Debug)]
pub struct Read {
    pub sent: Vec<Sending>,
    /// Routes sent whose method could not be read, with the line: each of the paths that fit.
    pub unread: Vec<(usize, Vec<String>)>,
    /// The paths the file binds to names, for the files that import them.
    pub bound: Bindings,
}

/// The routes `source` sends, as `side` writes them, with `imported` the paths it imports by name.
pub fn sent(source: &str, side: Side, routes: &Routes, imported: &Bindings) -> Read {
    let language = match side {
        Side::Client => Language::TypeScript,
        Side::Command => Language::Rust,
    };
    let lexed = lexed(source, language);
    let text = String::from_utf8_lossy(&lexed.code).to_string();
    let mut words: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    let bytes = text.as_bytes();
    let mut at = 0;
    while at < bytes.len() {
        if word_byte(bytes[at]) {
            let start = at;
            while at < bytes.len() && word_byte(bytes[at]) {
                at += 1;
            }
            words.entry(text[start..at].to_string()).or_default().push(start);
        } else {
            at += 1;
        }
    }
    let lines = std::iter::once(0)
        .chain(source.bytes().enumerate().filter(|&(_, byte)| byte == b'\n').map(|(at, _)| at + 1))
        .collect();
    let file = File {
        source,
        code: lexed.code,
        text,
        words,
        lines,
        literals: lexed.literals,
        side,
        language,
        imported,
    };
    file.read(routes)
}

/// Where a path or a name for one stands.
#[derive(Debug)]
enum Context {
    /// The path argument of a request sent with these methods (none where they cannot be read); `api`, where
    /// the path is under `/api` as written.
    Sent {
        methods: BTreeSet<String>,
        api: bool,
    },
    /// The value of a name, defined at a place, made with these parameters.
    Bound {
        name: String,
        at: usize,
        parameters: Vec<String>,
    },
    /// An argument of a `format!` that is not its text: part of a path made of others.
    Format,
    Nothing,
}

/// What reading a file has found so far.
struct Walk<'a> {
    routes: &'a Routes,
    read: Read,
}

struct File<'a> {
    source: &'a str,
    code: Vec<u8>,
    /// The code as text, to find words in.
    text: String,
    /// Where each word of the code is, and where each line begins.
    words: BTreeMap<String, Vec<usize>>,
    lines: Vec<usize>,
    literals: Vec<Literal>,
    side: Side,
    language: Language,
    imported: &'a Bindings,
}

/// How many bytes back a request or a binding is looked for from a path.
const REACH: usize = 6_000;
/// How many paths one literal may come to, its holes' choices and the names they name multiplied out.
const MOST_SHAPES: usize = 16;

impl File<'_> {
    fn read(&self, routes: &Routes) -> Read {
        let mut walk = Walk { routes, read: Read::default() };
        let mut done = BTreeSet::new();
        // The names imported, wherever this file uses them and binds none of its own.
        for (name, bounds) in self.imported {
            if !self.definitions(name).is_empty() {
                continue;
            }
            for used in self.uses_anywhere(name) {
                for bound in bounds {
                    self.follow_use(&mut walk, name, bound, used, 1);
                }
            }
        }
        // Paths begun by text first, then those that name others bound in the rounds before.
        for _ in 0..3 {
            for (index, literal) in self.literals.iter().enumerate() {
                if done.contains(&index) {
                    continue;
                }
                let parts = self.parts(literal);
                let shapes: Vec<Vec<Part>> = self
                    .expanded(&parts, &walk.read.bound, 0)
                    .into_iter()
                    .filter(|shape| matches!(shape.first(), Some(Part::Text(text)) if text.starts_with('/')))
                    .collect();
                match parts.first() {
                    Some(Part::Hole(_)) if shapes.is_empty() => continue,
                    Some(Part::Text(text)) if !text.starts_with('/') => {
                        done.insert(index);
                        continue;
                    }
                    _ => {}
                }
                done.insert(index);
                for shape in shapes {
                    let under_api =
                        matches!(shape.first(), Some(Part::Text(text)) if text.starts_with("/api/"));
                    if self.side == Side::Command && !under_api {
                        continue;
                    }
                    self.follow(&mut walk, &shape, literal.start, true, 0);
                }
            }
        }
        let mut read = walk.read;
        read.sent.sort_by(|a, b| (a.line, &a.route, &a.method).cmp(&(b.line, &b.route, &b.method)));
        read.sent.dedup();
        read
    }

    /// Where a path stands, at `from`: sent, or bound to a name whose uses are followed in turn.
    fn follow(&self, walk: &mut Walk, shape: &[Part], from: usize, literal: bool, depth: usize) {
        match self.context(from, literal) {
            Context::Sent { methods, api } => self.matched(walk, shape, from, &methods, api),
            Context::Bound { name, at, parameters } => {
                let bound = Bound { parameters, parts: shape.to_vec() };
                walk.read.bound.entry(name.clone()).or_default().push(bound.clone());
                if depth < 3 {
                    for used in self.uses(&name, at) {
                        self.follow_use(walk, &name, &bound, used, depth + 1);
                    }
                }
            }
            Context::Format | Context::Nothing => {}
        }
    }

    /// A use of a name bound to a path, at `used`: the path made with what it is called with there.
    fn follow_use(&self, walk: &mut Walk, name: &str, bound: &Bound, used: usize, depth: usize) {
        let mut after = used + name.len();
        while self.code.get(after).is_some_and(u8::is_ascii_whitespace) {
            after += 1;
        }
        let given: Vec<String> = match self.code.get(after) {
            Some(b'(') => self
                .arguments(after)
                .into_iter()
                .map(|(start, end)| self.source[start..end].to_string())
                .collect(),
            _ => Vec::new(),
        };
        for shape in self.substituted(bound, &given, &walk.read.bound, depth) {
            self.follow(walk, &shape, used, false, depth);
        }
    }

    fn line(&self, at: usize) -> usize {
        self.lines.partition_point(|&start| start <= at)
    }

    /// A literal's parts: a Rust `format!`'s text with its holes filled by what they name.
    fn parts(&self, literal: &Literal) -> Vec<Part> {
        if self.language == Language::TypeScript {
            return literal.parts.clone();
        }
        let Some(text) = literal.text() else { return literal.parts.clone() };
        let mut before = literal.start;
        while before > 0 && self.code[before - 1].is_ascii_whitespace() {
            before -= 1;
        }
        let formatted = before > 0
            && self.code[before - 1] == b'('
            && matches!(self.callee(before - 1).as_str(), "format!" | "&format!");
        if !formatted {
            return vec![Part::Text(text)];
        }
        let arguments: Vec<String> = self
            .arguments(before - 1)
            .into_iter()
            .skip(1)
            .map(|(start, end)| self.source[start..end].trim().to_string())
            .collect();
        formatted_parts(&text, &arguments)
    }

    /// The parts a piece of code given for a parameter is: a literal's own, or a hole.
    fn given_parts(&self, code: &str) -> Vec<Part> {
        let trimmed = code.trim();
        let lexed = lexed(trimmed, self.language);
        match lexed.literals.as_slice() {
            [one] if one.start == 0 && one.end == trimmed.len() => one.parts.clone(),
            _ => vec![Part::Hole(trimmed.to_string())],
        }
    }

    /// A bound path made with `given` for its parameters (none given where none is, as a default of `''`).
    fn substituted(
        &self,
        bound: &Bound,
        given: &[String],
        bindings: &Bindings,
        depth: usize,
    ) -> Vec<Vec<Part>> {
        let mut parts = Vec::new();
        for part in &bound.parts {
            match part {
                Part::Hole(expression) => {
                    match bound.parameters.iter().position(|name| name == expression.trim()) {
                        Some(index) => parts
                            .extend(given.get(index).map(|code| self.given_parts(code)).unwrap_or_default()),
                        None => parts.push(part.clone()),
                    }
                }
                Part::Text(_) => parts.push(part.clone()),
            }
        }
        self.expanded(&parts, bindings, depth + 1)
    }

    /// Every path `parts` may come to: each hole that names a bound path made that path, each that chooses
    /// between two literals either.
    fn expanded(&self, parts: &[Part], bindings: &Bindings, depth: usize) -> Vec<Vec<Part>> {
        let mut shapes: Vec<Vec<Part>> = vec![Vec::new()];
        for (index, part) in parts.iter().enumerate() {
            // A path begins with `/`: one a hole names is joined where a path begins or goes on, never after a
            // `/` (as `{path}` in `/api/pages/{path}/move`, which is a part, whatever else `path` names).
            let joins = match index.checked_sub(1).map(|before| &parts[before]) {
                None => true,
                Some(Part::Text(text)) => !text.ends_with('/'),
                Some(Part::Hole(_)) => false,
            };
            let choices = match part {
                Part::Hole(expression) if depth < 4 => self.hole_choices(expression, bindings, depth, joins),
                _ => vec![vec![part.clone()]],
            };
            let mut next = Vec::new();
            for shape in &shapes {
                for choice in &choices {
                    if next.len() < MOST_SHAPES {
                        let mut one = shape.clone();
                        one.extend(choice.iter().cloned());
                        next.push(joined(one));
                    }
                }
            }
            shapes = next;
        }
        shapes
    }

    /// What a hole may be: the paths of the name it names, either of two literals it chooses between, or itself.
    fn hole_choices(
        &self,
        expression: &str,
        bindings: &Bindings,
        depth: usize,
        joins: bool,
    ) -> Vec<Vec<Part>> {
        let trimmed = expression.trim().trim_start_matches('&');
        // A component's `props.base`, handed down as `base={base}`.
        let trimmed = trimmed.strip_prefix("props.").unwrap_or(trimmed);
        let name: String = trimmed.bytes().take_while(|&byte| word_byte(byte)).map(char::from).collect();
        let rest = trimmed[name.len()..].trim_start();
        if joins && is_name(&name) && (rest.is_empty() || rest.starts_with('(') || rest.starts_with('.')) {
            let found = bindings.get(&name).or_else(|| self.imported.get(&name));
            if let Some(bounds) = found {
                let given: Vec<String> = match rest.strip_prefix('(') {
                    Some(inner) => split_top(inner),
                    None => Vec::new(),
                };
                return bounds
                    .iter()
                    .flat_map(|bound| self.substituted(bound, &given, bindings, depth))
                    .collect();
            }
        }
        if self.language == Language::TypeScript && trimmed.contains('?') && trimmed.contains(':') {
            let lexed = lexed(trimmed, Language::TypeScript);
            if let [first, second] = lexed.literals.as_slice() {
                return [first, second]
                    .iter()
                    .flat_map(|literal| self.expanded(&literal.parts, bindings, depth + 1))
                    .collect();
            }
        }
        vec![vec![Part::Hole(expression.to_string())]]
    }

    /// The word before the `(` at `open`: `call`, `.get`, `format!`.
    fn callee(&self, open: usize) -> String {
        let code = &self.code;
        let mut at = open;
        while at > 0 && code[at - 1].is_ascii_whitespace() {
            at -= 1;
        }
        // A type's arguments, as `call<Kept>(`.
        if at > 0 && code[at - 1] == b'>' && self.language == Language::TypeScript {
            let mut depth = 0;
            let mut index = at;
            while index > 0 && at - index < 300 {
                index -= 1;
                match code[index] {
                    b'>' => depth += 1,
                    b'<' => {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    _ => {}
                }
            }
            if depth == 0 && index > 0 && word_byte(code[index - 1]) {
                at = index;
            }
        }
        let end = at;
        while at > 0 && (word_byte(code[at - 1]) || code[at - 1] == b'!') {
            at -= 1;
        }
        let word = String::from_utf8_lossy(&code[at..end]).to_string();
        let mut before = at;
        if before > 0 && code[before - 1] == b'?' {
            before -= 1;
        }
        match before > 0 && code[before - 1] == b'.' {
            true => format!(".{word}"),
            false if before > 0 && code[before - 1] == b'&' => format!("&{word}"),
            false => word,
        }
    }

    /// The arguments of the call whose `(` is at `open`, as spans of the source.
    fn arguments(&self, open: usize) -> Vec<(usize, usize)> {
        let mut found = Vec::new();
        let mut depth = 0;
        let mut start = open + 1;
        for index in open + 1..self.code.len() {
            match self.code[index] {
                b'(' | b'[' | b'{' => depth += 1,
                b')' | b']' | b'}' if depth == 0 => {
                    if !self.source[start..index].trim().is_empty() {
                        found.push((start, index));
                    }
                    return found;
                }
                b')' | b']' | b'}' => depth -= 1,
                b',' if depth == 0 => {
                    found.push((start, index));
                    start = index + 1;
                }
                _ => {}
            }
        }
        found
    }

    /// The literals in a span of the source.
    fn literals_in(&self, start: usize, end: usize) -> impl Iterator<Item = &Literal> {
        self.literals.iter().filter(move |literal| literal.start >= start && literal.end <= end)
    }

    /// Where what is at `at` stands. A `format!` around a path's own literal is part of it.
    fn context(&self, at: usize, literal: bool) -> Context {
        let code = &self.code;
        let mut depth = 0usize;
        let mut index = at;
        let floor = at.saturating_sub(REACH);
        while index > floor {
            index -= 1;
            match code[index] {
                b')' | b']' | b'}' => depth += 1,
                b'(' | b'[' | b'{' if depth > 0 => depth -= 1,
                b'(' => {
                    let callee = self.callee(index);
                    if let Some(sent) = self.request(&callee, index, at) {
                        return sent;
                    }
                    if !literal && matches!(callee.as_str(), "format!" | "&format!") {
                        return Context::Format;
                    }
                }
                b'[' => {}
                b'{' => {
                    let head = self.line_before(index);
                    if let Some(name) = function_named(&head) {
                        let parameters =
                            head.find('(').map(|open| parameters(&head[open + 1..])).unwrap_or_default();
                        return Context::Bound { name, at: index, parameters };
                    }
                    if !opens_an_expression(&head) {
                        return Context::Nothing;
                    }
                }
                // A statement before: what follows it is the value of its block, where the block is one.
                b';' if depth == 0 => match self.block_open(index) {
                    Some(open) if opens_an_expression(&self.line_before(open)) => index = open,
                    Some(open) if function_named(&self.line_before(open)).is_some() => index = open + 1,
                    _ => return Context::Nothing,
                },
                b'=' if depth == 0 && assigns(code, index) => {
                    return match bound_name(&self.line_before(index)) {
                        Some(name) => {
                            Context::Bound { name, at: index, parameters: self.parameters_after(index, at) }
                        }
                        None => Context::Nothing,
                    };
                }
                _ => {}
            }
        }
        Context::Nothing
    }

    /// The `{` of the block that the code at `at` is in.
    fn block_open(&self, at: usize) -> Option<usize> {
        let mut depth = 0usize;
        let mut index = at;
        while index > at.saturating_sub(REACH) {
            index -= 1;
            match self.code[index] {
                b')' | b']' | b'}' => depth += 1,
                b'(' | b'[' | b'{' if depth > 0 => depth -= 1,
                b'{' => return Some(index),
                b'(' | b'[' => return None,
                _ => {}
            }
        }
        None
    }

    /// The parameters of a function a binding's `=` at `at` is given (`(p) =>`, `|door|`), before `until`.
    fn parameters_after(&self, at: usize, until: usize) -> Vec<String> {
        let value = String::from_utf8_lossy(&self.code[at + 1..until]).to_string();
        let value = value.trim_start();
        if let Some(inner) = value.strip_prefix('|') {
            return inner.split('|').next().map(parameters).unwrap_or_default();
        }
        if value.starts_with('(') {
            let mut depth = 0;
            for (index, letter) in value.char_indices() {
                match letter {
                    '(' => depth += 1,
                    ')' => {
                        depth -= 1;
                        if depth == 0 {
                            return match value[index + 1..].trim_start().starts_with("=>") {
                                true => parameters(&value[1..index]),
                                false => Vec::new(),
                            };
                        }
                    }
                    _ => {}
                }
            }
        }
        Vec::new()
    }

    /// What of its line is before `at`, in the code.
    fn line_before(&self, at: usize) -> String {
        let start = self.code[..at].iter().rposition(|&byte| byte == b'\n').map_or(0, |found| found + 1);
        String::from_utf8_lossy(&self.code[start..at]).to_string()
    }

    /// The request a call to `callee` at `open` sends, where what is at `at` is its path argument.
    fn request(&self, callee: &str, open: usize, at: usize) -> Option<Context> {
        let one = |method: &str| BTreeSet::from([method.to_string()]);
        let (path_argument, methods, api) = match (self.side, callee) {
            (Side::Client, "call") => (1, self.quoted_methods(open), true),
            (Side::Client, "gathered") => (0, one("GET"), true),
            (Side::Client, "upload" | "uploading") => (0, one("POST"), true),
            (Side::Client, "fetch") => {
                let all = self.arguments(open);
                let named =
                    all.last().map(|&(start, end)| self.methods_quoted_in(start, end)).unwrap_or_default();
                (0, if all.len() > 1 && !named.is_empty() { named } else { one("GET") }, false)
            }
            (Side::Client, "EventSource" | "shown") => (0, one("GET"), false),
            // A request's `open(method, path)`, or a window's `open(path, …)`.
            (Side::Client, ".open") => match self.quoted_methods(open) {
                methods if methods.is_empty() => (0, one("GET"), false),
                methods => (1, methods, false),
            },
            (Side::Command, ".get" | ".get_or_gone" | ".stream" | ".stream_or_gone" | ".bytes") => {
                (0, one("GET"), true)
            }
            (Side::Command, ".post" | ".post_granted" | ".upload") => (0, one("POST"), true),
            (Side::Command, ".put_bytes") => (0, one("PUT"), true),
            (Side::Command, ".call") => (1, self.rust_methods(open), true),
            // A request of the command line's catalogue (`catalogue::Request::asking(Verb::Post, path, body)`).
            (Side::Command, "asking") => {
                let first = self.arguments(open).first().map(|&(start, end)| &self.source[start..end]);
                (1, first.map(verbs_named).unwrap_or_default(), true)
            }
            _ => return None,
        };
        let arguments = self.arguments(open);
        let which = arguments.iter().position(|&(start, end)| start <= at && at < end);
        Some(match which == Some(path_argument) {
            true => Context::Sent { methods, api },
            false => Context::Nothing,
        })
    }

    fn methods_quoted_in(&self, start: usize, end: usize) -> BTreeSet<String> {
        self.literals_in(start, end)
            .filter_map(Literal::text)
            .filter(|text| METHODS.contains(&text.as_str()))
            .collect()
    }

    /// The methods quoted in a client call's first argument, or in what the name there is bound to.
    fn quoted_methods(&self, open: usize) -> BTreeSet<String> {
        let Some(&(start, end)) = self.arguments(open).first() else { return BTreeSet::new() };
        let quoted = self.methods_quoted_in(start, end);
        if !quoted.is_empty() {
            return quoted;
        }
        let name = self.source[start..end].trim();
        self.bound_statements(name)
            .into_iter()
            .flat_map(|(start, end)| self.methods_quoted_in(start, end))
            .collect()
    }

    /// The `Method::…` in a Rust call's first argument, or in what the name there is bound to.
    fn rust_methods(&self, open: usize) -> BTreeSet<String> {
        let Some(&(start, end)) = self.arguments(open).first() else { return BTreeSet::new() };
        let named = methods_named(&self.source[start..end]);
        if !named.is_empty() {
            return named;
        }
        let name = self.source[start..end].trim();
        self.bound_statements(name)
            .into_iter()
            .flat_map(|(start, end)| methods_named(&self.source[start..end]))
            .collect()
    }

    /// Where `name` is in the code as a whole word.
    fn whole_words(&self, name: &str) -> Vec<usize> {
        self.words.get(name).cloned().unwrap_or_default()
    }

    /// Where `name` is bound by `let`, `const`, `var`, `fn` or `function`: the place of the name, and of the
    /// statement that binds it where it is no function's.
    fn bindings_of(&self, name: &str) -> Vec<(usize, Option<usize>)> {
        let mut found = Vec::new();
        for place in self.whole_words(name) {
            let before = &self.code[place.saturating_sub(16)..place];
            let keyword = ["let mut ", "let (mut ", "let (", "let ", "const ", "var ", "fn ", "function "]
                .into_iter()
                .find(|keyword| {
                    before.ends_with(keyword.as_bytes()) && {
                        let start = before.len() - keyword.len();
                        start == 0 || !word_byte(before[start - 1])
                    }
                });
            if let Some(keyword) = keyword {
                let statement = !matches!(keyword, "fn " | "function ");
                found.push((place, statement.then(|| place - keyword.len())));
            }
        }
        found
    }

    /// The spans of each statement that binds `name` (`let name = …;`, `let (name, …) = …;`), to its `;`.
    fn bound_statements(&self, name: &str) -> Vec<(usize, usize)> {
        if !is_name(name) {
            return Vec::new();
        }
        let mut found = Vec::new();
        for start in self.bindings_of(name).into_iter().filter_map(|(_, statement)| statement) {
            let mut depth = 0i64;
            let mut end = self.code.len();
            for index in start..self.code.len() {
                match self.code[index] {
                    b'(' | b'[' | b'{' => depth += 1,
                    b')' | b']' | b'}' => depth -= 1,
                    b';' if depth <= 0 => {
                        end = index;
                        break;
                    }
                    _ => {}
                }
                if depth < 0 {
                    end = index;
                    break;
                }
            }
            found.push((start, end));
        }
        found
    }

    /// Where `name` is bound by `let`, `const`, `var`, `fn` or `function`: the place of the name.
    fn definitions(&self, name: &str) -> Vec<usize> {
        self.bindings_of(name).into_iter().map(|(place, _)| place).collect()
    }

    /// Where `name`, bound at `at`, is used: in the block it is bound in, where no other binding of the
    /// name comes between; and a component's `props.name` where it is handed down as `name={name}`.
    fn uses(&self, name: &str, at: usize) -> Vec<usize> {
        let code = &self.code;
        let function = code.get(at) == Some(&b'{');
        // The end of the block the binding is in; a function's name is used outside its own body.
        let mut end = code.len();
        if !function {
            let mut depth = 0i64;
            for (index, &byte) in code.iter().enumerate().skip(at) {
                match byte {
                    b'{' | b'(' | b'[' => depth += 1,
                    b'}' | b')' | b']' => {
                        depth -= 1;
                        if depth < 0 {
                            end = index;
                            break;
                        }
                    }
                    _ => {}
                }
            }
        }
        let start = if function { 0 } else { at };
        let defined = self.definitions(name);
        let mine = defined.iter().copied().filter(|&place| place <= at).max();
        let mut found = Vec::new();
        for place in self.whole_words(name) {
            if place < start || place >= end || defined.contains(&place) {
                continue;
            }
            if place > 0 && code[place - 1] == b'.' {
                continue;
            }
            let nearest = defined.iter().copied().filter(|&one| one < place).max();
            if !function && nearest != mine {
                continue;
            }
            found.push(place);
        }
        if self.language == Language::TypeScript && self.source.contains(&format!("{name}={{{name}}}")) {
            found.extend(
                self.whole_words(name).into_iter().filter(|&place| self.text[..place].ends_with("props.")),
            );
        }
        found
    }

    /// Where an imported `name` is used in this file.
    fn uses_anywhere(&self, name: &str) -> Vec<usize> {
        self.whole_words(name)
            .into_iter()
            .filter(|&place| place == 0 || self.code[place - 1] != b'.')
            .collect()
    }

    /// The words a hole may be: those it quotes; or those its name is bound to, matched as, typed as, chosen
    /// by in a match's arm, or called with.
    fn hole_words(&self, expression: &str, at: usize) -> BTreeSet<String> {
        let quoted: BTreeSet<String> = lexed(expression, self.language)
            .literals
            .iter()
            .filter_map(Literal::text)
            .filter(|text| word_like(text))
            .collect();
        let name = expression.trim().trim_start_matches('&');
        if !quoted.is_empty() || !is_name(name) {
            return quoted;
        }
        let mut words = BTreeSet::new();
        let take = |start: usize, end: usize, words: &mut BTreeSet<String>| {
            words.extend(
                self.literals_in(start, end).filter_map(Literal::text).filter(|text| word_like(text)),
            );
        };
        for (start, end) in self.bound_statements(name) {
            take(start, end, &mut words);
        }
        // Matched as, in Rust (`Some(doing @ ("use" | "update"))`); typed as, in TypeScript (`doing: 'use' | 'update'`).
        for marker in [format!("{name} @ ("), format!("{name}: '"), format!("{name}: \"")] {
            let mut from = 0;
            while let Some(found) = self.source[from..].find(&marker) {
                let start = from + found + marker.len() - 1;
                from = start + 1;
                let end = self.source[start..]
                    .find([',', ')', ';', '=', '\n'])
                    .map_or(self.source.len(), |end| start + end);
                take(start, end, &mut words);
            }
        }
        // Chosen by the arm of a match it is in, in Rust: `"sync" | "keep" => …`.
        if self.language == Language::Rust {
            for line in self.source[..at].lines().rev().take(30) {
                if let Some((pattern, _)) = line.split_once("=>") {
                    let lexed = lexed(pattern, Language::Rust);
                    words.extend(
                        lexed.literals.iter().filter_map(Literal::text).filter(|text| word_like(text)),
                    );
                    break;
                }
            }
        }
        // Called with: the function or closure the name is a parameter of, by what it is called with here.
        if let Some(callable) = self.parameter_of(name, at) {
            for place in self.whole_words(&callable) {
                let open = place + callable.len();
                let before = self.line_before(place);
                let defines = before.trim_end().ends_with("fn") || before.trim_end().ends_with("function");
                if self.code.get(open) == Some(&b'(') && !defines {
                    let arguments = self.arguments(open);
                    if let (Some(&(start, _)), Some(&(_, end))) = (arguments.first(), arguments.last()) {
                        take(start, end, &mut words);
                    }
                }
            }
        }
        words
    }

    /// The function or closure that has `name` as a parameter, nearest before `at` and as far as 200 lines.
    fn parameter_of(&self, name: &str, at: usize) -> Option<String> {
        for line in self.text[..at].lines().rev().take(200) {
            let has = line
                .split(|letter: char| !(letter.is_ascii_alphanumeric() || letter == '_' || letter == '$'))
                .any(|word| word == name);
            if !has {
                continue;
            }
            if let Some(function) = function_named(line) {
                return Some(function);
            }
            if (line.contains("= |") || line.contains("=>"))
                && let Some((before, _)) = line.split_once('=')
            {
                return bound_name(before);
            }
        }
        None
    }

    /// A path's parts made into segments; a part after a hole within a segment ends it (a query).
    fn segments(&self, shape: &[Part]) -> Vec<Segment> {
        let mut segments = Vec::new();
        let mut current: Vec<Part> = Vec::new();
        let mut cut = false;
        let finish = |current: &mut Vec<Part>, segments: &mut Vec<Segment>| -> bool {
            let parts = std::mem::take(current);
            match parts.first() {
                None => segments.push(Segment::Word(String::new())),
                Some(Part::Hole(expression)) => segments.push(Segment::Hole(expression.clone())),
                Some(Part::Text(text)) => segments.push(Segment::Word(text.clone())),
            }
            parts.len() > 1
        };
        'parts: for part in shape {
            match part {
                Part::Hole(expression) => current.push(Part::Hole(expression.clone())),
                Part::Text(text) => {
                    for letter in text.chars() {
                        match letter {
                            '?' | '#' => break 'parts,
                            '/' => {
                                if finish(&mut current, &mut segments) {
                                    cut = true;
                                    break 'parts;
                                }
                            }
                            _ => match current.last_mut() {
                                Some(Part::Text(said)) => said.push(letter),
                                _ => current.push(Part::Text(letter.to_string())),
                            },
                        }
                    }
                }
            }
        }
        if !cut {
            finish(&mut current, &mut segments);
        }
        // The path begins with `/`: what is before it is nothing.
        if matches!(segments.first(), Some(Segment::Word(word)) if word.is_empty()) {
            segments.remove(0);
        }
        segments
    }

    /// The routes a path sent at `at` fits, kept as sent with the methods it is sent with.
    fn matched(&self, walk: &mut Walk, shape: &[Part], at: usize, methods: &BTreeSet<String>, api: bool) {
        let mut segments = self.segments(shape);
        let under_api = matches!(segments.first(), Some(Segment::Word(word)) if word == "api");
        if api && !under_api {
            segments.insert(0, Segment::Word("api".to_string()));
        }
        let mut best = 0;
        let mut fitting = Vec::new();
        let mut words: BTreeMap<usize, BTreeSet<String>> = BTreeMap::new();
        let mut may_be = |index: usize, word: &str| {
            let words = words.entry(index).or_insert_with(|| match &segments[index] {
                Segment::Hole(expression) => self.hole_words(expression, at),
                Segment::Word(_) => BTreeSet::new(),
            });
            words.contains(word)
        };
        for (route, has) in &walk.routes.methods {
            if !methods.is_empty() && has.is_disjoint(methods) {
                continue;
            }
            let Some(score) = fits(route, &segments, &mut may_be) else { continue };
            if score > best {
                best = score;
                fitting.clear();
            }
            if score == best {
                fitting.push(route.clone());
            }
        }
        let line = self.line(at);
        let read = &mut walk.read;
        if methods.is_empty() {
            let all: BTreeSet<&String> =
                fitting.iter().flat_map(|route| &walk.routes.methods[route]).collect();
            if all.len() == 1 {
                let method = all.into_iter().next().cloned().unwrap_or_default();
                for route in fitting {
                    read.sent.push(Sending { method: method.clone(), route, line });
                }
            } else if !fitting.is_empty() && self.side == Side::Client {
                read.unread.push((line, fitting));
            }
            return;
        }
        for route in fitting {
            for method in walk.routes.methods[&route].intersection(methods) {
                read.sent.push(Sending { method: method.clone(), route: route.clone(), line });
            }
        }
    }
}
