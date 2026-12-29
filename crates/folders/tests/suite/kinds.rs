//! Which kinds of small durable state (`kv`) are a project's, held to the
//! source (card 1864): every kind any crate keeps is on the list of those a
//! project is the key of (`folders::renamed::kept::KEYED`), and is carried
//! with a project given another id, or is on the list here of those it is
//! not, and stays. One on neither fails, saying what to do: guessed at, it
//! would be lost to its project, or taken from whoever it is.
//!
//! What names a kind in the source is what `kv_get`, `kv_set`, `kv_list` and
//! a write's `keep`, `kept` and `forget` are handed first: a word, or a
//! constant, which is read where it is said. What is kept in SQL, or by a
//! name handed on, says its kinds in [`HANDED`].

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use folders::renamed::kept::KEYED;
use runs::beside::Whose;

/// The kinds no project is the key of, with what their keys are.
const OTHERS: &[(&str, &[&str])] = &[
    (
        "a word of the kind's own (`cursor`, `state`, `factory`): one row, or a few, for the whole journal",
        &[
            "agent-requests",
            "agent.settings",
            "beside",
            "client",
            "compared.counted",
            "conductor",
            "decide",
            "environment",
            "experiments",
            "factory",
            "following",
            "grants",
            "history",
            "icons",
            "identity",
            "journal",
            "logs.folder",
            "logs.kept",
            "machine",
            "noticing",
            "pages.blocked",
            "parts",
            "program",
            "project",
            "projects.aliases",
            "runs.deleting",
            "setup",
            "speaker",
            "storage",
            "storage-counted",
            "taking",
            "talk",
            "terminal",
            "topics",
            "trash.kept",
            "views",
        ],
    ),
    ("a word of its own, or a kind of said and a channel's id (`started/say/c1`)", &["agents"]),
    ("a word of its own: where the index has read to, and its settings", &["search"]),
    (
        "a blueprint's name, or its name and version",
        &["behaviours", "behaviours.brought", "behaviours.current"],
    ),
    (
        "an agent's name, what it is asked about, or its key's digest",
        &[
            "agent.connected",
            "agent.local.names",
            "agent.local.place",
            "agent.model",
            "agent.plans",
            "agent.session",
            "agent.worked",
            "identity.members.held",
        ],
    ),
    ("a package's name", &["agent.models", "extension.retired", "extension.switches"]),
    ("a comparison's name, and of what", &["compared", "compared.once", "compared.went"]),
    (
        "a process's id, which the program makes",
        &["asked", "at", "compared.reads", "pinned", "poll", "vouched"],
    ),
    ("a text's revision", &["pinned.texts"]),
    (
        "a device's name, a process sent to one, or an invitation's hash",
        &[
            "gateway.devices",
            "gateway.invitations",
            "gateway.programs",
            "gateway.seen",
            "gateway.started",
            "gateway.unjoined",
        ],
    ),
    ("an invitation's hash", &["identity.enrolments"]),
    (
        "the name of a caller, a host, a setup or a resource type",
        &["callers", "names", "project.setups", "types"],
    ),
    ("a key's id", &["otlp.used"]),
    ("a page's id", &["pages.placing"]),
    ("the number of a comment, after a word", &["comments.owed"]),
    ("an entry of the Trash", &["trash-left"]),
    ("an address of the web", &["articles", "bookmark-pictures", "bookmarks", "icons-of"]),
    ("an event's number", &["agent.root.said"]),
    ("a workspace's id", &["workspace.tree"]),
    (
        "the id a project had: the note of the change itself, which its alias is made by",
        &["project.renaming"],
    ),
];

