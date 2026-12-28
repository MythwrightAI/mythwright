//! Something attached to a message or a record, as it is served: a file
//! of a project posted as that file, a copy made one, the file handed to
//! whoever may read it, and a page shown in a box of its own.
//!
//! **Recognised here.** Whoever attaches something may say where they
//! have it (`from`, the whole path as their system has it: the command
//! line says it of a file it is handed). Where that is a file of the
//! channel's project (of a channel that is no project's, of the project
//! whose folder holds it), which whoever attaches opens and may read, and
//! the bytes they sent are what that file holds as the daemon reads it,
//! nothing is kept beside the database: the attachment names the file by
//! its project and path (`talk::attachments::Posted`). Anything else is
//! kept as a copy, as it always was, a file of a project they do not open
//! among it: they had its bytes, and what it becomes is not theirs to
//! read. The bytes are held to the file so that a path that
//! only reads the same on another device names nothing of this one's.
//!
//! **Read as whoever reads.** What such a file is now, and how big, is
//! read when the message is read and as the reader may read that file
//! ([`seen`], by `studio::posted::standing`): `there` with its size,
//! `gone`, or `kept` from them. Whether they open its project is asked
//! first (decision 0012): to somebody who does not, the attachment says its
//! own name and that it is kept from them, and nothing of the project, the
//! path or the size. One that is gone says where it went, where that is the
//! Trash and they could read it there (`Projects::in_trash`): its row
//! there, and whether they may give it back. Its bytes are handed through
//! the same questions: the project opened, `projects:read` and
//! `Projects::may_read_path`.
//!
//! **Whoever posts is told** where not everybody who reads the channel will
//! read the file (`Agents::kept_from_some`): that there is somebody, and never
//! who. A copy is how a file is handed to them all.
//!
//! **A copy made a file of a project** (`POST /attachments/{id}/project`):
//! written among the project's files through the door that writes a new
//! one (`Projects::write_new`, which asks `projects:write` and refuses
//! where anything is there), and the attachment then made to name it in
//! one write with what is said of it (`Channels::placed_file`), so that
//! the message names the file from then on.
//!
//! **Handed over.** A file is shown where a browser draws it without
//! running anything, and is otherwise to be saved ([`file_of`]); a page
//! is shown in a box with no origin of its own ([`view`]).
//!
//! It came out of the daemon (`api`) when that crate was at its ceiling:
//! its routes (`routes/posted.rs`, `channelled/src/channels.rs`) are each a call of
//! what is here, handed the studio and whoever asks.

use std::path::Path as FsPath;

use axum::http::StatusCode;
use axum::http::header::{
    ACCEPT_RANGES, CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_RANGE, CONTENT_SECURITY_POLICY, CONTENT_TYPE,
    REFERRER_POLICY, X_CONTENT_TYPE_OPTIONS,
};
use axum::response::{IntoResponse, Response};
use kernel::{Error, Principal, Result};
use studio::posted::standing;
use studio::{Attachment, Channel, Message, Posted, Studio};

/// The file of `project` and its path that `from` is, where it is one of
/// `channel`'s project (or of a channel that is no project's, the project
/// whose folder holds it, the deepest), `who` opens that project and may
/// read the file, and what it holds is `bytes`.
pub async fn recognised(
    studio: &Studio,
    who: &Principal,
    channel: &Channel,
    from: &str,
    bytes: &[u8],
) -> Option<(String, String)> {
    who.require("projects:read").ok()?;
    let from = FsPath::new(from);
    let candidates: Vec<String> = match &channel.project {
        Some(project) => vec![project.clone()],
        None => studio.projects.list().await.ok()?.into_iter().map(|project| project.id).collect(),
    };
    let mut found: Option<(String, String)> = None;
    for project in candidates {
        let Some(root) = studio.projects.dir_of(&project).and_then(|dir| kernel::whole::whole(&dir).ok())
        else {
            continue;
        };
        let Some(rest) = kernel::whole::under(from, &root) else { continue };
        let names: Vec<String> =
            rest.components().map(|part| part.as_os_str().to_string_lossy().into_owned()).collect();
        if names.is_empty() {
            continue;
        }
        let path = names.join("/");
        // The deepest folder that holds it, where projects' folders are one in another.
        if found.as_ref().is_some_and(|(_, was)| was.len() <= path.len()) {
            continue;
        }
        found = Some((project, path));
    }
    let (project, path) = found?;
    // Asked of the project whose the file is, and not before of each: one of a project they do not open, in a folder
    // of one they do, is no file of the wider one to name either.
    if !who.opens(&project) {
        return None;
    }
    studio.projects.may_read_path(&project, &path, who).await.ok()?;
    let there = studio.projects.read_bytes(&project, &path).await.ok()?;
    (there == bytes).then_some((project, path))
}

