//! A project's site (`design/site.json`, D7): written out as plain files
//! ([`publish`]), and served live while it is designed ([`open`],
//! [`serve`], [`sent`]).
//!
//! Both draw with the daemon's renderer (`design::publish`), from the
//! project's design files as they are now, and from the records of its
//! tables as whoever asks may read them (`studio::Records::list`, the
//! check every route of the API asks): a table they may not read draws
//! nothing, as if it had no records. A page of the factory's topics is
//! drawn by the client's renderer of a topic, handed in as a
//! [`design::topical::Drawer`], from the topics as whoever asks may read
//! them ([`crate::sitetopics`]).
//!
//! **Published** by whoever publishes, into a folder of the project
//! (`site/` unless another is said), each file written through the
//! project's files as any write is; what was there from before and is no
//! part of the site now goes to the Trash. Or handed over whole
//! ([`files`]), for the command line to write where it runs. What a
//! published site draws (records, topics, pictures, the pages run among a
//! topic's words) is read as whoever will read it ([`Principal::public`]),
//! and as its publisher too, so that nobody publishes what they may not
//! read: a private table, a page of a private library and a file of a
//! folder kept private are left out, and the answer says each that its
//! publisher may read in `left_out` (card 911). The design itself is the
//! publisher's to read, and is what they publish. A page run in a frame is
//! written with its folder, and three with it where it imports three
//! ([`crate::exported`], card 910).
//!
//! **Live** through a way in of its own (`/sites/in/<name>/`), as a
//! project's pages are ([`crate::ways`]): the site in a place of its own,
//! each page drawn as it is asked for, and a form posted there kept as a
//! new record of the form's `table`, as the reader who opened the way in.
//! That is what the way in is for, so it is the one thing it changes, and
//! the only request a page in a place of its own is let make that changes
//! anything ([`crate::guard`]).

use std::collections::BTreeSet;

use axum::http::StatusCode;
use axum::http::header::{
    ACCESS_CONTROL_ALLOW_ORIGIN, CACHE_CONTROL, CONTENT_SECURITY_POLICY, CONTENT_TYPE, LOCATION,
    REFERRER_POLICY, X_CONTENT_TYPE_OPTIONS,
};
use axum::response::{IntoResponse, Response};
use base64::Engine;
use behaviour::ActionSpec;
use behaviour::ValueType as T;
use design::publish::{self, Body, Design, Tables};
use design::topical::Drawer;
use kernel::addressed::{sent_on, unwritten, written};
use kernel::{BoxFut, Error, Principal, Result};
use runner::{ActionError, ActionResult, Registry};
use serde_json::{Map, Value, json};
use studio::Studio;

use crate::carried::SHOWN;
use crate::sitetopics;
use crate::ways::{self, Kind, Ways, listed};

/// Where a site is written unless another folder is said.
pub const FOLDER: &str = "site";
/// What the action that publishes a site is called.
pub const PUBLISH: &str = "design.publish";

/// The design of `project` as its site is drawn from it, as `who`, who opens the project, may read it.
pub async fn design_of(studio: &Studio, project: &str, who: &Principal) -> Result<Design> {
    who.require("projects:read")?;
    let projects = &studio.projects;
    projects.dir_for(project, who)?;
    projects.may_read_path(project, design::FOLDER, who).await?;
    let mut site = projects.read(project, design::site::FILE).await.map_err(|_| {
        Error::not_found(format!(
            "`{project}` has no site: write `{}` with its pages, or add one on the Design page's Site tab",
            design::site::FILE
        ))
    })?;
    // A site written before topics were called pages says `page` from the first time it is read on.
    if let Some(renamed) = design::site::renamed(&site)
        && projects.write(project, design::site::FILE, &renamed, &Principal::system()).await.is_ok()
    {
        site = renamed;
    }
    let library = design::library::Library::of(projects, project).await;
    let mut screens = Vec::new();
    for name in &library.screens {
        if let Ok(text) = projects.read(project, &design::screen_path(name)).await {
            screens.push((name.clone(), text));
        }
    }
    Design::of(library.tokens.as_deref(), &library.components, &screens, &site).map_err(Error::invalid)
}

