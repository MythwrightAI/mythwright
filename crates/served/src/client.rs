//! Serving the client, and noticing when it is replaced.
//!
//! The client is a folder of static files. It is served from disk rather
//! than compiled in, so changing it never rebuilds the daemon; a release
//! ships the folder beside the binary.
//!
//! It also never restarts the daemon. A new client is put in place by
//! replacing the folder's entry page, last and in one step, after the files
//! it names are there. The system tells the daemon that the page changed
//! (nothing looks for it on a timer), the daemon records `client.updated`,
//! and pages that are open offer to reload. Nothing the daemon runs is
//! touched.
//!
//! It came out of the daemon (`api::ui`) when that crate was at its
//! ceiling, handed the client, the journal and what follows files.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use axum::http::header::{CACHE_CONTROL, CONTENT_SECURITY_POLICY, CONTENT_TYPE};
use axum::http::{HeaderValue, StatusCode, Uri};
use axum::response::{Html, IntoResponse, Response};
use hosting::{Changes, Watch};
use journal::Journal;
use kernel::Source;
use serde_json::json;
use tokio::sync::Notify;

/// Where the last build seen is remembered, so a client replaced while the
/// daemon was down is announced when it comes back.
pub const REMEMBERED: (&str, &str) = (folders::snapshot::CLIENT, "build");

/// The build a client's entry page says it is, which the client's build
/// writes there as `<meta name="build" content="...">`.
pub fn build_of(page: &str) -> Option<String> {
    let marker = "name=\"build\" content=\"";
    let rest = &page[page.find(marker)? + marker.len()..];
    let id = &rest[..rest.find('"')?];
    let plain = !id.is_empty() && id.len() <= 64 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
    plain.then(|| id.to_string())
}

/// The client this daemon serves: where it is, and which build it was when
/// last looked at.
pub struct Client {
    configured: Option<PathBuf>,
    build: Mutex<Option<String>>,
    /// Where the client was the last time anyone asked, and the signal that
    /// it is now somewhere else (or exists at last).
    found: Mutex<Option<PathBuf>>,
    moved: Notify,
}

impl Client {
    /// Finds the client and compares it with what the last daemon on this
    /// data saw.
    pub async fn open(journal: &Journal, configured: Option<PathBuf>) -> Client {
        let remembered = journal.kv_get(REMEMBERED.0, REMEMBERED.1).await.ok().flatten();
        let build = remembered.and_then(|value| value.as_str().map(str::to_string));
        let client =
            Client { configured, build: Mutex::new(build), found: Mutex::default(), moved: Notify::new() };
        client.look(journal).await;
        client
    }

    /// Where the client's files are, if it has been built.
    pub fn dir(&self) -> Option<PathBuf> {
        let dir = locate(self.configured.as_deref());
        let mut found = self.found.lock().expect("client lock");
        if *found != dir {
            found.clone_from(&dir);
            self.moved.notify_one();
        }
        dir
    }

    /// The build being served, read now rather than remembered: whoever
    /// asks is about to load it.
    pub async fn build(&self, journal: &Journal) -> Option<String> {
        self.look(journal).await;
        self.build.lock().expect("client lock").clone()
    }

    /// Reads the entry page and, if it is a different build from the last
    /// one seen, records that.
    async fn look(&self, journal: &Journal) {
        let Some(dir) = self.dir() else { return };
        // An entry page that cannot be read, or says nothing about its
        // build, changes nothing: the last build seen stands.
        let Ok(page) = tokio::fs::read_to_string(dir.join("index.html")).await else { return };
        let Some(found) = build_of(&page) else { return };
        let was = {
            let mut build = self.build.lock().expect("client lock");
            if build.as_deref() == Some(found.as_str()) {
                return;
            }
            build.replace(found.clone())
        };
        let _ = journal.kv_set(REMEMBERED.0, REMEMBERED.1, &json!(found)).await;
        // The first client a daemon ever sees replaced nothing, and nobody
        // has a page open to tell.
        if was.is_some() {
            let data = json!({ "build": found, "was": was });
            let _ = journal.emit("client.updated", Source::actor("system"), data).await;
        }
    }
}

