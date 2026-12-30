//! Every place in the command line's sources that writes a file on this
//! machine. An agent held to its commands starts this program unasked, so a
//! file it writes at the agent's word goes by way of `commanded::written`,
//! which asks where that may be (`allowedrun.rs` plays it). Each place that
//! writes is there, or is said here to be free of it and why; and so is each
//! command that goes that way. One in neither list fails.

use std::collections::BTreeSet;
use std::path::Path;

/// The one place that writes for whoever calls: a function of `commanded`.
const WRITTEN: &str = "commanded/src/written.rs";

/// The commands that write a file where whoever calls them says, by the
/// function that asks.
const THROUGH: &[(&str, &str)] = &[
    ("cli/src/attached.rs", "attachment"),
    ("commanded/src/seldom.rs", "preview"),
    ("commanded/src/designed.rs", "version"),
    ("commanded/src/designed.rs", "publish"),
    ("commanded/src/telemetried.rs", "captured"),
];

/// The functions that write a file and ask nobody, and why each may.
const FREE: &[(&str, &str, &str)] = &[
    (WRITTEN, "begins", "it is the place that is asked"),
    ("cli/src/installed.rs", "copy_tree", "`install`, which takes `full`"),
    ("cli/src/installed.rs", "copy_whole", "`install`, which takes `full`"),
    ("cli/src/installed.rs", "place", "`install`, which takes `full`"),
    ("cli/src/installed.rs", "publish", "`install`, which takes `full`"),
    ("cli/src/installed.rs", "run", "`install`, which takes `full`"),
    ("cli/src/installed.rs", "running_in", "`install`, which takes `full`"),
    ("cli/src/unpack.rs", "put", "`install`, which takes `full`"),
    ("cli/src/checked.rs", "copy", "`install`, which takes `full`"),
    ("cli/src/docs.rs", "docs", "`docs export`, which takes `full`"),
    ("cli/src/issuers.rs", "local", "`issuer keypair`, which takes `full`"),
    ("cli/src/pairing.rs", "save", "`agent join --app`, which takes `full`"),
    ("cli/src/pairing.rs", "local", "`agent join --app`, which takes `full`"),
    (
        "commanded/src/joined.rs",
        "keep",
        "`agent join`: a credential, at a place that is not the caller's to say but by where its settings are \
         (card 1967)",
    ),
    ("commanded/src/client.rs", "write_session", "`login` and `register`: the session, the same (card 1967)"),
    ("commanded/src/client.rs", "save_session", "`login` and `register`: the session, the same (card 1967)"),
];

/// What a line that writes a file, or puts one in place, has in it.
const WRITES: &[&str] = &[
    "fs::write(",
    "File::create",
    "OpenOptions::new",
    "File::options",
    "fs::copy(",
    "fs::rename(",
    "fs::hard_link(",
    "create_dir",
    "owned::write(",
    "write_private(",
    "put_in(",
];

/// The functions of `source` that have one of `marks` on a line of theirs, by the last `fn` before it.
fn functions_with(source: &str, marks: &[&str]) -> BTreeSet<String> {
    let mut function = String::from("(no function)");
    let mut found = BTreeSet::new();
    for line in source.lines() {
        let code = line.split("//").next().unwrap_or_default();
        if let Some((before, after)) = code.split_once("fn ")
            && before
                .split_whitespace()
                .all(|word| word.starts_with("pub") || word == "async" || word == "const")
        {
            function = after.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
        }
        if marks.iter().any(|mark| code.contains(mark)) {
            found.insert(function.clone());
        }
    }
    found
}

/// Each function of the two crates that has one of `marks`, with its file.
fn everywhere(marks: &[&str]) -> BTreeSet<(String, String)> {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut found = BTreeSet::new();
    let mut folders = vec![crates.join("cli/src"), crates.join("commanded/src")];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|kind| kind == "rs") {
                let file = path.strip_prefix(crates).unwrap().to_string_lossy().replace('\\', "/");
                let source = std::fs::read_to_string(&path).unwrap();
                found.extend(functions_with(&source, marks).into_iter().map(|one| (file.clone(), one)));
            }
        }
    }
    found
}

fn listed<'a>(list: impl Iterator<Item = (&'a str, &'a str)>) -> BTreeSet<(String, String)> {
    list.map(|(file, function)| (file.to_string(), function.to_string())).collect()
}

#[test]
fn every_command_that_writes_a_file_asks_where_it_may_or_is_said_to_be_free_and_why() {
    assert_eq!(
        everywhere(WRITES),
        listed(FREE.iter().map(|(file, function, _)| (*file, *function))),
        "a command writes a file, or no longer does. Where whoever calls it says where, it goes by way of \
         `commanded::written`, so that an agent held to its commands writes in its work alone; anything else is said \
         in `FREE` here, with why"
    );
    assert_eq!(
        everywhere(&["written::file(", "written::folder("]),
        listed(THROUGH.iter().copied()),
        "a command goes by way of `commanded::written`, or no longer does: say so in `THROUGH` here, and play it in \
         `allowedrun.rs`"
    );
}

#[test]
fn a_command_that_writes_a_file_and_is_in_neither_list_is_found() {
    let made_up = "\
/// Uses `std::fs::write(` and does not.
pub async fn harmless(client: &Client) { show(client); } // fs::write(

pub(crate) async fn planted(out: &str) -> Result<(), String> {
    let bytes = asked().await?;
    std::fs::write(out, bytes).map_err(|err| err.to_string())
}

fn opened(out: &str) {
    let file = std::fs::OpenOptions::new().append(true).open(out);
}

fn made(out: &str) {
    let file = File::create(out);
}
";
    let found = functions_with(made_up, WRITES);
    assert_eq!(found, ["made", "opened", "planted"].map(String::from).into());
}
