//! A text that ships under a version is the text that version was
//! written down with.
//!
//! A blueprint a package brings (`extensions/*/blueprints/`, and a
//! package among the examples, `examples/tracker/`) is kept by the
//! factory that installed the package, by its name and the version its
//! meta says: an instance begun on it goes on asking that text after the
//! package is updated. A version is one text, so an update that brings
//! another text under a version kept is refused (`modules::brought`),
//! and the package cannot be updated there at all. An example built into
//! the program (`setup::examples::OFFERED`) is loaded as the factory's
//! own and kept the same way (`modules::kept`). Every test had passed
//! when a release changed the words of nine such texts and left their
//! versions as they were: each test installs its packages new, and
//! installed new, any text under any version is taken.
//!
//! So what each such text comes to is written down: its name, its
//! version, and the hash of its text with the words files it reads. A
//! package's are in its own folder (`texts.txt` beside its manifest),
//! since nothing outside it names a package; an example's built into the
//! program in `contract/texts.txt`. A text that ships under a version
//! written down with another fails here. A version not written down yet
//! is written by
//!
//!   WRITE_TEXTS=1 cargo test -p api the_texts
//!
//! and committed with the text. A line is never changed that way, and
//! stays when its version no longer ships: a factory that brought it
//! keeps it.
//!
//! Not held here, and why:
//!
//! - A text whose meta says no version: its version is its text's hash,
//!   so another text is another version by itself.
//! - The blueprints that ship in `behaviours/std/`. Nothing keeps their
//!   texts by version: they are the program's own, found by name in the
//!   program that runs (`modules::shipped`), and an instance of one keeps
//!   only `behaviour:<name>@<version>`, whose text is whatever the
//!   program running it ships, as an instance of one written in Rust is
//!   answered by the program's code. A version of one is a meaning, as a
//!   Rust one's is: a change of meaning is a new version, the one before
//!   kept found while instances may be on it (`behaviours::WAS`), and a
//!   change of words that does what it did is the same version.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Where the versions of what ships outside a package are written down.
const KEPT: &str = "contract/texts.txt";
/// Where a package's are, in its folder.
const PACKAGE_KEPT: &str = "texts.txt";

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A text kept by its version: what it is called, its version, where it
/// is, what it comes to, and the file it is written down in.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Shipped {
    name: String,
    version: String,
    from: String,
    mark: String,
    kept_in: String,
}

/// What `text`, with the words files `words` it reads, comes to: what a
/// factory holds a version to.
fn mark(text: &str, words: &BTreeMap<String, String>) -> String {
    let mut whole = text.as_bytes().to_vec();
    for (file, said) in words {
        for part in [b"\0".as_slice(), file.as_bytes(), b"\0", said.as_bytes()] {
            whole.extend_from_slice(part);
        }
    }
    modules::hash(&whole)[..16].to_string()
}

/// `text` as it loads, unless its version is its hash: what it is
/// called, its version and the words files its meta names.
fn read(
    text: &str,
    from: &str,
    inspect: &mut impl FnMut(&behaviour::Meta),
) -> Option<(String, String, Vec<String>)> {
    let loaded = modules::script(text, modules::script::FUEL)
        .unwrap_or_else(|why| panic!("{from} does not load: {why}"));
    let meta = loaded.meta();
    inspect(meta);
    (meta.version != modules::hash(text.as_bytes())[..16])
        .then(|| (meta.name.clone(), meta.version.clone(), meta.words.clone()))
}

/// The folders of the repository that are packages.
fn packages() -> Vec<PathBuf> {
    let mut found = Vec::new();
    for top in ["extensions", "examples"] {
        for entry in std::fs::read_dir(repo().join(top)).unwrap().flatten() {
            if entry.path().join(agents::MANIFEST).is_file() {
                found.push(entry.path());
            }
        }
    }
    found.sort();
    found
}

