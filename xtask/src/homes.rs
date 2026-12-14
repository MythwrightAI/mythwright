//! Where a path into somebody's home folder or a machine's scratch folder is
//! written in a file, read as bytes so that a database or a built file is read
//! as surely as source.
//!
//! The repository is public, and a path like that says whose machine a file
//! was made on and how it is laid out (a fixture once held the folder it was
//! made in, three times over). A path into a home folder is refused unless the
//! name in it stands for anybody (`PLACEHOLDERS`), or a file kept as it was
//! built says it (`KEPT_AS_BUILT`). The `homes` gate reads every tracked file
//! with this, after holding it to `CANARIES`, so that a pattern edited wrongly
//! fails before it lets anything through.

/// Names that stand for anybody in a home folder's path: what an example or a
/// test writes for a person. Compared without case, and a name that begins
/// with one and a space is one of them followed by words.
pub const PLACEHOLDERS: &[&str] = &["a", "ada", "me", "you", "somebody", "someone", "some one"];

/// A file kept byte for byte as another project built it, and the one name
/// of a home folder its paths may say, with why.
pub const KEPT_AS_BUILT: &[(&str, &str, &str)] = &[(
    "crates/modules/engine/javy-plugin-9.1.0.wasm",
    "runner",
    "the JavaScript engine as its project's release ships it, built on a hosted machine whose home is the \
     runner's; its panics name where the libraries were built",
)];

/// What the gate is held to before it reads anything: each text, written with
/// `|` for `/` and `!` for `\` so that this file says none of them, and
/// whether it is to be caught. One with a zero byte is read as a binary file.
pub const CANARIES: &[(&str, bool)] = &[
    ("|home|jane|notes.txt", true),
    ("file:|||home|jane|shop.git", true),
    ("\"|home|jane\"", true),
    ("|home|jane doe|x", true),
    ("|home|adam|x", true),
    ("|home|youth|x", true),
    ("|var|home|jane|x", true),
    ("|Users|jane|Desktop", true),
    ("|mnt|c|Users|jane|x", true),
    ("|mnt|d|USERS|jane", true),
    ("C:!Users!jane!x", true),
    ("c:!!users!!jane!!x", true),
    ("D:|Users|jane", true),
    ("|root|.cargo|x", true),
    ("|tmp|agent-1000|s|x", true),
    ("|tmp|build-7|x", true),
    ("|tmp|report-final|x", false),
    ("|tmp|run-1000", false),
    ("|var|folders|xy|T|x", true),
    ("|private|var|folders|xy", true),
    // In a database a row's length is the byte before its text, which may be a letter.
    ("\u{0}\u{1}S|home|jane|x", true),
    ("slots|builder|home|.gitconfig", false),
    ("frames|home|x", false),
    ("|api|users|7", false),
    ("contains(\"|home|\")", false),
    ("|home|ada|.cache", false),
    ("|home|you", false),
    ("C:!Users!you!x", false),
    ("c:!!users!!YOU!!x", false),
    ("|home|some one|a $folder", false),
    ("|home|…|run.log", false),
    ("|home|$USER|x", false),
    ("|tmp|outside", false),
    ("target|tmp|simulation", false),
    ("|mnt|c|Windows|System32", false),
];

/// A canary as it is meant, with its slashes back.
pub fn canary(text: &str) -> String {
    text.replace('|', "/").replace('!', "\\")
}

/// One path found: where it begins, on which line (counted from one), and as
/// much of it as says whose it is.
#[derive(Debug, PartialEq, Eq)]
pub struct Found {
    pub at: usize,
    pub line: usize,
    pub path: String,
}