/// [`design_of`], with what its pages draw of the topics, as `who` may read them, drawn by `drawer`.
pub async fn drawn_of(studio: &Studio, project: &str, who: &Principal, drawer: &Drawer) -> Result<Design> {
    let mut design = design_of(studio, project, who).await?;
    design.topics = sitetopics::topics(studio, &design, &[who], drawer).await;
    Ok(design)
}

/// What a site to be published is drawn from: `who`'s design, with what its pages draw of the topics as both `who`
/// and whoever reads a published site may read them (nobody publishes what they may not read themselves); and each
/// topic `who` may read that whoever reads it may not, left out.
async fn published_of(
    studio: &Studio,
    project: &str,
    who: &Principal,
    drawer: &Drawer,
) -> Result<(Design, Vec<Value>)> {
    let public = Principal::public();
    let mut design = design_of(studio, project, who).await?;
    // Placed as both, and not placed as one and cut down to the other: a title left in the tree, or an address numbered
    // after a page that is left out, would tell of it.
    design.topics = sitetopics::topics(studio, &design, &[&public, who], drawer).await;
    let theirs = sitetopics::topics(studio, &design, &[who], drawer).await;
    let mut left_out = Vec::new();
    for (id, topic) in &theirs.read {
        if !design.topics.read.contains_key(id) {
            left_out.push(kept("page", id, &topic.title));
        }
    }
    Ok((design, left_out))
}

/// One thing a published site leaves out: what it is (`table`, `page`, `file`), which, and why.
fn kept(what: &str, which: &str, called: &str) -> Value {
    let named = if called.is_empty() || called == which {
        format!("`{which}`")
    } else {
        format!("{called} (`{which}`)")
    };
    json!({
        "what": what, "which": which,
        "why": format!(
            "the {what} {named} is kept private, or kept from whoever reads a published site: a site is written as \
             they read it, not as you do, so nothing of it is published"
        ),
    })
}

/// The records of every table a site to be published draws from, as both `who` and whoever reads a published site
/// may read them; and each table `who` may read that whoever reads it may not, left out.
async fn published_tables(
    studio: &Studio,
    project: &str,
    design: &Design,
    who: &Principal,
) -> (Tables, Vec<Value>) {
    let public = Principal::public();
    let mut tables = Tables::new();
    let mut left_out = Vec::new();
    for table in design.tables() {
        let theirs = studio.records.list(project, &table, who).await.is_ok();
        let records = match studio.records.list(project, &table, &public).await {
            Ok(records) if theirs => records,
            Ok(_) => Vec::new(),
            Err(_) => {
                if theirs {
                    left_out.push(kept("table", &table, ""));
                }
                Vec::new()
            }
        };
        tables.insert(table, records.into_iter().map(|record| record.data).collect());
    }
    (tables, left_out)
}

/// What a file a published site shows holds, as whoever reads it may read it; with `left_out` told where `who` may
/// read it and they may not.
async fn published_body(
    studio: &Studio,
    project: &str,
    path: &str,
    body: &Body,
    (who, publish): (&Principal, Option<&str>),
    left_out: &mut Vec<Value>,
) -> Option<(Vec<u8>, Vec<(String, Vec<u8>)>)> {
    let theirs = body_of(studio, project, path, body, (who, publish)).await.is_some();
    let read = body_of(studio, project, path, body, (&Principal::public(), publish)).await;
    if read.is_none() && theirs {
        left_out.push(kept("file", &which_file(path, body), ""));
    }
    read.filter(|_| theirs)
}

/// Which file a file of a site shows, as what it leaves out names it.
fn which_file(path: &str, body: &Body) -> String {
    match body {
        Body::Text(_) => path.to_string(),
        Body::Copied(from) => from.clone(),
        Body::Attached(id) => id.clone(),
        Body::Framed { project, path } | Body::Modelled { project, path } => format!("{project}/{path}"),
    }
}

