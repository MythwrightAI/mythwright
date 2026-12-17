//! The literals of a source file, and its code with them and its comments blanked.
//!
//! The `headless` gate reads which routes the client calls and which `mw` sends from the sources (`sent`),
//! and needs to know what is code, what is a string and what is a comment. This reads TypeScript (TSX too)
//! and Rust as far as that takes: strings, template literals with their holes, comments, regular expressions
//! in TypeScript, and raw strings, characters and lifetimes in Rust. Every byte of a comment, and of a literal
//! but its quotes, is a space in `code` but for a line's end, so a position is the same in both and a bracket
//! in a string is never counted.
//!
//! What it does not read is left as code: a quote right after a letter in TypeScript (an apostrophe in
//! the text of a TSX element, as `It's`) begins no string, nor does a quote whose line ends before it closes.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Language {
    TypeScript,
    Rust,
}

/// A piece of a literal: its text, or the code of a hole in a template literal (`${…}`).
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Part {
    Text(String),
    Hole(String),
}

#[derive(Clone, Debug)]
pub struct Literal {
    /// Where it begins (its opening quote) and ends (after its closing one).
    pub start: usize,
    pub end: usize,
    pub parts: Vec<Part>,
}

impl Literal {
    /// Its text, where it has no hole.
    pub fn text(&self) -> Option<String> {
        let mut text = String::new();
        for part in &self.parts {
            match part {
                Part::Text(said) => text.push_str(said),
                Part::Hole(_) => return None,
            }
        }
        Some(text)
    }
}

pub struct Lexed {
    pub code: Vec<u8>,
    pub literals: Vec<Literal>,
}

/// `source` read as `language`.
pub fn lexed(source: &str, language: Language) -> Lexed {
    let bytes = source.as_bytes();
    let mut code = bytes.to_vec();
    let mut literals = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        let (end, literal) = match language {
            Language::TypeScript => typescript(source, at, &code),
            Language::Rust => rust(source, at),
        };
        if end == at {
            at += 1;
            continue;
        }
        // A literal keeps its quotes, so that what comes after it is read as after a value: `"type" />` is no
        // regular expression.
        let (from, to) = if literal.is_some() && end - at >= 2 { (at + 1, end - 1) } else { (at, end) };
        for byte in &mut code[from..to] {
            if *byte != b'\n' {
                *byte = b' ';
            }
        }
        if let Some(parts) = literal {
            literals.push(Literal { start: at, end, parts });
        }
        at = end;
    }
    Lexed { code, literals }
}

fn word_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'$'
}

/// The words after which an expression begins, so that a quote or a slash there begins a literal.
const BEGIN_AFTER: &[&str] =
    &["return", "case", "typeof", "in", "of", "await", "yield", "throw", "else", "void"];

/// Whether what is before `at` in the code read so far leaves an expression to begin there.
fn expression_begins(code: &[u8], at: usize, after: &[u8]) -> bool {
    let mut before = at;
    while before > 0 && code[before - 1].is_ascii_whitespace() {
        before -= 1;
    }
    let Some(&last) = before.checked_sub(1).and_then(|index| code.get(index)) else { return true };
    // After an arrow, `=> /re/`.
    if last == b'>' && before >= 2 && code[before - 2] == b'=' {
        return true;
    }
    if word_byte(last) {
        let mut start = before;
        while start > 0 && word_byte(code[start - 1]) {
            start -= 1;
        }
        let word = std::str::from_utf8(&code[start..before]).unwrap_or("");
        return BEGIN_AFTER.contains(&word);
    }
    after.contains(&last)
}

/// What begins at `at` in TypeScript: where it ends (`at` where nothing is), and a literal's parts.
fn typescript(source: &str, at: usize, code: &[u8]) -> (usize, Option<Vec<Part>>) {
    let bytes = source.as_bytes();
    match bytes[at] {
        b'/' if bytes.get(at + 1) == Some(&b'/') => (line_end(bytes, at), None),
        b'/' if bytes.get(at + 1) == Some(&b'*') => (comment_end(bytes, at, false), None),
        b'\'' | b'"' if expression_begins(code, at, b"(,=:[!&|?{};+-*%<>~^}") => {
            match quoted(bytes, at, false) {
                Some(end) => (end, Some(vec![Part::Text(unescaped(&source[at + 1..end - 1]))])),
                None => (at, None),
            }
        }
        b'`' => {
            let (end, parts) = template(source, at);
            (end, Some(parts))
        }
        // Not after `<`, `>` or `}`: in a TSX element's text, `</b>` and `{a}/{b}` are no expressions.
        b'/' if expression_begins(code, at, b"(,=:[!&|?{;+-*%~^") => (regex(bytes, at).unwrap_or(at), None),
        _ => (at, None),
    }
}

