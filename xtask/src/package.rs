//! What a package is: a folder someone unpacks and runs.
//!
//! A package holds everything the product needs and nothing has to be
//! built, installed or fetched to use it: the daemon under the command's
//! name, a client and its window under the product's name where one is
//! built beside the repository (the product ships none), the packages that
//! come with it, the licences, the notices of other people's libraries it
//! is built from (`notices.rs`), a line saying which revision it is, and a
//! page of its own on how to start it. A program in it is a copy like an
//! installed one (`crates/folders/src/place.rs`): it reads nothing from any
//! checkout, and what is built or edited afterwards never reaches it.
//!
//! There is one for each system the product is written for, and each is
//! that system's own: a `.tar.gz` for Linux and for macOS, a `.zip` for
//! Windows, whose programs end in `.exe`; and a page whose every command
//! and path is that system's. Only the one for Linux is of a system the
//! product is tested on, and each page says what has been run where.
//!
//! This half is what can be asked as a function: what a package is called
//! on a system, what its programs are called there and where cargo put
//! them, which of the client's files belong in one, what makes the one
//! file of it, and what its page is written from (the page's words are in
//! `readme.rs`). The making of one is in the program (`packing.rs`).

pub use crate::readme::readme;

/// The profile a package is built with: what is released, not what is
/// worked with.
pub const PROFILE: &str = "release";

/// A system there is a package for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum System {
    Linux,
    Macos,
    Windows,
}

impl System {
    /// The system a word names, as `std::env::consts::OS` and a package's
    /// own name say one.
    pub fn of(word: &str) -> Option<System> {
        match word {
            "linux" => Some(System::Linux),
            "macos" => Some(System::Macos),
            "windows" => Some(System::Windows),
            _ => None,
        }
    }

    /// The system in a package's name.
    pub fn word(self) -> &'static str {
        match self {
            System::Linux => "linux",
            System::Macos => "macos",
            System::Windows => "windows",
        }
    }

    /// The system as people write it.
    pub fn called(self) -> &'static str {
        match self {
            System::Linux => "Linux",
            System::Macos => "macOS",
            System::Windows => "Windows",
        }
    }

    /// What the file of a program called `name` is called on this system.
    pub fn program(self, name: &str) -> String {
        match self {
            System::Windows => format!("{name}.exe"),
            System::Linux | System::Macos => name.to_string(),
        }
    }

    /// How the one file of a package ends: what the system opens by
    /// itself. Windows opens a zip and nothing else.
    pub fn archive(self) -> &'static str {
        match self {
            System::Windows => ".zip",
            System::Linux | System::Macos => ".tar.gz",
        }
    }
}

/// The system a package is made on or for, by the word
/// `std::env::consts::OS` has for one, or that there is no package for it.
pub fn on(system: &str) -> Result<System, String> {
    System::of(system).ok_or_else(|| {
        format!(
            "a package is made on and for Linux, macOS and Windows, and this is {system}. On this machine `cargo xtask install` builds it and puts a copy where it is used"
        )
    })
}

/// What a package for a system and a kind of processor is called. A
/// pinned release's says its version; a nightly's says [`NIGHTLY`] there.
pub fn named(id: &str, version: &str, system: System, processor: &str) -> String {
    format!("{id}-{version}-{}-{processor}", system.word())
}

/// Whether a file or folder of where packages are put, by its name, is a package of this product (`id`) that says
/// another version than `said` (a version, or [`NIGHTLY`]) where [`named`] puts one, or its one file, or that file's
/// sum. What a release attaches is what that folder holds, and a build folder kept between runs once held the
/// nightly's packages beside a version's, which were attached with it (card 1306); a package of another product,
/// or anything else, is not.
pub fn of_another_making(id: &str, said: &str, entry: &str) -> bool {
    let Some(rest) = entry.strip_prefix(id).and_then(|rest| rest.strip_prefix('-')) else {
        return false;
    };
    let Some(at) = [System::Linux, System::Macos, System::Windows]
        .iter()
        .filter_map(|system| rest.find(&format!("-{}-", system.word())))
        .min()
    else {
        return false;
    };
    let made = &rest[..at];
    made != said && (made == NIGHTLY || made.starts_with(|first: char| first.is_ascii_digit()))
}

/// What a nightly's package says in its name where a pinned release's
/// says its version: `sample-nightly-linux-x86_64`. The `nightly` release
/// is one release whose files are replaced each night, so they are
/// called the same every night, and a link to one leads to the latest;
/// which night and which commit it is, its version says inside it.
pub const NIGHTLY: &str = "nightly";

