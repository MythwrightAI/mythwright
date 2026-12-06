//! three as this program ships it (`_app/three/` of the client's folder,
//! copied there by the client's build), served under every way in, so that
//! a page in a place of its own may import it from its own way in and from
//! nowhere else (card 910, C7). The name `_app/` of a way in is this
//! program's: a project's own folder of that name is not served through one.
//!
//! It is held to what any file of a way in is: the way must be there and of
//! its kind, only ordinary names inside the folder are read, and it is sent
//! with the way's own policy, `nosniff` and the header that lets a page in
//! a place of its own read it. Each load reads it again (`no-store`, as every
//! file of a way in): about 2 MB for a scene that imports three and nothing
//! else.

use std::path::{Component, Path, PathBuf};

use axum::response::{IntoResponse, Response};
use kernel::{Error, Result};

use crate::ways::{self, Kind, Ways};

/// Where three is asked for under a way in.
pub const AT: &str = kernel::importmap::THREE;

/// Where the viewer a site draws a model block in is asked for under a way in (card 910, C8): its page and its
/// script, built by the client's build beside three.
pub const VIEWER: &str = "_app/model/";

/// The file `rest` of three (what follows `_app/three/`) for whoever holds the way in `name` of `kind`; `client` is
/// the client's folder, where the build put it.
pub async fn serve(
    client: Option<PathBuf>,
    ways: &Ways,
    (kind, name): (Kind, &str),
    now: i64,
    host: Option<&str>,
    rest: &str,
) -> Result<Response> {
    served(client, AT, ways, (kind, name), now, host, rest).await
}

/// The file `rest` of the model viewer (what follows `_app/model/`), as three's are (card 910, C8): its page is sent
/// as a frame's page is, framed by anything, since the site's page that frames it is in a place of its own; and it
/// may read the `blob:` and `data:` addresses it makes of a model's pictures and buffers ([`ways::policy_viewer`]).
pub async fn viewer(
    client: Option<PathBuf>,
    ways: &Ways,
    (kind, name): (Kind, &str),
    now: i64,
    host: Option<&str>,
    rest: &str,
) -> Result<Response> {
    served(client, VIEWER, ways, (kind, name), now, host, rest).await
}

async fn served(
    client: Option<PathBuf>,
    folder: &'static str,
    ways: &Ways,
    (kind, name): (Kind, &str),
    now: i64,
    host: Option<&str>,
    rest: &str,
) -> Result<Response> {
    let way = ways.way(name, now).filter(|way| way.kind == kind);
    if way.is_none() {
        return Err(Error::not_found(
            "there is no such way in: it has run out, or the daemon has started again since. Open it again from the \
             client",
        ));
    }
    let ordinary = !rest.is_empty()
        && !rest.contains(['\\', ':'])
        && Path::new(rest).components().all(|part| matches!(part, Component::Normal(_)));
    if !ordinary {
        return Err(Error::invalid(format!("`{rest}` is not a file of three")));
    }
    let root = client
        .map(|client| client.join(folder))
        .ok_or_else(|| Error::not_found("this daemon serves no client, and so no three"))?;
    let path = rest.to_string();
    let bytes = tokio::task::spawn_blocking(move || std::fs::read(root.join(&path)))
        .await
        .map_err(|err| Error::internal(format!("reading three crashed: {err}")))?
        .map_err(|_| Error::not_found(format!("there is no file `{rest}` of three here")))?;
    let page = rest.ends_with(".html");
    let policy = match kind {
        _ if folder == VIEWER && page => ways::policy_viewer(host, &kind.into(name)),
        Kind::Site => ways::policy_sending(host, &kind.into(name)),
        _ => ways::policy(host, &kind.into(name)),
    };
    Ok((ways::sent(rest, policy), bytes).into_response())
}
