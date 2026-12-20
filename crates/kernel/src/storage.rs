//! What a factory takes on disk, as plain values (card 1629, `docs/working/storage.md`): the parts a project's
//! bytes are shown under, in plain words, each made of lines that say where they are; which line a file of a
//! project's folder is counted in; the settings a count is held to; and bytes and ages as a person reads them.
//!
//! Every byte is counted once and in one line: a whole count walks each folder once, and a file is sorted here by
//! where it is, never by what a row says of it. The walking and the keeping are the `storage` crate's.

use std::collections::{BTreeMap, HashMap};

use serde::{Deserialize, Serialize};

/// Where the settings of the counts are kept in the factory's journal (`kv`): they go with a copy of it.
pub const SETTINGS: &str = "storage";
/// The key of the settings in [`SETTINGS`].
pub const SETTINGS_KEY: &str = "settings";
/// Where the last whole count is kept (`kv`): a copy counts again, so it does not go.
pub const COUNTED: &str = "storage-counted";
/// The key of the last whole count in [`COUNTED`].
pub const COUNTED_KEY: &str = "last";

/// The folders a build makes, by their names, unless the factory says otherwise: counted as what can be made
/// again. Only a name: nothing is freed by it (freeing is held, decision 0053).
pub const BUILT: &[&str] = &["target", "node_modules", "dist", "build", ".venv", "__pycache__"];
/// How old a count may be before `mw storage` counts again first, in minutes, unless the factory says otherwise.
pub const FRESH_MINUTES: u64 = 60;
/// How long after a count ends another is not begun, in seconds, unless the factory says otherwise: the last is
/// answered instead, so that nobody keeps the disk walking.
pub const FLOOR_SECONDS: u64 = 60;
/// The most minutes and seconds either may be said as: a day.
pub const MOST_MINUTES: u64 = 24 * 60;
pub const MOST_SECONDS: u64 = 24 * 60 * 60;

/// The factory's settings of its counts: each is changed by whoever manages the factory, and each default is said by
/// the route.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
    /// The names of the folders counted as what a build makes.
    pub built: Vec<String>,
    pub fresh_minutes: u64,
    pub floor_seconds: u64,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            built: BUILT.iter().map(|name| name.to_string()).collect(),
            fresh_minutes: FRESH_MINUTES,
            floor_seconds: FLOOR_SECONDS,
        }
    }
}

impl Settings {
    /// The settings with what somebody said changed, or why what they said cannot be: a name of a folder is one
    /// name, with no `/` and not `.`, `..`, `.git` or `.lanes`, which are counted as what they are.
    pub fn changed(
        &self,
        built: Option<Vec<String>>,
        fresh: Option<u64>,
        floor: Option<u64>,
    ) -> Result<Settings, String> {
        let mut now = self.clone();
        if let Some(built) = built {
            let mut names: Vec<String> = Vec::new();
            for name in built.iter().map(|name| name.trim()).filter(|name| !name.is_empty()) {
                if name.contains(['/', '\\']) || [".", "..", ".git", ".lanes"].contains(&name) {
                    return Err(format!(
                        "`{name}` is no name of a folder a build makes: say one name each, such as `target` \
                         (a repository's history and the lanes are counted as what they are)"
                    ));
                }
                if !names.iter().any(|had| had == name) {
                    names.push(name.to_string());
                }
            }
            now.built = names;
        }
        if let Some(fresh) = fresh {
            if fresh == 0 || fresh > MOST_MINUTES {
                return Err(format!("say how many minutes a count is fresh for, from 1 to {MOST_MINUTES}"));
            }
            now.fresh_minutes = fresh;
        }
        if let Some(floor) = floor {
            if floor > MOST_SECONDS {
                return Err(format!(
                    "say how many seconds after a count another is not begun, from 0 to {MOST_SECONDS}"
                ));
            }
            now.floor_seconds = floor;
        }
        Ok(now)
    }
}

/// The parts a project's bytes are shown under, in the order they are shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Part {
    Files,
    Media,
    Versions,
    MadeAgain,
    Trash,
}

impl Part {
    pub const ALL: [Part; 5] = [Part::Files, Part::Media, Part::Versions, Part::MadeAgain, Part::Trash];

    /// As a person reads it.
    pub fn says(self) -> &'static str {
        match self {
            Part::Files => "Your files",
            Part::Media => "Media",
            Part::Versions => "Versions",
            Part::MadeAgain => "Can likely be made again",
            Part::Trash => "The Trash",
        }
    }
}