/// Says of something attached that names a file what that file is now,
/// as `who` may read it: to somebody who does not open its project, that it
/// is kept from them, and neither which project nor where. A copy is as it
/// is.
pub async fn seen(studio: &Studio, who: &Principal, attachment: &mut Attachment) {
    let Some(file) = attachment.file.as_mut() else { return };
    if !who.opens(&file.project) {
        (*file, attachment.size) = (Posted::withheld(), 0);
        return;
    }
    let (state, size) = standing(studio, who, file).await;
    file.state = Some(state);
    attachment.size = size;
    // A file that went is said to be in the Trash where it is there and theirs to know of, with whether they may
    // give it back: never a link that hands over nothing (card 1067).
    if state == "gone"
        && let Some(trashed) = studio.projects.in_trash(&file.project, &file.path, who).await
    {
        (file.trash, file.restores) = (Some(trashed.id), trashed.may);
    }
}

/// The same of everything attached to each of `messages`.
pub async fn seen_all(studio: &Studio, who: &Principal, messages: &mut [Message]) {
    for message in messages {
        for attachment in &mut message.attachments {
            seen(studio, who, attachment).await;
        }
    }
}

/// What the file something attached names holds, for `who`: refused as
/// reading that project's file is refused them, and said to be gone where
/// it is. Somebody who does not open its project is told no more than that
/// it is kept from them, whether it is there or not.
pub async fn bytes_of(studio: &Studio, who: &Principal, found: &Attachment) -> Result<Vec<u8>> {
    let file = found.file.as_ref().expect("a file of a project");
    if !who.opens(&file.project) {
        return Err(Error::denied(format!(
            "`{}` is a file of a project you do not open, so it is kept from you: whoever posted it can post a copy",
            found.name
        )));
    }
    who.require("projects:read")?;
    let projects = &studio.projects;
    let gone = || Error::not_found(format!("`{}` of `{}` is no longer there", file.path, file.project));
    if projects.dir_of(&file.project).is_none() {
        return Err(gone());
    }
    projects.may_read_path(&file.project, &file.path, who).await?;
    projects.read_bytes(&file.project, &file.path).await.map_err(|error| match error.kind {
        kernel::ErrorKind::NotFound => gone(),
        _ => error,
    })
}

/// Writes a copy attached to a message among the files of `project`, at
/// `path`, and has the message name that file from then on: what is
/// attached, as it is now.
pub async fn to_project(
    studio: &Studio,
    who: &Principal,
    id: &str,
    project: &str,
    path: &str,
) -> Result<Attachment> {
    let channels = &studio.channels;
    let channel = channels.where_attached(id, who).await?;
    let reader = channels.may_write(&channel, who).await?;
    who.require("projects:write")?;
    let path = path.trim().trim_start_matches('/');
    let (found, _) = channels.attachment_in(&reader, id).await?;
    if found.file.is_some() {
        return Err(talk::posted::already(&found, who));
    }
    // Said plainly before anything is written: a path that leads out of the project is no file of it.
    studio::docs::Doc::file(project, path)?;
    // The project is named in the body, where the layer holds nobody to it: one they do not open is none there.
    if !who.opens(project) {
        return Err(Error::not_found(format!("there is no project `{project}`")));
    }
    studio.projects.get(project).await?;
    let bytes = tokio::fs::read(channels.attachments.path(&found.id))
        .await
        .map_err(|_| Error::not_found(format!("the file of `{}` is no longer here", found.name)))?;
    studio.projects.write_new(project, path, bytes, who).await?;
    let mut placed = channels.placed_file(&reader, id, project, path, who).await?;
    seen(studio, who, &mut placed).await;
    Ok(placed)
}

/// What a view is held to, wherever it is opened: it runs in a box with no
/// origin of its own, so it has nobody's session and can read nothing of
/// the client; it may run its own scripts and those that are served beside
/// the client; and it reaches nothing over the network.
pub const VIEW_POLICY: &str = "sandbox allow-scripts; default-src 'none'; script-src 'unsafe-inline' 'self'; \
                           style-src 'unsafe-inline'; img-src data: blob:; media-src data: blob:; \
                           font-src data:; form-action 'none'; base-uri 'none'";