/// What may come before a path for it to begin there: anything but a letter,
/// a digit or what a folder's name is made of. A `/` may, as in `file:///`.
fn begins_after(byte: u8) -> bool {
    !(byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-' | b'~' | b'$' | b'%'))
}

/// What ends a folder's name in a path as written in a file. A space does not:
/// a home folder may be called by two words.
fn ends_a_name(byte: u8) -> bool {
    byte < 0x20
        || matches!(
            byte,
            b'/' | b'\\'
                | b'"'
                | b'\''
                | b'`'
                | b'<'
                | b'>'
                | b'('
                | b')'
                | b'['
                | b']'
                | b'{'
                | b'}'
                | b','
                | b';'
                | b':'
                | b'|'
                | b'*'
                | b'?'
                | 0x7f
        )
}

/// Whether `bytes` at `at` begin with `word`, with or without case.
fn says(bytes: &[u8], at: usize, word: &str, any_case: bool) -> bool {
    let Some(there) = bytes.get(at..at + word.len()) else { return false };
    if any_case { there.eq_ignore_ascii_case(word.as_bytes()) } else { there == word.as_bytes() }
}

/// Past the slashes, either way, from `at`; `None` where there is none.
fn past_slashes(bytes: &[u8], mut at: usize) -> Option<usize> {
    let from = at;
    while bytes.get(at).is_some_and(|byte| matches!(byte, b'/' | b'\\')) {
        at += 1;
    }
    (at > from).then_some(at)
}

/// The folder's name that begins at `at`, and where it ends.
fn name_at(bytes: &[u8], at: usize) -> (String, usize) {
    let mut end = at;
    while bytes.get(end).is_some_and(|byte| !ends_a_name(*byte)) {
        end += 1;
    }
    (String::from_utf8_lossy(&bytes[at..end]).trim().to_string(), end)
}

/// Whether a home folder's name stands for anybody rather than somebody.
fn anybody(name: &str) -> bool {
    let lower = name.to_lowercase();
    lower.is_empty()
        || lower.starts_with('$')
        || lower.starts_with('%')
        || lower.chars().all(|ch| ch == '.' || ch == '…')
        || PLACEHOLDERS.iter().any(|one| lower == *one || lower.starts_with(&format!("{one} ")))
}

/// Where the name of a home folder begins, if a path into one begins at `at`.
fn home_at(bytes: &[u8], at: usize) -> Option<usize> {
    for root in ["/home/", "/var/home/", "/usr/home/", "/export/home/", "/Users/"] {
        if says(bytes, at, root, false) {
            return Some(at + root.len());
        }
    }
    // A Windows drive's users as a Linux beside it mounts them (`/mnt/c/Users/`), in any case.
    if says(bytes, at, "/mnt/", false)
        && bytes.get(at + 5).is_some_and(u8::is_ascii_alphabetic)
        && bytes.get(at + 6) == Some(&b'/')
        && says(bytes, at + 7, "users/", true)
    {
        return Some(at + 13);
    }
    // A Windows drive's users (`C:\Users\`), either slash, doubled as a string writes it, in any case.
    if bytes[at].is_ascii_alphabetic() && bytes.get(at + 1) == Some(&b':') {
        let users = past_slashes(bytes, at + 2)?;
        if says(bytes, users, "users", true) {
            return past_slashes(bytes, users + 5);
        }
    }
    None
}

/// Where a path into somebody's home folder or a scratch folder begins at
/// `at`, and where what says whose it is ends; `None` where none does or its
/// name stands for anybody (or `allowed`, a name a file kept as built may say).
/// In a `binary` file it may begin after anything.
fn found_at(bytes: &[u8], at: usize, allowed: Option<&str>, binary: bool) -> Option<usize> {
    if !binary && at > 0 && !begins_after(bytes[at - 1]) {
        return None;
    }
    if let Some(name) = home_at(bytes, at) {
        let (name, end) = name_at(bytes, name);
        let kept = allowed.is_some_and(|allowed| name == allowed);
        return (!anybody(&name) && !kept).then_some(end);
    }
    // The superuser's home has one owner and no name to stand for anybody.
    if says(bytes, at, "/root/", false) && bytes.get(at + 6).is_some_and(|byte| !ends_a_name(*byte)) {
        return Some(name_at(bytes, at + 6).1);
    }
    // A scratch folder made for one person by their number (`/tmp/<program>-<uid>/`, as an agent's program makes
    // one), and a Mac's own for each person. As with the superuser's, a name must follow: the folder alone says nobody's.
    if says(bytes, at, "/tmp/", false) {
        let (name, end) = name_at(bytes, at + 5);
        let numbered = name.rsplit_once('-').is_some_and(|(program, uid)| {
            !program.is_empty() && !uid.is_empty() && uid.bytes().all(|byte| byte.is_ascii_digit())
        });
        return (numbered && bytes.get(end) == Some(&b'/')).then_some(end);
    }
    for scratch in ["/var/folders/", "/private/var/folders/"] {
        if says(bytes, at, scratch, false)
            && bytes.get(at + scratch.len()).is_some_and(|byte| !ends_a_name(*byte))
        {
            return Some(name_at(bytes, at + scratch.len()).1);
        }
    }
    None
}

/// Every path into somebody's home folder or a scratch folder in `bytes`.
/// `file` is where they are kept, from the top of the repository, for what a
/// file kept as built may say.
pub fn found(file: &str, bytes: &[u8]) -> Vec<Found> {
    // In a binary file what comes before a string is any byte (a database's row says its length in the byte
    // before), so a path begins wherever it is said there.
    let binary = bytes.contains(&0);
    let allowed = KEPT_AS_BUILT.iter().find(|(kept, _, _)| *kept == file).map(|(_, name, _)| *name);
    let mut all = Vec::new();
    let (mut line, mut counted) = (1, 0);
    let mut at = 0;
    while at < bytes.len() {
        let byte = bytes[at];
        let may = byte == b'/' || (byte.is_ascii_alphabetic() && bytes.get(at + 1) == Some(&b':'));
        if may && let Some(end) = found_at(bytes, at, allowed, binary) {
            line += bytes[counted..at].iter().filter(|byte| **byte == b'\n').count();
            counted = at;
            all.push(Found { at, line, path: String::from_utf8_lossy(&bytes[at..end]).into_owned() });
            at = end.max(at + 1);
            continue;
        }
        at += 1;
    }
    all
}

/// Each canary that is not caught or let through as it is meant to be, said.
pub fn canaries_missed() -> Vec<String> {
    CANARIES
        .iter()
        .filter_map(|(text, caught)| {
            let text = canary(text);
            let was = !found("", text.as_bytes()).is_empty();
            (was != *caught).then(|| match caught {
                true => format!("the pattern no longer catches `{text}`, which it must"),
                false => format!("the pattern now catches `{text}`, which it must let through"),
            })
        })
        .collect()
}
