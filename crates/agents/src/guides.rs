//! What a project keeps for whoever works in it, told as text.
//!
//! The program of an agent held to `read` or `edit` reads no settings of the
//! project it works in (`crate::goesby`), and with them goes the project's own
//! guide, which it would have read itself. That is told to it by the factory,
//! after its brief: each file its package names (`agent.held.guides`), of each
//! folder from the top of the place it works in down to the folder it works
//! in, and what those files bring in with them (`@another-file`).
//!
//! **The daemon reads them, and it has no wall.** What is told is therefore
//! only what lies in that place: each file is come to by its name from the top,
//! held open, by no link ([`hosting::opened::Folder`]), and is a plain file. A
//! link, a way out (`~`, `/`, `..`), a repository's own folder and what a table
//! keeps private from the agent are not read. What is left out is named in the
//! same text, so that nobody takes it for told.

use std::collections::HashSet;
use std::path::{Component, Path, PathBuf};

use extensions::goesby::Held;
use hosting::opened::{Folder, Is};

use crate::{Agents, Slot, prompts};

/// The most that an agent is handed ahead of what it is asked: a system holds
/// one argument to 128 KiB, and some programs are handed this as one.
const MOST: usize = 100 * 1024;

/// What of that is kept for saying what was left out.
const KEPT_FOR_LEFT: usize = 4 * 1024;

/// How deep one file brings in another.
const DEEPEST: usize = 4;

/// The most files that are named as left out, and the most letters of each.
const NAMED: usize = 20;
const LETTERS: usize = 100;

/// Where a turn works, for its guides to be found.
pub(crate) struct Place<'a> {
    pub workdir: &'a Path,
    /// Folders of its project that its program is not shown for this turn,
    /// from the project's top.
    pub hidden: &'a [String],
}

impl Agents {
    /// `system`, what `slot`'s agent is told ahead of what it is asked, with the
    /// guides of the project it works in after it, where its package says that
    /// it is told them. What it has of its own goes whole, whatever is left out.
    /// Whatever keys it was handed that the words came to hold are taken out
    /// (`unsaid`).
    pub(crate) fn with_guides(
        &self,
        slot: &Slot,
        system: String,
        place: &Place<'_>,
        unsaid: impl Fn(&str) -> String,
    ) -> String {
        let Some((_, held)) = self.held_package(slot) else { return system };
        unsaid(&self.guided(slot, system, place, &held))
    }

    fn guided(&self, slot: &Slot, system: String, place: &Place<'_>, held: &Held) -> String {
        let project = slot.project.as_deref();
        let Some(mut reading) = self.reads_guides(slot, place, MOST.saturating_sub(system.len())) else {
            return system;
        };
        reading.all(&held.guides);
        let Reading { mut told, mut left, .. } = reading;
        loop {
            if told.is_empty() && left.is_empty() {
                return system;
            }
            let one = |(path, text): &(String, String)| {
                self.told(&prompts::GUIDE, project, &[("path", path), ("text", text)])
            };
            let guides: Vec<String> = told.iter().map(one).collect();
            let not = match left.is_empty() {
                true => String::new(),
                false => self.told(&prompts::GUIDES_LEFT, project, &[("left", &named(&left))]),
            };
            let with = [("guides", guides.join("\n\n")), ("left", not)];
            let with = with.each_ref().map(|(name, value)| (*name, value.as_str()));
            let said = self.told(&prompts::GUIDES, project, &with);
            let all = format!("{system}\n\n{}", said.trim());
            if all.len() < MOST {
                return all;
            }
            // The words around them are the project's to change, and may be long.
            match told.pop() {
                Some((path, _)) => left.push(format!("`{path}` ({TOO_LONG})")),
                None => return system,
            }
        }
    }