/// The day a nightly is of, as it is said to `--nightly` and written in
/// its version (`20261124`, the day in UTC), or why what was said is not
/// one. The workflow says one day to the packages of every system, so a
/// night's three are one version whichever finished after midnight.
pub fn nightly_day(said: &str) -> Result<&str, String> {
    let refused = || {
        format!(
            "`--nightly` is followed by the day the nightly is of, as YYYYMMDD in UTC (`20261124`), and `{said}` is not one"
        )
    };
    if said.len() != 8 || !said.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(refused());
    }
    let number = |from: usize, to: usize| said[from..to].parse::<u32>().unwrap_or(0);
    let (year, month, day) = (number(0, 4), number(4, 6), number(6, 8));
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return Err(refused()),
    };
    if year < 2000 || day == 0 || day > days {
        return Err(refused());
    }
    Ok(said)
}

/// What a nightly of `version` calls itself: the version, then that it is
/// a nightly of a day, then the commit it was built from, as semantic
/// versioning writes a pre-release and what a build was made of
/// (`0.1.0-nightly.20261124+abc1234`). It is no version of its own: the
/// program is still `version`, and the notes of releases have no heading
/// for a night (the daemon says this where it says its version, read
/// from what the package says of itself, `note`).
pub fn nightly_version(version: &str, day: &str, commit: &str) -> String {
    format!("{version}-nightly.{day}+{commit}")
}

/// The system and the kind of processor a target is, as cargo names
/// targets (`x86_64-pc-windows-gnu`, `aarch64-apple-darwin`): the processor
/// is the first part, and the system one of those after it.
pub fn target(triple: &str) -> Result<(System, String), String> {
    let mut parts = triple.split('-');
    let processor = parts.next().filter(|processor| !processor.is_empty());
    let system = parts.find_map(|part| match part {
        "linux" => Some(System::Linux),
        "darwin" => Some(System::Macos),
        "windows" => Some(System::Windows),
        _ => None,
    });
    match (processor, system) {
        (Some(processor), Some(system)) => Ok((system, processor.to_string())),
        _ => Err(format!(
            "`{triple}` does not say a system there is a package for: a target is written as cargo writes one, such as x86_64-pc-windows-gnu, aarch64-apple-darwin or x86_64-unknown-linux-gnu"
        )),
    }
}

/// Where cargo puts what it builds, from the top of the repository, with
/// `/` between the parts: a folder for the profile, inside one for the
/// target where a target was said. Cargo calls the profile `dev` and its
/// folder `debug`.
pub fn built_in(target: Option<&str>, profile: &str) -> String {
    let folder = if profile == "dev" { "debug" } else { profile };
    match target {
        Some(target) => format!("target/{target}/{folder}"),
        None => format!("target/{folder}"),
    }
}

/// What cargo is asked, to build the package `krate` as it is packaged:
/// `word` is `build`, or what stands in for it where another program does
/// the building for a system this is not (`zigbuild`).
pub fn build(word: &str, profile: &str, target: Option<&str>, krate: &str) -> Vec<String> {
    let mut asked: Vec<String> = [word, "--profile", profile, "-p", krate].map(str::to_string).to_vec();
    if let Some(target) = target {
        asked.extend(["--target".to_string(), target.to_string()]);
    }
    asked
}

/// Everything a `tar` that is not told to go into folders has to be named
/// to hold the folder `name` with `files` in it: the folder, and each
/// folder inside it before the first thing it holds, in the order the
/// files are given. That order is then the archive's, whatever order the
/// system would have listed them in.
pub fn listed(name: &str, files: &[String]) -> Vec<String> {
    let mut all = vec![name.to_string()];
    for file in files {
        let mut folder = name.to_string();
        let mut parts = file.split('/').peekable();
        while let Some(part) = parts.next() {
            folder = format!("{folder}/{part}");
            // A folder is named once; a file is whatever is last.
            if parts.peek().is_none() || !all.contains(&folder) {
                all.push(folder.clone());
            }
        }
    }
    all
}

