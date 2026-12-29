//! Mockups, served: a page somebody made to try an idea with, shown so
//! that it can do nothing as whoever looks at it.
//!
//! A mockup is a folder of plain web files (`studio::mockups`). Its page
//! may hold scripts, and they run: a prototype is no use otherwise. So it
//! is served in a place of its own.
//!
//! **A way in.** Whoever may read the project's records asks for one
//! (`POST /api/mockups/way`), and is given an address that holds a name
//! nobody could guess: `/mockups/in/<name>/`. That name lets its holder
//! read the files of that one mockup's folder and nothing else, for a
//! while, and is no credential: it is not a session, it opens no route of
//! the API, and what it reads it cannot change. It is how the page's own
//! files (its style sheet, its scripts, its pictures) are let through
//! without the session: a page in a place of its own is not sent the
//! session's cookie, so the cookie could never have fetched them.
//!
//! **A place of its own.** Everything served under a way in carries a
//! policy that makes the browser treat it as belonging to nowhere
//! (`sandbox`): it has no cookies and no storage, what it asks of this
//! daemon is asked as a stranger, and it may fetch only from its own way
//! in. That holds whether it is shown in the client's frame or opened at
//! its own address, and for every kind of file, since a picture that is a
//! drawing can hold a script too.
//!
//! **An address of its own.** `/mockups/<id>` is where a mockup is opened
//! outside the client, on a phone say, by whoever is signed in and may
//! read the project: it makes a way in and sends the browser there.
//!
//! Whatever is asked for is held inside the mockup's folder. What a way
//! in is, and what everything under one is sent with, is [`crate::ways`],
//! which a project's pages are served through too.
//!
//! It came out of the daemon (`api::mockups`, which keeps the routes,
//! each a call of this) when that crate was at its ceiling, handed the
//! studio and the ways in there are.

use kernel::{Error, Principal, Result};
use studio::mockups::{folder_of, name_of};
use studio::{Collection, Store, Studio};

pub use crate::ways::Ways;
use crate::ways::{self, Kind};

/// The mockup known by `id`, for someone who may read it: its collection
/// and its folder, from the top of its project. One they do not open is
/// refused as one that is not there.
pub async fn mockup(studio: &Studio, who: &Principal, id: &str) -> Result<(Collection, String)> {
    who.require("records:read")?;
    let (collection, _) = studio.collections.record_for(id, who).await?;
    let name = name_of(&collection, id).filter(|_| collection.store == Store::Mockups).ok_or_else(|| {
        Error::not_found(format!(
            "`{id}` is not a mockup: it is a record of `{}`, which has no page to show",
            collection.name
        ))
    })?;
    let folder = folder_of(&collection, &name);
    Ok((collection, folder))
}

/// The address of a way in.
pub fn way_into(name: &str) -> String {
    Kind::Mockup.into(name)
}

/// A file of the mockup a way in leads to, for whoever holds the way in:
/// `host` is what the browser asked this daemon as.
pub async fn serve(
    studio: &Studio,
    ways: &Ways,
    now: i64,
    host: Option<&str>,
    name: &str,
    path: &str,
) -> Result<axum::response::Response> {
    ways::serve(studio, ways, Kind::Mockup, now, host, name, path).await
}
