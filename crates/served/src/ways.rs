//! Ways in: how a page somebody made is served so that it can do nothing
//! as whoever looks at it. A mockup's page is served through one
//! ([`crate::mockups`]), and so is any page of a project's files
//! ([`crate::pages`]).
//!
//! Such a page may hold scripts, and they run: a prototype or a simulator
//! is no use otherwise. So it is served in a place of its own.
//!
//! **A way in.** Whoever may read what the page is made of asks for one,
//! and is given an address that holds a name nobody could guess
//! (`/mockups/in/<name>/`, `/pages/in/<name>/`). That name lets its holder
//! read the files of one folder and nothing else, for a while, and is no
//! credential: it is not a session, it opens no route of the API, and
//! what it reads it cannot change. It is how the page's own files (its
//! style sheet, its scripts and modules, its pictures, its data) are let
//! through without the session: a page in a place of its own is not sent
//! the session's cookie, so the cookie could never have fetched them.
//!
//! **A place of its own.** Everything served under a way in carries a
//! policy that makes the browser treat it as belonging to nowhere
//! (`sandbox`): it has no cookies and no storage, what it asks of this
//! daemon is asked as a stranger, and it may fetch only from its own way
//! in. That holds whether it is shown in the client's frame or opened at
//! its own address, and for every kind of file, since a picture that is a
//! drawing can hold a script too.
//!
//! Whatever is asked for is held inside the way's folder. A way in to a
//! project's pages is besides held to what the one who asked for it may
//! read there, and to what the project lists: nothing hidden, nothing in a
//! folder nothing lists (`kernel::walked::IGNORED_DIRS`).

use std::collections::HashMap;
use std::path::{Component, Path as FilePath};
use std::sync::Mutex;

use axum::http::header::{
    ACCESS_CONTROL_ALLOW_ORIGIN, CACHE_CONTROL, CONTENT_SECURITY_POLICY, CONTENT_TYPE, REFERRER_POLICY,
    X_CONTENT_TYPE_OPTIONS,
};
use axum::response::{IntoResponse, Response};
use kernel::walked::IGNORED_DIRS;
use kernel::{Error, Principal, Result};
use studio::Studio;
use studio::projects::{MAX_RAW_BYTES, resolve};

/// How long a way in lasts, in milliseconds, unless the factory was
/// started saying otherwise (`Ways::lasting`). Asked for again, one with
/// more than half of that left is given again, so that a page that shows
/// many mockups, or shows them often, does not make many. A page shown
/// longer has the one it holds kept on before it runs out (`Ways::kept_on`,
/// the client's `LiveFrame`), so that what runs in it goes on running.
pub const LASTS_MS: i64 = 60 * 60 * 1000;

/// How many ways in are kept at once. Past it, the ones that have run out
/// go first, and then the ones that will soonest.
const MOST: usize = 2048;

/// What a folder's address is: its page.
pub const PAGE: &str = "index.html";

/// Where a way in is, and what its files are held to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// One mockup's folder (`/mockups/in/<name>/`).
    Mockup,
    /// A project's pages (`/pages/in/<name>/`): held to what its reader
    /// may read of the project, and to what the project lists.
    Page,
    /// A project's site, drawn live (`/sites/in/<name>/`, [`crate::sites`]):
    /// held to what its reader may read, and its forms sent to it.
    Site,
}

impl Kind {
    /// Where the ways in of this kind are, ending in `/`.
    pub fn at(self) -> &'static str {
        match self {
            Kind::Mockup => "/mockups/in/",
            Kind::Page => "/pages/in/",
            Kind::Site => "/sites/in/",
        }
    }

    /// The address of one way in, ending in `/`.
    pub fn into(self, name: &str) -> String {
        format!("{}{name}/", self.at())
    }

    fn what(self) -> &'static str {
        match self {
            Kind::Mockup => "a mockup",
            Kind::Page => "a project's pages",
            Kind::Site => "a project's site",
        }
    }
}

/// What a way in leads to while it lasts.
#[derive(Clone, Debug)]
pub struct Way {
    pub kind: Kind,
    pub project: String,
    /// The folder, from the top of its project; `""` for the whole of it.
    pub folder: String,
    /// Who asked for it, where what it reads is held to what they may.
    pub reader: Option<Principal>,
    pub until: i64,
}

/// The ways in there are. They are kept in memory and nowhere else: a
/// daemon that starts again has none, and whoever shows a page asks again.
#[derive(Default)]
pub struct Ways {
    held: Mutex<HashMap<String, Way>>,
    /// How long each lasts where it is not `LASTS_MS`; nothing for that.
    lasts: std::sync::atomic::AtomicI64,
    /// Told each time a way in to a project's pages is opened anew, so
    /// that what follows the folders of projects whose pages are open
    /// follows its project's too (`crate::pages::follow`).
    pub opened: tokio::sync::Notify,
}