/// What the `tar` of the system a package is made on is asked, to make
/// `archive` of the folder `name`, or why that system makes no such file.
///
/// What is asked for is one file that is the same whoever makes it: the
/// files are nobody's in particular (owner and group nought, and no
/// names), and in the same order every time. Linux's `tar` is GNU's and
/// sorts by name itself. macOS's is another program (bsdtar), which
/// cannot sort and says the owner otherwise: it is told not to go into
/// folders and is handed `list`, a file naming everything in the order
/// wanted (`listed`).
pub fn tar(made_on: System, archive: &str, name: &str, list: &str) -> Result<Vec<String>, String> {
    let asked: &[&str] = match made_on {
        System::Linux => &[
            "--create",
            "--gzip",
            "--owner=0",
            "--group=0",
            "--numeric-owner",
            "--sort=name",
            "--file",
            archive,
            name,
        ],
        System::Macos => &[
            "-c",
            "-z",
            "--uid",
            "0",
            "--gid",
            "0",
            "--numeric-owner",
            "--no-recursion",
            "-f",
            archive,
            "-T",
            list,
        ],
        System::Windows => {
            return Err(format!(
                "a package for {} or {} is not made on Windows: a program in one has to say that it can be run, and a file on Windows cannot say so. Make it on the system it is for; what is made here is the package for Windows",
                System::Linux.called(),
                System::Macos.called()
            ));
        }
    };
    Ok(asked.iter().map(|word| word.to_string()).collect())
}

/// The one line a package says of itself beside its programs, which the
/// daemon reads and says as it starts: for a nightly first its version
/// and that it is one (`0.1.0-nightly.20261124+abc1234, a nightly`), which
/// is what the daemon then says its version is (`place::version_in` of
/// `folders`, held to this line by a case of the API suite); then the
/// revision, and for a package built on another system than it is for,
/// that it is.
pub fn note(
    revision: Option<&str>,
    elsewhere: Option<(System, System)>,
    nightly: Option<&str>,
) -> Option<String> {
    let nightly = nightly.map(|version| format!("{version}, a nightly"));
    let elsewhere = elsewhere.map(|(on, system)| {
        format!("built on {} for {}, for trying and never a release", on.called(), system.called())
    });
    let said: Vec<String> =
        [nightly, revision.map(str::to_string), elsewhere].into_iter().flatten().collect();
    (!said.is_empty()).then(|| said.join(", "))
}

/// The version every crate here has: `version` under `[workspace.package]`
/// in the root manifest.
pub fn version(manifest: &str) -> Option<String> {
    let mut inside = false;
    for line in manifest.lines().map(str::trim) {
        if line.starts_with('[') {
            inside = line == "[workspace.package]";
        } else if inside && let Some(rest) = line.strip_prefix("version") {
            let value = rest.trim_start().strip_prefix('=')?.trim();
            return Some(value.trim_matches('"').to_string()).filter(|version| !version.is_empty());
        }
    }
    None
}

/// The build an entry page is of, as the client's build writes it there.
pub fn build_of(entry: &str) -> Option<&str> {
    let marker = "name=\"build\" content=\"";
    let rest = &entry[entry.find(marker)? + marker.len()..];
    Some(&rest[..rest.find('"')?])
}

/// Which of the client's files a package holds, of all that its build left.
///
/// The client's folder keeps the files of the builds before the last one,
/// for pages that are still open on one of them. Nobody has a package's client open
/// before it is unpacked, so a package takes the one build its entry page
/// is of: the files `builds.json` lists for it, and whatever is not a
/// build's at all (the entry page, what is under `lib/`). Neither that
/// list nor what the build says it was built from (`built-from.json`,
/// which a check of the client reads in the checkout) is for anybody who
/// unpacks it. Where the list cannot be read, it takes everything, which
/// is too much and never too little.
pub fn client_files(all: &[String], entry: &str, builds: Option<&str>) -> Vec<String> {
    let wanted = || -> Option<Vec<String>> {
        let build = build_of(entry)?;
        let builds = builds?;
        let listed = &builds[builds.find(&format!("\"id\":\"{build}\""))?..];
        let files = &listed[listed.find("\"files\":[")? + "\"files\":[".len()..];
        let files = &files[..files.find(']')?];
        Some(files.split(',').map(|file| file.trim().trim_matches('"').to_string()).collect())
    };
    let Some(wanted) = wanted() else { return all.to_vec() };
    all.iter()
        .filter(|file| {
            !["builds.json", "built-from.json"].contains(&file.as_str())
                && (!file.starts_with("assets/") || wanted.iter().any(|one| one == *file))
        })
        .cloned()
        .collect()
}