/// What a file of a site published holds: its text, or what it copies as `who` may read it (nothing where
/// that is not there to copy); and the files a page run among a topic's words names from beside it.
async fn body_of(
    studio: &Studio,
    project: &str,
    path: &str,
    body: &Body,
    (who, publish): (&Principal, Option<&str>),
) -> Option<(Vec<u8>, Vec<(String, Vec<u8>)>)> {
    match body {
        Body::Text(text) => Some((text.clone().into_bytes(), Vec::new())),
        Body::Copied(from) => Some((copied(studio, project, from, who).await?, Vec::new())),
        Body::Attached(id) => Some((sitetopics::attached(studio, id, who).await?, Vec::new())),
        Body::Modelled { project, path: model } => {
            crate::modelled::of(studio, (project, model), path, who).await
        }
        Body::Framed { project, path: page } => {
            let bytes = sitetopics::framed(studio, project, page, who).await?;
            let mut beside = Vec::new();
            if page.ends_with(".html") || page.ends_with(".htm") {
                let folder = path.strip_suffix(page.as_str()).unwrap_or_default().to_string();
                // Its whole folder, unless that is the top, the design's or where the site goes (`exported`).
                let around = match kernel::importmap::folder_refused(page, publish) {
                    None => crate::exported::folder_of(studio, project, page, who).await.0,
                    Some(_) => {
                        let mut named = Vec::new();
                        for one in sitetopics::named_beside(page, &String::from_utf8_lossy(&bytes)) {
                            if let Some(more) = sitetopics::framed(studio, project, &one, who).await {
                                named.push((one, more));
                            }
                        }
                        named
                    }
                };
                for (named, more) in around {
                    let at = format!("{folder}{named}");
                    beside.push((at.clone(), crate::exported::mapped(&at, more)));
                }
            }
            Some((crate::exported::mapped(path, bytes), beside))
        }
    }
}

/// The records of every table the site draws from, as `who` may read them.
pub async fn tables_of(studio: &Studio, project: &str, design: &Design, who: &Principal) -> Tables {
    let mut tables = Tables::new();
    for table in design.tables() {
        let records = studio.records.list(project, &table, who).await.unwrap_or_default();
        tables.insert(table, records.into_iter().map(|record| record.data).collect());
    }
    tables
}

/// Whether `folder` is one of a project a site may be written into.
fn folder_checked(folder: &str) -> Result<String> {
    let folder = folder.trim().trim_matches('/').to_string();
    let parts: Vec<&str> = folder.split('/').collect();
    let fine = !folder.is_empty()
        && !folder.contains('\\')
        && parts.iter().all(|part| !part.is_empty() && *part != "." && *part != "..")
        && parts[0] != design::FOLDER;
    if !fine {
        return Err(Error::invalid(format!(
            "`{folder}` is no folder to publish a site into: say one of the project's, like `{FOLDER}` or `public/www`, \
             and not the design itself"
        )));
    }
    listed(&folder)?;
    Ok(folder)
}

/// What publishing came to.
pub struct Published {
    pub folder: String,
    pub files: Vec<String>,
    pub removed: Vec<String>,
    pub notes: Vec<String>,
    /// What its publisher may read that whoever reads it may not, and so is not in it: each what, which and why.
    pub left_out: Vec<Value>,
}

impl Published {
    pub fn as_value(&self) -> Value {
        json!({
            "folder": self.folder, "files": self.files, "removed": self.removed, "notes": self.notes,
            "left_out": self.left_out,
        })
    }
}