/// Where a byte is, each line in one part of a project's, or of the factory's own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Line {
    /// The project's folder, outside every other line.
    Folder,
    /// What the factory keeps for the project in its data folder (its own words and blueprints).
    Kept,
    /// A card's own copy of the project's files, on its branch (`.lanes/<card>`), outside a build's folders.
    Lanes,
    /// Pictures, video, sound and models among the project's files.
    Pictures,
    /// What is attached to its cards, records and pages.
    Attached,
    /// What was posted in its channels.
    Posted,
    /// Earlier versions of its files, in its repository (`.git`).
    History,
    /// Its journal: its records, pages and what happened, and its runs packed away.
    Records,
    /// Folders a build makes, by their names, in its folder.
    Built,
    /// The same inside a card's lane.
    BuiltInLanes,
    /// What of it was deleted and is kept in the Trash.
    Trashed,
    // The factory's own, of no project.
    /// The factory's journal: accounts, channels, messages, settings, measurements.
    Journal,
    /// The search index, which is made again where it is lost.
    Search,
    /// What runs and services printed.
    Logs,
    /// The agents' own folders and the sign-ins the factory keeps for their programs.
    Agents,
    /// Packages and the program put beside the factory.
    Program,
    /// Folders of projects that are no more, and whatever else the data folder holds.
    Other,
}

impl Line {
    /// The part a line is shown under; none for the factory's own.
    pub fn part(self) -> Option<Part> {
        Some(match self {
            Line::Folder | Line::Kept | Line::Lanes => Part::Files,
            Line::Pictures | Line::Attached | Line::Posted => Part::Media,
            Line::History | Line::Records => Part::Versions,
            Line::Built | Line::BuiltInLanes => Part::MadeAgain,
            Line::Trashed => Part::Trash,
            _ => return None,
        })
    }

    /// As a person reads it.
    pub fn says(self) -> &'static str {
        match self {
            Line::Folder => "in its folder",
            Line::Kept => "kept by the factory for it",
            Line::Lanes => "cards' own copies, in lanes",
            Line::Pictures => "pictures, video and sound among its files",
            Line::Attached => "attached to its cards, records and pages",
            Line::Posted => "posted in its channels",
            Line::History => "earlier versions of its files",
            Line::Records => "records, pages and what happened",
            Line::Built => "possible build output, by its folders' names",
            Line::BuiltInLanes => "possible build output in lanes, by its folders' names",
            Line::Trashed => "deleted, kept until its days are out",
            Line::Journal => "the factory's records: people, channels, settings",
            Line::Search => "the search index, made again where lost",
            Line::Logs => "what runs and services printed",
            Line::Agents => "agents' own folders and sign-ins",
            Line::Program => "packages and the program",
            Line::Other => "anything else in its data folder",
        }
    }
}

/// So many bytes, in so many files, as the disk holds them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tally {
    pub bytes: u64,
    pub files: u64,
}

impl Tally {
    pub fn add(&mut self, bytes: u64) {
        self.bytes += bytes;
        self.files += 1;
    }

    pub fn and(&mut self, other: Tally) {
        self.bytes += other.bytes;
        self.files += other.files;
    }
}

/// What one project, or the factory's own, takes: each line, and of each what is kept from some readers (in a
/// folder a table keeps private, of a private table, or in a channel kept to its members), which is in the line too.
/// A project's says which project it was: when it was made and the folder walked, so that another made under its id
/// since, or it with its folder moved, is never shown these figures.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Weighed {
    #[serde(default)]
    pub made: i64,
    #[serde(default)]
    pub folder: String,
    /// What was kept from some readers as it was counted ([`restrictions`]): where it is otherwise now, what the
    /// count put in a line may since be kept from a reader, and its detail waits for the next count.
    #[serde(default)]
    pub restricted: u64,
    /// Its records, pages and what happened are kept in the factory's own journal, not one of its own (a project
    /// of a factory from before, or a factory that keeps every project there): its share of that file cannot be told
    /// apart, so it is counted under the factory's own part and said so here.
    #[serde(default)]
    pub records_with_the_factory: bool,
    pub lines: BTreeMap<Line, Tally>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub kept: BTreeMap<Line, Tally>,
}

impl Weighed {
    /// Whether these are the figures of the project made at `made` with its folder at `folder`.
    pub fn is_of(&self, made: i64, folder: &str) -> bool {
        self.made == made && self.folder == folder
    }

    pub fn add(&mut self, line: Line, bytes: u64, kept: bool) {
        self.lines.entry(line).or_default().add(bytes);
        if kept {
            self.kept.entry(line).or_default().add(bytes);
        }
    }

    /// Everything, whoever reads it.
    pub fn whole(&self) -> Tally {
        let mut all = Tally::default();
        for tally in self.lines.values() {
            all.and(*tally);
        }
        all
    }
}

/// A whole count: every project's, the factory's own and each disk's share, as of one walk.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Count {
    /// When it began and ended, in milliseconds since the epoch.
    pub began: i64,
    pub ended: i64,
    pub took_ms: u64,
    /// The names of the folders it counted as build output: a count by other names is no count of these.
    #[serde(default)]
    pub built: Vec<String>,
    pub projects: BTreeMap<String, Weighed>,
    pub factory: Weighed,
    /// What the factory takes on each disk it is on, by where the disk is mounted.
    pub disks: BTreeMap<String, u64>,
}

/// A thing of the data folder, by its id, and whose it is: a project's, or none for the factory's own; and whether
/// it is kept from some readers. Said in bulk, before a walk, by the crate that keeps each kind (an attachment, an
/// entry of the Trash), by its own rules of who reads what.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Whose {
    pub id: String,
    pub project: Option<String>,
    pub kept: bool,
}

