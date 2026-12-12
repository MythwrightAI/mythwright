//! A package's version and where it came from (card 298): installed from
//! an archive checked by its SHA-256, or from its folder's text, each
//! keeping where it came from; one whose hash does not match, or whose
//! `requires` the program or the packages installed do not meet, refused
//! in a sentence with nothing installed; and one another needs kept, and
//! not replaced by a version that one does not take.

use axum::http::{Method, StatusCode};
use base64::Engine;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::rig::Rig;

fn manifest(name: &str, more: &str) -> String {
    format!(
        "extension: {name}\ntitle: {name}\nprogram: {name}-program\nactions:\n  knock:\n    description: Knock.\n    \
         args: [\"knock\"]\n{more}"
    )
}

/// A tar of the package's folder, as `tar -c` packs it: one ustar entry a file.
fn tar(files: &[(&str, &str)]) -> Vec<u8> {
    let mut out = Vec::new();
    for (name, text) in files {
        let mut header = [0u8; 512];
        header[..name.len()].copy_from_slice(name.as_bytes());
        header[100..108].copy_from_slice(b"0000644\0");
        header[124..136].copy_from_slice(format!("{:011o}\0", text.len()).as_bytes());
        header[148..156].copy_from_slice(b"        ");
        header[156] = b'0';
        header[257..263].copy_from_slice(b"ustar\0");
        let sum: u32 = header.iter().map(|byte| u32::from(*byte)).sum();
        header[148..156].copy_from_slice(format!("{sum:06o}\0 ").as_bytes());
        out.extend_from_slice(&header);
        out.extend_from_slice(text.as_bytes());
        out.resize(out.len().div_ceil(512) * 512, 0);
    }
    out.resize(out.len() + 1024, 0);
    out
}

fn hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect()
}

/// The version the installed package `name` is listed at.
async fn version_of(rig: &Rig, name: &str) -> Value {
    let listed = rig.read("/api/packages").await;
    let found = listed["packages"].as_array().unwrap().iter().find(|one| one["name"] == name).cloned();
    found.unwrap_or_else(|| panic!("{listed}"))["version"].clone()
}