/// The site of `project` written into its folder `folder`, as `who`.
pub async fn publish(
    studio: &Studio,
    project: &str,
    (folder, three): (&str, Option<&std::path::Path>),
    who: &Principal,
    drawer: &Drawer,
) -> Result<Published> {
    who.require("projects:write")?;
    let folder = folder_checked(folder)?;
    let publish = Some(folder.as_str());
    let (design, mut left_out) = published_of(studio, project, who, drawer).await?;
    let (tables, kept_tables) = published_tables(studio, project, &design, who).await;
    left_out.extend(kept_tables);
    let site = publish::publish(&design, &tables);
    let projects = &studio.projects;
    let mut files = Vec::new();
    let mut framed = Vec::new();
    let mut modelled = false;
    for file in &site.files {
        let Some((bytes, beside)) =
            published_body(studio, project, &file.path, &file.body, (who, publish), &mut left_out).await
        else {
            continue;
        };
        let three_of = |at: &str| at.starts_with("_frames/");
        modelled |= matches!(file.body, Body::Modelled { .. });
        for (at, bytes) in std::iter::once((file.path.clone(), bytes)).chain(beside) {
            let path = format!("{folder}/{at}");
            if !files.contains(&path) {
                if three_of(&at) {
                    framed.push(bytes.clone());
                }
                projects.write(project, &path, bytes, who).await?;
                files.push(path);
            }
        }
    }
    // Three, where a frame imports it, once at the site's top (card 910).
    for (at, bytes) in three.map(|root| crate::exported::three_for(root, &framed)).unwrap_or_default() {
        let path = format!("{folder}/{at}");
        projects.write(project, &path, bytes, who).await?;
        files.push(path);
    }
    // The viewer a model is drawn in, with the parts of three it imports, where a page has a model (card 910, C8).
    let viewer = three.filter(|_| modelled).map(crate::modelled::viewer_files).unwrap_or_default();
    for (at, bytes) in viewer {
        let path = format!("{folder}/{at}");
        if !files.contains(&path) {
            projects.write(project, &path, bytes, who).await?;
            files.push(path);
        }
    }
    // What a site published before had and this one has not is taken away, into the Trash: never a page the site
    // runs in a frame, nor what it names, which may be in the folder it is published into (card 910).
    let sources = framed_sources(studio, project, &site.files).await;
    let kept: BTreeSet<&str> = files.iter().chain(&sources).map(String::as_str).collect();
    let mut removed = Vec::new();
    let within = format!("{folder}/");
    for entry in projects.tree(project).await.unwrap_or_default() {
        if !entry.dir && entry.path.starts_with(&within) && !kept.contains(entry.path.as_str()) {
            projects.delete(project, &entry.path, who).await?;
            removed.push(entry.path);
        }
    }
    let mut notes = site.notes;
    // A file left out is said so there, and not as one the project has not got.
    let planned: Vec<publish::Written> = site
        .files
        .iter()
        .filter(|file| {
            !left_out.iter().any(|one| one["which"] == which_file(&file.path, &file.body).as_str())
        })
        .cloned()
        .collect();
    notes.extend(missing(&planned, &files, &folder));
    notes.extend(framed_notes(&site.files, publish, &framed));
    notes.extend(model_notes(studio, &site.files, modelled).await);
    Ok(Published { folder, files, removed, notes, left_out })
}

/// The files of `project` its site runs in frames, and what each of those names from beside it.
async fn framed_sources(studio: &Studio, project: &str, files: &[publish::Written]) -> Vec<String> {
    let mut sources = Vec::new();
    for file in files {
        if let Body::Framed { project: of, path } = &file.body
            && of == project
        {
            sources.push(path.clone());
            if let Ok(bytes) = studio.projects.read_bytes(project, path).await {
                sources.extend(sitetopics::named_beside(path, &String::from_utf8_lossy(&bytes)));
            }
        }
        // A model a page draws, kept where the site is published, is never taken away with what it had.
        if let Body::Modelled { project: of, path } = &file.body
            && of == project
        {
            sources.push(path.clone());
        }
    }
    sources
}

/// What the notes say of the pages run in frames: each whose folder is not written whole, and why; and how a site
/// whose frames are modules is to be served (card 910).
fn framed_notes(files: &[publish::Written], publish: Option<&str>, framed: &[Vec<u8>]) -> Vec<String> {
    let mut notes = Vec::new();
    for file in files {
        if let Body::Framed { project, path } = &file.body
            && let Some(why) = kernel::importmap::folder_refused(path, publish)
            && (path.ends_with(".html") || path.ends_with(".htm"))
        {
            notes.push(format!(
                "The page `{path}` of `{project}` is run in a frame, and its folder {why}: only what its HTML names is \
                 written beside it. Give it a folder of its own, such as `scenes/<name>/`."
            ));
        }
    }
    let modules = framed.iter().any(|bytes| {
        let text = String::from_utf8_lossy(bytes);
        text.contains("type=\"module\"") || text.contains("type='module'") || text.contains("type=module")
    });
    if modules {
        notes.push(crate::exported::SERVED.to_string());
    }
    notes
}