/// Put ahead of a view's own page. It gives the page the reader's colours
/// as they are told to it (`--text`, `--accent` and the rest, and a
/// `theme` event when they change), a plain starting look, and tells the
/// channel how tall the page is so that it is given that much room, and
/// that Escape was pressed in it where the page did not take it, so that a
/// viewer it fills can be closed from it (card 1680). It can say nothing
/// to the channel but that. It asks for the colours only
/// once the page's own scripts have run, so that one listening for them
/// is listening by the time they come.
const VIEW_START: &str = r#"<!doctype html><meta charset="utf-8">
<style>html{color-scheme:light dark}body{margin:0;padding:12px;font:13px/1.5 system-ui,sans-serif;color:var(--text,CanvasText);background:transparent}</style>
<script>(()=>{const id="__ID__",root=document.documentElement,say=(m)=>parent.postMessage(Object.assign({view:id},m),"*"),
size=()=>say({height:Math.ceil(root.getBoundingClientRect().height)});
addEventListener("message",(e)=>{const t=e.source===parent&&e.data&&e.data.theme;if(!t)return;
for(const k in t.colours)root.style.setProperty("--"+k,t.colours[k]);root.style.colorScheme=t.scheme;
window.theme=t;dispatchEvent(new CustomEvent("theme",{detail:t}))});
addEventListener("DOMContentLoaded",()=>{new ResizeObserver(size).observe(root);size();say({ready:true})});
addEventListener("load",size);
addEventListener("keydown",(e)=>{if(e.key==="Escape")setTimeout(()=>e.defaultPrevented||say({escape:true}))})})();</script>
"#;

/// An attachment that is a page, as it is shown in a channel: its own
/// HTML, with a start put ahead of it, held to [`VIEW_POLICY`]. `whole`
/// leaves out the start's padding and nothing else, for a page that fills
/// the box it is in (a page's visual, card 870 A2).
pub async fn view(studio: &Studio, who: &Principal, id: &str, whole: bool) -> Result<Response> {
    let not_a_page =
        |name: &str| Error::invalid(format!("`{name}` is not a page, so there is nothing to show of it"));
    let gone = |name: &str| Error::not_found(format!("the file of `{name}` is no longer here"));
    // A page attached to a record (a topic's, put in its text) is shown as that record is read, by whoever may read it.
    let (id, page) = if studio::attaching::is_of_a_record(id) {
        let (found, path) = studio.records.attachment(id, who).await?;
        if found.media != studio::attachments::VIEW {
            return Err(not_a_page(&found.name));
        }
        (found.id, tokio::fs::read(&path).await.map_err(|_| gone(&found.name))?)
    } else {
        let (found, path) = studio.channels.attached(id, who).await?;
        if found.media != studio::attachments::VIEW {
            return Err(not_a_page(&found.name));
        }
        let page = match found.file {
            Some(_) => bytes_of(studio, who, &found).await?,
            None => tokio::fs::read(&path).await.map_err(|_| gone(&found.name))?,
        };
        (found.id, page)
    };
    let mut start = VIEW_START.replace("__ID__", &id);
    if whole {
        start = start.replace("padding:12px", "padding:0");
    }
    let body = format!("{start}{}", String::from_utf8_lossy(&page));
    let headers = [
        (CONTENT_TYPE, "text/html; charset=utf-8"),
        (X_CONTENT_TYPE_OPTIONS, "nosniff"),
        (CONTENT_SECURITY_POLICY, VIEW_POLICY),
        (CACHE_CONTROL, "private, max-age=3600"),
    ];
    Ok((headers, body).into_response())
}

/// What is shown in the page as it is: pictures a browser draws without
/// running anything, and videos and sounds it plays (the kinds the client
/// plays, `mediaKind` in the classic client's `src/context.ts`). Everything else is handed
/// over to be saved. An SVG is
/// drawn by an `<img>`, which runs nothing in it, and opened by itself is
/// held by the policy `file` sends (`sandbox`, nothing loaded): it is how a
/// diagram is shown in a topic.
const SHOWN: &[&str] = &[
    "image/png",
    "image/jpeg",
    "image/gif",
    "image/webp",
    "image/avif",
    "image/svg+xml",
    "application/pdf",
    "video/mp4",
    "video/webm",
    "video/ogg",
    "audio/mpeg",
    "audio/mp4",
    "audio/ogg",
    "audio/wav",
    "audio/x-wav",
    "audio/webm",
    "audio/flac",
    "text/plain",
];

