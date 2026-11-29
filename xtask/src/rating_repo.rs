//! The repository a rate step's project works in: a size a team's would
//! be, written in one go by `git fast-import` so that laying it out takes
//! seconds and no file is written twice.
//!
//! `files` files of source-like text, a third of a kilobyte to three each, in fifty
//! folders, as a first commit; then `history` commits each changing five
//! of them, so that a merge has history to walk. What is in each is made
//! from its number alone, so every step's repository is the same.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

/// A number that follows from the one before, the same every time.
fn next(state: &mut u64) -> u64 {
    *state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
    *state >> 33
}

const WORDS: &[&str] = &[
    "let", "value", "count", "items", "return", "match", "order", "price", "total", "basket", "shelf",
    "until", "found", "where", "first", "after", "changes", "record", "table", "field", "kept", "said",
    "into", "from",
];

fn file_text(number: usize, version: usize) -> Vec<u8> {
    let mut state = (number as u64) << 20 | version as u64;
    let lines = 10 + (next(&mut state) % 50) as usize;
    let mut text = format!("// File {number}, as changed {version} times.\n");
    for line in 0..lines {
        let words = 3 + (next(&mut state) % 8) as usize;
        text.push_str(&"    ".repeat((next(&mut state) % 3) as usize));
        for word in 0..words {
            if word > 0 {
                text.push(' ');
            }
            text.push_str(WORDS[(next(&mut state) as usize) % WORDS.len()]);
        }
        text.push_str(&format!("_{line};\n"));
    }
    text.into_bytes()
}

fn path_of(number: usize) -> String {
    format!("src/part{:02}/file{number:05}.rs", number % 50)
}

/// Lays the repository out at `at`, checked out on `main`.
pub fn lay_out(at: &Path, home: &Path, files: usize, history: usize) -> Result<(), String> {
    let git = |args: &[&str]| -> Result<(), String> {
        let done = Command::new("git")
            .args(args)
            .current_dir(at)
            .env("HOME", home)
            .output()
            .map_err(|err| format!("could not run git: {err}"))?;
        if done.status.success() {
            Ok(())
        } else {
            Err(format!("`git {}` failed: {}", args.join(" "), String::from_utf8_lossy(&done.stderr).trim()))
        }
    };
    git(&["init", "--quiet", "-b", "main", "."])?;
    let mut stream = Vec::new();
    let mut time = 1_700_000_000u64;
    // Each commit after the first goes on from the one before it on the
    // same branch, as fast-import does by itself.
    let mut commit = |stream: &mut Vec<u8>, message: &str, changed: &[(String, Vec<u8>)]| {
        time += 3600;
        let _ =
            write!(stream, "commit refs/heads/main\ncommitter Rate <rate@example.invalid> {time} +0000\n");
        let _ = write!(stream, "data {}\n{message}\n", message.len() + 1);
        for (path, text) in changed {
            let _ = write!(stream, "M 100644 inline {path}\ndata {}\n", text.len());
            stream.extend_from_slice(text);
            stream.push(b'\n');
        }
        stream.push(b'\n');
    };
    let all: Vec<(String, Vec<u8>)> = (0..files).map(|n| (path_of(n), file_text(n, 0))).collect();
    let mut readme = vec![("README.md".to_string(), b"# Shop\n\nWhat the shop sells, and how.\n".to_vec())];
    readme.extend(all);
    commit(&mut stream, "As it began", &readme);
    let mut state = 7u64;
    for version in 1..=history {
        let changed: Vec<(String, Vec<u8>)> = (0..5)
            .map(|_| {
                let n = (next(&mut state) as usize) % files.max(1);
                (path_of(n), file_text(n, version))
            })
            .collect();
        commit(&mut stream, &format!("Change {version}"), &changed);
    }
    let mut importing = Command::new("git")
        .args(["fast-import", "--quiet"])
        .current_dir(at)
        .env("HOME", home)
        .stdin(Stdio::piped())
        .spawn()
        .map_err(|err| format!("could not run git fast-import: {err}"))?;
    importing
        .stdin
        .take()
        .ok_or("git fast-import took nothing to read")?
        .write_all(&stream)
        .map_err(|err| format!("could not hand git fast-import the history: {err}"))?;
    let status = importing.wait().map_err(|err| format!("git fast-import: {err}"))?;
    if !status.success() {
        return Err(format!("git fast-import failed ({status})"));
    }
    git(&["reset", "--quiet", "--hard", "main"])?;
    git(&["gc", "--quiet"])
}