/// What the notes say of the models a site's pages draw (card 910, C8): each it cannot draw, read as whoever reads the
/// site reads it, and how a site with models is to be served.
async fn model_notes(studio: &Studio, files: &[publish::Written], modelled: bool) -> Vec<String> {
    let mut notes = Vec::new();
    for file in files {
        if let Body::Modelled { project, path } = &file.body {
            notes.extend(crate::modelled::notes_of(studio, (project, path), &Principal::public()).await);
        }
    }
    if modelled {
        notes.push(crate::modelled::SERVED.to_string());
    }
    notes
}

/// A picture of the project a page shows, for whoever may read it: none
/// where it is not there or not theirs to read.
async fn copied(studio: &Studio, project: &str, path: &str, who: &Principal) -> Option<Vec<u8>> {
    listed(path).ok()?;
    studio.projects.may_read_path(project, path, who).await.ok()?;
    studio.projects.read_bytes(project, path).await.ok()
}

/// A sentence for each picture or page a page shows that was not there to copy.
fn missing(planned: &[publish::Written], written: &[String], folder: &str) -> Vec<String> {
    planned
        .iter()
        .filter(|file| !written.contains(&format!("{folder}/{}", file.path)))
        .filter_map(|file| missed(&file.body))
        .collect()
}

/// What is said of a file a page shows that was not there to copy.
fn missed(body: &Body) -> Option<String> {
    match body {
        Body::Text(_) => None,
        Body::Copied(from) => Some(format!(
            "The picture `{from}` is shown, and the project has no such file to publish: add it, or change the node that shows it."
        )),
        Body::Attached(id) => Some(format!("The picture `{id}` a page shows could not be read to publish.")),
        Body::Framed { project, path } => Some(format!(
            "The page `{path}` of `{project}` is run in a page, and is not there, or not yours to read: its frame is empty."
        )),
        Body::Modelled { project, path } => Some(format!(
            "The model `{path}` of `{project}` is drawn on a page, and is not there, or not yours to read: its frame says \
             it is not on the site."
        )),
    }
}

/// The site of `project` as files, each its path and its text or its
/// bytes in base64, not written anywhere: for the command line to write
/// into a folder where it runs.
pub async fn files(
    studio: &Studio,
    project: &str,
    (who, three): (&Principal, Option<&std::path::Path>),
    drawer: &Drawer,
) -> Result<Value> {
    let publish = None;
    let (design, mut left_out) = published_of(studio, project, who, drawer).await?;
    let (tables, kept_tables) = published_tables(studio, project, &design, who).await;
    left_out.extend(kept_tables);
    let site = publish::publish(&design, &tables);
    let mut files: Vec<Value> = Vec::new();
    let mut framed = Vec::new();
    let mut notes = site.notes.clone();
    for file in &site.files {
        if let Body::Text(text) = &file.body {
            files.push(json!({ "path": file.path, "text": text }));
            continue;
        }
        let was = left_out.len();
        let Some((bytes, beside)) =
            published_body(studio, project, &file.path, &file.body, (who, publish), &mut left_out).await
        else {
            if left_out.len() == was {
                notes.extend(missed(&file.body));
            }
            continue;
        };
        for (path, bytes) in std::iter::once((file.path.clone(), bytes)).chain(beside) {
            if !files.iter().any(|one| one["path"] == path.as_str()) {
                if path.starts_with("_frames/") {
                    framed.push(bytes.clone());
                }
                let base64 = base64::engine::general_purpose::STANDARD.encode(bytes);
                files.push(json!({ "path": path, "base64": base64 }));
            }
        }
    }
    let modelled = site.files.iter().any(|file| matches!(file.body, Body::Modelled { .. }));
    let viewer = three.filter(|_| modelled).map(crate::modelled::viewer_files).unwrap_or_default();
    let three = three.map(|root| crate::exported::three_for(root, &framed)).unwrap_or_default();
    for (path, bytes) in three.into_iter().chain(viewer) {
        if !files.iter().any(|one| one["path"] == path.as_str()) {
            let base64 = base64::engine::general_purpose::STANDARD.encode(bytes);
            files.push(json!({ "path": path, "base64": base64 }));
        }
    }
    notes.extend(framed_notes(&site.files, publish, &framed));
    notes.extend(model_notes(studio, &site.files, modelled).await);
    Ok(json!({ "files": files, "notes": notes, "left_out": left_out }))
}

