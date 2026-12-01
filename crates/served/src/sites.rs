//! A project's site (`design/site.json`, D7): written out as plain files
//! ([`publish`]), and served live while it is designed ([`open`],
//! [`serve`], [`sent`]).
//!
//! Both draw with the daemon's renderer (`design::publish`), from the
//! project's design files as they are now, and from the records of its
//! tables as whoever asks may read them (`studio::Records::list`, the
//! check every route of the API asks): a table they may not read draws
//! nothing, as if it had no records.
//!
//! **Published** as whoever publishes, into a folder of the project
//! (`site/` unless another is said), each file written through the
//! project's files as any write is; what was there from before and is no
//! part of the site now goes to the Trash. Or handed over whole
//! ([`files`]), for the command line to write where it runs.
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
use conductor::{ActionError, ActionResult, Registry};
use design::publish::{self, Body, Design, Tables};
use kernel::addressed::{unwritten, written};
use kernel::{BoxFut, Error, Principal, Result};
use serde_json::{Map, Value, json};
use studio::Studio;

use crate::ways::{self, Kind, Ways, listed};

/// Where a site is written unless another folder is said.
pub const FOLDER: &str = "site";
/// What the action that publishes a site is called.
pub const PUBLISH: &str = "design.publish";

/// The design of `project` as its site is drawn from it, as `who` may read it.
pub async fn design_of(studio: &Studio, project: &str, who: &Principal) -> Result<Design> {
    who.require("projects:read")?;
    let projects = &studio.projects;
    projects.may_read_path(project, design::FOLDER, who).await?;
    let site = projects.read(project, design::site::FILE).await.map_err(|_| {
        Error::not_found(format!(
            "`{project}` has no site: write `{}` with its pages, or add one on the Design page's Site tab",
            design::site::FILE
        ))
    })?;
    let library = design::library::Library::of(projects, project).await;
    let mut screens = Vec::new();
    for name in &library.screens {
        if let Ok(text) = projects.read(project, &design::screen_path(name)).await {
            screens.push((name.clone(), text));
        }
    }
    Design::of(library.tokens.as_deref(), &library.components, &screens, &site).map_err(Error::invalid)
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
}

impl Published {
    pub fn as_value(&self) -> Value {
        json!({ "folder": self.folder, "files": self.files, "removed": self.removed, "notes": self.notes })
    }
}

/// The site of `project` written into its folder `folder`, as `who`.
pub async fn publish(studio: &Studio, project: &str, folder: &str, who: &Principal) -> Result<Published> {
    who.require("projects:write")?;
    let folder = folder_checked(folder)?;
    let design = design_of(studio, project, who).await?;
    let tables = tables_of(studio, project, &design, who).await;
    let site = publish::publish(&design, &tables);
    let projects = &studio.projects;
    let mut files = Vec::new();
    for file in &site.files {
        let path = format!("{folder}/{}", file.path);
        let bytes = match &file.body {
            Body::Text(text) => text.clone().into_bytes(),
            Body::Copied(from) => match copied(studio, project, from, who).await {
                Some(bytes) => bytes,
                None => continue,
            },
        };
        projects.write(project, &path, bytes, who).await?;
        files.push(path);
    }
    // What a site published before had and this one has not is taken away, into the Trash.
    let kept: BTreeSet<&str> = files.iter().map(String::as_str).collect();
    let mut removed = Vec::new();
    let within = format!("{folder}/");
    for entry in projects.tree(project).await.unwrap_or_default() {
        if !entry.dir && entry.path.starts_with(&within) && !kept.contains(entry.path.as_str()) {
            projects.delete(project, &entry.path, who).await?;
            removed.push(entry.path);
        }
    }
    let mut notes = site.notes;
    notes.extend(missing(&site.files, &files, &folder));
    Ok(Published { folder, files, removed, notes })
}

/// A picture of the project a page shows, for whoever may read it: none
/// where it is not there or not theirs to read.
async fn copied(studio: &Studio, project: &str, path: &str, who: &Principal) -> Option<Vec<u8>> {
    listed(path).ok()?;
    studio.projects.may_read_path(project, path, who).await.ok()?;
    studio.projects.read_bytes(project, path).await.ok()
}

/// A sentence for each picture a page shows that was not there to copy.
fn missing(planned: &[publish::Written], written: &[String], folder: &str) -> Vec<String> {
    planned
        .iter()
        .filter_map(|file| match &file.body {
            Body::Copied(from) if !written.contains(&format!("{folder}/{}", file.path)) => Some(format!(
                "The picture `{from}` is shown, and the project has no such file to publish: add it, or change the node that shows it."
            )),
            _ => None,
        })
        .collect()
}