/// What keeps a kind by a name the source does not say there: each file, how often it hands a name on, how often it
/// puts a row into `kv` in SQL, and the kinds that come of it.
const HANDED: &[(&str, usize, usize, &[&str])] = &[
    // When an agent was last connected, and last worked: both are read where they are kept.
    ("crates/agents/src/connected.rs", 1, 0, &[]),
    ("crates/folders/src/repack.rs", 2, 0, &["journal"]),
    // The journal's own doors, which are handed the kind, and what it keeps of itself.
    ("crates/journal/src/copy.rs", 0, 1, &[]),
    ("crates/journal/src/giver.rs", 0, 1, &["journal"]),
    ("crates/journal/src/lib.rs", 0, 2, &["journal"]),
    ("crates/journal/src/numbered.rs", 0, 3, &["journal"]),
    ("crates/journal/src/set.rs", 0, 1, &["journal"]),
    ("crates/journal/src/together.rs", 0, 1, &[]),
    // What was asked of the web, by the kind each `Fetcher` is made with, which is read there.
    ("crates/paging/src/bookmarked.rs", 1, 0, &[]),
    ("crates/paging/src/fetched.rs", 2, 0, &[]),
    ("crates/requested/src/lib.rs", 0, 1, &["agent-requests"]),
    // Of the runner's own list.
    ("crates/runner/src/beside.rs", 2, 0, &[]),
    ("crates/runner/src/trigger.rs", 1, 0, &[]),
    ("crates/runs/src/runs.rs", 0, 2, &[]),
    ("crates/runs/src/schema.rs", 0, 2, &["beside", "setup"]),
    ("crates/search/src/lib.rs", 0, 1, &["search"]),
    ("crates/search/src/own.rs", 0, 1, &["search.own"]),
    ("crates/storage/src/lib.rs", 0, 1, &["storage", "storage-counted"]),
    ("crates/talk/src/decided.rs", 0, 1, &["decide"]),
    // Where the followers have heard to, handed to the write that tells of it.
    ("crates/talk/src/following.rs", 1, 0, &["following"]),
    ("crates/talk/src/limited.rs", 0, 1, &["talk"]),
    // What is said once, by the mark a `Place` has (`once`), which is read there.
    ("crates/talk/src/said.rs", 0, 1, &[]),
    ("crates/talk/src/speaker.rs", 0, 2, &["speaker"]),
    // Of the runner's own list, as a project is deleted for good.
    ("crates/trash/src/lib.rs", 2, 1, &["trash-left"]),
];

/// A file of the source: its path from the top of the repository, and its text with no line that is a comment.
struct File {
    path: String,
    text: String,
}

/// Every file of Rust under `crates/*/src`.
fn source() -> Vec<File> {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf();
    let mut folders: Vec<PathBuf> =
        std::fs::read_dir(&crates).unwrap().map(|one| one.unwrap().path().join("src")).collect();
    let mut files = Vec::new();
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|ending| ending == "rs") {
                let text = std::fs::read_to_string(&path).unwrap();
                let lines = text.lines().filter(|line| !line.trim_start().starts_with("//"));
                let path = path.strip_prefix(crates.parent().unwrap()).unwrap();
                files.push(File {
                    path: path.to_string_lossy().replace('\\', "/"),
                    text: lines.collect::<Vec<_>>().join("\n"),
                });
            }
        }
    }
    files.sort_by(|a, b| a.path.cmp(&b.path));
    assert!(files.len() > 500, "the source is there to be read: {} files", files.len());
    files
}

/// The word a quoted text at the start of `text` says.
fn quoted(text: &str) -> Option<String> {
    text.strip_prefix('"')?.split_once('"').map(|(word, _)| word.to_string())
}

/// What each constant of `file` that is a text, or a pair of them, is said as: its word, or another constant's name.
fn constants(file: &File) -> Vec<(String, String)> {
    let mut found = Vec::new();
    for (at, _) in file.text.match_indices("const ") {
        let Some((name, rest)) = file.text[at + 6..].split_once(':') else { continue };
        let Some((of, value)) = rest.split_once('=') else { continue };
        let of = of.trim();
        if !["&str", "&'static str", "(&str, &str)"].contains(&of) {
            continue;
        }
        let value = value.trim_start().trim_start_matches('(').trim_start();
        let said = match quoted(value) {
            Some(word) => format!("\"{word}\""),
            None => value.split([';', ',', ')']).next().unwrap_or_default().trim().to_string(),
        };
        found.push((name.trim().to_string(), said));
    }
    found
}

/// The constants of the source, and how a name of one is read where it is said.
struct Names<'a> {
    files: &'a [File],
    /// By name: each file that says one, and as what.
    said: BTreeMap<String, Vec<(&'a File, String)>>,
}

