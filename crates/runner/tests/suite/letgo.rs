//! Every write of the runner's whose result is let go of, read from the source, and why it may be (card 1558).
//!
//! What the runner writes is what a restart goes by. A write the journal refuses is asked again where something rests
//! on it (`refused.rs` in its source, decision 0049), and `?` hands the rest to whoever asked. What is left is a
//! write whose refusal changes nothing that matters, or nothing more than is said here. One not listed fails, and so
//! does a listed one that is gone: a new write is used, or is added here with what is lost where it is refused.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// Each such write: its file, what is called, how many times it is let go of there, and what is lost where it is
/// refused, or why nothing is.
const LET_GO: &[(&str, &str, usize, &str)] = &[
    // Asked again until it is kept, so there is nothing to hand on.
    ("carry.rs", "end_run_by", 1, "asked for as long as there is a journal"),
    (
        "settle.rs",
        "save_stop",
        1,
        "asked for as long as there is a journal: nothing is done of a stop before",
    ),
    ("unbegun.rs", "taken_down", 1, "asked for as long as there is a journal"),
    (
        "unbegun.rs",
        "fail_process",
        1,
        "asked for as long as there is a journal; no, where it was stopped meanwhile",
    ),
    (
        "unbegun.rs",
        "go_back",
        1,
        "asked for as long as there is a journal; no, where it was stopped meanwhile",
    ),
    ("settle.rs", "rest_process", 1, "asked for as long as there is a journal; no, where it is not at rest"),
    // Tried for a while, and gone on without.
    (
        "hooks.rs",
        "put_down",
        1,
        "tried for ten minutes; then what is done around a step, or as an instance stops, may be done twice",
    ),
    (
        "run.rs",
        "put_held_saying",
        1,
        "tried for ten minutes; it is held still, and goes with the run's ending",
    ),
    (
        "owed.rs",
        "begin_run",
        1,
        "the first step's record is refused next, and fails the run; a run with none says twice that it started",
    ),
    (
        "carry.rs",
        "set_process_state",
        1,
        "what the instance keeps is written again by the first thing that sets it",
    ),
    (
        "trigger.rs",
        "set_place",
        3,
        "the events since are handed to the handler again at the next start, which passes by those it passed by",
    ),
    (
        "trigger/places.rs",
        "set_place",
        1,
        "the handler says its place itself as it begins to listen (`trigger.rs`)",
    ),
    (
        "trigger/started.rs",
        "set_place",
        1,
        "the handler says its place itself as it begins to listen (`trigger.rs`)",
    ),
    (
        "trigger.rs",
        "kv_set",
        1,
        "passed by: the next reading is held to the one before, or the time of day fires again at a start",
    ),
    ("trigger/polled.rs", "kv_set", 1, "the first reading after a start is taken for the first there was"),
    (
        "trigger/at.rs",
        "kv_set",
        1,
        "its first listening: a start goes from when its instance was made, and what is fired is kept with its run",
    ),
    (
        "settle.rs",
        "set_process_holds",
        1,
        "what an update held is given back once more as the instance stops, the same done twice",
    ),
    (
        "settle.rs",
        "taken_down",
        3,
        "one is asked for as long as there is a journal; the others are still owed, and said at the next start",
    ),
    // Not tried again: what is lost is nothing, or is done again by itself.
    (
        "trigger.rs",
        "end_left",
        1,
        "it is written as under way still, and ended at the next start (`left.rs`)",
    ),
    ("settle.rs", "end_left", 1, "it is written as under way still, and ended at the next start (`left.rs`)"),
    ("trigger.rs", "drop_places", 1, "a place nobody reads stays until the instance is taken out"),
    (
        "settle.rs",
        "keep_places",
        2,
        "a place of a handler that is gone stays, and is written over if its name comes back",
    ),
    (
        "unbegun.rs",
        "keep_places",
        1,
        "a place of a handler that is gone stays, and is written over if its name comes back",
    ),
    (
        "current.rs",
        "looked_below",
        1,
        "the look is owed still, and done again at the next start, the same done twice",
    ),
    (
        "asked.rs",
        "asked_whole",
        1,
        "the asking counts as one cut short, of which the third running is not asked again",
    ),
    (
        "beside.rs",
        "kv_set",
        2,
        "a key brought over stays where it was too, and is brought over again, the same done twice",
    ),
    ("words.rs", "kv_set", 1, "words asked for by their revision are then read as they are now"),
    ("engine.rs", "emit", 1, "a line of what went wrong or was tidied: nothing waits for one"),
    ("whose.rs", "emit", 1, "a line of what went wrong: nothing waits for one"),
];

/// What writes in the journal by itself, beside the store's own.
const JOURNALS: [&str; 5] = ["emit", "emit_here", "kv_set", "emit_once", "pass_on"];

/// What the body of a method of the store's that writes has in it: a statement, a write of the journal's, or one of the
/// store's own that is either.
const WRITES: [&str; 8] = [
    "UPDATE ",
    "INSERT ",
    "DELETE ",
    ".write(",
    "put(",
    "| asked(",
    "set_process_state_with(",
    "end_run_by(",
];

