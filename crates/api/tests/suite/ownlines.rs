//! Every place that puts a line in somebody's inbox, listed with what
//! switches it.
//!
//! The inbox holds what its owner chose to be told. A program ended for
//! lack of memory came to the owner's inbox each time, and the kinds of
//! notice had no switch for it (card 1692): the daemon told it by itself,
//! in a telling of its own that asked nobody's choice. What the daemon
//! tells by itself now names its kind of notice
//! (`talk::telling::Telling::kind`), which says whether it is told and to
//! whom, and the source is read here, so a line written later fails until
//! somebody has said which kind turns it off, or whose word it is.
//!
//! What is counted, leaving out comment lines: every `Telling {`
//! and `Tell {` written as a value under `crates/*/src` (not where one is
//! declared, implemented or returned by a function, and not an
//! automation's step, `Step::Tell`). Every line of an inbox is made by one
//! of those: `talk::telling::Telling` is what the daemon and a blueprint
//! tell, `talk::inbox::Tell` the line itself.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// What says whether a line told at a place is told.
enum Switch {
    /// The daemon tells it by itself: the kinds of notice the tellings of
    /// the file name, each one that ships, turned off by a person for
    /// themselves (`inbox off <kind>`) or for the factory by whoever
    /// manages it (`inbox kind <kind> --off`).
    Kinds(&'static [&'static str]),
    /// It is not the daemon's own word, or is no line of a person's: whose
    /// it is, and what switches it where something does.
    Theirs(&'static str),
}
use Switch::{Kinds, Theirs};

/// Where the conductors' crate tells the owner every line of its own.
const OWNERS: &str = "crates/conducting/src/owners.rs";

/// Each file with places that put a line in a box (its path from the top
/// of the repository), how many, and what switches them.
const TELLS: &[(&str, usize, Switch)] = &[
    ("crates/conducting/src/answer.rs", 2, Kinds(&["memory.ended", "conductor.failed"])),
    ("crates/conducting/src/told.rs", 1, Kinds(&["process.failed"])),
    // Of runs deleted and packed, and of what an update left the owner (card 1918): one place for each file's lines.
    (OWNERS, 1, Kinds(&["runs.deleting", "runs.deleted", "runs.packed", "update.left"])),
    ("crates/shaped/src/settled.rs", 1, Kinds(&["parts.waiting"])),
    ("crates/shaped/src/followed.rs", 1, Kinds(&["parts.refused"])),
    ("crates/shaped/src/offered.rs", 1, Kinds(&["workspace.offered"])),
    ("crates/served/src/filed.rs", 1, Kinds(&["blueprint.refused"])),
    ("crates/agents/src/discussing.rs", 1, Kinds(&["agents.waiting"])),
    ("crates/conducting/src/fleets.rs", 1, Kinds(&["fleet.mended"])),
    (
        "crates/talk/src/telling.rs",
        1,
        Theirs(
            "the one place a telling becomes a line: of the daemon's own it asks the kind the telling names \
             (`notices::chosen`), of a blueprint's nothing",
        ),
    ),
    (
        "crates/talk/src/noticing.rs",
        1,
        Theirs(
            "a notice said from an event by a kind's row: its `why` is that kind, asked as it is told \
             (`notices::told_of`)",
        ),
    ),
    (
        "crates/talk/src/actions.rs",
        1,
        Theirs(
            "`inbox.tell`, a blueprint's telling: said as whoever applied it, in the blueprint's words, to whom \
             its settings say; whoever applied it changes those or stops it",
        ),
    ),
    (
        "crates/automations/src/doing.rs",
        1,
        Theirs("a table's automation, a row somebody wrote: switched by it (`automation off`)"),
    ),
    (
        "crates/automations/src/pressed.rs",
        1,
        Theirs("a button's automation, a row somebody wrote, told as whoever pressed it: switched by it"),
    ),
    (
        "crates/typed/src/automations.rs",
        1,
        Theirs("no line: the step of an automation that tells, as a value, where it is declared"),
    ),
    (
        "crates/deciding/src/told.rs",
        1,
        Theirs(
            "no line: what `tells.whom` answers `std/told`, which tells through `inbox.tell` whom the fleet's \
             settings say",
        ),
    ),
    (
        "crates/talk/src/inbox.rs",
        4,
        Theirs(
            "somebody's own word to its owner: a message that names them or replies to them (the kinds `named` \
             and `replied`, asked in `notices::told_of`), and a message of a conversation they are in",
        ),
    ),
    (
        "crates/talk/src/commented.rs",
        1,
        Theirs("somebody names its owner in a comment on a record; a reply there is the kind `replied`"),
    ),
    (
        "crates/talk/src/followed.rs",
        1,
        Theirs("a page its owner follows changed: the kind `followed`, off until they turn it on"),
    ),
    (
        "crates/talk/src/following.rs",
        2,
        Theirs(
            "something its owner chose to follow changed, at once and as a digest: the kind `following`, off \
             until they turn it on",
        ),
    ),
    (
        "crates/talk/src/invited.rs",
        1,
        Theirs("somebody added or invited its owner to a channel, or answered their invitation"),
    ),
    (
        "crates/talk/src/decided.rs",
        1,
        Theirs("somebody answered a question of a message its owner asked, was asked or spoke on"),
    ),
    (
        "crates/studio/src/board/decided.rs",
        1,
        Theirs("somebody answered a question of a card its owner made (the kind `decided`)"),
    ),
    (
        "crates/topics/src/decided.rs",
        1,
        Theirs("somebody answered a question of a page its owner is told of"),
    ),
    (
        "crates/told/src/goes.rs",
        1,
        Theirs(
            "a run waits on its owner's word to go on: asked of them by name, by the blueprint that waits",
        ),
    ),
    (
        "crates/told/src/taken.rs",
        1,
        Theirs("an agent asks its owner's leave to take a blueprint they applied"),
    ),
    (
        "crates/told/src/asks.rs",
        2,
        Theirs(
            "somebody asks its owner to approve a change of a record, and whoever asked is told what came of it",
        ),
    ),
    (
        "crates/agents/src/given.rs",
        1,
        Theirs("somebody gave a card to an external agent: an agent's line, which waits on it"),
    ),
    (
        "crates/agents/src/seated.rs",
        2,
        Theirs(
            "an external agent is asked to sit in a seat, and reminded that its answer is still waited for: an \
             agent's lines, which wait on it, and no person's",
        ),
    ),
    (
        "crates/agents/src/external.rs",
        1,
        Theirs("a message an external agent hears as one named would: an agent's line"),
    ),
];