impl Ways {
    /// Has each way in opened from here last `ms`, where that is more
    /// than nothing: for a factory started saying so (`--way-lasts`),
    /// which is how a page left open past its way in is tried without
    /// waiting an hour.
    pub fn lasting(&self, ms: Option<i64>) {
        self.lasts.store(ms.filter(|ms| *ms > 0).unwrap_or(0), std::sync::atomic::Ordering::Relaxed);
    }

    /// How long a way in opened now lasts.
    pub fn lasts_ms(&self) -> i64 {
        match self.lasts.load(std::sync::atomic::Ordering::Relaxed) {
            0 => LASTS_MS,
            ms => ms,
        }
    }

    /// A way in to one mockup's folder: its name, and when it runs out.
    pub fn open(&self, project: &str, folder: &str, now: i64) -> (String, i64) {
        self.open_as(Kind::Mockup, project, folder, None, now)
    }

    /// A way in of a kind, for a reader where one is said: its name, and
    /// when it runs out. One that is there for the same, with more than
    /// half of its time left, is given again.
    pub fn open_as(
        &self,
        kind: Kind,
        project: &str,
        folder: &str,
        reader: Option<&Principal>,
        now: i64,
    ) -> (String, i64) {
        let lasts = self.lasts_ms();
        let mut held = self.held.lock().expect("ways lock");
        let there = held.iter().find(|(_, way)| {
            way.kind == kind
                && way.project == project
                && way.folder == folder
                && way.reader.as_ref() == reader
                && way.until - now > lasts / 2
        });
        if let Some((name, way)) = there {
            return (name.clone(), way.until);
        }
        held.retain(|_, way| way.until > now);
        while held.len() >= MOST {
            let Some(soonest) = held.iter().min_by_key(|(_, way)| way.until).map(|(name, _)| name.clone())
            else {
                break;
            };
            held.remove(&soonest);
        }
        let name = kernel::id::secret();
        let way = Way {
            kind,
            project: project.to_string(),
            folder: folder.to_string(),
            reader: reader.cloned(),
            until: now + lasts,
        };
        held.insert(name.clone(), way);
        drop(held);
        if kind == Kind::Page {
            self.opened.notify_one();
        }
        (name, now + lasts)
    }

    /// The way in that `holds` names (the address it was given there,
    /// `/pages/in/<name>/…`), kept on: made to last as long from now as
    /// one opened now would, where it has not run out and leads to the
    /// same folder of the same project for the same reader. Otherwise one
    /// opened as [`Ways::open_as`] opens it. Its name, and when it runs out.
    ///
    /// A page left open keeps its way in this way, so that it is not drawn
    /// again from its start under a new one as each runs out (a simulation
    /// left running went back to its start every hour). Keeping one on
    /// takes what opening one takes (whoever asks may read what it leads
    /// to, and is its reader) and its name besides; one that has run out is
    /// never brought back, and none is kept on for longer than a new one
    /// would last.
    pub fn kept_on(
        &self,
        kind: Kind,
        (project, folder): (&str, &str),
        reader: Option<&Principal>,
        holds: Option<&str>,
        now: i64,
    ) -> (String, i64) {
        let name = holds
            .and_then(|held| held.strip_prefix(kind.at())?.split('/').next())
            .filter(|name| !name.is_empty());
        if let Some(name) = name {
            let mut held = self.held.lock().expect("ways lock");
            let same = |way: &&mut Way| {
                way.kind == kind
                    && way.project == project
                    && way.folder == folder
                    && way.reader.as_ref() == reader
                    && way.until > now
            };
            if let Some(way) = held.get_mut(name).filter(same) {
                way.until = way.until.max(now + self.lasts_ms());
                return (name.to_string(), way.until);
            }
        }
        self.open_as(kind, project, folder, reader, now)
    }

    /// The project and folder a way in to a mockup leads to, while it lasts.
    pub fn leads(&self, name: &str, now: i64) -> Option<(String, String)> {
        self.way(name, now).filter(|way| way.kind == Kind::Mockup).map(|way| (way.project, way.folder))
    }

    /// The projects that a way in to their pages is open for now, by id.
    pub fn paged(&self, now: i64) -> Vec<String> {
        let held = self.held.lock().expect("ways lock");
        let mut projects: Vec<String> = held
            .values()
            .filter(|way| way.kind == Kind::Page && way.until > now)
            .map(|way| way.project.clone())
            .collect();
        projects.sort();
        projects.dedup();
        projects
    }

    /// What a way in leads to, while it lasts.
    pub fn way(&self, name: &str, now: i64) -> Option<Way> {
        let held = self.held.lock().expect("ways lock");
        held.get(name).filter(|way| way.until > now).cloned()
    }
}