/// The end of a string quoted with the byte at `at`, or none where its line ends first (and `lines` is
/// not given, as a Rust string may go on).
fn quoted(bytes: &[u8], at: usize, lines: bool) -> Option<usize> {
    let quote = bytes[at];
    let mut index = at + 1;
    while index < bytes.len() {
        match bytes[index] {
            b'\\' => index += 2,
            b'\n' if !lines => return None,
            byte if byte == quote => return Some(index + 1),
            _ => index += 1,
        }
    }
    None
}

/// A string's text with its escapes of quotes and backslashes undone; the rest is kept as written.
fn unescaped(text: &str) -> String {
    let mut out = String::new();
    let mut chars = text.chars();
    while let Some(one) = chars.next() {
        if one == '\\' {
            match chars.next() {
                Some(next @ ('\'' | '"' | '`' | '\\' | '$' | '{' | '}')) => out.push(next),
                Some(next) => {
                    out.push('\\');
                    out.push(next);
                }
                None => {}
            }
        } else {
            out.push(one);
        }
    }
    out
}

fn line_end(bytes: &[u8], at: usize) -> usize {
    bytes[at..].iter().position(|&byte| byte == b'\n').map_or(bytes.len(), |found| at + found)
}

/// The end of a comment that begins `/*` at `at`, nested as Rust nests them where `nested` is given.
fn comment_end(bytes: &[u8], at: usize, nested: bool) -> usize {
    let mut depth = 0;
    let mut index = at;
    while index + 1 < bytes.len() {
        if bytes[index] == b'/' && bytes[index + 1] == b'*' {
            depth += 1;
            index += 2;
            if !nested && depth > 1 {
                depth = 1;
            }
        } else if bytes[index] == b'*' && bytes[index + 1] == b'/' {
            depth -= 1;
            index += 2;
            if depth == 0 {
                return index;
            }
        } else {
            index += 1;
        }
    }
    bytes.len()
}

/// The end of a regular expression that begins at `at`, with its flags; none where its line ends first.
fn regex(bytes: &[u8], at: usize) -> Option<usize> {
    let mut index = at + 1;
    let mut class = false;
    while index < bytes.len() {
        match bytes[index] {
            b'\\' => index += 2,
            b'\n' => return None,
            b'[' => {
                class = true;
                index += 1;
            }
            b']' => {
                class = false;
                index += 1;
            }
            b'/' if !class => {
                index += 1;
                while index < bytes.len() && bytes[index].is_ascii_alphabetic() {
                    index += 1;
                }
                return Some(index);
            }
            _ => index += 1,
        }
    }
    None
}

/// A template literal that begins at `at`: where it ends, and its text and holes.
fn template(source: &str, at: usize) -> (usize, Vec<Part>) {
    let bytes = source.as_bytes();
    let mut parts = Vec::new();
    let mut text = String::new();
    let mut from = at + 1;
    let mut index = at + 1;
    while index < bytes.len() {
        match bytes[index] {
            b'\\' => index += 2,
            b'`' => {
                text.push_str(&source[from..index]);
                if !text.is_empty() {
                    parts.push(Part::Text(unescaped(&text)));
                }
                return (index + 1, parts);
            }
            b'$' if bytes.get(index + 1) == Some(&b'{') => {
                text.push_str(&source[from..index]);
                if !text.is_empty() {
                    parts.push(Part::Text(unescaped(&std::mem::take(&mut text))));
                }
                let close = hole_end(source, index + 2);
                parts.push(Part::Hole(source[index + 2..close.min(bytes.len())].to_string()));
                index = close + 1;
                from = index;
            }
            _ => index += 1,
        }
    }
    (bytes.len(), parts)
}

