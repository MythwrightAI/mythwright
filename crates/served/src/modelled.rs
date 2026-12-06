//! A model a page of a site draws (card 910, C8): its file and the files a glTF names beside it, written under
//! `assets/_files/<project>/` and served there by the live preview, each read as a frame's file is (as whoever reads
//! the site may read it, `sitetopics::framed`); and the viewer it is drawn in (`_app/model/`), written once at the
//! site's top with the parts of three it imports, where a page has a model.
//!
//! A glTF a site cannot decode (Draco, KTX2 needed) or that names a file elsewhere is said in the notes, as its
//! frame says it on the site.

use std::path::Path;

use kernel::{Principal, gltf};
use studio::Studio;

use crate::sitetopics;
use crate::three::VIEWER;

/// The model `path` of `project` and what a glTF names beside it, each its path in the site and its bytes, as `who`
/// may read it: nothing where the model itself is not theirs to read, or not there.
pub async fn of(
    studio: &Studio,
    (project, path): (&str, &str),
    at: &str,
    who: &Principal,
) -> Option<(Vec<u8>, Vec<(String, Vec<u8>)>)> {
    let bytes = sitetopics::framed(studio, project, path, who).await?;
    let mut beside = Vec::new();
    if let Some(json) = json_of(path, &bytes) {
        let folder = at.strip_suffix(path).unwrap_or_default();
        for file in gltf::neighbours(&json, path).0 {
            if let Some(more) = sitetopics::framed(studio, project, &file, who).await {
                beside.push((format!("{folder}{file}"), more));
            }
        }
    }
    Some((bytes, beside))
}

/// The JSON of a glTF at `path`, where it is one and reads.
fn json_of(path: &str, bytes: &[u8]) -> Option<serde_json::Value> {
    let lower = path.to_ascii_lowercase();
    let binary = lower.ends_with(".glb");
    (binary || lower.ends_with(".gltf")).then(|| gltf::json_of(bytes, binary, path).ok()).flatten()
}

/// What the notes say of a model a page of the site draws, read as `who` reads it: one it cannot decode, or one that
/// names a file elsewhere.
pub async fn notes_of(studio: &Studio, (project, path): (&str, &str), who: &Principal) -> Vec<String> {
    let Some(bytes) = sitetopics::framed(studio, project, path, who).await else { return Vec::new() };
    let Some(json) = json_of(path, &bytes) else { return Vec::new() };
    let mut notes = Vec::new();
    if let Some(what) = gltf::undecoded(&json) {
        notes.push(format!(
            "The model `{path}` of `{project}` needs {what} decoded, which a site cannot do: its frame says so. Save it \
             uncompressed, or with meshopt, and its pictures as PNG or JPEG."
        ));
    }
    let elsewhere = gltf::neighbours(&json, path).1;
    if !elsewhere.is_empty() {
        notes.push(format!(
            "The model `{path}` of `{project}` reads {}, which is not in the project: nothing is fetched from anywhere \
             else, so its frame says so.",
            elsewhere.join(", ")
        ));
    }
    notes
}

/// The viewer's files and the parts of three it imports, each its path at the site's top and its bytes, read from
/// the client's folder `client` as its build put them.
pub fn viewer_files(client: &Path) -> Vec<(String, Vec<u8>)> {
    let mut files = Vec::new();
    for name in ["index.html", "viewer.js"] {
        if let Ok(bytes) = std::fs::read(client.join(VIEWER).join(name)) {
            files.push((format!("{VIEWER}{name}"), bytes));
        }
    }
    let script: Vec<Vec<u8>> =
        files.iter().filter(|(path, _)| path.ends_with(".js")).map(|(_, bytes)| bytes.clone()).collect();
    files.extend(crate::exported::three_for(client, &script));
    files
}

/// What the notes say of a site with models: how it is to be served, since its viewer reads them as a stranger.
pub const SERVED: &str = "A model on a page here is drawn in a frame that reads its files as a stranger: serve the site \
                          over http from a host that answers `Access-Control-Allow-Origin: *` for `_app/` and \
                          `assets/_files/`. Opened from the disk, or from a host that does not, its models are not drawn.";
