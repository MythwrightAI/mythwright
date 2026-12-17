//! What a request carries of who it is: its token, in a bearer header or
//! the browser's cookie, and the page that asks for it where the address
//! may say that (`by`). Read by the daemon (`api::state`) before anything
//! else; it came out of there when that crate was at its ceiling.

use axum::http::header::{AUTHORIZATION, COOKIE};
use axum::http::request::Parts;

/// The header a page of this daemon's own sends its key in, beside the
/// browser's cookie (`studio::Came`).
pub const PAGE_KEY: &str = "x-page-key";

/// What a request says of the door it came through, where it is one that says (the command line says
/// [`COMMAND_LINE`]): only what is kept of what it made (`project.created`'s `through`, card 1462), never who it is
/// or what it may do, which its credential alone says.
pub const DOOR: &str = "x-door";
/// What the command line says it is, as [`DOOR`].
pub const COMMAND_LINE: &str = "command line";

/// The token a request carries and whether it came in a browser's cookie:
/// a bearer token, or the cookie called `cookie` and no other the browser
/// sent.
pub fn carried(parts: &Parts, cookie: &str) -> Option<(String, bool)> {
    if let Some(value) = parts.headers.get(AUTHORIZATION).and_then(|value| value.to_str().ok())
        && let Some(token) = value.strip_prefix("Bearer ")
    {
        return Some((token.trim().to_string(), false));
    }
    let cookies = parts.headers.get(COOKIE)?.to_str().ok()?;
    cookies.split(';').find_map(|pair| {
        let (name, value) = pair.trim().split_once('=')?;
        (name == cookie).then(|| (value.to_string(), true))
    })
}

/// The token a request carries, however it came.
pub fn token_of(parts: &Parts, cookie: &str) -> Option<String> {
    carried(parts, cookie).map(|(token, _)| token)
}

/// The address of a request, without where the API begins.
fn asked_at(parts: &Parts) -> &str {
    let path = parts.uri.path();
    path.strip_prefix("/api").unwrap_or(path)
}

/// What says, in the address, which page asks: `by`.
pub const SHOWN: &str = "by";

/// What a request the client's page has its browser make says in its
/// address beside the cookie (`by`), where it is one that only reads and
/// cannot carry the page's key: a file or a picture shown, something
/// attached, the stream of events, a page of a library and what its links
/// lead to, a mockup's, a page's or a project site's own address (card 1288). Said anywhere else, it is not heard:
/// an address is no way to ask for anything that changes something.
pub fn shown(parts: &Parts) -> Option<String> {
    // The kinds of address, each exactly: a project's file as it is,
    // something attached, the stream, a library's pages, a mockup's
    // address, a page's address, a project site's address, a picture or font the factory's own
    // stylesheet names, a file of this machine followed as it grows, what the factory spends followed under Measurements, a site's icon before a link, a bookmark's picture,
    // the page that frames a site beside a page, a window of a project's captured exports saved as a file, and the
    // picture of one of the factory's own emoji. Not anything that begins or ends as one of them
    // does (a project that is called `raw`, an attachment shown as a page,
    // which the page asks for with its key). What is under a way
    // in asks for no one at all (`served::ways`).
    let parts_of: Vec<&str> = asked_at(parts).split('/').filter(|part| !part.is_empty()).collect();
    let fetched = matches!(
        parts_of.as_slice(),
        ["projects", _, "raw"]
            | ["attachments", _]
            | ["events"]
            | ["library", _, _, ..]
            | ["mockups", _]
            | ["pages", _, _, ..]
            | ["sites", _]
            | ["parts", "style", "file"]
            | ["machine", "follow"]
            | ["metrics", "resources", "follow"]
            | ["icons", _]
            | ["bookmarks", "picture" | "framed"]
            | ["projects", _, "telemetry", "captured"]
            | ["emoji", _]
    );
    if parts.method != axum::http::Method::GET || !fetched {
        return None;
    }
    let query = parts.uri.query()?;
    query.split('&').find_map(|pair| {
        let (name, said) = pair.split_once('=')?;
        (name == SHOWN).then(|| said.to_string())
    })
}
