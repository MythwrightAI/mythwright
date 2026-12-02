//! Every route the daemon serves, as values: what `GET /api/routes`
//! answers, and what the client's API page lists and tries.
//!
//! They are read from the API guide as it was when the program was built:
//! each row of a table of `docs/api/routes.md`, *Every route, by area*
//! (`| `METHOD /path` | scope | what it does |`), under the area its `##`
//! heading names, joined with the requests the guide writes out with what
//! came back (a line of a block of code that sends to `$URL`, of `docs/api.md` and the pages
//! beside it). The router cannot be asked what it holds; the API suite's
//! `routed.rs` holds the guide to the routes it serves, read from the code
//! that makes it, and holds what this answers to the same.

use std::sync::OnceLock;

use serde::Serialize;
use serde_json::Value;

/// The second half of the API guide: every route, by area.
pub const ROUTES: &str = include_str!("../../../docs/api/routes.md");

const METHODS: &[&str] = &["GET", "POST", "PUT", "PATCH", "DELETE"];

/// One route the daemon serves.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Route {
    pub method: String,
    /// As the guide writes it: `{id}` a part of the path, `{*path}` the rest of it.
    pub path: String,
    /// The `##` heading its table is under.
    pub area: String,
    /// What the key or session must hold, as the guide says it (with its backticks).
    pub scope: String,
    /// The scopes that says by name, each as it is held (`board:write`, `admin`).
    pub scopes: Vec<String>,
    /// What it does, as the guide says it.
    pub does: String,
    /// A request the guide writes out with what came back, where it has one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub example: Option<Example>,
}

/// A request written out in the guide, as it was sent, and what came back.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Example {
    /// The path as it was sent, with its query: `/api/board/items/shop-1`.
    pub path: String,
    /// The JSON body sent, where one was.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<Value>,
    /// What came back, as it came.
    pub answer: String,
}

/// The program the guide sends its requests with, as it writes it: the
/// first word of the first line it writes out that sends to `$URL`. What
/// the client copies a request as is written with it, so that it is what
/// the guide says, and the program is named only there.
pub fn sender() -> &'static str {
    static READ: OnceLock<String> = OnceLock::new();
    READ.get_or_init(|| {
        crate::guides::guide("api")
            .lines()
            .filter_map(|line| line.strip_prefix("$ "))
            .find(|command| command.contains(" $URL") || command.contains(" \"$URL"))
            .and_then(|command| command.split_whitespace().next())
            .unwrap_or_default()
            .to_string()
    })
}

/// Every route, in the order the guide writes them down, each with its
/// first worked example; read once.
pub fn routes() -> &'static [Route] {
    static READ: OnceLock<Vec<Route>> = OnceLock::new();
    READ.get_or_init(|| {
        let examples: Vec<(String, Example)> =
            [crate::guides::guide("api"), ROUTES].iter().flat_map(|text| examples(text)).collect();
        let mut routes = tables(ROUTES);
        for route in &mut routes {
            let of: Vec<&Example> = examples
                .iter()
                .filter(|(method, example)| *method == route.method && fits(&route.path, &example.path))
                .map(|(_, example)| example)
                .collect();
            // What it does where it is done, before what it says where it refuses (the guide's errors).
            let refused = |example: &&Example| example.answer.starts_with("{\"error\"");
            route.example =
                of.iter().find(|example| !refused(example)).or(of.first()).map(|example| (*example).clone());
        }
        routes
    })
}

/// The areas, in the order the guide writes them.
pub fn areas() -> Vec<&'static str> {
    let mut areas: Vec<&str> = Vec::new();
    for route in routes() {
        if !areas.contains(&route.area.as_str()) {
            areas.push(&route.area);
        }
    }
    areas
}

/// Each row of a table whose first cell is `` `METHOD /path` ``, under its `##` heading.
pub fn tables(text: &str) -> Vec<Route> {
    let mut area = String::new();
    let mut found = Vec::new();
    for line in text.lines() {
        if let Some(heading) = line.strip_prefix("## ") {
            area = heading.trim().to_string();
            continue;
        }
        let Some(row) = line.strip_prefix('|').and_then(|row| row.trim_end().strip_suffix('|')) else {
            continue;
        };
        let cells: Vec<&str> = row.split('|').map(str::trim).collect();
        let [first, scope, does] = cells.as_slice() else { continue };
        let Some((method, path)) = first.trim_matches('`').split_once(' ') else { continue };
        if !first.starts_with('`') || !METHODS.contains(&method) || !path.starts_with('/') {
            continue;
        }
        found.push(Route {
            method: method.to_string(),
            path: path.to_string(),
            area: area.clone(),
            scope: scope.to_string(),
            scopes: named_scopes(scope),
            does: does.to_string(),
            example: None,
        });
    }
    found
}