impl<'a> Names<'a> {
    fn of(files: &'a [File]) -> Names<'a> {
        let mut said: BTreeMap<String, Vec<(&'a File, String)>> = BTreeMap::new();
        for file in files {
            for (name, value) in constants(file) {
                said.entry(name).or_default().push((file, value));
            }
        }
        Names { files, said }
    }

    /// The word `named` is, said in `file`: nothing where the source does not say it there.
    fn word(&self, file: &File, named: &str, deep: usize) -> Option<String> {
        let named = named.trim().trim_start_matches('&').trim();
        if let Some(word) = quoted(named) {
            return Some(word);
        }
        let named = named.strip_suffix(".0").unwrap_or(named);
        let parts: Vec<&str> = named.split("::").collect();
        let name = *parts.last()?;
        let constant = name.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_');
        if deep > 4 || name.is_empty() || !constant {
            return None;
        }
        let all = self.said.get(name).map(Vec::as_slice).unwrap_or_default();
        let read = |(at, said): &(&'a File, String)| self.word(at, said, deep + 1);
        let modules: Vec<&str> = parts[..parts.len() - 1]
            .iter()
            .copied()
            .filter(|p| !["crate", "self", "super", "Self"].contains(p))
            .collect();
        let Some(module) = modules.last() else {
            // Its own, or one it brings in by name, or the only one of its crate.
            let own = all.iter().find(|(at, _)| at.path == file.path);
            let near = || {
                let mut near = all.iter().filter(|(at, _)| crate_of(&at.path) == crate_of(&file.path));
                near.next().filter(|_| near.next().is_none())
            };
            return own
                .and_then(read)
                .or_else(|| self.brought(file, name, deep))
                .or_else(|| near().and_then(read));
        };
        // One of a module, of the same crate before another's; or what that module brings in by name.
        let krate = modules.first().filter(|_| modules.len() > 1).copied().unwrap_or(crate_of(&file.path));
        let of = |path: &str| {
            module_of(path) == *module || (crate_of(path) == *module && module_of(path) == "lib")
        };
        let mut near: Vec<&(&File, String)> = all.iter().filter(|(at, _)| of(&at.path)).collect();
        if near.iter().any(|(at, _)| crate_of(&at.path) == krate) {
            near.retain(|(at, _)| crate_of(&at.path) == krate);
        }
        if let [one] = near.as_slice() {
            return read(one);
        }
        let bringing = self.files.iter().filter(|one| of(&one.path) && near.is_empty());
        let words: BTreeSet<String> = bringing.filter_map(|one| self.brought(one, name, deep)).collect();
        (words.len() == 1).then(|| words.into_iter().next()).flatten()
    }

    /// The word of `name`, which `file` brings in (`use a::b::{.., NAME, ..}`).
    fn brought(&self, file: &File, name: &str, deep: usize) -> Option<String> {
        for (at, _) in file.text.match_indices("use ") {
            let brings = file.text[at + 4..].split(';').next().unwrap_or_default();
            let last = |one: &&str| one.rsplit("::").next() == Some(name);
            if let Some((path, names)) = brings.split_once("::{")
                && let Some(one) = names.split(['{', '}', ',', ' ', '\n']).find(last)
            {
                return self.word(file, &format!("{}::{one}", path.trim()), deep + 1);
            }
            if brings.trim().ends_with(&format!("::{name}")) {
                return self.word(file, brings.trim(), deep + 1);
            }
        }
        None
    }
}

/// The module a file is, by its path.
fn module_of(path: &str) -> &str {
    let stem = path.trim_end_matches(".rs").trim_end_matches("/mod");
    stem.rsplit('/').next().unwrap_or_default()
}

fn crate_of(path: &str) -> &str {
    path.split('/').nth(1).unwrap_or_default()
}

/// What `text` is handed at each place it asks `asked` of something, counted from nought: `nth`.
fn handed_at<'t>(text: &'t str, asked: &str, nth: usize) -> Vec<&'t str> {
    let given = |at: usize| text[at + asked.len()..].split([',', ')']).nth(nth).unwrap_or_default().trim();
    // `writing.keep(` is no asking of `rewriting`.
    let whole = |at: usize| {
        !asked.starts_with(char::is_alphabetic)
            || !text[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_')
    };
    text.match_indices(asked).filter(|(at, _)| whole(*at)).map(|(at, _)| given(at)).collect()
}

/// What names a kind, and which of what it is handed does: what is asked of a journal, or of a write that is under
/// way; the mark of what is said once; and what fetches of the web, which keeps what it asked.
const ASKS: &[(&str, usize)] = &[
    (".kv_get(", 0),
    (".kv_set(", 0),
    (".kv_list(", 0),
    ("writing.keep(", 0),
    ("writing.kept(", 0),
    ("writing.forget(", 0),
    ("w.keep(", 0),
    ("w.kept(", 0),
    ("w.forget(", 0),
    ("once: Some((", 0),
    ("Fetcher::new(", 2),
];

/// What a write is called wherever something is handed one: its kinds are found by it.
fn writes(text: &str) -> BTreeSet<&str> {
    let word = |c: char| c.is_alphanumeric() || c == '_';
    let mut called = BTreeSet::new();
    for handed in [": &mut Writing<", ": &mut journal::Writing<", ": &Writing<", ": &journal::Writing<"] {
        called.extend(
            text.match_indices(handed)
                .map(|(at, _)| text[..at].rsplit(|c| !word(c)).next().unwrap_or_default()),
        );
    }
    for begun in [".write(move |", ".write(|"] {
        called.extend(
            text.match_indices(begun)
                .map(|(at, _)| text[at + begun.len()..].split(|c| !word(c)).next().unwrap_or_default()),
        );
    }
    called
}

#[test]
fn every_kind_that_is_kept_is_said_to_be_a_projects_or_not() {
    let files = source();
    let names = Names::of(&files);
    let mut kept: BTreeMap<String, String> = BTreeMap::new();
    let mut handed: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    let (mut wrong, mut unread) = (Vec::new(), Vec::new());
    for file in &files {
        // A write called anything else would be read past.
        for called in
            writes(&file.text).into_iter().filter(|one| !["writing", "_writing", "w", "_"].contains(one))
        {
            wrong.push(format!(
                "{}: a write is called `{called}`: call it `writing`, by which this test finds what it keeps",
                file.path
            ));
        }
        for (asked, nth) in ASKS {
            for named in handed_at(&file.text, asked, *nth) {
                match names.word(file, named, 0) {
                    Some(word) => drop(kept.entry(word).or_insert(file.path.clone())),
                    None => {
                        unread.push(format!("{}: `{asked}{named}`", file.path));
                        handed.entry(&file.path).or_default().0 += 1;
                    }
                }
            }
        }
        let rows = file.text.matches("INTO kv ").count() + file.text.matches(".kv (namespace").count();
        if rows > 0 {
            handed.entry(&file.path).or_default().1 += rows;
        }
    }
    let of = |path: &str| -> String {
        let of = format!("{path}: ");
        unread.iter().filter_map(|one| one.strip_prefix(&of)).collect::<Vec<_>>().join(", ")
    };
    for (path, named, rows, kinds) in HANDED {
        let is = handed.remove(path).unwrap_or_default();
        if is != (*named, *rows) {
            wrong.push(format!(
                "{path}: it keeps by a name handed on {} times ({}) and by SQL {} times, and `HANDED` says {named} \
                 and {rows}: read which kinds they are, and say them there",
                is.0,
                of(path),
                is.1
            ));
        }
        for kind in *kinds {
            kept.entry(kind.to_string()).or_insert(path.to_string());
        }
    }
    for (path, (named, rows)) in handed {
        wrong.push(format!(
            "{path}: it keeps what this test cannot read the kind of ({named} by a name handed on: {}; {rows} by \
             SQL): say it in `HANDED`, with the kinds",
            of(path)
        ));
    }
    // What the runner and the comparisons keep, some of which only an earlier program wrote.
    for (kind, ..) in runs::beside::KEPT.iter().chain(comparisons::copy::KEPT) {
        kept.entry(kind.to_string()).or_insert("the runner's own list".into());
    }
    let keyed: BTreeSet<&str> = KEYED.iter().map(|(kind, _)| *kind).collect();
    let others: Vec<&str> = OTHERS.iter().flat_map(|(_, kinds)| kinds.iter().copied()).collect();
    for (kind, path) in &kept {
        let kind = kind.as_str();
        match (keyed.contains(kind), others.contains(&kind)) {
            (false, false) => wrong.push(format!(
                "`{kind}` ({path}) is kept, and nobody has said whose it is. Where its keys say a project, add it to \
                 `KEYED` in crates/folders/src/renamed/kept.rs with how they say it, and to `by_key` in \
                 crates/folders/tests/suite/renamed.rs: it is then carried as a project's id is changed. Where they \
                 do not, add it to `OTHERS` here with what they are; and if what it keeps names a project, to `SAYS` \
                 beside `KEYED`"
            )),
            (true, true) => wrong.push(format!("`{kind}` is said to be a project's, and not to be one")),
            _ => {}
        }
    }
    for kind in others.iter().filter(|kind| !kept.contains_key(**kind)) {
        wrong.push(format!("`{kind}` is kept nowhere any more: take it off `OTHERS`"));
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}

#[test]
fn every_kind_on_the_list_is_played_and_what_the_runner_says_is_a_projects_is_on_it() {
    let played: BTreeSet<&str> = crate::renamed::by_key("shop").into_iter().map(|(kind, ..)| kind).collect();
    let keyed: BTreeSet<&str> = KEYED.iter().map(|(kind, _)| *kind).collect();
    assert_eq!(played, keyed, "each kind of `KEYED` has its line in `by_key` (renamed.rs)");
    for (kind, whose, _) in runs::beside::KEPT.iter().chain(comparisons::copy::KEPT) {
        assert_eq!(keyed.contains(kind), *whose == Whose::Project, "`{kind}` is said to be {whose:?}'s");
    }
}
