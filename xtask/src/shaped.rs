//! The small readings `sent` makes of a path and of the code around it: a path's segments and how they fit a
//! route, a Rust format string's holes, the methods a Rust text names, and what a statement's head binds;
//! the routes the guides write down, and what a TypeScript file imports.

use std::collections::{BTreeMap, BTreeSet};

use crate::lexed::Part;
use crate::sent::METHODS;

/// A part of a path between slashes.
#[derive(Debug)]
pub enum Segment {
    Word(String),
    /// A hole, by its code: what words it may be is asked only where a route has a word there.
    Hole(String),
}

pub fn word_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'$'
}

pub fn is_name(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(word_byte) && !text.as_bytes()[0].is_ascii_digit()
}

/// Whether a quoted text may be a word of a path.
pub fn word_like(text: &str) -> bool {
    !text.is_empty()
        && text.len() <= 40
        && text
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-' || byte == b'_')
}

/// The names of a parameter list's parameters (what is inside its brackets or bars): `project: string`,
/// `more = ''`, `mut name: &str`, `&self`.
pub fn parameters(list: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut depth = 0;
    let mut current = String::new();
    for letter in list.chars().chain(std::iter::once(',')) {
        match letter {
            '(' | '[' | '{' | '<' => depth += 1,
            ')' | ']' | '}' | '>' => depth -= 1,
            ',' if depth == 0 => {
                let one = std::mem::take(&mut current);
                let one = one.trim().trim_start_matches('&').trim_start_matches("mut ").trim();
                let name: String = one
                    .chars()
                    .take_while(|letter| letter.is_ascii_alphanumeric() || *letter == '_' || *letter == '$')
                    .collect();
                found.push(name);
                continue;
            }
            _ => {}
        }
        current.push(letter);
    }
    found
}

/// How well `segments` fit a route: how many of its words they say, or none where they do not fit it.
/// `may_be` says whether the hole at an index of `segments` may be a word.
pub fn fits(route: &str, segments: &[Segment], may_be: &mut dyn FnMut(usize, &str) -> bool) -> Option<usize> {
    let pattern: Vec<&str> = route.trim_start_matches('/').split('/').collect();
    let rest = pattern.last().is_some_and(|last| last.starts_with("{*"));
    let fixed = if rest { pattern.len() - 1 } else { pattern.len() };
    if (!rest && segments.len() != pattern.len()) || (rest && segments.len() < pattern.len()) {
        return None;
    }
    // Words first, so that a hole is asked about only where the rest fits.
    let mut score = 0;
    for (word, segment) in pattern[..fixed].iter().zip(segments) {
        match segment {
            _ if word.starts_with('{') => {}
            Segment::Word(said) if said == word => score += 1,
            Segment::Word(_) => return None,
            Segment::Hole(_) => {}
        }
    }
    for (index, (word, segment)) in pattern[..fixed].iter().zip(segments).enumerate() {
        if let Segment::Hole(_) = segment
            && !word.starts_with('{')
        {
            match may_be(index, word) {
                true => score += 1,
                false => return None,
            }
        }
    }
    Some(score)
}

/// A Rust format string's parts: `{}` and `{0}` filled by the arguments, `{name}` by the name.
pub fn formatted_parts(text: &str, arguments: &[String]) -> Vec<Part> {
    let mut parts = Vec::new();
    let mut plain = String::new();
    let mut next = 0;
    let mut chars = text.chars().peekable();
    while let Some(letter) = chars.next() {
        match letter {
            '{' if chars.peek() == Some(&'{') => {
                chars.next();
                plain.push('{');
            }
            '}' if chars.peek() == Some(&'}') => {
                chars.next();
                plain.push('}');
            }
            '{' => {
                let inner: String = chars.by_ref().take_while(|&one| one != '}').collect();
                let named = inner.split(':').next().unwrap_or("").trim().to_string();
                let expression = if named.is_empty() {
                    next += 1;
                    arguments.get(next - 1).cloned().unwrap_or_default()
                } else if let Ok(position) = named.parse::<usize>() {
                    arguments.get(position).cloned().unwrap_or_default()
                } else {
                    named
                };
                if !plain.is_empty() {
                    parts.push(Part::Text(std::mem::take(&mut plain)));
                }
                parts.push(Part::Hole(expression));
            }
            _ => plain.push(letter),
        }
    }
    if !plain.is_empty() {
        parts.push(Part::Text(plain));
    }
    parts
}

/// The methods a Rust text names as `Method::…`.
pub fn methods_named(text: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let mut from = 0;
    while let Some(at) = text[from..].find("Method::") {
        let start = from + at + "Method::".len();
        let word: String = text[start..].chars().take_while(char::is_ascii_alphabetic).collect();
        if METHODS.contains(&word.as_str()) {
            found.insert(word);
        }
        from = start;
    }
    found
}

/// The methods of the command line's catalogue's `Verb::…` (`Verb::Post`) in `text`, as HTTP writes them.
pub fn verbs_named(text: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let mut from = 0;
    while let Some(at) = text[from..].find("Verb::") {
        let start = from + at + "Verb::".len();
        let word: String = text[start..].chars().take_while(char::is_ascii_alphabetic).collect();
        if METHODS.contains(&word.to_uppercase().as_str()) {
            found.insert(word.to_uppercase());
        }
        from = start;
    }
    found
}