/// The scopes a cell names in backticks: a scope there is (`board:write`),
/// an area of them (`board`), or one of an area's own kind (`emit:<topic>`).
pub fn named_scopes(cell: &str) -> Vec<String> {
    let areas: Vec<&str> =
        kernel::principal::SCOPES.iter().map(|(name, _)| name.split(':').next().unwrap_or(name)).collect();
    let mut named = Vec::new();
    for quoted in cell.split('`').skip(1).step_by(2) {
        let area = quoted.split(':').next().unwrap_or(quoted);
        let worded = quoted.chars().all(|c| c.is_ascii_lowercase() || ":<>{}_-.".contains(c));
        if worded && areas.contains(&area) && !named.iter().any(|one| one == quoted) {
            named.push(quoted.to_string());
        }
    }
    named
}

/// Whether a path as sent (`/api/board/items/shop-1?x=1`) is one the
/// route's path (`/api/board/items/{id}`) names.
pub fn fits(route: &str, sent: &str) -> bool {
    let sent = sent.split('?').next().unwrap_or(sent);
    let (mut wanted, mut given) = (route.split('/'), sent.split('/'));
    loop {
        match (wanted.next(), given.next()) {
            (None, None) => return true,
            (Some(part), Some(_)) if part.starts_with("{*") => return true,
            (Some(part), Some(said)) if part.starts_with('{') && !said.is_empty() => {}
            (Some(part), Some(said)) if part == said => {}
            _ => return false,
        }
    }
}

/// Each request written out in a block of code as it was sent (by its
/// method), with what came back on the lines after it. One that follows a
/// stream, shows the answer's head, or sends what is not JSON, says
/// nothing that could be sent again as it is, and is left out.
pub fn examples(text: &str) -> Vec<(String, Example)> {
    let mut found = Vec::new();
    let mut in_code = false;
    let lines: Vec<&str> = text.lines().collect();
    for (at, line) in lines.iter().enumerate() {
        if line.trim_start().starts_with("```") {
            in_code = !in_code;
            continue;
        }
        let Some(command) = line.strip_prefix("$ ").filter(|_| in_code) else { continue };
        let Some((program, command)) = command.split_once(' ') else { continue };
        if program != sender() {
            continue;
        }
        let answer: Vec<&str> = lines[at + 1..]
            .iter()
            .take_while(|next| !next.trim().is_empty() && !next.starts_with("$ ") && !next.starts_with("```"))
            .copied()
            .collect();
        if let Some(sent) = sent(command, &answer.join("\n")) {
            found.push(sent);
        }
    }
    found
}

/// One command's method and request, where it can be sent again as written.
fn sent(command: &str, answer: &str) -> Option<(String, Example)> {
    let words = words(command)?;
    let (mut method, mut body, mut path) = (None, None, None);
    let mut each = words.iter();
    while let Some(word) = each.next() {
        match word.as_str() {
            "-X" => method = each.next().cloned(),
            "-d" | "--data" => body = Some(each.next()?.clone()),
            "-i" | "-sN" | "-N" | "-I" => return None,
            "-H" => {
                each.next();
            }
            other => {
                if let Some(rest) = other.strip_prefix("$URL") {
                    path = Some(rest.to_string());
                }
            }
        }
    }
    let path = path.filter(|path| path.starts_with("/api/") && !path.contains('$'))?;
    let body = match body {
        Some(text) => Some(serde_json::from_str::<Value>(&text).ok()?),
        None => None,
    };
    let method = method.unwrap_or_else(|| if body.is_some() { "POST" } else { "GET" }.to_string());
    (!answer.is_empty()).then(|| (method, Example { path, body, answer: answer.to_string() }))
}

/// A command's words as a shell reads them, quotes taken off; nothing
/// where it says what a shell works out (`$(…)`), which is no request
/// written down.
fn words(command: &str) -> Option<Vec<String>> {
    let (mut words, mut word, mut quote, mut any) = (Vec::new(), String::new(), None, false);
    for letter in command.chars() {
        match (quote, letter) {
            (None, '\'' | '"') => {
                quote = Some(letter);
                any = true;
            }
            (Some(open), _) if letter == open => quote = None,
            (None, ' ') => {
                if any || !word.is_empty() {
                    words.push(std::mem::take(&mut word));
                }
                any = false;
            }
            (None, '>' | '&' | '|') => break,
            _ => word.push(letter),
        }
    }
    if any || !word.is_empty() {
        words.push(word);
    }
    (!words.iter().any(|word| word.starts_with("$("))).then_some(words)
}
