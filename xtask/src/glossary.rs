//! The glossary (`docs/glossary.md`) says what is so.
//!
//! It is one table, a row a word people read, with the code's word beside
//! it where the code says something else, where each lives and what it
//! means (card 902). Every conversation about a pair split between the two
//! goes through that translation, so a row that has gone stale misleads
//! whoever reads it. What this gate holds: each word people read is found
//! in what `mw` says of itself (`crates/manual/src`) or in the guides people
//! read (`docs/*.md`), whole, in any case, or as many of it, since the
//! product ships no client; each code word written in
//! backticks is found in the sources (the crates' `src` and the behaviours
//! that ship; a route by what follows `/api`, as the routes
//! are written); each place written in backticks is there; and a row is
//! marked split `on purpose` or not at all. A rename on either side that
//! misses the glossary fails here, naming the row. It reads files and
//! needs no compiler.

use crate::gates::{GateResult, Scope};
use crate::repo::Repo;

pub const FILE: &str = "docs/glossary.md";
/// The heading the table is under.
const WORDS: &str = "## Words";
/// What the code-word cell says where the code's word is people's.
const SAME: &str = "same";
/// What the last cell says of a pair kept apart by a decision.
const SPLIT: &str = "on purpose";

/// One row of the table, by its line.
struct Row {
    line: usize,
    people: String,
    code: String,
    places: String,
    meaning: String,
    split: String,
}

/// What is written between backticks in `cell`.
fn ticked(cell: &str) -> Vec<String> {
    cell.split('`')
        .skip(1)
        .step_by(2)
        .map(str::trim)
        .filter(|one| !one.is_empty())
        .map(str::to_string)
        .collect()
}

/// The rows of the table under [`WORDS`], or why it cannot be read.
fn rows(text: &str, problems: &mut Vec<String>) -> Vec<Row> {
    let mut found = Vec::new();
    let mut under = false;
    for (index, line) in text.lines().enumerate() {
        if line.starts_with("## ") {
            under = line.trim() == WORDS;
            continue;
        }
        if !under || !line.trim_start().starts_with('|') {
            continue;
        }
        let cells: Vec<String> =
            line.trim().trim_matches('|').split('|').map(|cell| cell.trim().to_string()).collect();
        // The head of the table and the line under it.
        if cells.first().is_some_and(|first| first == "People read")
            || cells.iter().all(|cell| cell.chars().all(|letter| letter == '-' || letter == ':'))
        {
            continue;
        }
        let [people, code, places, meaning, split] = <[String; 5]>::try_from(cells).unwrap_or_default();
        if people.is_empty() {
            problems.push(format!(
                "{FILE}:{}: a row has five cells: the word people read, the code's word (or `same`), where each \
                 lives, what it means, and `on purpose` where the pair is split by a decision",
                index + 1
            ));
            continue;
        }
        found.push(Row { line: index + 1, people, code, places, meaning, split });
    }
    if !under && found.is_empty() {
        problems.push(format!("{FILE}: has no `{WORDS}` section with its table"));
    }
    found
}

/// Whether `word` is in `text` whole: no letter or digit right before or after it.
fn whole(text: &str, word: &str) -> bool {
    let mut from = 0;
    while let Some(at) = text[from..].find(word) {
        let start = from + at;
        let end = start + word.len();
        let before = text[..start].chars().next_back().is_none_or(|one| !one.is_alphanumeric());
        let after = text[end..].chars().next().is_none_or(|one| !one.is_alphanumeric());
        if before && after {
            return true;
        }
        from = end;
    }
    false
}

/// Whether a file is one of the sources a code word is looked for in.
fn a_source(path: &str) -> bool {
    let code = [".rs", ".js", ".ts", ".tsx", ".json"].iter().any(|ending| path.ends_with(ending));
    let crate_source = path.starts_with("crates/") && path.contains("/src/");
    code && (crate_source || path.starts_with("behaviours/"))
}

/// Whether a file is one of those that say what people read: what `mw` says of itself, and the guides (but the
/// glossary itself, which would find every word it says).
fn read_by_people(path: &str) -> bool {
    let guide = path != FILE
        && path.strip_prefix("docs/").is_some_and(|name| name.ends_with(".md") && !name.contains('/'));
    guide || (path.starts_with("crates/manual/src/") && path.ends_with(".rs"))
}

pub fn glossary(repo: &Repo, _: &Scope) -> GateResult {
    let Some(text) = repo.read(FILE) else {
        return Err(vec![format!(
            "{FILE} is not there: it is the table of the words people read beside the code's, which every \
             conversation about a pair split between them goes through"
        )]);
    };
    let mut problems = Vec::new();
    let rows = rows(&text, &mut problems);

    let files = repo.files();
    let read = |keep: fn(&str) -> bool| -> Vec<String> {
        files.iter().filter(|path| keep(path)).filter_map(|path| repo.read(path)).collect()
    };
    let people_texts: Vec<String> =
        read(read_by_people).into_iter().map(|text| text.to_lowercase()).collect();
    let sources = read(a_source);

    let mut wanted: Vec<(usize, String)> = Vec::new();
    for row in &rows {
        let at = |what: String| format!("{FILE}:{}: {} ({what})", row.line, row.people);
        let word = row.people.to_lowercase();
        // Read as it is or as many of it (`Processes`), whole.
        let forms = [word.clone(), format!("{word}s"), format!("{word}es")];
        if !people_texts.iter().any(|text| forms.iter().any(|form| whole(text, form))) {
            problems.push(at(format!(
                "people are said to read `{}`, and neither `mw`'s help nor a guide says it: say the word they \
                 read now, or take the row away",
                row.people
            )));
        }
        if row.meaning.is_empty() {
            problems.push(at("says nothing of what it means".into()));
        }
        if !row.split.is_empty() && row.split != SPLIT {
            problems.push(at(format!("its last cell is `{SPLIT}` or empty, and says `{}`", row.split)));
        }
        let code = ticked(&row.code);
        if row.code != SAME && code.is_empty() {
            problems.push(at(format!(
                "the code's word is `{SAME}`, or each word the code says written in backticks, and it says `{}`",
                row.code
            )));
        }
        if row.code == SAME && row.split == SPLIT {
            problems.push(at(format!("a word the code says the same is no pair split `{SPLIT}`")));
        }
        for one in code {
            // A route is written as the API is asked it, and in the code by what follows `/api`.
            let sought =
                one.strip_prefix("/api").filter(|rest| rest.starts_with('/')).unwrap_or(&one).to_string();
            wanted.push((row.line, sought));
        }
        let places = ticked(&row.places);
        if places.is_empty() {
            problems.push(at("says nowhere it lives".into()));
        }
        for place in places {
            if place.contains("..") || !repo.root.join(&place).exists() {
                problems.push(at(format!("`{place}` is said to be where it lives, and is not there")));
            }
        }
    }

    // Each code word sought once through the sources, those found taken off as they are.
    let mut missing = wanted.clone();
    for source in &sources {
        if missing.is_empty() {
            break;
        }
        missing.retain(|(_, word)| !source.contains(word.as_str()));
    }
    for (line, word) in missing {
        let people =
            rows.iter().find(|row| row.line == line).map(|row| row.people.as_str()).unwrap_or_default();
        problems.push(format!(
            "{FILE}:{line}: {people} (the code is said to say `{word}`, which no source does: write what the code \
             says now)"
        ));
    }

    if problems.is_empty() {
        let split = rows.iter().filter(|row| row.split == SPLIT).count();
        Ok(format!("{} words people read, {split} split from the code's on purpose", rows.len()))
    } else {
        Err(problems)
    }
}
