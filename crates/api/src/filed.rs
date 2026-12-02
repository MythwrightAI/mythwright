//! A project's own behaviours saved as files of its folder, loaded as
//! they are saved, as a project's own behaviour was run as its file was
//! saved.
//!
//! A behaviour's file is `<project>/<product>/blueprints/<name>.js` (the
//! folder named after the product, beside the settings files), and one
//! under a name with a `/` is in a folder of that name
//! (`blueprints/std/lane-round.js`). The words files it reads are the
//! `.md` files of `prompts/` beside it. Where the project's files are
//! followed (`settings following`), each saved is loaded as `blueprint
//! load <name> <file> --project <project>` loads it: as whoever follows
//! the files, with no more than a file heard changed is ever applied with
//! (`settings::followed`), held to holding what the behaviour may use;
//! kept as a version, made the project's current, and running for what
//! begins there from then on, with no restart. One that does not load
//! changes nothing: what was current is current still, and why is said
//! once, as `blueprint.refused` and in the project's channel.
//!
//! A file is loaded once for each text it is saved with (and the words
//! beside it), so a version made current by hand since is not undone by a
//! start. A file taken away takes nothing away: `blueprint remove` does.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use behaviour::Kind;
use serde_json::Value;

use crate::state::App;

/// The folder of a project's settings files that its own behaviours are in.
pub const FOLDER: &str = "blueprints";

/// How deep a behaviour's file may be under it: `std/lane-round.js`, and a
/// package's name besides.
const DEEPEST: usize = 3;

/// Follows the behaviours' files of every project whose files are
/// followed, for as long as the daemon runs: each saved is looked at, and
/// all of them as it starts, for what was saved while it was away.
pub(crate) async fn follow(app: App) {
    let mut heard =
        app.journal.follow_every(app.journal.now(), "project.file.changed,settings.followed,project.moved");
    let mut due = followed(&app).await;
    // The same changes all the while, made to follow the folders named
    // each time: what is saved while anything else is heard or looked at
    // is told after it, where changes asked for again would have lost it.
    let mut changes = app.hosting.watch().within(&[]).or_looking_slowly();
    loop {
        // Told of first, then looked at: what is saved between the two is
        // seen by the look, and what is saved after it is told of. A folder
        // followed for the first time is looked at for what was saved
        // before it was.
        let folders = folders(&app).await;
        let named: Vec<&Path> = folders.iter().map(|(_, folder)| folder.as_path()).collect();
        let new = app.hosting.watch().within_now(&mut changes, &named);
        due.extend(
            folders
                .iter()
                .filter(|(_, folder)| new.contains(&folder.as_path()))
                .map(|(project, _)| project.clone()),
        );
        due.sort();
        due.dedup();
        for project in due.drain(..) {
            look(&app, &project).await;
        }
        tokio::select! {
            () = changes.next(), if !named.is_empty() => {
                due = folders.iter().map(|(project, _)| project.clone()).collect();
                due.dedup();
            }
            event = heard.next() => {
                let Ok(event) = event else { return };
                let Some(project) = event.data["project"].as_str() else { continue };
                let ours = format!("{}/{FOLDER}/", settings::file::folder());
                let saved = event.data["path"].as_str().is_some_and(|path| path.starts_with(&ours));
                // A folder moved is followed where it went, and looked at there.
                if event.topic == "settings.followed" || event.topic == "project.moved" || saved {
                    due.push(project.to_string());
                }
            }
        }
    }
}

/// The projects whose files are followed.
async fn followed(app: &App) -> Vec<String> {
    let mut followed = Vec::new();
    for project in app.studio.projects.list().await.unwrap_or_default() {
        if matches!(app.settings.following(&project.id).await, Ok(Some(_))) {
            followed.push(project.id);
        }
    }
    followed
}

/// The folder of a project's own behaviours, where it has a folder.
fn folder_of(app: &App, project: &str) -> Option<PathBuf> {
    Some(app.studio.projects.dir_of(project)?.join(settings::file::folder()).join(FOLDER))
}

/// Every folder to be told of, for each followed project: its own folder
/// and its settings folder (where a first behaviours folder is made), and
/// every folder under its behaviours, since a folder is followed only as
/// itself.
async fn folders(app: &App) -> Vec<(String, PathBuf)> {
    let mut folders = Vec::new();
    for project in followed(app).await {
        let Some(top) = folder_of(app, &project) else { continue };
        for above in top.ancestors().skip(1).take(2).filter(|above| above.is_dir()) {
            folders.push((project.clone(), above.to_path_buf()));
        }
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
            folders.push((project.clone(), folder));
        }
    }
    folders
}

/// Each behaviour's file of the folder, by the name it is found by.
fn files(top: &Path) -> Vec<(String, PathBuf)> {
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
fn words_beside(file: &Path) -> BTreeMap<String, String> {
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

/// Looks at every behaviour's file of `project`, and loads each saved
/// with a text it was not last looked at with.
pub(crate) async fn look(app: &App, project: &str) {
    let (Some(top), Some(by)) = (folder_of(app, project), app.settings.follower(project).await) else {
        return;
    };
    let Some(dir) = app.studio.projects.dir_of(project) else { return };
    for (name, file) in files(&top) {
        let Ok(source) = std::fs::read_to_string(&file) else { continue };
        let words = words_beside(&file);
        let mut whole = source.clone();
        for (named, text) in &words {
            whole.push_str(&format!("\n\u{0}{named}\u{0}{text}"));
        }
        let hash = modules::hash(whole.as_bytes());
        let path = file.strip_prefix(&dir).unwrap_or(&file).to_string_lossy().replace('\\', "/");
        if app
            .behaviours
            .filed(project, &path)
            .await
            .is_some_and(|had| had["hash"] == Value::String(hash.clone()))
        {
            continue;
        }
        let vouch = crate::routes::behaved::vouch_as(&app.engine, &by);
        let loading = modules::Loading {
            kind: Kind::Script,
            source: &source,
            by: &by,
            project: Some(project),
            name: Some(&name),
            vouch: &vouch,
            words: &words,
        };
        match app.behaviours.load_in(loading).await {
            Ok(loaded) => {
                let _ = app.behaviours.file_loaded(project, &path, &hash, &loaded.version).await;
            }
            Err(error) => {
                let why = error.message;
                let refused = modules::filed::Refused {
                    project,
                    path: &path,
                    name: &name,
                    hash: &hash,
                    why: &why,
                    by: &by.actor(),
                };
                if app.behaviours.file_refused(refused).await.is_ok() {
                    said(app, project, &path, &why, &by).await;
                }
            }
        }
    }
}

/// Says where the project talks, as the factory's bot, that a file did
/// not load, and that nothing changed; or, where the project has no
/// channel the bot speaks in, in the inbox of whoever follows its files.
async fn said(app: &App, project: &str, path: &str, why: &str, by: &kernel::Principal) {
    let channels = &app.studio.channels;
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
        bell: None,
    };
    let _ = channels.tell(by, telling).await;
}
