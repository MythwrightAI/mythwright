//! The commands the guides for agents name that write a kept file again
//! (`WRITE_<NAME>=1 cargo test -p <crate> <filter>`), and what is stale in
//! them: a variable no suite reads, a crate there is not, or a filter that
//! matches no test of that crate's suite.
//!
//! AGENTS.md once named `WRITE_SCHEMA=1 cargo test -p api the_schema_kept`
//! long after the test and the variable were gone (card 1350), and a topic
//! file named a crate that had been renamed. Each such command is read out
//! of the text (a span of code may go on over lines), and held to the
//! suites as they are, so that a rename on either side fails in a test.

use std::collections::{BTreeMap, BTreeSet};

/// One mention of a `WRITE_` variable, and the command around it where it is one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Named {
    /// The file it is in, and its line there.
    pub file: String,
    pub line: usize,
    /// The variable, whole (`WRITE_STEPS`).
    pub var: String,
    /// The crate `cargo test -p` names after `=1`, where it does.
    pub krate: Option<String>,
    /// The filter after the crate, where there is one.
    pub filter: Option<String>,
}

/// A crate's suite as it is read: its tests' names, each as cargo knows it
/// (`module::name`), and whether its sources read each variable.
#[derive(Debug, Clone, Default)]
pub struct Suite {
    pub tests: Vec<String>,
    pub text: String,
}

impl Suite {
    /// A suite from its files: each one's place under `tests/suite/` and its text.
    pub fn of(files: &[(String, String)]) -> Suite {
        let mut suite = Suite::default();
        for (place, text) in files {
            let module = place.trim_end_matches(".rs").trim_end_matches("/mod").replace('/', "::");
            let module = if module == "main" { String::new() } else { format!("{module}::") };
            suite.tests.extend(tests(text).into_iter().map(|name| format!("{module}{name}")));
            suite.text.push_str(text);
            suite.text.push('\n');
        }
        suite
    }

    /// Whether its sources read `var`, as `std::env::var("WRITE_…")` and its kin do: by its name in quotes.
    pub fn reads(&self, var: &str) -> bool {
        self.text.contains(&format!("\"{var}\""))
    }
}

/// The names of the tests in a file's text: each `fn` after `#[test]` or `#[tokio::test…]`.
fn tests(text: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut marked = false;
    for line in text.lines().map(str::trim) {
        if line.starts_with("#[test]") || line.starts_with("#[tokio::test") {
            marked = true;
            continue;
        }
        if !marked {
            continue;
        }
        if let Some(at) = line.find("fn ") {
            let name: String =
                line[at + 3..].chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
            names.push(name);
            marked = false;
        }
    }
    names
}

/// Every mention of a `WRITE_` variable in a Markdown file's text, with
/// the command it begins where it is `WRITE_<NAME>=1 cargo test -p …`. A
/// command ends where its span of code does, at a blank line, or at a
/// fence; inside it, lines are one.
pub fn named(file: &str, text: &str) -> Vec<Named> {
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(at) = text[from..].find("WRITE_").map(|at| at + from) {
        from = at + "WRITE_".len();
        let before = text[..at].chars().next_back();
        if before.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_') {
            continue;
        }
        let rest = &text[at..];
        let mut end = rest.find('`').unwrap_or(rest.len());
        for stop in ["\n\n", "\n```"] {
            if let Some(stopped) = rest.find(stop) {
                end = end.min(stopped);
            }
        }
        let words: Vec<&str> = rest[..end].split_whitespace().collect();
        let first = words.first().copied().unwrap_or_default();
        let var: String =
            first.chars().take_while(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || *c == '_').collect();
        let line = text[..at].matches('\n').count() + 1;
        let mut named = Named { file: file.to_string(), line, var: var.clone(), krate: None, filter: None };
        let command = first.strip_prefix(var.as_str()) == Some("=1")
            && words.get(1..4) == Some(&["cargo", "test", "-p"][..]);
        if command {
            let token = |word: Option<&&str>| {
                word.map(|word| word.trim_end_matches([')', ',', '.', ';', ':']).to_string())
                    .filter(|word| !word.is_empty() && !word.starts_with('-'))
            };
            named.krate = token(words.get(4));
            named.filter = token(words.get(5));
        }
        found.push(named);
    }
    found
}

/// What is stale in each command named, against the suites there are (by
/// crate) and the variables read anywhere else (the client's scripts):
/// one sentence each, where it is.
pub fn stale(named: &[Named], suites: &BTreeMap<String, Suite>, elsewhere: &BTreeSet<String>) -> Vec<String> {
    let mut problems = Vec::new();
    for one in named {
        let at = format!("{}:{}", one.file, one.line);
        let read_anywhere =
            elsewhere.contains(&one.var) || suites.values().any(|suite| suite.reads(&one.var));
        if !read_anywhere {
            problems.push(format!("{at}: `{}` is read by no suite: say what writes that file now", one.var));
            continue;
        }
        let Some(krate) = &one.krate else { continue };
        let Some(suite) = suites.get(krate) else {
            problems.push(format!("{at}: `cargo test -p {krate}` names no crate with a suite"));
            continue;
        };
        if !suite.reads(&one.var) {
            problems.push(format!("{at}: the `{krate}` suite does not read `{}`", one.var));
        }
        if let Some(filter) = &one.filter
            && !suite.tests.iter().any(|test| test.contains(filter.as_str()))
        {
            problems.push(format!("{at}: `{filter}` matches no test of the `{krate}` suite"));
        }
    }
    problems
}