async fn next(changes: &mut Option<Changes>) {
    match changes {
        Some(changes) => changes.next().await,
        None => std::future::pending().await,
    }
}

/// Follows the client's folder for as long as the daemon runs, and looks at
/// the entry page when the system says it changed.
///
/// Nothing here runs on a timer. If the system cannot say (see
/// `hosting::Watch`), a new client is noticed when someone next asks which
/// build is being served, which every page does as it loads.
pub async fn watch(client: &Client, journal: &Journal, files: &Watch) {
    // The folder is followed by name even while it is not there, so that one
    // removed and built again is seen coming back.
    let mut last: Option<PathBuf> = None;
    loop {
        let dir = client.dir();
        if dir.is_some() {
            last.clone_from(&dir);
        }
        let mut page = dir.as_ref().map(|dir| files.files(&[&dir.join("index.html")]));
        let mut folder = last.as_ref().map(|dir| files.files(&[dir]));
        loop {
            // First, for whatever changed before anyone was listening.
            client.look(journal).await;
            tokio::select! {
                () = next(&mut page) => {}
                () = next(&mut folder) => {
                    // A folder that was replaced is a different folder to
                    // the system, which goes on watching the old one.
                    if let Some(dir) = &last {
                        files.refresh(dir);
                    }
                    break;
                }
                () = client.moved.notified() => break,
            }
        }
    }
}

/// The folder a client of the product is kept in beside its repository,
/// `<id>-client` (a repository of its own, since the product ships none),
/// whose build is in `dist` there. The classic client, while it is still
/// used, is served by naming it (`--ui`) or installed by naming it.
pub fn client_folder() -> String {
    format!("{}-client", brand::ID)
}

/// Where the client's files are: where the node was told, else beside the
/// program (where an install puts the client it found), else, for a
/// program run from the checkout it was built in, the client built beside
/// that checkout (`client_folder`). A copy of the program anywhere else never looks in
/// a checkout ((`folders::place`)). The product itself ships no client.
pub fn locate(configured: Option<&Path>) -> Option<PathBuf> {
    let beside = folders::place::program_dir().map(|dir| dir.join("ui"));
    let checkout = folders::place::checkout()
        .and_then(|root| root.parent().map(|above| above.join(client_folder()).join("dist")));
    configured
        .map(Path::to_path_buf)
        .into_iter()
        .chain(beside)
        .chain(checkout)
        .find(|dir| dir.join("index.html").is_file())
}

/// Why there is no client, and what to do about it: which differs for a
/// program run from its checkout and a copy on its own.
fn no_client() -> String {
    let client = client_folder();
    if folders::place::checkout().is_some() {
        format!(
            "the product ships none, and no client is built beside this repository. Put the client in a \
             folder called <code>{client}</code> beside it, run <code>npm ci &amp;&amp; npm run build</code> \
             there, then reload."
        )
    } else {
        format!(
            "the product ships none, and a copy serves the client that is in a folder called <code>ui</code> \
             beside it. Put the client (<code>{client}</code>) beside the repository and install again, or \
             start the daemon with <code>--ui</code> and where a client is built."
        )
    }
}

pub(crate) fn content_type(path: &Path) -> &'static str {
    match path.extension().and_then(|extension| extension.to_str()).unwrap_or_default() {
        "html" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" | "map" => "application/json",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "txt" => "text/plain; charset=utf-8",
        "xml" => "application/xml",
        "ico" => "image/x-icon",
        "woff2" => "font/woff2",
        "wasm" => "application/wasm",
        _ => "application/octet-stream",
    }
}