fn refused(said: &(StatusCode, Value), status: StatusCode) -> String {
    assert_eq!(said.0, status, "{}", said.1);
    said.1["error"]["message"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn a_package_from_an_archive_is_installed_only_with_its_sha256_and_keeps_where_it_came_from() {
    let rig = Rig::new().await;
    let archive = tar(&[("reach/extension.yaml", &manifest("reach", "version: 1.2.0\n"))]);
    let sent = base64::engine::general_purpose::STANDARD.encode(&archive);
    let sha = hex(&archive);
    let send =
        |sha256: Option<&str>| json!({ "archive": sent, "sha256": sha256, "path": "/somewhere/reach.tar" });

    // With no hash, or another, nothing is installed.
    let none = refused(&rig.post("/api/packages", send(None)).await, StatusCode::BAD_REQUEST);
    assert!(none.contains("an archive is installed with its SHA-256"), "{none}");
    let other = hex(b"another archive");
    let wrong = refused(&rig.post("/api/packages", send(Some(&other))).await, StatusCode::BAD_REQUEST);
    assert!(
        wrong.contains(&format!("the archive's SHA-256 is {sha}, not the {other} it was given with")),
        "{wrong}"
    );
    assert!(rig.read("/api/packages").await["packages"].as_array().unwrap().is_empty());

    // With its own, it is installed, and says its version and where it came from.
    let added = rig.send("/api/packages", send(Some(&sha.to_uppercase()))).await;
    assert_eq!(added["version"], "1.2.0");
    assert_eq!(
        added["origin"],
        json!({
            "from": "archive", "path": "/somewhere/reach.tar", "version": "1.2.0", "sha256": sha,
            "hashed": "archive", "program": brand::VERSION, "changed": false,
        })
    );
    let listed = rig.read("/api/packages").await;
    assert_eq!(listed["packages"][0]["origin"], added["origin"]);
    let event = rig.event("package.added", |_| true).await;
    assert_eq!(
        (&event.data["from"], &event.data["sha256"], &event.data["version"]),
        (&json!("archive"), &json!(sha), &json!("1.2.0"))
    );

    // What is kept beside the copy holds its manifest as it came, which tells a copy changed since.
    let kept: Value = serde_json::from_str(
        &std::fs::read_to_string(rig.dir.join("data/extensions/reach/origin.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(kept["manifest"], manifest("reach", "version: 1.2.0\n"));

    // An archive that is no package is refused, saying why.
    let junk = b"not an archive at all".to_vec();
    let body =
        json!({ "archive": base64::engine::general_purpose::STANDARD.encode(&junk), "sha256": hex(&junk) });
    let said = refused(&rig.post("/api/packages", body).await, StatusCode::BAD_REQUEST);
    assert!(said.contains("a .tar, a .tar.gz (.tgz) or a .zip; nothing was installed"), "{said}");
}

#[tokio::test]
async fn a_package_from_its_folder_is_checked_by_its_files_hash_where_one_is_given() {
    let rig = Rig::new().await;
    let source = manifest("reach", "");
    let files = json!({});
    let sha = {
        let lines = format!("{}  extension.yaml\n", hex(source.as_bytes()));
        hex(lines.as_bytes())
    };
    let wrong = hex(b"else");
    let body =
        json!({ "source": source, "files": files, "from": "folder", "path": "/here/reach", "sha256": wrong });
    let said = refused(&rig.post("/api/packages", body).await, StatusCode::BAD_REQUEST);
    assert!(said.contains(&format!("the package's SHA-256 is {sha}, not the {wrong}")), "{said}");
    let body =
        json!({ "source": source, "files": files, "from": "folder", "path": "/here/reach", "sha256": sha });
    let added = rig.send("/api/packages", body).await;
    assert_eq!(
        (
            &added["origin"]["from"],
            &added["origin"]["path"],
            &added["origin"]["hashed"],
            &added["origin"]["sha256"]
        ),
        (&json!("folder"), &json!("/here/reach"), &json!("files"), &json!(sha))
    );
    assert_eq!(added["version"], Value::Null);
    // Its text alone, as the client's From a file sends it, is said to be that.
    let other = rig.send("/api/packages", json!({ "source": manifest("other", "") })).await;
    assert_eq!(other["origin"]["from"], "text");
}

#[tokio::test]
async fn a_package_whose_needs_are_not_met_is_refused_and_one_another_needs_is_not_removed() {
    let rig = Rig::new().await;
    let needs =
        |wanted: &str| manifest("reach", &format!("requires:\n  packages:\n    tracker: \"{wanted}\"\n"));

    let said =
        refused(&rig.post("/api/packages", json!({ "source": needs(">= 1.0") })).await, StatusCode::CONFLICT);
    assert!(said.contains("`reach` needs the package `tracker` (>= 1.0), which is not installed"), "{said}");
    assert!(said.ends_with("Nothing was installed."), "{said}");
    let newer = manifest("reach", "requires:\n  version: \">= 999\"\n");
    let said = refused(&rig.post("/api/packages", json!({ "source": newer })).await, StatusCode::CONFLICT);
    assert!(said.contains(&format!("at >= 999, and this is {}", brand::VERSION)), "{said}");

    rig.send("/api/packages", json!({ "source": manifest("tracker", "version: 0.9.0\n") })).await;
    let said =
        refused(&rig.post("/api/packages", json!({ "source": needs(">= 1.0") })).await, StatusCode::CONFLICT);
    assert!(said.contains("`reach` needs `tracker` at >= 1.0, and `tracker` 0.9.0 is installed"), "{said}");
    assert_eq!(rig.read("/api/packages").await["packages"].as_array().unwrap().len(), 1);

    rig.send("/api/packages", json!({ "source": manifest("tracker", "version: 1.1.0\n") })).await;
    let added = rig.send("/api/packages", json!({ "source": needs(">= 1.0, < 2") })).await;
    assert_eq!(added["requires"], json!({ "version": null, "packages": { "tracker": ">= 1.0, < 2" } }));

    // What another needs stays until that one goes.
    let (status, error) = rig.call(Method::DELETE, "/api/packages/tracker", Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::CONFLICT, "{error}");
    assert!(
        error["error"]["message"].as_str().unwrap().contains("`tracker` is needed by `reach`"),
        "{error}"
    );
    for name in ["reach", "tracker"] {
        let path = format!("/api/packages/{name}");
        assert_eq!(rig.call(Method::DELETE, &path, Some(&rig.token), None).await.0, StatusCode::OK);
    }
}

#[tokio::test]
async fn a_package_put_in_place_of_one_another_needs_at_a_version_it_does_not_take_is_refused() {
    let rig = Rig::with("api-replaced", |config, dir| {
        let offered = dir.join("offered");
        std::fs::create_dir_all(offered.join("tracker")).unwrap();
        std::fs::write(offered.join("tracker/extension.yaml"), manifest("tracker", "version: 1.1.0\n"))
            .unwrap();
        config.packages_dir = Some(offered);
    })
    .await;
    let rig = Rig::owned(rig).await;
    rig.send("/api/packages", json!({ "name": "tracker" })).await;
    let needs = manifest("reach", "requires:\n  packages:\n    tracker: \">= 1.0, < 2\"\n");
    rig.send("/api/packages", json!({ "source": needs })).await;

    // Installed over the one that is there, at a version `reach` does not take, nothing is replaced.
    let newer = json!({ "source": manifest("tracker", "version: 2.0.0\n") });
    let said = refused(&rig.post("/api/packages", newer).await, StatusCode::CONFLICT);
    assert_eq!(
        said,
        "`tracker` 2.0.0 would not meet what `reach` needs of it, `tracker` at >= 1.0, < 2, which `reach` says \
         in its `requires`: install a version of `tracker` that does, or update or remove `reach` first. Nothing \
         was installed."
    );
    let unsaid = json!({ "source": manifest("tracker", "") });
    let said = refused(&rig.post("/api/packages", unsaid).await, StatusCode::CONFLICT);
    assert!(said.starts_with("a `tracker` that says no version would not meet what `reach` needs"), "{said}");

    // Nor is it taken from what came with the program when that one is such a version.
    let came = rig.dir.join("offered/tracker/extension.yaml");
    std::fs::write(&came, manifest("tracker", "version: 2.0.0\n")).unwrap();
    let taken = rig.post("/api/packages/tracker/update", json!({})).await;
    assert!(refused(&taken, StatusCode::CONFLICT).starts_with("`tracker` 2.0.0 would not meet"));
    assert_eq!(version_of(&rig, "tracker").await, "1.1.0");

    // One that meets it is taken, by either door.
    std::fs::write(&came, manifest("tracker", "version: 1.2.0\n")).unwrap();
    assert_eq!(rig.send("/api/packages/tracker/update", json!({})).await["version"], "1.2.0");
    let met = rig.send("/api/packages", json!({ "source": manifest("tracker", "version: 1.9.0\n") })).await;
    assert_eq!(met["version"], "1.9.0");
}

#[tokio::test]
async fn a_package_that_came_with_the_program_says_so_as_where_it_came_from() {
    let rig = Rig::with("api-provenance", |config, dir| {
        let offered = dir.join("offered");
        std::fs::create_dir_all(offered.join("sample")).unwrap();
        std::fs::write(offered.join("sample/extension.yaml"), manifest("sample", "")).unwrap();
        config.packages_dir = Some(offered);
    })
    .await;
    let rig = Rig::owned(rig).await;
    let added = rig.send("/api/packages", json!({ "name": "sample" })).await;
    assert_eq!(
        (&added["origin"]["from"], &added["origin"]["program"]),
        (&json!("program"), &json!(brand::VERSION))
    );
    assert_eq!(added["origin"]["changed"], false);
}
