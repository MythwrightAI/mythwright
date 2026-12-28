//! A project's pages, served live: any `.html` file of a project's folder,
//! opened as the page it is, with its scripts, modules, styles, pictures
//! and data from anywhere in that folder (`../sim/engine.js` from
//! `web/index.html` is the project's `sim/engine.js`).
//!
//! A page is somebody's, or an agent's, and its scripts run: a simulator
//! is no use otherwise. So it is served as a mockup is, through a way in
//! ([`crate::ways`]): whoever may read the project's files asks for one
//! (`POST /api/livepages/way`), and is given `/pages/in/<name>/`, under which
//! the project's files are, in a place of their own that is sent nothing
//! of the session and may fetch only from that way in.
//!
//! A way in to a project's pages is its reader's: what it reads is held to
//! what they may read of the project (a folder a table keeps private is
//! not read through it), and to what the project lists (nothing hidden,
//! nothing in a folder nothing lists, such as `node_modules` or
//! `target`), however it is asked for and wherever a link leads.
//!
//! **Drawn again as it changes.** While a way in to a project's pages is
//! open, the project's folders are followed (`hosting::Watch`), as a
//! library's are: something written there by another program (an editor,
//! an agent) has the project's files looked over once, and what that finds
//! is said the usual way (`project.file.changed`), which the page showing
//! it goes by. Nothing runs on a timer: a way in that has run out is let go
//! of the next time anything is heard.
//!
//! **An address of its own.** `/pages/<project>/<path>` is where a page
//! is opened outside the client, in a browser's tab of its own or on a
//! phone, by whoever is signed in there and may read the project's files:
//! it makes a way in and sends the browser to the page under it.

use std::path::{Path as FilePath, PathBuf};

use hosting::Watch;
use journal::Journal;
use kernel::addressed::written;
use kernel::{Error, Principal, Result};
use studio::Studio;
use studio::projects::resolve;

use crate::ways::{self, Kind, Ways, listed};

/// Whether a path names a page: a file whose name ends in `.html` or `.htm`.
pub fn is_page(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    lower.ends_with(".html") || lower.ends_with(".htm")
}

/// Where a page is opened by itself, for whoever is signed in.
pub fn address_of(project: &str, path: &str) -> String {
    format!("/pages/{}/{}", written(project), written(path.trim_matches('/')))
}

/// The page at `path` under a way in.
pub fn under(name: &str, path: &str) -> String {
    format!("{}{}", Kind::Page.into(name), written(path.trim_matches('/')))
}

/// A way in to a project's pages, for `who`, who opens the project and may
/// read the page at `path`: the way in's name, and when it runs out. Where `holds` is the
/// address of a page under one of theirs that has not run out, that one is
/// kept on ([`Ways::kept_on`]), so that the page shown under it is not drawn
/// again from its start.
pub async fn open(
    studio: &Studio,
    ways: &Ways,
    who: &Principal,
    (project, path): (&str, &str),
    holds: Option<&str>,
    now: i64,
) -> Result<(String, i64)> {
    who.require("projects:read")?;
    // Before what is wrong with the path, so that no path tells a project not opened from one that is not there.
    let dir = studio.projects.dir_for(project, who)?;
    let path = path.trim_matches('/');
    if !is_page(path) {
        return Err(Error::invalid(format!(
            "`{path}` is not a page: a page is a file whose name ends in `.html`, opened with what it uses"
        )));
    }
    listed(path)?;
    studio.projects.may_read_path(project, path, who).await?;
    let asked = path.to_string();
    tokio::task::spawn_blocking(move || -> Result<()> {
        let target = resolve(&dir, &asked)?;
        match std::fs::metadata(&target) {
            Ok(meta) if meta.is_file() => Ok(()),
            _ => Err(Error::not_found(format!("there is no page `{asked}` in this project"))),
        }
    })
    .await
    .map_err(|err| Error::internal(format!("looking for the page crashed: {err}")))??;
    Ok(ways.kept_on(Kind::Page, (project, ""), Some(who), holds, now))
}

/// A file of the project a way in to its pages leads to, for whoever
/// holds the way in: `host` is what the browser asked this daemon as.
pub async fn serve(
    studio: &Studio,
    ways: &Ways,
    now: i64,
    host: Option<&str>,
    name: &str,
    path: &str,
) -> Result<axum::response::Response> {
    ways::serve(studio, ways, Kind::Page, now, host, name, path).await
}

/// How many folders of the projects whose pages are open are followed at
/// most: a project with more is followed in the first so many, by name.
const MOST_FOLLOWED: usize = 1024;

/// The folders of a project a page may be made of, its own first: none
/// hidden, none that nothing lists, and no link followed.
fn folders(root: &FilePath, most: usize) -> Vec<PathBuf> {
    let mut found = vec![root.to_path_buf()];
    let mut next = 0;
    while next < found.len() && found.len() < most {
        let mut inside: Vec<PathBuf> = std::fs::read_dir(&found[next])
            .into_iter()
            .flatten()
            .flatten()
            .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
            .filter(|entry| listed(&entry.file_name().to_string_lossy()).is_ok())
            .filter(|entry| {
                !kernel::walked::IGNORED_DIRS
                    .iter()
                    .any(|never| entry.file_name().eq_ignore_ascii_case(never))
            })
            .map(|entry| entry.path())
            .collect();
        inside.sort();
        found.extend(inside.into_iter().take(most - found.len()));
        next += 1;
    }
    found
}

/// Follows the folders of every project a way in to whose pages is open,
/// for as long as the daemon runs: told that something there changed, the
/// project's files are looked over once.
pub async fn follow(studio: &Studio, ways: &Ways, journal: &Journal, files: &Watch) {
    loop {
        let projects = ways.paged(journal.now_ms());
        let roots: Vec<PathBuf> =
            projects.iter().filter_map(|project| studio.projects.dir_of(project)).collect();
        let listed = tokio::task::spawn_blocking(move || {
            let mut left = MOST_FOLLOWED;
            let mut all = Vec::new();
            for root in roots.iter().filter(|root| root.is_dir()) {
                let some = folders(root, left);
                left = left.saturating_sub(some.len());
                all.extend(some);
            }
            all
        });
        let followed = listed.await.unwrap_or_default();
        let named: Vec<&FilePath> = followed.iter().map(PathBuf::as_path).collect();
        let mut changes = files.within(&named);
        tokio::select! {
            () = changes.next(), if !named.is_empty() => {
                for project in &projects {
                    let _ = studio.projects.scan(project).await;
                }
            }
            () = ways.opened.notified() => {}
        }
    }
}