/// Adds `design.publish`: a step any blueprint can take, a project's pipeline's above all.
pub fn register(registry: &mut Registry, studio: Studio, drawer: Drawer, client: Option<std::path::PathBuf>) {
    let spec = ActionSpec::new(
        PUBLISH,
        "Publish a project's site (`design/site.json`) as plain files into a folder of the project: each page's HTML, \
         its style sheet from the tokens, its pictures, a sitemap and robots.txt; what is gone from it into the Trash.",
    )
    .arg("project", T::String, "which project (default: this instance's)")
    .finishing()
    .arg("to", T::String, "the folder of the project it is written into (default: `site`)")
    .capability("projects:write")
    .output("folder", "the folder it was written into")
    .output("files", "each file written, from the top of the project")
    .output("removed", "what was there from before and is no part of the site now, put in the Trash")
    .output("notes", "what is not right in it, each a sentence")
    .output(
        "left_out",
        "what you may read and whoever reads the site may not, so it is not in it: each its `what` (`table`, `page`, \
         `file`), `which`, and `why`",
    )
    .idempotent();
    registry.add_fn(spec, move |cx, args| -> BoxFut<'static, ActionResult> {
        let (studio, drawer, client) = (studio.clone(), drawer.clone(), client.clone());
        Box::pin(async move {
            let project = match args.get("project").and_then(Value::as_str) {
                Some(project) => project.to_string(),
                None => cx.project().map(str::to_string).ok_or_else(|| {
                    ActionError::new("which project? give `project`, or apply this blueprint within one")
                })?,
            };
            let to = args.get("to").and_then(Value::as_str).filter(|to| !to.is_empty()).unwrap_or(FOLDER);
            // Three as the client the daemon serves has it, found as the client is (`client::locate`).
            let three = crate::client::locate(client.as_deref());
            Ok(publish(&studio, &project, (to, three.as_deref()), cx.principal(), &drawer).await?.as_value())
        })
    });
}

// ---- Live -----------------------------------------------------------------------------

/// A way in to `project`'s site, for `who`, who may read its design: its name, and when it runs out.
pub async fn open(
    studio: &Studio,
    ways: &Ways,
    who: &Principal,
    project: &str,
    now: i64,
) -> Result<(String, i64)> {
    design_of(studio, project, who).await?;
    Ok(ways.open_as(Kind::Site, project, "", Some(who), now))
}

fn way_of(ways: &Ways, name: &str, now: i64) -> Result<(String, Principal)> {
    let way = ways.way(name, now).filter(|way| way.kind == Kind::Site).ok_or_else(|| {
        Error::not_found(
            "there is no such way in to a project's site: it has run out, or the daemon has started again since. \
             Open the live preview again from the Design page",
        )
    })?;
    let reader = way.reader.ok_or_else(|| Error::denied("a site's way in is somebody's"))?;
    Ok((way.project, reader))
}

/// What everything of a site's way in is sent with: in a place of its own,
/// its forms sent to its own way in and nowhere else.
fn sent_with(host: Option<&str>, name: &str, media: &str, status: StatusCode, body: Vec<u8>) -> Response {
    let headers = [
        (CONTENT_TYPE, media.to_string()),
        (X_CONTENT_TYPE_OPTIONS, "nosniff".to_string()),
        (CONTENT_SECURITY_POLICY, ways::policy_sending(host, &Kind::Site.into(name))),
        (REFERRER_POLICY, "no-referrer".to_string()),
        (CACHE_CONTROL, "no-store".to_string()),
        (ACCESS_CONTROL_ALLOW_ORIGIN, "*".to_string()),
    ];
    (status, headers, body).into_response()
}

/// What `query` (`a=1&b=2`) says of `key`.
fn asked(query: &str, key: &str) -> Option<String> {
    query.split('&').find_map(|pair| {
        let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
        (name == key).then(|| unwritten(&value.replace('+', " ")))
    })
}