    /// The reading of the guides there, with `room` for them.
    fn reads_guides(&self, slot: &Slot, place: &Place<'_>, room: usize) -> Option<Reading> {
        let id = slot.project.as_ref()?;
        let whole = |path: &Path| kernel::whole::whole(path).ok();
        let project = whole(&self.inner.studio.projects.dir_of(id)?)?;
        let within = whole(place.workdir)?.strip_prefix(&project).ok()?.to_path_buf();
        // A card's place is a whole project of its own.
        let mut parts = within.components();
        let lane: PathBuf = match (parts.next(), parts.next()) {
            (Some(lanes), Some(lane)) if lanes.as_os_str() == ".lanes" => [lanes, lane].iter().collect(),
            _ => PathBuf::new(),
        };
        let mut top = Folder::at(&project).ok()?;
        for name in lane.components() {
            top = top.within(name.as_os_str()).ok()??;
        }
        // Nothing of a repository's own, of another card's place, or of what is kept from this agent.
        let kept = self.inner.studio.projects.kept_from(id, &self.principal_of(slot));
        let hidden = place.hidden.iter().filter_map(|hidden| Path::new(hidden).strip_prefix(&lane).ok());
        let mut shut: Vec<PathBuf> = hidden.map(Path::to_path_buf).collect();
        shut.extend(kept.iter().map(PathBuf::from));
        shut.extend([".git", ".lanes"].map(PathBuf::from));
        let down = within.strip_prefix(&lane).ok()?.to_path_buf();
        let room = room.saturating_sub(KEPT_FOR_LEFT);
        Some(Reading { top, down, shut, room, seen: HashSet::new(), told: Vec::new(), left: Vec::new() })
    }
}

const TOO_LONG: &str = "too long to be told with the rest";

/// The guides of one place as they are read.
struct Reading {
    top: Folder,
    /// The folder worked in, from the top.
    down: PathBuf,
    /// Folders nothing is read of.
    shut: Vec<PathBuf>,
    /// How much more can be told.
    room: usize,
    seen: HashSet<PathBuf>,
    /// Each file, with what it says.
    told: Vec<(String, String)>,
    /// What was not read, and why.
    left: Vec<String>,
}

/// What is at a name from the top.
enum There {
    Nothing,
    File(String),
    Not(&'static str),
}

impl Reading {
    fn all(&mut self, guides: &[String]) {
        let mut folder = PathBuf::new();
        let names: Vec<PathBuf> =
            self.down.components().map(|part| PathBuf::from(part.as_os_str())).collect();
        for name in std::iter::once(PathBuf::new()).chain(names) {
            folder.push(name);
            for guide in guides {
                self.one(&folder.join(guide), 0);
            }
        }
    }

    /// Reads the file at `path`, and after it what it brings in.
    fn one(&mut self, path: &Path, depth: usize) {
        if !self.seen.insert(path.to_path_buf()) {
            return;
        }
        let text = match self.there(path) {
            There::Nothing => return,
            There::Not(why) => return self.leaves(&path.to_string_lossy(), why),
            There::File(text) => text,
        };
        // With the line that says which file it is.
        let takes = text.len() + path.as_os_str().len() + 200;
        if takes > self.room {
            return self.leaves(&path.to_string_lossy(), TOO_LONG);
        }
        self.room -= takes;
        let brought = brings_in(&text);
        self.told.push((clean(&path.to_string_lossy()), text));
        for written in brought {
            self.brought(path, &written, depth + 1);
        }
    }

    /// Reads what the file at `by` brings in as `written`.
    fn brought(&mut self, by: &Path, written: &str, depth: usize) {
        if written.starts_with(['~', '/']) || Path::new(written).is_absolute() {
            return self.leaves(written, OUTSIDE);
        }
        // As it is written, and else without what ends a sentence.
        let bare =
            written.trim_end_matches(['.', ',', ';', ':', '!', '?', ')', ']', '}', '"', '\'', '*', '_']);
        let ways = [written, bare];
        for written in ways.iter().take(if bare == written { 1 } else { 2 }).filter(|way| !way.is_empty()) {
            let Some(path) = from(by.parent().unwrap_or(Path::new("")), written) else {
                return self.leaves(written, OUTSIDE);
            };
            if self.seen.contains(&path) {
                return;
            }
            // Most words that begin so name no file: somebody is mentioned.
            if path.as_os_str().is_empty() || matches!(self.there(&path), There::Nothing) {
                continue;
            }
            if depth > DEEPEST {
                return self.leaves(&path.to_string_lossy(), "brought in by too many files, one by another");
            }
            return self.one(&path, depth);
        }
    }