fn folder(of: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(of)
}

/// Every Rust file under `at`, by its path from there, and its lines with no comment in them.
fn sources(at: &Path) -> Vec<(String, String)> {
    let mut found = Vec::new();
    let mut open = vec![at.to_path_buf()];
    while let Some(folder) = open.pop() {
        for entry in std::fs::read_dir(&folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                open.push(path);
            } else if path.extension().is_some_and(|kind| kind == "rs") {
                let text = std::fs::read_to_string(&path).unwrap();
                let code = text.lines().filter(|line| !line.trim_start().starts_with("//"));
                let name = path
                    .strip_prefix(at)
                    .unwrap()
                    .components()
                    .map(|part| part.as_os_str().to_str().unwrap());
                found.push((name.collect::<Vec<_>>().join("/"), code.collect::<Vec<_>>().join("\n")));
            }
        }
    }
    found.sort();
    found
}

/// The store's methods that write, by their bodies.
fn writes() -> BTreeSet<String> {
    let mut all: BTreeSet<String> = JOURNALS.iter().map(|one| one.to_string()).collect();
    for (_, code) in sources(&folder("../runs/src")) {
        for method in code.split("pub async fn ").skip(1) {
            let name: String = method.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
            let body = method.split("\n    }\n").next().unwrap();
            if WRITES.iter().any(|word| body.contains(word)) {
                all.insert(name);
            }
        }
    }
    // The runner's own, over one of them.
    all.extend(["end_left", "put_down"].map(String::from));
    all
}

/// The statement around `at`: from after the last `;`, or a brace that opens or ends a line, up to its own `;`.
fn statement(code: &str, at: usize) -> &str {
    let mut from = 0;
    let mut offset = 0;
    for line in code[..at].split_inclusive('\n') {
        offset += line.len();
        let ends = line.trim_end();
        if line.ends_with('\n') && (ends.ends_with(';') || ends.ends_with('{') || ends.ends_with('}')) {
            from = offset;
        }
    }
    let mut depth = 0i32;
    for (more, c) in code[at..].char_indices() {
        match c {
            '(' | '{' | '[' => depth += 1,
            ')' | '}' | ']' => depth -= 1,
            _ => {}
        }
        if (c == ';' && depth <= 0) || (c == '}' && depth < 0) {
            return &code[from..at + more + 1];
        }
    }
    &code[from..]
}

#[test]
fn every_write_whose_result_is_let_go_of_is_listed_with_why() {
    let writes = writes();
    assert!(writes.contains("put_step_saying") && writes.contains("set_place"), "{writes:?}");
    let mut found: Vec<(String, String)> = Vec::new();
    for (file, code) in sources(&folder("src")) {
        for name in &writes {
            for (at, _) in code.match_indices(&format!("{name}(")) {
                let before = &code[..at];
                let other =
                    before.ends_with(|c: char| c.is_alphanumeric() || c == '_') || before.ends_with("fn ");
                if !other && (dropped(statement(&code, at)) || through(&code, at)) {
                    found.push((file.clone(), name.clone()));
                }
            }
        }
    }
    found.sort();
    let mut counted: Vec<(&str, &str, usize)> = Vec::new();
    for (file, name) in &found {
        match counted.last_mut() {
            Some((of, what, times)) if of == file && what == name => *times += 1,
            _ => counted.push((file, name, 1)),
        }
    }
    let listed = |one: &(&str, &str, usize)| {
        LET_GO.iter().any(|(file, name, times, _)| *one == (*file, *name, *times))
    };
    let unlisted: Vec<_> = counted.iter().filter(|one| !listed(one)).collect();
    let gone: Vec<_> = LET_GO
        .iter()
        .filter(|(file, name, times, _)| !counted.contains(&(*file, *name, *times)))
        .map(|(file, name, times, _)| (file, name, times))
        .collect();
    assert!(
        unlisted.is_empty() && gone.is_empty(),
        "let go of and not listed (or listed as another number): {unlisted:?}\nlisted and not there: {gone:?}\nA write \
         is used (`?`, `Engine::tried`, `Engine::until_kept`), or listed here with what is lost where it is refused"
    );
}

/// Whether what a statement asks for is let go of where it was refused.
fn dropped(said: &str) -> bool {
    said.trim_start().starts_with("let _ =")
        || [".await.ok()", ".await.unwrap_or"].iter().any(|end| said.contains(end))
}

/// Whether the write at `at` is named first (`let write = || ...;`) and handed to what tries it again, whose own answer
/// is let go of.
fn through(code: &str, at: usize) -> bool {
    let said = statement(code, at);
    let Some((name, asks)) = said.trim_start().strip_prefix("let ").and_then(|rest| rest.split_once(" = "))
    else {
        return false;
    };
    let handed = [format!("({name}).await"), format!(", {name}).await")];
    let next = &code[at..];
    let first = handed.iter().filter_map(|one| next.find(one.as_str())).min();
    asks.starts_with("||") && first.is_some_and(|first| dropped(statement(next, first)))
}
