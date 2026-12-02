//! Which files of a crate's suite no test program compiles.
//!
//! A crate's tests are one program, `tests/suite/main.rs`, and the modules
//! it declares. A file put beside them that no `mod` line reaches is never
//! compiled and never run, and nothing says so: three of the API suite's
//! were left that way for days, among them the test that every example is
//! run by something. So every `.rs` file under a `tests/suite/` is held
//! to be reached from some suite's `main.rs`, by `mod` lines, inline
//! modules and `#[path]` attributes, as the compiler finds them. A file
//! one suite shares with others by `#[path]` (the runner's `plan.rs`) is
//! reached through them.
//!
//! The source is read a line at a time as `cargo fmt` leaves it: an item
//! begins its line, and an inline module ends at a `}` as far in as its
//! `mod` line. That is all of Rust this needs.

use std::collections::BTreeSet;

/// The files of `files` (paths from the repository's top, `/` between
/// folders) under a `tests/suite/` and ending `.rs` that no suite's
/// `main.rs` reaches, with what `read` gives of each file it is asked for.
pub fn unreached(files: &[String], read: impl Fn(&str) -> Option<String>) -> Vec<String> {
    let known: BTreeSet<&str> = files.iter().map(String::as_str).collect();
    let mut reached = BTreeSet::new();
    let mut to_read: Vec<String> =
        files.iter().filter(|file| is_suite(file) && file.ends_with("/suite/main.rs")).cloned().collect();
    while let Some(file) = to_read.pop() {
        if !reached.insert(file.clone()) {
            continue;
        }
        let Some(text) = read(&file) else { continue };
        for declared in declares(&file, &text) {
            // Where a module may be either of two files, the one there is.
            let found = declared.iter().find(|path| known.contains(path.as_str())).or(declared.first());
            if let Some(path) = found {
                to_read.push(path.clone());
            }
        }
    }
    files
        .iter()
        .filter(|file| is_suite(file) && file.ends_with(".rs") && !reached.contains(*file))
        .cloned()
        .collect()
}

fn is_suite(file: &str) -> bool {
    file.starts_with("tests/suite/") || file.contains("/tests/suite/")
}

/// The files the modules `file` declares are in: for each module, the
/// file it may be in, or the two (`name.rs`, `name/mod.rs`) it may be.
pub fn declares(file: &str, text: &str) -> Vec<Vec<String>> {
    let (dir, name) = file.rsplit_once('/').unwrap_or(("", file));
    let stem = name.strip_suffix(".rs").unwrap_or(name);
    // A module's own modules are beside it where it is a crate's root or a
    // `mod.rs`, and in a folder of its name otherwise; a `#[path]` outside
    // every inline module is from the file's own folder either way.
    let children = match stem {
        "main" | "lib" | "mod" => dir.to_string(),
        _ => joined(dir, stem),
    };
    // The inline modules open around a line: how far in each began, and
    // the folder its modules are found in.
    let mut open: Vec<(usize, String)> = Vec::new();
    let mut path: Option<String> = None;
    let mut found = Vec::new();
    for line in text.lines() {
        let item = line.trim_start();
        let indent = line.len() - item.len();
        if open.last().is_some_and(|(began, _)| *began == indent && item.starts_with('}')) {
            open.pop();
            path = None;
            continue;
        }
        if let Some(rest) = item.strip_prefix("#[path") {
            path = rest.split('"').nth(1).map(str::to_string);
            continue;
        }
        if item.starts_with("#[") || item.starts_with("//") {
            continue;
        }
        let said = path.take();
        let Some((module, inline)) = module(item) else { continue };
        let (plain, pathed) = match open.last() {
            Some((_, inner)) => (inner.clone(), inner.clone()),
            None => (children.clone(), dir.to_string()),
        };
        if inline {
            if !item.trim_end().ends_with('}') {
                open.push((indent, joined(&plain, said.as_deref().unwrap_or(module))));
            }
        } else if let Some(said) = said {
            found.push(vec![joined(&pathed, &said)]);
        } else {
            found.push(vec![
                joined(&plain, &format!("{module}.rs")),
                joined(&plain, &format!("{module}/mod.rs")),
            ]);
        }
    }
    found
}

/// The module an item declares, and whether its body is inline.
fn module(item: &str) -> Option<(&str, bool)> {
    let mut rest = item;
    if let Some(after) = rest.strip_prefix("pub") {
        rest = after.trim_start();
        if rest.starts_with('(') {
            rest = rest.split_once(')')?.1.trim_start();
        }
    }
    let rest = rest.strip_prefix("mod ")?.trim_start();
    let rest = rest.strip_prefix("r#").unwrap_or(rest);
    let end = rest.find(|c: char| !(c.is_alphanumeric() || c == '_'))?;
    let (name, after) = rest.split_at(end);
    let after = after.trim_start();
    if name.is_empty() {
        None
    } else if after.starts_with(';') {
        Some((name, false))
    } else if after.starts_with('{') {
        Some((name, true))
    } else {
        None
    }
}

/// `to` from the folder `from`, with `.` and `..` taken as they say.
fn joined(from: &str, to: &str) -> String {
    let mut parts: Vec<&str> = from.split('/').filter(|part| !part.is_empty()).collect();
    for part in to.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            part => parts.push(part),
        }
    }
    parts.join("/")
}
