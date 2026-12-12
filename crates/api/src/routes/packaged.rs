//! A package as `POST /api/packages` is given it, beside one that came with
//! the program (taken by its name): its manifest's text and the files of
//! its folder (`source`, `files`), or an archive of its folder (`archive`,
//! its bytes in base64), each with where it was (`path`) and the SHA-256
//! it is to have (`sha256`). An archive is refused without one; a folder's
//! is checked where it is given. And an installed package as it is listed,
//! with where it came from.

use std::collections::BTreeMap;

use agents::origin::{self, Given};
use base64::Engine;
use kernel::Error;
use serde_json::{Value, json};

use super::{required, text};
use crate::state::App;

/// What an archive sent may come to in a body, in base64, with room for the rest.
pub const MOST_BODY: usize = agents::archived::MOST_SENT / 3 * 4 + 64 * 1024;

/// The manifest, the files beside it and where they came from, of a package
/// given by its text or as an archive; one whose SHA-256 is not the one it
/// was given with is refused, and so is an archive given none.
pub fn given(body: &Value) -> Result<(String, BTreeMap<String, String>, Given), Error> {
    let path = text(body, "path").map(str::to_string);
    let sha256 = text(body, "sha256");
    if let Some(archive) = text(body, "archive") {
        let bytes = base64::engine::general_purpose::STANDARD.decode(archive.trim()).map_err(|_| {
            Error::invalid("`archive` is the archive's bytes in base64, and this is not base64")
        })?;
        let Some(sha256) = sha256 else {
            return Err(Error::invalid(format!(
                "an archive is installed with its SHA-256 (`{} package add <archive> --sha256 <hex>`), as \
                 whoever made it published it, so that one changed on the way is refused; nothing was installed",
                brand::CLI
            )));
        };
        let actual = origin::sha256(&bytes);
        origin::matches("archive", Some(sha256), &actual).map_err(Error::invalid)?;
        let unpacked = agents::archived::unpack(&bytes)
            .map_err(|why| Error::invalid(format!("{why}; nothing was installed")))?;
        let given = Given { from: "archive".into(), path, archive: Some(actual) };
        return Ok((unpacked.manifest, unpacked.beside, given));
    }
    let source = required(body, "source")?.to_string();
    // The files of the package's folder beside its manifest, by where
    // each is in it: what its manifest names is kept.
    let beside: BTreeMap<String, String> =
        serde_json::from_value(body.get("files").cloned().unwrap_or_else(|| json!({})))
            .map_err(|_| Error::invalid("`files` is each file's place in the package and its text"))?;
    origin::matches("package", sha256, &origin::files(&source, &beside)).map_err(Error::invalid)?;
    let from = match text(body, "from") {
        Some(from @ ("folder" | "file")) => from.to_string(),
        Some(other) => {
            return Err(Error::invalid(format!(
                "`from` says where a package's text came from, `folder` or `file`, not `{other}`"
            )));
        }
        None if path.is_some() => "folder".into(),
        None => "text".into(),
    };
    Ok((source, beside, Given { from, path, archive: None }))
}

/// An installed package as it is listed, with where it came from (none for one installed before that was kept).
pub fn listed(app: &App, extension: &agents::Extension) -> Value {
    let mut info = extension.listed();
    info["origin"] =
        app.agents.origin(&extension.name).map_or(Value::Null, |kept| kept.listed(&extension.source));
    info
}