/// The file of the client that a request's path names, when it names one
/// that is there and inside the client's folder.
///
/// A path is taken apart as the system would take it apart, and only
/// ordinary names are let through: no `..`, nothing that starts again from
/// the top, no drive (`C:`), which on Windows makes whatever it is joined to
/// irrelevant, and no backslash, which is a separator there and part of a
/// name everywhere else. What is left is then resolved, links and all, and
/// must still be under the folder. This route answers without a credential,
/// so what it can be made to read is what anyone can read.
pub fn within(root: &Path, requested: &str) -> Option<PathBuf> {
    if requested.is_empty() || requested.contains('\\') || requested.contains(':') {
        return None;
    }
    let ordinary =
        Path::new(requested).components().all(|part| matches!(part, std::path::Component::Normal(_)));
    if !ordinary || requested.split('/').any(|part| part.is_empty() || part == "." || part == "..") {
        return None;
    }
    let file = root.join(requested);
    let (real, top) = (kernel::whole::whole(&file).ok()?, kernel::whole::whole(root).ok()?);
    (kernel::whole::within(&real, &top) && real.is_file()).then_some(file)
}

/// Whether a path that names no file of the client's is one of its files
/// that is not there, and not an address of a thing: a name with a dot in
/// it at the top of the client's folder, or anything under one of its
/// folders.
fn missing_asset(root: &Path, requested: &str) -> bool {
    match requested.split_once('/') {
        None => requested.contains('.'),
        Some((first, _)) => !first.is_empty() && root.join(first).is_dir(),
    }
}

/// Serves a file of the client, or its entry page for any path that is not a
/// file: the client does its own routing.
/// What the client's own page may fetch and frame: this daemon and no other.
/// Besides the daemon it may read only what is already in the page: a
/// `blob:` it made and a `data:` address, which reach nothing. The model
/// viewer reads both, a picture a binary glTF holds (handed to itself as a
/// `blob:`) and a buffer a glTF holds in its address (`data:`); neither can
/// carry anything off the machine.
pub const CLIENT_POLICY: &str = "frame-src 'self'; img-src 'self' data: blob:; media-src 'self' blob:; \
                                 connect-src 'self' blob: data:; style-src 'self' 'unsafe-inline'; font-src 'self' data:; \
                                 object-src 'none'; base-uri 'self'; form-action 'self'";

/// The factory's own loading screen as the entry page is served with it
/// (`shaped::booted`): a picture in place of the product's mark, a sheet
/// worn while it shows, both already written to be put in a page; and the
/// lines it says under the mark, as text (`kernel::booting`).
#[derive(Debug, Default, Clone)]
pub struct Booting {
    pub picture: Option<String>,
    pub sheet: Option<String>,
    pub lines: Vec<String>,
}

/// Whether a page's address leaves the factory's own look out of its
/// window (`?nocss`, with a value or none), as the client reads it
/// (`leftOut` in the classic client's `src/ownstyle.ts`).
pub fn left_out(query: Option<&str>) -> bool {
    query.unwrap_or_default().split('&').any(|pair| {
        let name = pair.split_once('=').map_or(pair, |(name, _)| name);
        kernel::addressed::unwritten(&name.replace('+', " ")) == "nocss"
    })
}

