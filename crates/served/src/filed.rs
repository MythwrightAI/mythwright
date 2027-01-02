//! A project's own blueprints as files of its folder (`api`'s `filed`,
//! which follows them): which files there are and the words beside each,
//! and what is said where one did not load. They came out of the daemon's
//! routes when that crate was at its ceiling.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// How deep a behaviour's file may be under it: `std/lane-round.js`, and a
/// package's name besides.
const DEEPEST: usize = 3;

/// Every folder under `top` a behaviour's file may be in, `top` among them.
pub fn under(top: PathBuf) -> Vec<PathBuf> {
    let mut folders = Vec::new();
    let mut under = vec![(top, 0)];
    while let Some((folder, depth)) = under.pop() {
        if !folder.is_dir() || depth > DEEPEST {
            continue;
        }
        for entry in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
            if entry.path().is_dir() {
                under.push((entry.path(), depth + 1));
            }
        }
        folders.push(folder);
    }
    folders
}

/// Each behaviour's file of the folder, by the name it is found by.
pub fn files(top: &Path) -> Vec<(String, PathBuf)> {
    let mut found = Vec::new();
    let mut under = vec![(top.to_path_buf(), String::new(), 0)];
    while let Some((folder, within, depth)) = under.pop() {
        for entry in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') {
                continue;
            }
            if path.is_dir() && name != "prompts" && depth < DEEPEST {
                under.push((path, format!("{within}{name}/"), depth + 1));
            } else if let Some(stem) = name.strip_suffix(".js").filter(|stem| !stem.is_empty()) {
                found.push((format!("{within}{stem}"), path));
            }
        }
    }
    found.sort();
    found
}

/// The words files beside a behaviour's file: the `.md` of `prompts/` next
/// to it, by their names.
pub fn words_beside(file: &Path) -> BTreeMap<String, String> {
    let folder = file.parent().unwrap_or(Path::new("")).join("prompts");
    let mut words = BTreeMap::new();
    for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.ends_with(".md")
            && !name.starts_with('.')
            && let Ok(text) = std::fs::read_to_string(entry.path())
        {
            words.insert(name, text);
        }
    }
    words
}

/// Says where the project talks, as the factory's bot, that a file did
/// not load, and that nothing changed; or, where the project has no
/// channel the bot speaks in, in the inbox of whoever follows its files.
pub async fn said(studio: &studio::Studio, (project, path): (&str, &str), why: &str, by: &kernel::Principal) {
    let channels = &studio.channels;
    let body = format!(
        "`{path}` was not loaded as this project's own blueprint: {why}\nWhat ran before runs still; the file is \
         loaded once it is saved put right."
    );
    if let Ok(reader) = channels.may_find(project, &kernel::Principal::system()).await {
        let _ = channels.post_speaker(&reader, project, &body, studio::Place::default()).await;
        return;
    }
    let telling = studio::telling::Telling {
        to: vec![by.actor()],
        says: body,
        why: "refused".to_string(),
        about: project.to_string(),
        place: String::new(),
        said_by: format!("once {project} {path} {why}"),
        parts: Vec::new(),
        agent: String::new(),
        notice: None,
        kind: "blueprint.refused".into(),
    };
    let _ = channels.tell(by, telling).await;
}