/// The `}` that closes a hole whose code begins at `at`, past strings, templates and comments in it.
fn hole_end(source: &str, at: usize) -> usize {
    let bytes = source.as_bytes();
    let mut depth = 0;
    let mut index = at;
    // The last byte of code before, to tell a regular expression's `/` from a division's.
    let mut last = b'{';
    while index < bytes.len() {
        let byte = bytes[index];
        let was = last;
        if !byte.is_ascii_whitespace() {
            last = byte;
        }
        match byte {
            b'/' if bytes.get(index + 1) != Some(&b'/')
                && bytes.get(index + 1) != Some(&b'*')
                && b"(,=:[!&|?{;+-*%~^".contains(&was) =>
            {
                if let Some(end) = regex(bytes, index) {
                    index = end;
                    last = b'/';
                    continue;
                }
            }
            b'{' => depth += 1,
            b'}' if depth == 0 => return index,
            b'}' => depth -= 1,
            b'\'' | b'"' => {
                if let Some(end) = quoted(bytes, index, false) {
                    index = end;
                    continue;
                }
            }
            b'`' => {
                index = template(source, index).0;
                continue;
            }
            b'/' if bytes.get(index + 1) == Some(&b'/') => {
                index = line_end(bytes, index);
                continue;
            }
            b'/' if bytes.get(index + 1) == Some(&b'*') => {
                index = comment_end(bytes, index, false);
                continue;
            }
            _ => {}
        }
        index += 1;
    }
    bytes.len()
}

/// What begins at `at` in Rust: where it ends (`at` where nothing is), and a literal's parts.
fn rust(source: &str, at: usize) -> (usize, Option<Vec<Part>>) {
    let bytes = source.as_bytes();
    let after_word = at > 0 && word_byte(bytes[at - 1]);
    match bytes[at] {
        b'/' if bytes.get(at + 1) == Some(&b'/') => (line_end(bytes, at), None),
        b'/' if bytes.get(at + 1) == Some(&b'*') => (comment_end(bytes, at, true), None),
        b'"' => match quoted(bytes, at, true) {
            Some(end) => (end, Some(vec![Part::Text(unescaped(&source[at + 1..end - 1]))])),
            None => (bytes.len(), None),
        },
        b'r' | b'b' if !after_word => raw(source, at),
        // A character, as `'"'` or `'\''`; a lifetime (`'a`) is code.
        b'\'' => match (bytes.get(at + 1), bytes.get(at + 2)) {
            (Some(b'\\'), _) => (
                bytes[at + 2..].iter().position(|&byte| byte == b'\'').map_or(at, |found| at + 3 + found),
                None,
            ),
            (Some(_), Some(b'\'')) => (at + 3, None),
            _ => {
                // A character of more than one byte, as `'—'`.
                let rest = &source[at + 1..];
                match rest.chars().next() {
                    Some(one) if one.len_utf8() > 1 && rest[one.len_utf8()..].starts_with('\'') => {
                        (at + 2 + one.len_utf8(), None)
                    }
                    _ => (at, None),
                }
            }
        },
        _ => (at, None),
    }
}

/// A raw string (`r"…"`, `r#"…"#`, `br"…"`) or a byte string (`b"…"`) that begins at `at`.
fn raw(source: &str, at: usize) -> (usize, Option<Vec<Part>>) {
    let bytes = source.as_bytes();
    let mut index = at;
    if bytes[index] == b'b' {
        index += 1;
        if bytes.get(index) == Some(&b'"') {
            return match quoted(bytes, index, true) {
                Some(end) => (end, Some(vec![Part::Text(unescaped(&source[index + 1..end - 1]))])),
                None => (bytes.len(), None),
            };
        }
    }
    if bytes.get(index) != Some(&b'r') {
        return (at, None);
    }
    index += 1;
    let hashes = bytes[index..].iter().take_while(|&&byte| byte == b'#').count();
    index += hashes;
    if bytes.get(index) != Some(&b'"') {
        return (at, None);
    }
    let closing: String = std::iter::once('"').chain(std::iter::repeat_n('#', hashes)).collect();
    match source[index + 1..].find(&closing) {
        Some(found) => {
            let end = index + 1 + found + closing.len();
            (end, Some(vec![Part::Text(source[index + 1..index + 1 + found].to_string())]))
        }
        None => (bytes.len(), None),
    }
}