/// The entry page with the factory's own loading screen in it: the
/// picture in place of the mark in `#booting` (said `data-own`, so that
/// the client's look of the mark is not worn by it), and the sheet as a
/// `<style id="booting-own">` at the end of the head, after the client's
/// own, which the client takes away with the screen. The lines, from the
/// one at `first`, at the end of the screen as `#booting-lines`, with the
/// style that shows them in turn as a `<style id="booting-lines-sheet">`
/// before the factory's own sheet, which may place them elsewhere. Nothing
/// where the page has no screen to put it in (a client from before), or
/// nothing is to be put there.
pub fn worn(page: &str, booting: &Booting, first: usize) -> Option<String> {
    if booting.picture.is_none() && booting.sheet.is_none() && booting.lines.is_empty() {
        return None;
    }
    const SCREEN: &str = "id=\"booting\"";
    let at = page.find(SCREEN)?;
    let mut out = String::with_capacity(page.len() + 1024);
    match &booting.picture {
        Some(picture) => {
            let begins = at + page[at..].find("<svg")?;
            let ends = begins + page[begins..].find("</svg>")? + "</svg>".len();
            if page[at..begins].contains("</div>") {
                return None;
            }
            out.push_str(&page[..at]);
            out.push_str(SCREEN);
            out.push_str(" data-own");
            out.push_str(&page[at + SCREEN.len()..begins]);
            out.push_str(picture);
            out.push_str(&page[ends..]);
        }
        None => out.push_str(page),
    }
    if !booting.lines.is_empty() {
        let screen = out.find(SCREEN)?;
        let ends = screen + out[screen..].find("</div>")?;
        out.insert_str(ends, &kernel::booting::said(&booting.lines, first));
        let head = out.find("</head>")?;
        let sheet = kernel::booting::sheet(booting.lines.len());
        out.insert_str(head, &format!("<style id=\"booting-lines-sheet\">{sheet}</style>\n  "));
    }
    if let Some(sheet) = &booting.sheet {
        let head = out.find("</head>")?;
        out.insert_str(head, &format!("<style id=\"booting-own\">{sheet}</style>\n  "));
    }
    Some(out)
}

pub async fn serve(client: &Client, uri: Uri, booting: impl FnOnce() -> Option<Booting>) -> Response {
    let Some(root) = client.dir() else {
        let page = format!(
            "<!doctype html><meta charset=utf-8><title>{name}</title>\
             <body style=\"font:16px system-ui;max-width:40rem;margin:4rem auto;padding:0 1rem\">\
             <h1>{name} is running</h1>\
             <p>The daemon is up, but it has no client to serve: {why}</p>\
             <p>The API is at <code>/api</code>; the command line does everything without one.</p>",
            name = brand::DISPLAY,
            why = no_client()
        );
        return Html(page).into_response();
    };
    let requested = uri.path().trim_start_matches('/');
    // Only a file that is inside the client's folder is looked up; anything
    // else gets the entry page.
    let (file, fallback) = match within(&root, requested) {
        Some(file) => (file, false),
        None => (root.join("index.html"), true),
    };
    // A request for a missing asset is a 404, not the entry page: serving
    // HTML where a script was asked for hides the real problem. An asset is
    // a file at the top of the client's folder or in a folder of it; any
    // other path is an address of the client's, which names a thing by
    // where it is (`/shop/docs/guides/install.md`), and no project is
    // called what a folder of the client's is (`kernel::paths`).
    if fallback && missing_asset(&root, requested) {
        return StatusCode::NOT_FOUND.into_response();
    }
    let entry = fallback || requested.is_empty() || requested == "index.html";
    match tokio::fs::read(&file).await {
        Ok(mut bytes) => {
            // The factory's own loading screen, in the page itself, so that
            // it is there from the first frame.
            if entry
                && let Some(own) = booting()
                && let Some(page) = std::str::from_utf8(&bytes)
                    .ok()
                    .and_then(|page| worn(page, &own, kernel::booting::first(own.lines.len())))
            {
                bytes = page.into_bytes();
            }
            // Built assets carry a hash in their name and never change; the
            // entry page must always be fresh.
            let cache = if requested.starts_with("assets/") {
                "public, max-age=31536000, immutable"
            } else {
                "no-cache"
            };
            let mut response =
                ([(CONTENT_TYPE, content_type(&file)), (CACHE_CONTROL, cache)], bytes).into_response();
            // The client frames only what this daemon serves. A view shown
            // in a channel is in a frame, and one that tried to go somewhere
            // else would otherwise take its frame there. And it fetches
            // nothing from anywhere else: a picture in a document somebody
            // else wrote is a request the reader's browser makes, with the
            // reader's session if it is to another port of this machine,
            // and nothing leaves the machine unasked. What is shown in a
            // frame made here (a document as a page, a view) is held to
            // the same.
            if entry {
                response
                    .headers_mut()
                    .insert(CONTENT_SECURITY_POLICY, HeaderValue::from_static(CLIENT_POLICY));
            }
            response
        }
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}
