//! What the runner fills in itself: a value with holes (`${ … }`) worked
//! out against what a step or a handler is handed, and a condition.
//!
//! A behaviour decides with plain values, which the runner hands on as
//! they were decided (`asked::step_of` writes every `${` it was given as
//! `$${`). What is left with a hole is what a behaviour says of itself,
//! filled as it is begun or heard (a handler's `where`, `turn` and `at`,
//! what is done as it stops or fails: `${params.project}`,
//! `${event.data.card}`, `${ run.error ?? 'its round failed' }`), what
//! the runner writes for a decision over a list (`${item}`, `item["key"]`),
//! and what a `wait` is to hear (`event.data.card == 'shop-1' && …`).
//!
//! And what a behaviour asks to be filled as its step begins (`holes`), done
//! as its step starts, fails or ends (`${self.error}`), or asked of a step
//! (`when`), as a text's were. What is read is the expression language a
//! text's holes were written in ([`crate::expr`]): paths into what is
//! handed, words, arithmetic, comparisons, `a ? b : c`, `??`, lists and a
//! handful of pure functions. A path that leads nowhere is `null`.

use serde_json::{Map, Value};

use kernel::text::{display, truthy};

/// A condition, as it was written and as it is read.
#[derive(Clone, Debug, PartialEq)]
pub struct Cond {
    pub source: String,
    pub expr: Expr,
}

/// Why something with a hole could not be read: a sentence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unread {
    pub message: String,
}

impl std::fmt::Display for Unread {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl Cond {
    /// Reads `text`, which may be written inside a hole of its own (`${ … }`).
    pub fn parse(text: &str) -> Result<Cond, Unread> {
        let trimmed = text.trim();
        let inner = match trimmed.strip_prefix("${").and_then(|rest| rest.strip_suffix('}')) {
            Some(inner) if closing(trimmed, 1) == Some(trimmed.len() - 1) => inner,
            _ => trimmed,
        };
        Ok(Cond { source: inner.trim().to_string(), expr: parse(inner)? })
    }

    /// Whether it holds in `scope`.
    pub fn test(&self, scope: &Map<String, Value>) -> Result<bool, String> {
        self.expr.eval(scope).map(|value| truthy(&value))
    }
}

/// What is read inside a hole: the expression language a text's holes
/// were written in ([`crate::expr`]).
pub use crate::expr::{BinaryOp, Expr, UnaryOp};

/// Reads what is written inside a hole.
pub fn parse(source: &str) -> Result<Expr, Unread> {
    let source = source.trim();
    crate::expr::parse(source).map_err(|err| Unread { message: format!("`{source}`: {}", err.message) })
}

/// Where the `}` that closes the `{` at `open` is, quotes passed over.
fn closing(text: &str, open: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut depth = 0usize;
    let mut at = open;
    while at < bytes.len() {
        match bytes[at] {
            b'{' => depth += 1,
            b'}' => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return Some(at);
                }
            }
            quote @ (b'"' | b'\'') => {
                at += 1;
                while at < bytes.len() && bytes[at] != quote {
                    at += if bytes[at] == b'\\' { 2 } else { 1 };
                }
            }
            _ => {}
        }
        at += 1;
    }
    None
}

/// A piece of a text with holes in it.
enum Piece {
    Text(String),
    Hole(Expr, String),
}

/// Each hole of `text`, as it is written and as it is read, in order.
pub fn holes(text: &str) -> Result<Vec<(String, Expr)>, Unread> {
    Ok(pieces(text)?
        .into_iter()
        .filter_map(|piece| match piece {
            Piece::Hole(expr, written) => Some((written, expr)),
            Piece::Text(_) => None,
        })
        .collect())
}

fn pieces(text: &str) -> Result<Vec<Piece>, Unread> {
    let mut pieces = Vec::new();
    let mut literal = String::new();
    let mut at = 0;
    while at < text.len() {
        let rest = &text[at..];
        if rest.starts_with("$${") {
            literal.push_str("${");
            at += 3;
        } else if rest.starts_with("${") {
            let close = closing(text, at + 1)
                .ok_or_else(|| Unread { message: format!("`{text}`: this `${{` is never closed") })?;
            if !literal.is_empty() {
                pieces.push(Piece::Text(std::mem::take(&mut literal)));
            }
            pieces.push(Piece::Hole(parse(&text[at + 2..close])?, text[at + 2..close].to_string()));
            at = close + 1;
        } else {
            let ch = rest.chars().next().expect("at is inside the text");
            literal.push(ch);
            at += ch.len_utf8();
        }
    }
    if !literal.is_empty() {
        pieces.push(Piece::Text(literal));
    }
    Ok(pieces)
}