/// Where a site's way in is, and what it asks for: its name, the path under it, and its address's query.
pub struct Asked<'a> {
    pub name: &'a str,
    pub path: &'a str,
    pub query: &'a str,
}

/// A file of the site a way in leads to, drawn as it is asked for.
pub async fn serve(
    studio: &Studio,
    ways: &Ways,
    now: i64,
    host: Option<&str>,
    wanted: Asked<'_>,
    drawer: &Drawer,
) -> Result<Response> {
    let Asked { name, path, query } = wanted;
    let (project, reader) = way_of(ways, name, now)?;
    // A picture of a topic's, and a page of a project run among a topic's words: each as the reader may read it.
    if let Some(rest) = path.strip_prefix("assets/_topics/") {
        let id = unwritten(rest.split('/').next().unwrap_or_default());
        let bytes = sitetopics::attached(studio, &id, &reader)
            .await
            .ok_or_else(|| Error::not_found(format!("there is no picture `{id}` here")))?;
        return Ok(sent_with(host, name, ways::media(rest), StatusCode::OK, bytes));
    }
    if let Some((of, page)) = path.strip_prefix("_frames/").and_then(|rest| rest.split_once('/')) {
        let (of, page) = (unwritten(of), unwritten(page));
        let bytes = sitetopics::framed(studio, &of, &page, &reader)
            .await
            .ok_or_else(|| Error::not_found(format!("there is no page `{page}` of `{of}` here")))?;
        // A frame's page is given the one import map that names three under the site's way in (card 910).
        let bytes = ways::mapped(&page, bytes, &Kind::Site.into(name));
        let headers = [
            (CONTENT_TYPE, ways::media(&page).to_string()),
            (X_CONTENT_TYPE_OPTIONS, "nosniff".to_string()),
            (CONTENT_SECURITY_POLICY, ways::policy_framed(host, &Kind::Site.into(name))),
            (REFERRER_POLICY, "no-referrer".to_string()),
            (CACHE_CONTROL, "no-store".to_string()),
            (ACCESS_CONTROL_ALLOW_ORIGIN, "*".to_string()),
        ];
        return Ok((StatusCode::OK, headers, bytes).into_response());
    }
    let design = drawn_of(studio, &project, &reader, drawer).await?;
    if path == "site.css" {
        let css = publish::css(&design).into_bytes();
        return Ok(sent_with(host, name, "text/css; charset=utf-8", StatusCode::OK, css));
    }
    // A model a page draws, and what a glTF names beside it, by its project (card 910, C8): as a frame's file is read.
    if let Some((of, file)) = path.strip_prefix(design::publish::MODELS).and_then(|rest| rest.split_once('/'))
    {
        let (of, file) = (unwritten(of), unwritten(file));
        let bytes = sitetopics::framed(studio, &of, &file, &reader)
            .await
            .ok_or_else(|| Error::not_found(format!("there is no file `{file}` of `{of}` here")))?;
        return Ok(sent_with(host, name, ways::media(&file), StatusCode::OK, bytes));
    }
    if let Some(asset) = path.strip_prefix("assets/") {
        let asset = unwritten(asset);
        let bytes = copied(studio, &project, &asset, &reader)
            .await
            .ok_or_else(|| Error::not_found(format!("there is no picture `{asset}` here")))?;
        return Ok(sent_with(host, name, ways::media(&asset), StatusCode::OK, bytes));
    }
    // A page is a folder's: asked without its `/`, it is sent there, so that what it links to is found beside it,
    // with what was asked after its `?` (card 1260).
    let last = path.rsplit('/').next().unwrap_or_default();
    if !path.is_empty() && !path.ends_with('/') && !last.contains('.') {
        let to = sent_on(&format!("{last}/"), Some(query), SHOWN);
        return Ok((StatusCode::SEE_OTHER, [(LOCATION, to)]).into_response());
    }
    let address = format!("/{}", path.trim_end_matches("index.html").trim_end_matches('/'));
    let address = if address.len() > 1 { address } else { "/".to_string() };
    let tables = tables_of(studio, &project, &design, &reader).await;
    let sent = asked(query, "sent");
    let (status, html) = publish::live(&design, &tables, &unwritten(&address), sent.as_deref());
    let status = StatusCode::from_u16(status).unwrap_or(StatusCode::OK);
    Ok(sent_with(host, name, "text/html; charset=utf-8", status, html.into_bytes()))
}