/// Whether the `=` at `at` assigns: no `==`, `=>`, `<=`, `!=` or `+=`.
pub fn assigns(code: &[u8], at: usize) -> bool {
    let next = code.get(at + 1).copied().unwrap_or(b' ');
    let before = at.checked_sub(1).map_or(b' ', |index| code[index]);
    next != b'=' && next != b'>' && !b"=!<>+-*/%&|^".contains(&before)
}

/// The name a statement's head binds: `let mut path: String`, `const at`, `let (path, n)`, `path`.
pub fn bound_name(head: &str) -> Option<String> {
    let mut rest = head.trim();
    for keyword in ["export ", "pub ", "let ", "const ", "var ", "static ", "mut "] {
        if let Some(after) = rest.strip_prefix(keyword) {
            rest = after.trim_start();
        }
    }
    if let Some(inside) = rest.strip_prefix('(') {
        rest = inside.split([',', ')']).next().unwrap_or("").trim();
        rest = rest.strip_prefix("mut ").unwrap_or(rest).trim();
    }
    let name = rest.split(':').next().unwrap_or("").trim();
    is_name(name).then(|| name.to_string())
}

/// The function a line before a `{` begins: `fn at(…) -> String`, `function at(…)`.
pub fn function_named(head: &str) -> Option<String> {
    for keyword in ["fn ", "function "] {
        let mut from = 0;
        while let Some(found) = head[from..].find(keyword) {
            let start = from + found;
            from = start + keyword.len();
            if start > 0 && word_byte(head.as_bytes()[start - 1]) {
                continue;
            }
            let name: String =
                head[from..].bytes().take_while(|&byte| word_byte(byte)).map(char::from).collect();
            if is_name(&name) {
                return Some(name);
            }
        }
    }
    None
}

/// Whether a `{` after `head` opens an expression a path may be the value of (an arm, a branch, an
/// argument), and not a body or a block of statements.
pub fn opens_an_expression(head: &str) -> bool {
    let trimmed = head.trim_end();
    trimmed.contains("match ")
        || trimmed.contains("if ")
        || trimmed.contains("else")
        || trimmed.contains("=>")
        || trimmed.ends_with('=')
        || trimmed.ends_with('(')
        || trimmed.ends_with(',')
        || trimmed.ends_with('[')
        || trimmed.ends_with('?')
        || trimmed.ends_with(':')
        || trimmed.ends_with('|')
}

/// The routes the guides write down (`` `GET /api/me` ``): each path with its methods.
#[derive(Default, Debug)]
pub struct Routes {
    pub methods: BTreeMap<String, BTreeSet<String>>,
}

impl Routes {
    /// Every route written in backticks in `texts`, outside blocks of code.
    pub fn read(texts: &[&str]) -> Routes {
        let mut routes = Routes::default();
        for text in texts {
            let mut in_code = false;
            for line in text.lines() {
                if line.trim_start().starts_with("```") {
                    in_code = !in_code;
                }
                if in_code {
                    continue;
                }
                for quoted in line.split('`').skip(1).step_by(2) {
                    let Some((method, path)) = quoted.split_once(' ') else { continue };
                    if METHODS.contains(&method) && path.starts_with('/') && !path.contains(' ') {
                        let path = path.split('?').next().unwrap_or(path);
                        routes.methods.entry(path.to_string()).or_default().insert(method.to_string());
                    }
                }
            }
        }
        routes
    }
}

/// What a TypeScript file imports by name: the name it is known by here, the name it is exported as, and
/// the path it is imported from as written.
pub fn imports(source: &str) -> Vec<(String, String, String)> {
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(at) = source[from..].find("import ") {
        let start = from + at;
        from = start + 7;
        if start > 0 && !source.as_bytes()[start - 1].is_ascii_whitespace() {
            continue;
        }
        let Some(open) = source[from..].find('{').map(|found| from + found) else { break };
        let Some(close) = source[open..].find('}').map(|found| open + found) else { break };
        if source[from..open].contains(';') {
            continue;
        }
        let rest = source[close + 1..].trim_start();
        let Some(path) = rest.strip_prefix("from").map(str::trim_start) else { continue };
        let quote = path.chars().next().unwrap_or(' ');
        let Some(path) = path.get(1..).and_then(|path| path.split(quote).next()) else { continue };
        for one in source[open + 1..close].split(',') {
            let one = one.trim().trim_start_matches("type ").trim();
            let (exported, local) = one.split_once(" as ").unwrap_or((one, one));
            if is_name(exported.trim()) && is_name(local.trim()) {
                found.push((local.trim().to_string(), exported.trim().to_string(), path.to_string()));
            }
        }
        from = close;
    }
    found
}

/// Parts with each run of text made one.
pub fn joined(parts: Vec<Part>) -> Vec<Part> {
    let mut out: Vec<Part> = Vec::new();
    for part in parts {
        match (out.last_mut(), part) {
            (Some(Part::Text(before)), Part::Text(text)) => before.push_str(&text),
            (_, part) => out.push(part),
        }
    }
    out
}

/// The arguments of a call written as text, from just after its `(`, split at its commas.
pub fn split_top(inner: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut depth = 0;
    let mut current = String::new();
    let mut quote: Option<char> = None;
    for letter in inner.chars() {
        if let Some(open) = quote {
            current.push(letter);
            if letter == open {
                quote = None;
            }
            continue;
        }
        match letter {
            '\'' | '"' | '`' => quote = Some(letter),
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' if depth == 0 => break,
            ')' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => {
                found.push(std::mem::take(&mut current));
                continue;
            }
            _ => {}
        }
        current.push(letter);
    }
    if !current.trim().is_empty() {
        found.push(current);
    }
    found
}