fn top() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Every file of Rust under `dir`.
fn files(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            files(&path, found);
        } else if path.extension().is_some_and(|ends| ends == "rs") {
            found.push(path);
        }
    }
}

/// A path as [`TELLS`] says it, the same on every system.
fn as_listed(path: &Path) -> String {
    let within = path.strip_prefix(top()).unwrap();
    within.components().map(|part| part.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/")
}

fn comment(line: &str) -> bool {
    let line = line.trim_start();
    line.starts_with("//") || line.starts_with("/*")
}

/// Count constructors even where the opening brace is on the next line.
fn written(text: &str) -> usize {
    ["Telling", "Tell"]
        .iter()
        .flat_map(|what| text.match_indices(what))
        .filter(|(at, name)| {
            if !text[*at + name.len()..].trim_start().starts_with('{') {
                return false;
            }
            let before = &text[..*at];
            let word = before.chars().next_back().is_some_and(|c| c.is_alphanumeric() || c == '_');
            let declared = ["struct", "impl", "->"].iter().any(|said| before.trim_end().ends_with(said));
            !word && !declared && !before.ends_with("Step::")
        })
        .count()
}

/// Every file that puts a line in a box, by its path, with how many places do and its text.
fn found() -> BTreeMap<String, (usize, String)> {
    let mut rust = Vec::new();
    for member in std::fs::read_dir(top().join("crates")).unwrap().flatten() {
        let src = member.path().join("src");
        if src.is_dir() {
            files(&src, &mut rust);
        }
    }
    let mut found = BTreeMap::new();
    for path in rust {
        let text = std::fs::read_to_string(&path).unwrap();
        if !text.contains("Tell") {
            continue;
        }
        let text = text.lines().filter(|line| !comment(line)).collect::<Vec<_>>().join("\n");
        let count = written(&text);
        if count > 0 {
            found.insert(as_listed(&path), (count, text));
        }
    }
    found
}

/// The kind each line handed to `Conducting::tell_owner` says, in every file that hands it one.
fn owners_kinds() -> BTreeSet<String> {
    let mut rust = Vec::new();
    files(&top().join("crates/conducting/src"), &mut rust);
    let mut kinds = BTreeSet::new();
    for path in rust {
        let text = std::fs::read_to_string(&path).unwrap();
        let calls = text.matches(".tell_owner(").count();
        let lines: Vec<&str> = text
            .match_indices("Line {")
            .filter(|(at, _)| calls > 0 && !text[..*at].ends_with("struct "))
            .map(|(at, _)| &text[at..])
            .collect();
        assert_eq!(calls, lines.len(), "{}: each line told to the owner is written out", as_listed(&path));
        for line in lines {
            let kind = line.split_once("kind: \"").and_then(|(_, kind)| kind.split_once('"'));
            kinds.insert(kind.unwrap_or_else(|| panic!("{} says no kind", as_listed(&path))).0.to_string());
        }
    }
    kinds
}

#[test]
fn every_line_the_factory_tells_by_itself_is_of_a_kind_of_notice_that_can_be_turned_off() {
    let found = found();
    let listed: BTreeMap<&str, (usize, &Switch)> =
        TELLS.iter().map(|(path, count, switch)| (*path, (*count, switch))).collect();
    assert_eq!(listed.len(), TELLS.len(), "a file is listed twice in TELLS: list each once");
    let shipped: BTreeSet<String> = talk::notices::shipped().into_iter().map(|kind| kind.kind).collect();
    let mut wrong = Vec::new();
    for (path, (count, _)) in &found {
        match listed.get(path.as_str()) {
            None => wrong.push(format!(
                "{path} puts a line in an inbox at {count} place(s) and is not listed: where the daemon tells it \
                 by itself, give the telling its kind of notice (`Telling::kind`, a kind of \
                 `talk::notices::shipped`) so that it can be turned off, and list the file in TELLS with that \
                 kind; where it is somebody's own word, list it with whose"
            )),
            Some((listed, _)) if listed != count => wrong.push(format!(
                "{path} puts a line in an inbox at {count} place(s), and TELLS says {listed}: read what changed, \
                 say what switches the new line, and make the count {count}"
            )),
            Some(_) => {}
        }
    }
    let mut told = BTreeSet::new();
    for (path, (_, switch)) in &listed {
        let Some((_, text)) = found.get(*path) else {
            wrong.push(format!(
                "{path} is listed in TELLS and puts no line in an inbox any more: take it off"
            ));
            continue;
        };
        match switch {
            Kinds(kinds) => {
                for kind in *kinds {
                    told.insert(*kind);
                    if !shipped.contains(*kind) {
                        wrong.push(format!(
                            "{path} is listed with `{kind}`, which is no kind of notice that ships: nobody can \
                             turn it off"
                        ));
                    }
                }
                // Check the field of each telling in order. A kind mentioned elsewhere in
                // the file (or used twice in place of another) does not switch that line.
                let fields: Vec<_> = text
                    .split("Telling {")
                    .skip(1)
                    .map(|body| {
                        body.split("};")
                            .next()
                            .unwrap()
                            .lines()
                            .find_map(|line| line.trim().strip_prefix("kind: "))
                    })
                    .collect();
                let mut expected: Vec<_> = kinds.iter().map(|kind| format!("\"{kind}\".into(),")).collect();
                if *path == OWNERS {
                    // The one place the conductors tell the owner: each line handed to it says its kind.
                    assert_eq!(owners_kinds(), kinds.iter().map(|kind| kind.to_string()).collect(), "{path}");
                    expected = vec!["line.kind.into(),".into()];
                }
                if kinds.is_empty() || !fields.iter().copied().eq(expected.iter().map(|s| Some(s.as_str()))) {
                    wrong.push(format!(
                        "{path} must name each notice kind on its telling: expected {expected:?}, found {fields:?}"
                    ));
                }
            }
            Theirs(whose) if whose.trim().is_empty() => {
                wrong.push(format!("{path} is listed with no reason: say whose word its lines are"));
            }
            Theirs(_) => {}
        }
    }
    // Each kind with no event that is the daemon's own is told somewhere: one nothing tells is a switch of nothing.
    for own in talk::notices::OWN.iter().filter(|own| !told.contains(**own)) {
        wrong.push(format!(
            "`{own}` ships as a line the factory tells by itself, and no file of TELLS tells it"
        ));
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
