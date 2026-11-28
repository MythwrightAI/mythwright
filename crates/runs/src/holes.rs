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
//! So what is read here is small, and all of it is plain: a path into
//! what is handed (`event.data.card`, `item["said"].with`, `items[0]`), a
//! word (`'text'`, `"text"`, a number, `true`, `false`, `null`), and those
//! joined by `==`, `!=`, `<`, `>`, `<=`, `>=`, `in`, `??`, `!`, `&&`, `||`
//! and brackets. A path that leads nowhere is `null`.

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

/// What is read inside a hole.
#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    Lit(Value),
    Var(String),
    Member(Box<Expr>, String),
    Index(Box<Expr>, Box<Expr>),
    Not(Box<Expr>),
    Binary(Op, Box<Expr>, Box<Expr>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Or,
    And,
    Eq,
    Ne,
    Lt,
    Gt,
    Le,
    Ge,
    In,
    Coalesce,
}

impl Expr {
    /// What it comes to in `scope`, whose keys are the names a path begins with.
    pub fn eval(&self, scope: &Map<String, Value>) -> Result<Value, String> {
        Ok(match self {
            Expr::Lit(value) => value.clone(),
            Expr::Var(name) => scope.get(name).cloned().unwrap_or(Value::Null),
            Expr::Member(base, name) => base.eval(scope)?.get(name).cloned().unwrap_or(Value::Null),
            Expr::Index(base, index) => {
                let base = base.eval(scope)?;
                match index.eval(scope)? {
                    Value::String(key) => base.get(&key).cloned().unwrap_or(Value::Null),
                    Value::Number(at) => {
                        let len = base.as_array().map_or(0, Vec::len) as i64;
                        let at = at.as_i64().unwrap_or(-1);
                        let at = if at < 0 { at + len } else { at };
                        usize::try_from(at).ok().and_then(|at| base.get(at).cloned()).unwrap_or(Value::Null)
                    }
                    other => return Err(format!("cannot look into something by {other}")),
                }
            }
            Expr::Not(inner) => Value::Bool(!truthy(&inner.eval(scope)?)),
            Expr::Binary(Op::And, left, right) => {
                Value::Bool(truthy(&left.eval(scope)?) && truthy(&right.eval(scope)?))
            }
            Expr::Binary(Op::Or, left, right) => {
                Value::Bool(truthy(&left.eval(scope)?) || truthy(&right.eval(scope)?))
            }
            Expr::Binary(Op::Coalesce, left, right) => match left.eval(scope)? {
                Value::Null => right.eval(scope)?,
                value => value,
            },
            Expr::Binary(op, left, right) => compare(*op, &left.eval(scope)?, &right.eval(scope)?)?,
        })
    }
}

fn compare(op: Op, left: &Value, right: &Value) -> Result<Value, String> {
    let same = match (left.as_f64(), right.as_f64()) {
        (Some(a), Some(b)) if left.is_number() && right.is_number() => a == b,
        _ => left == right,
    };
    let ordered = |test: fn(f64, f64) -> bool| match (left.as_f64(), right.as_f64()) {
        (Some(a), Some(b)) => Ok(Value::Bool(test(a, b))),
        _ => Err(format!("{left} and {right} are not both numbers, and only numbers are compared so")),
    };
    match op {
        Op::Eq => Ok(Value::Bool(same)),
        Op::Ne => Ok(Value::Bool(!same)),
        Op::Lt => ordered(|a, b| a < b),
        Op::Gt => ordered(|a, b| a > b),
        Op::Le => ordered(|a, b| a <= b),
        Op::Ge => ordered(|a, b| a >= b),
        Op::In => Ok(Value::Bool(match right {
            Value::Array(items) => items.contains(left),
            Value::String(text) => text.contains(&display(left)),
            Value::Object(fields) => left.as_str().is_some_and(|key| fields.contains_key(key)),
            _ => false,
        })),
        Op::And | Op::Or | Op::Coalesce => unreachable!("joined before they are compared"),
    }
}

/// Reads what is written inside a hole.
pub fn parse(source: &str) -> Result<Expr, Unread> {
    let mut reading = Reading { text: source, at: 0 };
    let expr = reading.or()?;
    reading.space();
    if reading.at < source.len() {
        return Err(reading.unread(&format!("`{}` is not read here", &source[reading.at..])));
    }
    Ok(expr)
}

struct Reading<'a> {
    text: &'a str,
    at: usize,
}