/// The file of an attachment, for whoever may read it: the part of it
/// asked for (`range`, the request's `Range`), where one is, so that a
/// player starts a long film at once and plays it from anywhere. A copy
/// kept beside the database is read only as far as that part.
pub async fn file_of(studio: &Studio, who: &Principal, id: &str, range: Option<&str>) -> Result<Response> {
    // Something attached to a record is read as that record is, by whoever may read it.
    let (name, media, held) = if studio::attaching::is_of_a_record(id) {
        let (found, path) = studio.records.attachment(id, who).await?;
        let held = kept(&path, range).await.map_err(|_| no_longer(&found.name))?;
        (found.name, found.media, held)
    } else {
        let (found, path) = studio.channels.attached(id, who).await?;
        // A file of a project is read as that project's file, as whoever asks may read it.
        let held = match found.file {
            Some(_) => whole(bytes_of(studio, who, &found).await?, range),
            None => kept(&path, range).await.map_err(|_| no_longer(&found.name))?,
        };
        (found.name, found.media, held)
    };
    Ok(file(&name, &media, held))
}

fn no_longer(name: &str) -> Error {
    Error::not_found(format!("the file of `{name}` is no longer here"))
}

/// What of a file is handed over: its bytes, and where they are a part of
/// it, which part (`from` and `to`, counted from 0) of how many bytes.
struct Held {
    bytes: Vec<u8>,
    part: Option<(u64, u64, u64)>,
}

/// The part of `bytes` that `range` asks for, or the whole of them.
fn whole(bytes: Vec<u8>, range: Option<&str>) -> Held {
    let size = bytes.len() as u64;
    match range.and_then(|said| kernel::brought::range_of(said, size)) {
        Some((from, to)) => {
            Held { bytes: bytes[from as usize..=to as usize].to_vec(), part: Some((from, to, size)) }
        }
        None => Held { bytes, part: None },
    }
}

/// The part of the file at `path` that `range` asks for, read from disk as
/// far as that part and no further, or the whole file.
async fn kept(path: &FsPath, range: Option<&str>) -> std::io::Result<Held> {
    use tokio::io::{AsyncReadExt, AsyncSeekExt};
    let size = tokio::fs::metadata(path).await?.len();
    let Some((from, to)) = range.and_then(|said| kernel::brought::range_of(said, size)) else {
        return Ok(Held { bytes: tokio::fs::read(path).await?, part: None });
    };
    let mut opened = tokio::fs::File::open(path).await?;
    opened.seek(std::io::SeekFrom::Start(from)).await?;
    let mut bytes = vec![0; (to - from + 1) as usize];
    opened.read_exact(&mut bytes).await?;
    Ok(Held { bytes, part: Some((from, to, size)) })
}

/// A file attached, as it is handed to whoever may read it: shown where a
/// browser draws it without running anything, and otherwise to be saved;
/// the part of it asked for where a part is (`kernel::brought::range_of`,
/// as a project's file is handed over), and the whole of it otherwise.
fn file(name: &str, media: &str, held: Held) -> Response {
    let shown = SHOWN.contains(&media);
    // A name is put in a header: only what cannot break out of it.
    let name: String =
        name.chars().map(|c| if c.is_ascii_graphic() && c != '"' && c != '\\' { c } else { '_' }).collect();
    let headers = [
        (CONTENT_TYPE, if shown { media.to_string() } else { "application/octet-stream".to_string() }),
        (X_CONTENT_TYPE_OPTIONS, "nosniff".to_string()),
        (CONTENT_SECURITY_POLICY, "sandbox; default-src 'none'; style-src 'unsafe-inline'".to_string()),
        // Its address says which page asked (`by`): nothing it leads to is told where it was led from.
        (REFERRER_POLICY, "no-referrer".to_string()),
        (
            CONTENT_DISPOSITION,
            format!("{}; filename=\"{name}\"", if shown { "inline" } else { "attachment" }),
        ),
        (ACCEPT_RANGES, "bytes".to_string()),
    ];
    match held.part {
        Some((from, to, size)) => {
            let part = [(CONTENT_RANGE, format!("bytes {from}-{to}/{size}"))];
            (StatusCode::PARTIAL_CONTENT, headers, part, held.bytes).into_response()
        }
        None => (headers, held.bytes).into_response(),
    }
}