/// What kind of thing a file is, by what its name ends in.
pub fn media(path: &str) -> &'static str {
    let ending = path.rsplit('.').next().unwrap_or_default().to_ascii_lowercase();
    match ending.as_str() {
        "html" | "htm" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "json" | "map" => "application/json",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "avif" => "image/avif",
        "ico" => "image/x-icon",
        "woff2" => "font/woff2",
        "woff" => "font/woff",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        "mp4" => "video/mp4",
        "webm" => "video/webm",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "txt" | "md" => "text/plain; charset=utf-8",
        "csv" => "text/csv; charset=utf-8",
        "xml" => "application/xml",
        "wasm" => "application/wasm",
        "gltf" => "model/gltf+json",
        "glb" => "model/gltf-binary",
        _ => "application/octet-stream",
    }
}

/// What everything under a way in is sent with.
///
/// `sandbox` puts the page in a place of its own: no cookies, no storage,
/// and whatever it asks of this daemon it asks as a stranger. Scripts,
/// forms and dialogs work there, since a prototype needs them; a form is
/// sent nowhere. Then it may fetch from its own way in and from nowhere
/// else, this daemon's API included. `host` is what the browser asked
/// this daemon as, taken only when it is plainly an address.
///
/// Its own way in is written with its scheme. A page in a sandbox has no
/// origin of its own to take a scheme from, and WebKit (the desktop
/// window's engine) then matches a source written without one to nothing,
/// refusing the page's own scripts and styles; written `http://`, it also
/// matches the same address over `https`.
pub fn policy(host: Option<&str>, own: &str) -> String {
    policy_with(host, own, false)
}

/// What a site's way in is sent with: [`policy`], with its forms sent to
/// its own way in, where the factory keeps what they send ([`crate::sites`]).
pub fn policy_sending(host: Option<&str>, own: &str) -> String {
    policy_with(host, own, true)
}

/// What a page of a project run among a topic's words on a site's way in
/// is sent with ([`crate::sites`]): [`policy`], framed by anything. The
/// site's page that frames it is in a place of its own (`sandbox`), whose
/// origin is no origin, so that `frame-ancestors 'self'` refuses it
/// whatever it is; and what is framed is in a place of its own too, so
/// that a page framing it reaches nothing of it but what it shows.
pub fn policy_framed(host: Option<&str>, own: &str) -> String {
    let policy = policy(host, own);
    policy.trim_end_matches("; frame-ancestors 'self'").to_string()
}

/// What the page of the program's own model viewer is sent with (`_app/model/index.html`, card 910, C8):
/// [`policy_framed`], and its own `blob:` and `data:` addresses read beside its way in. three makes a binary glTF's
/// pictures into `blob:` addresses and reads a glTF's buffers held in `data:` ones, each fetched; both are what the
/// page holds itself, and neither reaches another address. The one page of the program's own whose policy is not a
/// frame's.
pub fn policy_viewer(host: Option<&str>, own: &str) -> String {
    policy_framed(host, own).replacen("connect-src ", "connect-src blob: data: ", 1)
}

fn policy_with(host: Option<&str>, own: &str, sending: bool) -> String {
    let plain = |host: &&str| {
        !host.is_empty() && host.chars().all(|c| c.is_ascii_alphanumeric() || ".-:[]".contains(c))
    };
    let own = match host.filter(plain) {
        Some(host) => format!("http://{host}{own}"),
        None => String::new(),
    };
    let forms = if sending && !own.is_empty() { own.clone() } else { "'none'".to_string() };
    format!(
        "sandbox allow-scripts allow-forms allow-modals; default-src 'none'; \
         script-src {own} 'unsafe-inline' 'unsafe-eval'; style-src {own} 'unsafe-inline'; \
         img-src {own} data: blob:; font-src {own} data:; media-src {own} data: blob:; \
         connect-src {own}; frame-src {own}; worker-src 'none'; \
         form-action {forms}; base-uri 'none'; frame-ancestors 'self'"
    )
}

/// Whether a path, as it is written from the top of a project, is one a
/// project's pages may be served from: nothing hidden and nothing in a
/// folder nothing lists. Refused, it says why.
pub fn listed(path: &str) -> Result<()> {
    let parts: Vec<&str> = path.split(['/', '\\']).filter(|part| !part.is_empty()).collect();
    let last = parts.len().saturating_sub(1);
    for (at, part) in parts.iter().enumerate() {
        if part.starts_with('.') {
            return Err(Error::denied(format!(
                "`{path}` is hidden (`{part}`): a project's pages are served only from what it lists"
            )));
        }
        if at < last && IGNORED_DIRS.iter().any(|never| never.eq_ignore_ascii_case(part)) {
            return Err(Error::denied(format!(
                "`{path}` is in `{part}/`, a folder a project's files never list, and a page is served \
                 nothing from it. Put what the page uses in a folder of its own"
            )));
        }
    }
    Ok(())
}

