//! A project's pages, served live: any `.html` file of a project's folder,
//! opened as the page it is, with its scripts, modules, styles, pictures
//! and data from anywhere in that folder (`../sim/engine.js` from
//! `web/index.html` is the project's `sim/engine.js`).
//!
//! A page is somebody's, or an agent's, and its scripts run: a simulator
//! is no use otherwise. So it is served as a mockup is, through a way in
//! ([`crate::ways`]): whoever may read the project's files asks for one
//! (`POST /api/pages/way`), and is given `/pages/in/<name>/`, under which
//! the project's files are, in a place of their own that is sent nothing
//! of the session and may fetch only from that way in.
//!
//! A way in to a project's pages is its reader's: what it reads is held to
//! what they may read of the project (a folder a table keeps private is
//! not read through it), and to what the project lists (nothing hidden,
//! nothing in a folder nothing lists, such as `node_modules` or
//! `target`), however it is asked for and wherever a link leads.
//!
//! **An address of its own.** `/pages/<project>/<path>` is where a page
//! is opened outside the client, in a browser's tab of its own or on a
//! phone, by whoever is signed in there and may read the project's files:
//! it makes a way in and sends the browser to the page under it.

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
    format!("/pages/{}/{}", written(project), written(path))
}

/// The page at `path` under a way in.
pub fn under(name: &str, path: &str) -> String {
    format!("{}{}", Kind::Page.into(name), written(path))
}

/// A way in to a project's pages, for `who`, who may read the page at
/// `path`: the way in's name, and when it runs out.
pub async fn open(
    studio: &Studio,
    ways: &Ways,
    who: &Principal,
    project: &str,
    path: &str,
    now: i64,
) -> Result<(String, i64)> {
    who.require("projects:read")?;
    let path = path.trim_matches('/');
    if !is_page(path) {
        return Err(Error::invalid(format!(
            "`{path}` is not a page: a page is a file whose name ends in `.html`, opened with what it uses"
        )));
    }
    listed(path)?;
    let dir = studio
        .projects
        .dir_of(project)
        .ok_or_else(|| Error::not_found(format!("there is no project `{project}`")))?;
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
    Ok(ways.open_as(Kind::Page, project, "", Some(who), now))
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
