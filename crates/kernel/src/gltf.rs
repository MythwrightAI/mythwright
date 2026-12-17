//! What a glTF reads beside itself, and what it needs decoded, read from its
//! bytes as the client reads them (the classic client's `src/model/known.ts`), case for case
//! (`crates/kernel/tests/cases/gltfcases.json`): what a site writes beside a model, and
//! what it says it cannot draw (card 910, C8).
//!
//! **Beside it.** A `.gltf` is JSON that names its buffers and pictures by
//! addresses from where it is (`scene.bin`, `textures/wood.png`); a `.glb`
//! holds them in its own bytes, and may name some too. Each address is
//! found from the model's folder, within the project; one held in the
//! address (`data:`) is read from there; one that leads elsewhere, or above
//! the project's top, is never read.
//!
//! **Decoded where.** A model whose meshes are compressed with Draco, or
//! whose pictures must be KTX2, is decoded in a worker, which a site's frame
//! may not make (`worker-src 'none'`): a site does not draw it. KTX2 only
//! used, with other pictures beside it, still draws.

use serde_json::Value;

/// The extension a model compressed with Draco says it uses.
pub const DRACO: &str = "KHR_draco_mesh_compression";
/// The extension a model whose pictures must be KTX2 says it needs.
pub const KTX2: &str = "KHR_texture_basisu";

/// The JSON a glTF is, from its bytes: the file itself for a `.gltf`, the first chunk of a `.glb`. Why not, in a
/// sentence naming `name`.
pub fn json_of(bytes: &[u8], binary: bool, name: &str) -> Result<Value, String> {
    let text = if binary {
        let word = |at: usize| {
            bytes.get(at..at + 4).map(|four| u32::from_le_bytes([four[0], four[1], four[2], four[3]]))
        };
        if bytes.len() < 20 || word(0) != Some(0x4654_6c67) {
            return Err(format!("{name} is not a binary glTF: it does not begin as one does."));
        }
        let version = word(4).unwrap_or_default();
        if version != 2 {
            return Err(format!(
                "{name} is a binary glTF of version {version}, and only version 2 is drawn here."
            ));
        }
        let length = word(12).unwrap_or_default() as usize;
        if word(16) != Some(0x4e4f_534a) || 20 + length > bytes.len() {
            return Err(format!("{name} is not a whole binary glTF: what it says of itself is not in it."));
        }
        String::from_utf8_lossy(&bytes[20..20 + length]).into_owned()
    } else {
        String::from_utf8_lossy(bytes).into_owned()
    };
    let json: Value = serde_json::from_str(&text)
        .map_err(|_| format!("{name} is not a glTF: what it holds is not JSON."))?;
    if !json.is_object() {
        return Err(format!("{name} is not a glTF: what it holds is not one."));
    }
    let version = json["asset"]["version"].as_str();
    if version.and_then(|said| said.split('.').next()) != Some("2") {
        return Err(format!(
            "{name} is a glTF of version {}, and only version 2 is drawn here.",
            version.unwrap_or("none it says")
        ));
    }
    Ok(json)
}

/// The files a glTF at `path` reads besides itself, each from the top of its project, once, in the order it names
/// them; and the addresses that lead elsewhere or out of the project, as it writes them.
pub fn neighbours(json: &Value, path: &str) -> (Vec<String>, Vec<String>) {
    let (mut files, mut elsewhere) = (Vec::new(), Vec::new());
    let named = ["buffers", "images"]
        .into_iter()
        .flat_map(|key| json[key].as_array().into_iter().flatten())
        .filter_map(|one| one["uri"].as_str())
        .filter(|uri| !uri.is_empty());
    for uri in named {
        if uri.len() >= 5 && uri[..5].eq_ignore_ascii_case("data:") {
            continue;
        }
        match file_from(path, uri) {
            Some(file) if !files.contains(&file) => files.push(file),
            Some(_) => {}
            None if !elsewhere.iter().any(|one| one == uri) => elsewhere.push(uri.to_string()),
            None => {}
        }
    }
    (files, elsewhere)
}

/// What a site cannot decode of a glTF, by name, where there is something: Draco used at all, or KTX2 needed.
pub fn undecoded(json: &Value) -> Option<&'static str> {
    let says = |key: &str, extension: &str| {
        json[key].as_array().is_some_and(|all| all.iter().any(|one| one.as_str() == Some(extension)))
    };
    if says("extensionsUsed", DRACO) || says("extensionsRequired", DRACO) {
        return Some("Draco");
    }
    says("extensionsRequired", KTX2).then_some("KTX2")
}

/// The file of the project an address in the document at `document` leads to, from the project's top: nothing where
/// it leads elsewhere (a scheme, `/`, `#`) or above the top. As `fileFrom` in the classic client's `src/brought.ts`.
pub fn file_from(document: &str, address: &str) -> Option<String> {
    let said = address.trim();
    let said = said.strip_prefix('<').and_then(|rest| rest.strip_suffix('>')).unwrap_or(said);
    // What comes before the first colon, as a scheme is.
    let scheme = said.find(':').is_some_and(|at| {
        let mut letters = said[..at].chars();
        letters.next().is_some_and(|first| first.is_ascii_alphabetic())
            && letters.all(|one| one.is_ascii_alphanumeric() || "+.-".contains(one))
    });
    if said.is_empty() || said.starts_with('/') || said.starts_with('#') || scheme {
        return None;
    }
    let path = said.split(['?', '#']).next().unwrap_or_default();
    let mut at: Vec<String> =
        document.split('/').filter(|part| !part.is_empty()).map(str::to_string).collect();
    at.pop();
    for part in path.split('/') {
        let part = decoded(part)?;
        match part.as_str() {
            "" | "." => {}
            ".." => {
                at.pop()?;
            }
            _ => at.push(part),
        }
    }
    (!at.is_empty()).then(|| at.join("/"))
}

/// A part of an address with its `%XX` read, as `decodeURIComponent` reads it; nothing where it does not read.
fn decoded(part: &str) -> Option<String> {
    let bytes = part.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] == b'%' {
            let hex = part.get(at + 1..at + 3)?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            at += 3;
        } else {
            out.push(bytes[at]);
            at += 1;
        }
    }
    String::from_utf8(out).ok()
}