/// The site of `project` as files, each its path and its text or its
/// bytes in base64, not written anywhere: for the command line to write
/// into a folder where it runs.
pub async fn files(studio: &Studio, project: &str, who: &Principal) -> Result<Value> {
    let design = design_of(studio, project, who).await?;
    let tables = tables_of(studio, project, &design, who).await;
    let site = publish::publish(&design, &tables);
    let mut files = Vec::new();
    let mut notes = site.notes.clone();
    for file in &site.files {
        match &file.body {
            Body::Text(text) => files.push(json!({ "path": file.path, "text": text })),
            Body::Copied(from) => match copied(studio, project, from, who).await {
                Some(bytes) => files.push(json!({
                    "path": file.path,
                    "base64": base64::engine::general_purpose::STANDARD.encode(bytes),
                })),
                None => notes.push(format!(
                    "The picture `{from}` is shown, and the project has no such file to publish: add it, or change the node that shows it."
                )),
            },
        }
    }
    Ok(json!({ "files": files, "notes": notes }))
}

/// Adds `design.publish`: a step any blueprint can take, a project's pipeline's above all.
pub fn register(registry: &mut Registry, studio: Studio) {
    let spec = ActionSpec::new(
        PUBLISH,
        "Publish a project's site (`design/site.json`) as plain files into a folder of the project: each page's HTML, \
         its style sheet from the tokens, its pictures, a sitemap and robots.txt; what is gone from it into the Trash.",
    )
    .arg("project", T::String, "which project (default: this instance's)")
    .arg("to", T::String, "the folder of the project it is written into (default: `site`)")
    .capability("projects:write")
    .output("folder", "the folder it was written into")
    .output("files", "each file written, from the top of the project")
    .output("removed", "what was there from before and is no part of the site now, put in the Trash")
    .output("notes", "what is not right in it, each a sentence")
    .idempotent();
    registry.add_fn(spec, move |cx, args| -> BoxFut<'static, ActionResult> {
        let studio = studio.clone();
        Box::pin(async move {
            let project = match args.get("project").and_then(Value::as_str) {
                Some(project) => project.to_string(),
                None => cx.project().map(str::to_string).ok_or_else(|| {
                    ActionError::new("which project? give `project`, or apply this blueprint within one")
                })?,
            };
            let to = args.get("to").and_then(Value::as_str).filter(|to| !to.is_empty()).unwrap_or(FOLDER);
            Ok(publish(&studio, &project, to, cx.principal()).await?.as_value())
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

/// A file of the site a way in leads to, drawn as it is asked for.
pub async fn serve(
    studio: &Studio,
    ways: &Ways,
    now: i64,
    host: Option<&str>,
    name: &str,
    path: &str,
    query: &str,
) -> Result<Response> {
    let (project, reader) = way_of(ways, name, now)?;
    let design = design_of(studio, &project, &reader).await?;
    if path == "site.css" {
        let css = publish::css(&design).into_bytes();
        return Ok(sent_with(host, name, "text/css; charset=utf-8", StatusCode::OK, css));
    }
    if let Some(asset) = path.strip_prefix("assets/") {
        let asset = unwritten(asset);
        let bytes = copied(studio, &project, &asset, &reader)
            .await
            .ok_or_else(|| Error::not_found(format!("there is no picture `{asset}` here")))?;
        return Ok(sent_with(host, name, ways::media(&asset), StatusCode::OK, bytes));
    }
    // A page is a folder's: asked without its `/`, it is sent there, so that what it links to is found beside it.
    let last = path.rsplit('/').next().unwrap_or_default();
    if !path.is_empty() && !path.ends_with('/') && !last.contains('.') {
        return Ok((StatusCode::SEE_OTHER, [(LOCATION, format!("{last}/"))]).into_response());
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
) -> Result<Response> {
    let Posted { name, screen, form, query, body } = posted;
    let (project, reader) = way_of(ways, name, now)?;
    let design = design_of(studio, &project, &reader).await?;
    let back = asked(query, "back").filter(|back| back.starts_with('/')).unwrap_or_else(|| "/".into());
    let found = design.forms_of(screen).into_iter().find(|one| one.name == form);
    let Some(found) = found else {
        return Ok(refused(
            host,
            name,
            &back,
            &[format!("There is no form `{form}` on the screen `{screen}`.")],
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