/// What a package's own page is written from.
pub struct About<'a> {
    /// The product's name as people read it.
    pub display: &'a str,
    /// The command people type.
    pub cli: &'a str,
    /// The product's name in folders, and the window's program.
    pub id: &'a str,
    pub version: &'a str,
    /// The system the package is for.
    pub system: System,
    pub processor: &'a str,
    /// What `install` would say of the checkout: `revision abc1234`.
    pub revision: Option<&'a str>,
    /// The system it was built on, and its C library where it says one.
    pub built_on: &'a str,
    /// The system it was built on, where that is another than it is for:
    /// such a package is for trying, and says so.
    pub elsewhere: Option<System>,
    /// Whether the window's program is in it, and on Linux what files it
    /// in a desktop's menu. The usual package has none (decision 0050).
    pub window: bool,
    /// Whether a client is in it, as the folder `ui`. The usual package
    /// has none.
    pub client: bool,
    /// Whether it is a nightly, built from the main line: then `version`
    /// is what a nightly calls itself (`nightly_version`).
    pub nightly: bool,
    /// Where the daemon answers unless told otherwise.
    pub address: &'a str,
}

/// What the notes of the first run are called in a package.
pub const NOTES: &str = "FIRST-RUN.md";

/// The page of the source those notes are, from the top of the repository:
/// the first hour in the client for a package that holds one, and for the
/// usual package, which holds none, the walk that is commands throughout.
pub fn walk(client: bool) -> &'static str {
    if client { "docs/first-run.md" } else { "docs/first-ten-minutes.md" }
}

/// What says on the first line of a guide that it is public, for the
/// pages the program writes out of itself.
const PUBLIC: &str = "<!-- public -->\n";

/// The notes of the first run as a package carries them: the source's own
/// text (`text`, the page `walk` names) under its own heading, with a head
/// that says what it is and how its commands are typed in this folder on
/// this system, and with the links to pages a package does not hold taken
/// out, their words left.
///
/// A package had its own page and nothing of the walk: what a project
/// starts with, a card taken by an agent, two ways compared were in the
/// repository alone, which somebody who downloaded a package has not got.
/// The text is not rewritten for a system: what it says of paths and of a
/// shell is said as the source says it, and the head says so where the
/// system is not the one it was written on.
pub fn notes(text: &str, about: &About) -> String {
    let About { display, cli, system, client, .. } = about;
    let command = match system {
        System::Linux | System::Macos => format!("./{cli}"),
        System::Windows => format!(".\\{}", System::Windows.program(cli)),
    };
    let elsewhere = match system {
        System::Linux => String::new(),
        System::Macos => " It was written on Linux, the system it is tested on.".to_string(),
        System::Windows => {
            " It was written on Linux, the system it is tested on: where it writes a path or a \
                            line of a shell, that is Linux's, and `README.md` beside this has this system's."
                .to_string()
        }
    };
    // What its head says of the file (that it is public, on a line of its
    // own or in the block of settings an older source has) is no part of
    // what is read.
    let text = text.strip_prefix(PUBLIC).unwrap_or(text);
    let text = text
        .strip_prefix("---\n")
        .and_then(|after| after.split_once("\n---\n"))
        .map_or(text, |(_, rest)| rest)
        .trim_start_matches('\n');
    let (heading, body) =
        text.strip_prefix("# ").and_then(|titled| titled.split_once('\n')).unwrap_or(("The first run", text));
    let page = walk(*client);
    // The walk that is commands throughout sends nobody to another page.
    let others = if *client {
        format!(
            "The other pages they name are in the source's `docs/` and\n\
             > not in this folder; `{command} help` lists the topics that say most of each."
        )
    } else {
        format!("`{command} help` lists the topics that say more.")
    };
    format!(
        "# {heading}\n\n> The notes of the first run from the source this package of {display} was built\n\
         > from (`{page}`), as they stand there. A command is written `{cli} ...`: in this\n\
         > folder that is `{command} ...`. {others}{elsewhere}\n\n{}",
        unlinked(body.trim_start_matches('\n'))
    )
}

/// A text with its links to other files taken out and their words left: a
/// link is `[words](where)`, and one that leads to an address or to a
/// place in the same page is left as it is.
fn unlinked(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(middle) = rest.find("](") {
        let (Some(open), Some(shut)) = (rest[..middle].rfind('['), rest[middle..].find(')')) else {
            out.push_str(&rest[..middle + 2]);
            rest = &rest[middle + 2..];
            continue;
        };
        let (words, to) = (&rest[open + 1..middle], &rest[middle + 2..middle + shut]);
        let stays = to.starts_with('#') || to.contains("://") || to.starts_with("mailto:");
        out.push_str(&rest[..open]);
        out.push_str(if stays { &rest[open..=middle + shut] } else { words });
        rest = &rest[middle + shut + 1..];
    }
    out.push_str(rest);
    out
}