/// A file of what a way in leads to, for whoever holds the way in: `host`
/// is what the browser asked this daemon as.
pub async fn serve(
    studio: &Studio,
    ways: &Ways,
    kind: Kind,
    now: i64,
    host: Option<&str>,
    name: &str,
    path: &str,
) -> Result<Response> {
    let gone = || {
        Error::not_found(format!(
            "there is no such way in to {}: it has run out, or the daemon has started again since. Open it \
             again from the client, or at its own address",
            kind.what()
        ))
    };
    let way = ways.way(name, now).filter(|way| way.kind == kind).ok_or_else(gone)?;
    // A folder's address is its page.
    let wanted = match path {
        "" => PAGE.to_string(),
        path if path.ends_with('/') => format!("{path}{PAGE}"),
        path => path.to_string(),
    };
    // Only ordinary names: nothing that goes up, starts again from the
    // top, or could be read as either on another system.
    let ordinary = !wanted.contains(['\\', ':'])
        && FilePath::new(&wanted).components().all(|part| matches!(part, Component::Normal(_)));
    if !ordinary {
        return Err(Error::invalid(format!(
            "`{wanted}` is not a file here: only what is in its own folder is shown"
        )));
    }
    let within =
        |rest: &str| if way.folder.is_empty() { rest.to_string() } else { format!("{}/{rest}", way.folder) };
    if let Some(reader) = &way.reader {
        listed(&within(&wanted))?;
        studio.projects.may_read_path(&way.project, &within(&wanted), reader).await?;
    }
    let dir = studio
        .projects
        .dir_of(&way.project)
        .ok_or_else(|| Error::not_found(format!("there is no project `{}`", way.project)))?;
    let (root, asked, held) = (dir.join(&way.folder), wanted.clone(), way.reader.is_some());
    let bytes = tokio::task::spawn_blocking(move || -> Result<Vec<u8>> {
        // Against the way's own folder, so that a link in it that leads
        // elsewhere is not followed out of it.
        let target = resolve(&root, &asked)?;
        if held {
            // And as it is on the disk, links followed: a link to a folder
            // nothing lists is not a way into it.
            let real = kernel::whole::whole(&target).ok();
            let inside = real
                .zip(kernel::whole::whole(&root).ok())
                .and_then(|(real, root)| kernel::whole::under(&real, &root));
            listed(&inside.map(|rest| rest.to_string_lossy().replace('\\', "/")).unwrap_or_default())?;
        }
        let meta = std::fs::metadata(&target)
            .ok()
            .filter(|meta| meta.is_file())
            .ok_or_else(|| Error::not_found(format!("there is no file `{asked}` here")))?;
        if meta.len() > MAX_RAW_BYTES {
            return Err(Error::invalid(format!(
                "`{asked}` is too large to show here ({} bytes)",
                meta.len()
            )));
        }
        Ok(std::fs::read(&target)?)
    })
    .await
    .map_err(|err| Error::internal(format!("reading the files of a way in crashed: {err}")))??;
    let bytes = mapped(&wanted, bytes, &kind.into(name));
    Ok((sent(&wanted, policy(host, &kind.into(name))), bytes).into_response())
}

/// What every file of a way in is sent with: `policy` is its own.
pub fn sent(wanted: &str, policy: String) -> [(axum::http::HeaderName, String); 6] {
    [
        (CONTENT_TYPE, media(wanted).to_string()),
        (X_CONTENT_TYPE_OPTIONS, "nosniff".to_string()),
        (CONTENT_SECURITY_POLICY, policy),
        // The address holds the way in: it is told to nobody the page
        // sends its reader on to.
        (REFERRER_POLICY, "no-referrer".to_string()),
        (CACHE_CONTROL, "no-store".to_string()),
        // A page in a place of its own asks for its own files as a
        // stranger would. They are let through to whoever holds the way
        // in, which is all that reading them ever took.
        (ACCESS_CONTROL_ALLOW_ORIGIN, "*".to_string()),
    ]
}

/// A page sent through the way in at `own` (`/pages/in/<name>/`), with the one import map that names the three this
/// program ships there (`kernel::importmap`, card 910): anything else, or a page that is to be sent as it is, as it
/// was read.
pub fn mapped(wanted: &str, bytes: Vec<u8>, own: &str) -> Vec<u8> {
    if !media(wanted).starts_with("text/html") {
        return bytes;
    }
    let Ok(html) = std::str::from_utf8(&bytes) else { return bytes };
    match kernel::importmap::mapped(html, &format!("{own}{}", kernel::importmap::THREE)) {
        Some(mapped) => mapped.into_bytes(),
        None => bytes,
    }
}