    fn there(&self, path: &Path) -> There {
        if self.shut.iter().any(|shut| path.starts_with(shut)) {
            return There::Not("not the agent's to read");
        }
        let names: Vec<_> = path.components().map(|part| part.as_os_str().to_os_string()).collect();
        let Some((last, folders)) = names.split_last() else { return There::Nothing };
        let mut held = None;
        for name in folders {
            let here = held.as_ref().unwrap_or(&self.top);
            match here.is(name) {
                Ok(Is::Folder) => {}
                Ok(Is::Link) => return There::Not(A_LINK),
                _ => return There::Nothing,
            }
            let Ok(Some(next)) = here.within(name) else { return There::Not(A_LINK) };
            held = Some(next);
        }
        let here = held.as_ref().unwrap_or(&self.top);
        match here.is(last) {
            Ok(Is::Link) => return There::Not(A_LINK),
            Ok(Is::Nothing | Is::Folder) => return There::Nothing,
            Ok(_) => {}
            Err(_) => return There::Not("not to be read"),
        }
        // One letter more than there could be room for says that there is none.
        match here.read(last, MOST + 1) {
            Ok(Some(text)) if text.len() > MOST => There::Not(TOO_LONG),
            Ok(Some(text)) if text.contains(&0) => There::Not("not text"),
            Ok(Some(text)) => String::from_utf8(text).map_or(There::Not("not text"), There::File),
            Ok(None) => There::Not("not a plain file"),
            Err(_) => There::Not("not to be read"),
        }
    }

    fn leaves(&mut self, what: &str, why: &str) {
        let said = format!("`{}` ({why})", clean(what));
        if !self.left.contains(&said) {
            self.left.push(said);
        }
    }
}

const OUTSIDE: &str = "outside the project";
const A_LINK: &str = "a link, or behind one";

/// Where `written` leads from the folder `folder`, from the top; nothing where
/// it leaves it.
fn from(folder: &Path, written: &str) -> Option<PathBuf> {
    let mut at = folder.to_path_buf();
    for part in Path::new(written).components() {
        match part {
            Component::CurDir => {}
            Component::Normal(name) => at.push(name),
            Component::ParentDir if at.pop() => {}
            _ => return None,
        }
    }
    Some(at)
}

/// Each path that `text` brings a file in by: a word that begins with `@`,
/// outside of code.
fn brings_in(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut fence: Option<(char, usize)> = None;
    for line in text.lines() {
        let bare = line.trim_start();
        let mark = bare.chars().next().filter(|c| matches!(c, '`' | '~'));
        let long = mark.map_or(0, |mark| bare.chars().take_while(|c| *c == mark).count());
        match (fence, mark) {
            (Some((open, by)), _) => {
                if mark == Some(open) && long >= by && bare[long..].trim().is_empty() {
                    fence = None;
                }
                continue;
            }
            (None, Some(mark)) if long >= 3 && !(mark == '`' && bare[long..].contains('`')) => {
                fence = Some((mark, long));
                continue;
            }
            _ => {}
        }
        // A space in a name is written `\ `, which no other text here holds as this.
        for word in without_code(line).replace("\\ ", "\0").split_whitespace() {
            if let Some(path) = word.strip_prefix('@').filter(|path| !path.is_empty()) {
                found.push(path.replace('\0', " "));
            }
        }
    }
    found
}

/// A line with what is code in it blanked: from a run of backticks to the next
/// run as long.
fn without_code(line: &str) -> String {
    let (mut out, mut rest) = (String::new(), line);
    while let Some(at) = rest.find('`') {
        let run = rest[at..].chars().take_while(|c| *c == '`').count();
        out.push_str(&rest[..at]);
        let after = &rest[at + run..];
        match closes(after, run) {
            Some(end) => {
                // In the place of what was there, so that no word begins where one did not.
                out.push('`');
                rest = &after[end..];
            }
            None => {
                out.push_str(&rest[at..at + run]);
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// Where the first run of just `run` backticks ends in `text`.
fn closes(text: &str, run: usize) -> Option<usize> {
    let mut at = 0;
    while let Some(next) = text[at..].find('`') {
        let start = at + next;
        let long = text[start..].chars().take_while(|c| *c == '`').count();
        if long == run {
            return Some(start + long);
        }
        at = start + long;
    }
    None
}

/// What was left out, as it is said in a sentence.
fn named(left: &[String]) -> String {
    let mut said = left.iter().take(NAMED).cloned().collect::<Vec<_>>().join(", ");
    if left.len() > NAMED {
        said.push_str(&format!(" and {} more", left.len() - NAMED));
    }
    said
}

/// A path as it can be said in a line: what somebody wrote is neither to end it
/// nor to be long.
fn clean(path: &str) -> String {
    let plain = |c: char| if c.is_control() || c == '`' { '?' } else { c };
    let mut said: String = path.chars().take(LETTERS).map(plain).collect();
    if path.chars().count() > LETTERS {
        said.push('…');
    }
    said
}
