//! What the daemon answers, gzipped for whoever says they take it (card
//! 1296).
//!
//! The client is some 4 MB of script and style sheet before it draws, and
//! the API's lists are JSON, which is mostly the same words again: over a
//! link between two machines (the owner's, at 50 ms and a few Mbit/s) it
//! was 6 MB and 6 s before anything was drawn, all of it sent as it was
//! written. Gzipped, the client's files are a fifth of that and the lists
//! a tenth. Gzip and no other: it is what every browser takes, and the
//! workspace already has it (`flate2`, its Rust backend); brotli would be a
//! fifth smaller again and a library the workspace has not got.
//!
//! What is compressed is what is worth it and safe to: a `GET` answered
//! `200` whole (a body of a size said beforehand, so never the event
//! stream or a file streamed in parts), of a kind that is text (script,
//! style sheets, JSON, SVG, HTML), of a kilobyte or more, not compressed
//! already and not a part (`Content-Range`). Only a `GET`, as what hands
//! out something secret once (a key made, an invitation) is answered to a
//! `POST`: a secret is never in a body whose length an onlooker could
//! learn something of by sending words beside it (the attack called
//! BREACH). Every answer that could have been compressed says `Vary:
//! Accept-Encoding`, so that nothing in between hands one asker's to
//! another.
//!
//! An answer said never to change (`immutable`: the client's files, whose
//! names carry a hash of what is in them) is compressed once, at its best,
//! and kept, up to [`KEPT_MOST`] bytes of them; the rest are compressed as
//! they go, quickly, off the threads that answer.

use std::collections::HashMap;
use std::io::Write;
use std::sync::{Arc, Mutex};

use axum::body::{Body, Bytes, HttpBody};
use axum::extract::{Request, State};
use axum::http::header::{
    ACCEPT_ENCODING, CACHE_CONTROL, CONTENT_ENCODING, CONTENT_LENGTH, CONTENT_RANGE, CONTENT_TYPE, VARY,
};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode};
use axum::middleware::Next;
use axum::response::Response;
use flate2::Compression;
use flate2::write::GzEncoder;

/// The least worth compressing: below it the gzip frame is most of what is saved.
pub const LEAST: u64 = 1024;
/// The most read into memory to compress: an answer larger is sent as it is.
pub const MOST: u64 = 64 * 1024 * 1024;
/// The most kept of the files said never to change, compressed: past it, what was kept is let go of and kept again as
/// asked. A build of the client is some 4 MB before it draws and under 20 MB whole, so a few builds fit.
pub const KEPT_MOST: usize = 48 * 1024 * 1024;
/// Above this an answer is compressed on a thread that may wait, not one that answers.
const ASIDE: usize = 64 * 1024;

/// What was compressed of the answers said never to change, by the path they were asked at.
#[derive(Default, Clone)]
pub struct Kept {
    held: Arc<Mutex<Held>>,
}

#[derive(Default)]
struct Held {
    bytes: usize,
    by_path: HashMap<String, Bytes>,
}

impl Kept {
    fn get(&self, path: &str) -> Option<Bytes> {
        self.held.lock().expect("compressed lock").by_path.get(path).cloned()
    }

    fn keep(&self, path: &str, gzipped: Bytes) {
        let mut held = self.held.lock().expect("compressed lock");
        if held.bytes + gzipped.len() > KEPT_MOST {
            held.by_path.clear();
            held.bytes = 0;
        }
        held.bytes += gzipped.len();
        if let Some(was) = held.by_path.insert(path.to_string(), gzipped) {
            held.bytes -= was.len();
        }
    }
}

/// Whether `headers` say gzip is taken: named, or `*`, with a weight that is not nothing.
pub fn takes_gzip(headers: &HeaderMap) -> bool {
    headers.get_all(ACCEPT_ENCODING).iter().filter_map(|value| value.to_str().ok()).any(|value| {
        value.split(',').any(|one| {
            let mut parts = one.split(';');
            let name = parts.next().unwrap_or_default().trim();
            let weight = parts
                .find_map(|part| part.trim().strip_prefix("q="))
                .map_or(1.0, |q| q.trim().parse::<f32>().unwrap_or(0.0));
            (name.eq_ignore_ascii_case("gzip") || name == "*") && weight > 0.0
        })
    })
}

/// Whether an answer of this kind is text, which compresses, and not the event stream, which is never held to be.
pub fn compresses(kind: &str) -> bool {
    let kind = kind.split(';').next().unwrap_or_default().trim().to_ascii_lowercase();
    if kind == "text/event-stream" {
        return false;
    }
    kind.starts_with("text/")
        || matches!(
            kind.as_str(),
            "application/json"
                | "application/javascript"
                | "application/xml"
                | "application/manifest+json"
                | "application/wasm"
                | "image/svg+xml"
        )
}

/// `bytes` gzipped at `level`.
pub fn gzip(bytes: &[u8], level: Compression) -> Vec<u8> {
    let mut encoder = GzEncoder::new(Vec::with_capacity(bytes.len() / 4 + 64), level);
    // Written to memory, which cannot fail but for want of it.
    encoder.write_all(bytes).expect("gzip into memory");
    encoder.finish().expect("gzip into memory")
}

/// The layer: every answer of the daemon's, compressed where it is worth it and whoever asked takes it.
pub async fn layer(State(kept): State<Kept>, request: Request, next: Next) -> Response {
    let asked = request.method() == Method::GET && takes_gzip(request.headers());
    let path = request.uri().path().to_string();
    let response = next.run(request).await;
    let size = response.body().size_hint().exact();
    let headers = response.headers();
    let text = headers.get(CONTENT_TYPE).and_then(|kind| kind.to_str().ok()).is_some_and(compresses);
    let whole = response.status() == StatusCode::OK
        && !headers.contains_key(CONTENT_ENCODING)
        && !headers.contains_key(CONTENT_RANGE)
        && size.is_some_and(|size| (LEAST..=MOST).contains(&size));
    if !(text && whole) {
        return response;
    }
    let (mut parts, body) = response.into_parts();
    parts.headers.append(VARY, HeaderValue::from_static("accept-encoding"));
    if !asked {
        return Response::from_parts(parts, body);
    }
    let never_changes = parts
        .headers
        .get(CACHE_CONTROL)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.contains("immutable"));
    let gzipped = match never_changes.then(|| kept.get(&path)).flatten() {
        Some(gzipped) => gzipped,
        None => {
            let Ok(bytes) = axum::body::to_bytes(body, MOST as usize).await else {
                // A body of a size said beforehand that could not be read whole: nothing is left to send of it.
                return Response::from_parts(parts, Body::empty());
            };
            let level = if never_changes { Compression::best() } else { Compression::fast() };
            let gzipped = match bytes.len() > ASIDE {
                true => {
                    let read = bytes.clone();
                    match tokio::task::spawn_blocking(move || gzip(&read, level)).await {
                        Ok(gzipped) => gzipped,
                        // The thread it was given to was lost (the daemon is stopping): sent as it is.
                        Err(_) => return Response::from_parts(parts, Body::from(bytes)),
                    }
                }
                false => gzip(&bytes, level),
            };
            let gzipped = Bytes::from(gzipped);
            if never_changes {
                kept.keep(&path, gzipped.clone());
            }
            gzipped
        }
    };
    parts.headers.remove(CONTENT_LENGTH);
    parts.headers.insert(CONTENT_ENCODING, HeaderValue::from_static("gzip"));
    Response::from_parts(parts, Body::from(gzipped))
}