/// Every text that ships and is kept by the version its meta says.
pub(super) fn shipped(mut inspect: impl FnMut(&behaviour::Meta)) -> Vec<Shipped> {
    let mut all = Vec::new();
    for folder in packages() {
        let within = folder.strip_prefix(repo()).unwrap_or(&folder).to_string_lossy().replace('\\', "/");
        let within = within.trim_start_matches("../../").to_string();
        let manifest = std::fs::read_to_string(folder.join(agents::MANIFEST)).unwrap();
        let read_in = extensions::brought::beside(&folder);
        let package = agents::Extension::load_package(&manifest, &read_in)
            .unwrap_or_else(|problems| panic!("{within} does not check: {}", problems.join("; ")));
        let words = agents::brought::words_of(&package.files);
        for (name, text) in &package.behaviours {
            let from = format!("{within}: {name}");
            let Some((called, version, reads)) = read(text, &from, &mut inspect) else { continue };
            assert_eq!(&called, name, "{from} calls itself `{called}`");
            let read: BTreeMap<String, String> =
                reads.iter().filter_map(|file| Some((file.clone(), words.get(file)?.clone()))).collect();
            let kept_in = format!("{within}/{PACKAGE_KEPT}");
            all.push(Shipped { name: called, version, from, mark: mark(text, &read), kept_in });
        }
    }
    for example in api::examples::OFFERED {
        for (file, text) in example.files {
            let from = format!("examples/{}/{file}", example.name);
            if let Some((name, version, _)) = read(text, &from, &mut inspect) {
                let (mark, kept_in) = (mark(text, &BTreeMap::new()), KEPT.to_string());
                all.push(Shipped { name, version, from, mark, kept_in });
            }
        }
    }
    all
}

/// A version's place among a name's: numbers by their value.
fn order(version: &str) -> (usize, String) {
    (version.len(), version.to_string())
}

/// What a version's text came to, and the file that says so.
#[derive(Clone, Debug, PartialEq)]
struct Line {
    mark: String,
    file: String,
}

/// What is written down: what each version of each name came to.
type Kept = BTreeMap<(String, (usize, String)), Line>;

/// Adds what `written`, the text of `file`, writes down to `kept`.
fn kept(file: &str, written: &str, kept: &mut Kept) {
    for line in written.lines().filter(|line| !line.starts_with('#') && !line.trim().is_empty()) {
        let said: Vec<&str> = line.split(' ').collect();
        assert_eq!(said.len(), 3, "`{file}` says a name, a version and what its text comes to: {line}");
        let at = (said[0].to_string(), order(said[1]));
        let was = kept.insert(at, Line { mark: said[2].to_string(), file: file.to_string() });
        assert!(was.is_none(), "`{file}` says a version written down already: {line}");
    }
}

/// What every file that holds what `shipped` is held to writes down.
fn read_kept(shipped: &[Shipped]) -> Kept {
    let mut files: Vec<&str> = shipped.iter().map(|one| one.kept_in.as_str()).collect();
    files.push(KEPT);
    files.sort();
    files.dedup();
    let mut all = Kept::new();
    for file in files {
        kept(file, &std::fs::read_to_string(repo().join(file)).unwrap_or_default(), &mut all);
    }
    all
}

const HEAD: &str = "\
# Blueprints that ship and are kept by the version their meta says: here
# a package's, in its folder, or in contract/texts.txt an example's built
# into the program that says a version. Each line is a name, a version,
# and what the text comes to with the words files it reads.
# A factory keeps a version it was given as one text, and refuses
# another under it, so a version here stays this text.
# Written by a test, never by hand. After giving a text a new version:
#   WRITE_TEXTS=1 cargo test -p api the_texts
# writes its line. Commit it with the text. A line is never changed,
# and stays when its version no longer ships.
";

/// Writes each file of `kept`, and `contract/texts.txt` whatever it has.
fn write(kept: &Kept) {
    let mut files = BTreeMap::from([(KEPT.to_string(), format!("{HEAD}\n"))]);
    for ((name, (_, version)), Line { mark, file }) in kept {
        let written = files.entry(file.clone()).or_insert_with(|| format!("{HEAD}\n"));
        written.push_str(&format!("{name} {version} {mark}\n"));
    }
    for (file, written) in files {
        std::fs::write(repo().join(&file), written).unwrap_or_else(|why| panic!("{file} not written: {why}"));
    }
}

/// What is wrong between the texts that ship and what they are held to.
#[derive(Debug, Default)]
struct Found {
    /// A text under a version written down with another, each a sentence.
    changed: Vec<String>,
    /// A version not written down yet, each a sentence.
    owed: Vec<String>,
    /// What is written down once those are.
    written: Kept,
}

/// The next version of `name` as `kept` has them, where its versions are
/// numbers.
fn next(name: &str, kept: &Kept) -> Option<u64> {
    let numbers = kept
        .iter()
        .filter(|((of, _), _)| of == name)
        .filter_map(|((_, (_, version)), _)| version.parse::<u64>().ok());
    numbers.max().map(|last| last + 1)
}