/// A page saying why what was sent was not kept, with the way back.
fn refused(host: Option<&str>, name: &str, back: &str, said: &[String]) -> Response {
    let lines: String =
        said.iter().map(|one| format!("<p>{}</p>", design::render::escape_text(one))).collect();
    let back = format!("{}{}", Kind::Site.into(name), written(back.trim_start_matches('/')));
    let html = format!(
        "<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n<title>Not sent</title>\n</head>\n<body>\n<main><h1>It was not sent.</h1>{lines}<p><a href=\"{}\">Back</a></p></main>\n</body>\n</html>\n",
        design::render::escape_attr(&back)
    );
    sent_with(host, name, "text/html; charset=utf-8", StatusCode::BAD_REQUEST, html.into_bytes())
}

/// What a form of a live site sent: through which way in, from which
/// screen and form, with its address's query (`back`, the page it was sent
/// from) and its body, as a browser sends a form.
pub struct Posted<'a> {
    pub name: &'a str,
    pub screen: &'a str,
    pub form: &'a str,
    pub query: &'a str,
    pub body: &'a [u8],
}

/// What a form of the live site sent, held to its fields and kept as a new
/// record of its table, as the reader who opened the way in; then back to
/// the page it was sent from, which says so. Refused, a page that says why
/// in its sentences.
pub async fn sent(
    studio: &Studio,
    ways: &Ways,
    now: i64,
    host: Option<&str>,
    posted: Posted<'_>,
    drawer: &Drawer,
) -> Result<Response> {
    let Posted { name, screen, form, query, body } = posted;
    let (project, reader) = way_of(ways, name, now)?;
    let back = asked(query, "back").filter(|back| back.starts_with('/')).unwrap_or_else(|| "/".into());
    // A form among a topic's words is sent by the topic's id, which no screen's name can be (`@-topics-…`).
    let topic = screen.starts_with(kernel::place::FACTORY);
    let design = match topic {
        true => drawn_of(studio, &project, &reader, drawer).await?,
        false => design_of(studio, &project, &reader).await?,
    };
    let forms = match topic {
        true => design::topical::forms_of(&design.topics, &design.library, screen),
        false => design.forms_of(screen),
    };
    let Some(found) = forms.into_iter().find(|one| one.name == form) else {
        let on = if topic { "page" } else { "screen" };
        return Ok(refused(
            host,
            name,
            &back,
            &[format!("There is no form `{form}` on the {on} `{screen}`.")],
        ));
    };
    let text = String::from_utf8_lossy(body);
    let mut said = Map::new();
    for pair in text.split('&').filter(|pair| !pair.is_empty()) {
        let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
        said.insert(unwritten(&key.replace('+', " ")), Value::String(unwritten(&value.replace('+', " "))));
    }
    let wrong: Vec<String> =
        design::forms::validate(&found.fields, &said).into_iter().map(|(_, why)| why).collect();
    if !wrong.is_empty() {
        return Ok(refused(host, name, &back, &wrong));
    }
    let Some(table) = &found.table else {
        return Ok(refused(
            host,
            name,
            &back,
            &[format!(
                "The form `{form}` says no `table`, so the factory keeps nothing it sends: give it the table its records go in."
            )],
        ));
    };
    let record = design::forms::record_of(&found.fields, &said);
    if let Err(err) = studio.records.add(&project, table, record, &reader, None).await {
        return Ok(refused(host, name, &back, &[err.to_string()]));
    }
    let page = back.trim_start_matches('/');
    let to = format!(
        "{}{}{}?sent={}",
        Kind::Site.into(name),
        written(page),
        if page.is_empty() { "" } else { "/" },
        written(form)
    );
    Ok((StatusCode::SEE_OTHER, [(LOCATION, to)]).into_response())
}