impl Reading<'_> {
    fn unread(&self, why: &str) -> Unread {
        Unread { message: format!("`{}`: {why}", self.text.trim()) }
    }

    fn space(&mut self) {
        while self.rest().starts_with(char::is_whitespace) {
            self.at += self.rest().chars().next().map_or(1, char::len_utf8);
        }
    }

    fn rest(&self) -> &str {
        &self.text[self.at..]
    }

    fn eat(&mut self, word: &str) -> bool {
        self.space();
        if self.rest().starts_with(word) {
            self.at += word.len();
            true
        } else {
            false
        }
    }

    fn joined(
        &mut self,
        ops: &[(&str, Op)],
        next: fn(&mut Self) -> Result<Expr, Unread>,
    ) -> Result<Expr, Unread> {
        let mut left = next(self)?;
        'more: loop {
            for (word, op) in ops {
                if self.eat(word) {
                    let right = next(self)?;
                    left = Expr::Binary(*op, Box::new(left), Box::new(right));
                    continue 'more;
                }
            }
            return Ok(left);
        }
    }

    fn or(&mut self) -> Result<Expr, Unread> {
        self.joined(&[("||", Op::Or)], Self::and)
    }

    fn and(&mut self) -> Result<Expr, Unread> {
        self.joined(&[("&&", Op::And)], Self::compared)
    }

    fn compared(&mut self) -> Result<Expr, Unread> {
        let left = self.coalesced()?;
        for (word, op) in
            [("==", Op::Eq), ("!=", Op::Ne), ("<=", Op::Le), (">=", Op::Ge), ("<", Op::Lt), (">", Op::Gt)]
        {
            if self.eat(word) {
                return Ok(Expr::Binary(op, Box::new(left), Box::new(self.coalesced()?)));
            }
        }
        self.space();
        if self.rest().starts_with("in")
            && !self.rest()[2..].starts_with(|c: char| c.is_alphanumeric() || c == '_')
        {
            self.at += 2;
            return Ok(Expr::Binary(Op::In, Box::new(left), Box::new(self.coalesced()?)));
        }
        Ok(left)
    }

    fn coalesced(&mut self) -> Result<Expr, Unread> {
        self.joined(&[("??", Op::Coalesce)], Self::unary)
    }

    fn unary(&mut self) -> Result<Expr, Unread> {
        self.space();
        if self.rest().starts_with('!') && !self.rest().starts_with("!=") {
            self.at += 1;
            return Ok(Expr::Not(Box::new(self.unary()?)));
        }
        self.path()
    }

    fn path(&mut self) -> Result<Expr, Unread> {
        let mut expr = self.primary()?;
        loop {
            if self.rest().starts_with('.') {
                self.at += 1;
                let name = self.name().ok_or_else(|| self.unread("a name is to come after `.`"))?;
                expr = Expr::Member(Box::new(expr), name);
            } else if self.rest().starts_with('[') {
                self.at += 1;
                let index = self.or()?;
                if !self.eat("]") {
                    return Err(self.unread("this `[` is never closed"));
                }
                expr = Expr::Index(Box::new(expr), Box::new(index));
            } else {
                return Ok(expr);
            }
        }
    }

    fn name(&mut self) -> Option<String> {
        let rest = self.rest();
        let len = rest.find(|c: char| !(c.is_alphanumeric() || c == '_' || c == '-')).unwrap_or(rest.len());
        let name = &rest[..len];
        // A name of a step may have a dash in it, but not end with one.
        let name = name.trim_end_matches('-').to_string();
        if name.is_empty() || name.starts_with(|c: char| c.is_ascii_digit()) {
            return None;
        }
        self.at += name.len();
        Some(name)
    }

    fn primary(&mut self) -> Result<Expr, Unread> {
        self.space();
        let rest = self.rest();
        if rest.starts_with('(') {
            self.at += 1;
            let inner = self.or()?;
            if !self.eat(")") {
                return Err(self.unread("this `(` is never closed"));
            }
            return Ok(inner);
        }
        if let Some(quote) = rest.chars().next().filter(|c| *c == '\'' || *c == '"') {
            let mut text = String::new();
            let mut chars = rest[1..].char_indices();
            while let Some((at, ch)) = chars.next() {
                match ch {
                    '\\' => {
                        if let Some((_, next)) = chars.next() {
                            text.push(next);
                        }
                    }
                    ch if ch == quote => {
                        self.at += at + 2;
                        return Ok(Expr::Lit(Value::String(text)));
                    }
                    ch => text.push(ch),
                }
            }
            return Err(self.unread("a quote is never closed"));
        }
        if rest.starts_with(|c: char| c.is_ascii_digit() || c == '-') {
            let len =
                rest[1..].find(|c: char| !(c.is_ascii_digit() || c == '.')).map_or(rest.len(), |at| at + 1);
            let number: Value =
                serde_json::from_str(&rest[..len]).map_err(|_| self.unread("this is not a number"))?;
            self.at += len;
            return Ok(Expr::Lit(number));
        }
        let name =
            self.name().ok_or_else(|| self.unread("a name, a word in quotes or a number is to be here"))?;
        Ok(match name.as_str() {
            "true" => Expr::Lit(Value::Bool(true)),
            "false" => Expr::Lit(Value::Bool(false)),
            "null" => Expr::Lit(Value::Null),
            _ => Expr::Var(name),
        })
    }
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