fn held(shipped: &[Shipped], kept: &Kept) -> Found {
    let mut found = Found { written: kept.clone(), ..Found::default() };
    let mut here = BTreeMap::<(String, String), &Shipped>::new();
    for one in shipped {
        if let Some(other) = here.insert((one.name.clone(), one.version.clone()), one)
            && other.mark != one.mark
        {
            found.changed.push(format!(
                "`{}` ships at version {} as two texts ({} and {}): a version is one text",
                one.name, one.version, other.from, one.from
            ));
        }
        let at = (one.name.clone(), order(&one.version));
        match kept.get(&at) {
            Some(was) if was.mark != one.mark => {
                let give =
                    next(&one.name, kept).map(|next| format!(" (`version: \"{next}\"`)")).unwrap_or_default();
                found.changed.push(format!(
                    "`{}` ({}) ships at version {} as another text than the one that version was written down \
                     with. A factory that was given version {} keeps that text, and refuses a package or an \
                     example that brings another under it, so it cannot be updated there. Give the new text the \
                     next version in its meta{give}",
                    one.name, one.from, one.version, one.version
                ));
            }
            Some(_) => {}
            None if found.written.contains_key(&at) => {}
            None => {
                found.owed.push(format!(
                    "`{}` ({}) at version {} is written down nowhere",
                    one.name, one.from, one.version
                ));
                found.written.insert(at, Line { mark: one.mark.clone(), file: one.kept_in.clone() });
            }
        }
    }
    found
}

/// The gate.
#[test]
fn the_texts_that_ship_under_a_version_are_the_texts_that_version_was_written_down_with() {
    let shipped = shipped(|_| {});
    assert!(
        shipped.len() >= 9,
        "only {} texts that say a version were found: is this still where they are?",
        shipped.len()
    );
    let found = held(&shipped, &read_kept(&shipped));
    assert!(
        found.changed.is_empty(),
        "{}.\nA version is one text: give each its next version, and write its line:\n  WRITE_TEXTS=1 cargo \
         test -p api the_texts",
        found.changed.join(".\n")
    );
    if std::env::var_os("WRITE_TEXTS").is_some() {
        write(&found.written);
        return;
    }
    assert!(
        found.owed.is_empty(),
        "{}.\nWrite down what each version's text comes to (a package's `{PACKAGE_KEPT}`, or `{KEPT}`), and \
         commit it with the text:\n  WRITE_TEXTS=1 cargo test -p api the_texts",
        found.owed.join(".\n")
    );
}

#[test]
fn a_text_changed_under_its_version_is_refused_with_its_next_version_and_only_a_new_version_is_owed() {
    let one = |name: &str, version: &str, mark: &str| Shipped {
        name: name.to_string(),
        version: version.to_string(),
        from: format!("{name}.js"),
        mark: mark.to_string(),
        kept_in: "made/texts.txt".to_string(),
    };
    let mut kept_here = Kept::new();
    let written = "# a head\n\nmade/same 1 aaaa\nmade/words 9 bbbb\nmade/words 10 cccc\nmade/gone 1 dddd\n";
    kept("made/texts.txt", written, &mut kept_here);
    let kept = kept_here;
    let shipped = [
        one("made/same", "1", "aaaa"),
        one("made/words", "10", "eeee"),
        one("made/new", "1", "ffff"),
        one("made/twice", "2", "gggg"),
        one("made/twice", "2", "hhhh"),
    ];
    let found = held(&shipped, &kept);

    assert_eq!(found.changed.len(), 2, "{:?}", found.changed);
    assert!(
        found.changed[0].starts_with("`made/words` (made/words.js) ships at version 10 as another text"),
        "{:?}",
        found.changed
    );
    assert!(
        found.changed[0].ends_with("next version in its meta (`version: \"11\"`)"),
        "{:?}",
        found.changed
    );
    assert!(found.changed[1].contains("`made/twice` ships at version 2 as two texts"), "{:?}", found.changed);
    assert_eq!(
        found.owed,
        [
            "`made/new` (made/new.js) at version 1 is written down nowhere",
            "`made/twice` (made/twice.js) at version 2 is written down nowhere"
        ]
    );
    // A version no longer shipped stays written down, and one owed is added.
    assert_eq!(found.written.len(), 6);
    assert_eq!(found.written[&("made/gone".to_string(), order("1"))].mark, "dddd");
    assert_eq!(found.written[&("made/new".to_string(), order("1"))].file, "made/texts.txt");
    // Ten comes after nine.
    let words: Vec<&str> =
        found.written.keys().filter(|(name, _)| name == "made/words").map(|(_, (_, v))| v.as_str()).collect();
    assert_eq!(words, ["9", "10"]);
}