/// Whether `text` has a hole, or a `$${` written where a hole would be.
pub fn has_holes(text: &str) -> bool {
    text.contains("${")
}

/// `value` with each hole in its texts filled from `scope`. A text that is
/// one hole and nothing else is what the hole comes to, whatever kind of
/// value that is; one with words around its holes is text.
pub fn render(value: &Value, scope: &Map<String, Value>) -> Result<Value, String> {
    Ok(match value {
        Value::String(text) if has_holes(text) => {
            let pieces = pieces(text).map_err(|unread| unread.message)?;
            match pieces.as_slice() {
                [Piece::Hole(expr, _)] => expr.eval(scope)?,
                _ => {
                    let mut out = String::new();
                    for piece in &pieces {
                        match piece {
                            Piece::Text(text) => out.push_str(text),
                            Piece::Hole(expr, _) => out.push_str(&display(&expr.eval(scope)?)),
                        }
                    }
                    Value::String(out)
                }
            }
        }
        Value::Array(items) => {
            Value::Array(items.iter().map(|item| render(item, scope)).collect::<Result<_, _>>()?)
        }
        Value::Object(fields) => {
            let mut out = Map::with_capacity(fields.len());
            for (key, item) in fields {
                out.insert(key.clone(), render(item, scope)?);
            }
            Value::Object(out)
        }
        other => other.clone(),
    })
}

/// A time of day written with holes (`${params.at}`), filled from `scope`,
/// and what it says.
pub fn at_filled(written: &str, scope: &Map<String, Value>) -> Result<(String, behaviour::at::At), String> {
    let text = render(&Value::String(written.to_string()), scope)?;
    let text = text.as_str().ok_or("what it says is not text")?.to_string();
    behaviour::at::read(&text).map(|at| (text, at))
}

/// What a behaviour says it hears (its meta's `hears`), as an instance
/// given `params` hears it: each `on`, `at` and `where` with its holes
/// filled from those params alone, as the runner fills what a handler
/// hears (`runner::trigger::heard`), so that what is shown of a process
/// is the event it hears (`build.ran`) and not what its behaviour writes
/// (`${params.topic}`). One that cannot be filled, or comes to nothing,
/// keeps what is written and says why in `unfilled`.
pub fn hears_filled(hears: &Value, params: &Value) -> Value {
    let Value::Array(items) = hears else {
        return hears.clone();
    };
    let mut scope = Map::new();
    scope.insert("params".to_string(), params.clone());
    let filled = items.iter().map(|item| {
        let Value::Object(fields) = item else {
            return item.clone();
        };
        let mut out = fields.clone();
        for key in ["on", "at", "where"] {
            let Some(written) = fields.get(key).filter(|written| holed(written)) else {
                continue;
            };
            match render(written, &scope) {
                Ok(come) if !nothing(&come) => {
                    out.insert(key.to_string(), come);
                }
                Ok(_) => {
                    let said = format!("its `{key}` names a setting this process is not given");
                    out.insert("unfilled".to_string(), Value::String(said));
                }
                Err(error) => {
                    out.insert("unfilled".to_string(), Value::String(error));
                }
            }
        }
        Value::Object(out)
    });
    Value::Array(filled.collect())
}

/// Whether a value has a hole in any of its texts.
fn holed(value: &Value) -> bool {
    match value {
        Value::String(text) => has_holes(text),
        Value::Array(items) => items.iter().any(holed),
        Value::Object(fields) => fields.values().any(holed),
        _ => false,
    }
}

/// Whether what a hole was filled with is nothing: no value, an empty text, or a mapping holding one.
fn nothing(value: &Value) -> bool {
    match value {
        Value::Null => true,
        Value::String(text) => text.is_empty(),
        Value::Object(fields) => fields.values().any(nothing),
        _ => false,
    }
}
