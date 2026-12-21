//! What a glTF reads beside it and what a site cannot decode of it, held to the client's cases
//! (`crates/kernel/tests/cases/gltfcases.json`, read by `known.test.ts` too).

use kernel::gltf;
use serde_json::{Value, json};

fn cases() -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/cases/gltfcases.json");
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn an_address_a_model_writes_leads_to_the_file_of_its_project_the_client_finds() {
    let all = cases();
    for case in all["addresses"].as_array().unwrap() {
        let found = gltf::file_from(case["document"].as_str().unwrap(), case["address"].as_str().unwrap());
        assert_eq!(found.as_deref(), case["file"].as_str(), "{}", case["says"]);
    }
}

#[test]
fn a_models_neighbours_and_what_a_site_cannot_decode_are_as_the_client_reads_them() {
    let all = cases();
    for case in all["models"].as_array().unwrap() {
        let (files, elsewhere) = gltf::neighbours(&case["json"], case["path"].as_str().unwrap());
        assert_eq!(json!(files), case["files"], "{}", case["says"]);
        assert_eq!(json!(elsewhere), case["elsewhere"], "{}", case["says"]);
        assert_eq!(gltf::undecoded(&case["json"]), case["undecoded"].as_str(), "{}", case["says"]);
    }
}

#[test]
fn a_binary_gltf_is_read_by_its_first_chunk_and_anything_else_is_said_in_a_sentence() {
    let text = br#"{"asset":{"version":"2.0"},"extensionsUsed":["KHR_draco_mesh_compression"]}  "#;
    let mut glb = Vec::new();
    glb.extend_from_slice(&0x4654_6c67u32.to_le_bytes());
    glb.extend_from_slice(&2u32.to_le_bytes());
    glb.extend_from_slice(&((20 + text.len()) as u32).to_le_bytes());
    glb.extend_from_slice(&(text.len() as u32).to_le_bytes());
    glb.extend_from_slice(&0x4e4f_534au32.to_le_bytes());
    glb.extend_from_slice(text);
    let json = gltf::json_of(&glb, true, "chair.glb").unwrap();
    assert_eq!(gltf::undecoded(&json), Some("Draco"));
    assert_eq!(
        gltf::json_of(b"not a model", true, "chair.glb").unwrap_err(),
        "chair.glb is not a binary glTF: it does not begin as one does."
    );
    assert_eq!(
        gltf::json_of(br#"{"asset":{"version":"1.0"}}"#, false, "old.gltf").unwrap_err(),
        "old.gltf is a glTF of version 1.0, and only version 2 is drawn here."
    );
}