impl Whose {
    /// As rows say it: `@` and nothing are the factory's own.
    pub fn of(id: String, project: Option<String>, kept: bool) -> Whose {
        let project = project.filter(|project| !project.is_empty() && project != crate::place::FACTORY);
        Whose { id, project, kept }
    }
}

/// What is kept from some readers in a project, as one number that is the same wherever it is worked out: its
/// private folders and the ids of what of it is kept (attached, posted, in the Trash), each in any order.
pub fn restrictions<'a>(
    folders: impl IntoIterator<Item = &'a str>,
    kept: impl IntoIterator<Item = &'a str>,
) -> u64 {
    let mut folders: Vec<&str> = folders.into_iter().collect();
    let mut kept: Vec<&str> = kept.into_iter().collect();
    folders.sort_unstable();
    kept.sort_unstable();
    // FNV-1a, written here so that it says the same across builds and starts, as a kept count needs.
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for word in folders.iter().chain([&"\u{1}"]).chain(kept.iter()) {
        for byte in word.bytes().chain([0]) {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0100_0000_01b3);
        }
    }
    hash
}

/// The instances a run of which ended, each with when one last did, as they are heard and until somebody asks whose
/// they are: so many at most. Past that none of them is named, and it is said that a run of any project may have ended,
/// so that a factory whose figures nobody reads keeps no more for being left running.
#[derive(Debug, Default)]
pub struct Heard {
    most: usize,
    each: HashMap<String, i64>,
    any: Option<i64>,
}

impl Heard {
    pub fn of(most: usize) -> Heard {
        Heard { most, ..Heard::default() }
    }

    /// A run of `instance` ended at `at`.
    pub fn run(&mut self, instance: &str, at: i64) {
        if let Some(last) = self.each.get_mut(instance) {
            *last = (*last).max(at);
        } else if self.each.len() < self.most {
            self.each.insert(instance.to_string(), at);
        } else {
            let latest = self.each.drain().map(|(_, at)| at).max();
            self.any = self.any.max(latest).max(Some(at));
        }
    }

    /// What was heard since this was last asked: each instance named, and when a run of any project may last have
    /// ended, where more ended than are named.
    pub fn taken(&mut self) -> (HashMap<String, i64>, Option<i64>) {
        (std::mem::take(&mut self.each), self.any.take())
    }
}

/// Which line a file of a project's folder is counted in, by its path from the top of the folder (`/` between
/// parts), the names of the folders a build makes, and whether its name is of a picture, video, sound or model.
pub fn sorted(path: &str, built: &[String]) -> Line {
    let parts: Vec<&str> = path.split('/').filter(|part| !part.is_empty()).collect();
    let folders = &parts[..parts.len().saturating_sub(1)];
    let is_built = |folders: &[&str]| folders.iter().any(|folder| built.iter().any(|name| name == folder));
    match folders.first() {
        Some(&".git") => Line::History,
        Some(&".lanes") if is_built(folders.get(2..).unwrap_or_default()) => Line::BuiltInLanes,
        Some(&".lanes") => Line::Lanes,
        _ if is_built(folders) => Line::Built,
        _ if is_media(parts.last().copied().unwrap_or_default()) => Line::Pictures,
        _ => Line::Folder,
    }
}

/// Whether a file is a picture, video, sound or a model, by its name.
pub fn is_media(name: &str) -> bool {
    let kind = crate::brought::media_of(name);
    if kind.starts_with("image/") || kind.starts_with("video/") || kind.starts_with("audio/") {
        return true;
    }
    let ending = name.rsplit_once('.').map(|(_, ending)| ending.to_ascii_lowercase()).unwrap_or_default();
    ["glb", "gltf", "obj", "fbx", "mov", "avi", "mkv", "tif", "tiff", "psd", "heic", "aiff", "aif", "blend"]
        .contains(&ending.as_str())
}

/// Bytes as a person reads them: `0 B`, `12 KB`, `1.5 MB`, `21 GB`.
pub fn bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1000.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    match unit {
        0 => format!("{bytes} B"),
        _ if value < 10.0 => {
            let said = format!("{value:.1}");
            format!("{} {}", said.strip_suffix(".0").unwrap_or(&said), UNITS[unit])
        }
        _ => format!("{value:.0} {}", UNITS[unit]),
    }
}

/// How long ago something was, as a person reads it: `just now`, `5 minutes ago`, `3 hours ago`, `2 days ago`.
pub fn ago(now: i64, then: i64) -> String {
    let seconds = (now - then).max(0) / 1000;
    let said = |count: i64, one: &str| {
        if count == 1 { format!("1 {one} ago") } else { format!("{count} {one}s ago") }
    };
    match seconds {
        0..60 => "just now".to_string(),
        60..3_600 => said(seconds / 60, "minute"),
        3_600..86_400 => said(seconds / 3_600, "hour"),
        _ => said(seconds / 86_400, "day"),
    }
}
