//! What New writes for each shape of builder: what each asks, what is
//! refused, and that what a person said is written as a value and never
//! as code. That each loads and runs is played in the API suite.

use behaviours::builders::{SHAPES, name_refused, shapes, written};
use serde_json::{Map, Value, json};

fn said(pairs: &[(&str, Value)]) -> Map<String, Value> {
    pairs.iter().map(|(name, value)| (name.to_string(), value.clone())).collect()
}

#[test]
fn each_shape_is_offered_with_what_it_asks() {
    let offered = shapes();
    let words: Vec<&str> =
        offered.as_array().unwrap().iter().map(|one| one["shape"].as_str().unwrap()).collect();
    assert_eq!(words, ["command", "service", "site", "image"]);
    let site = &offered[2];
    assert_eq!(site["title"], "A static site");
    let folder = site["fields"].as_array().unwrap().iter().find(|one| one["name"] == "folder").unwrap();
    assert_eq!((&folder["default"], &folder["required"]), (&json!("dist"), &json!(true)));
    let port = site["fields"].as_array().unwrap().iter().find(|one| one["name"] == "port").unwrap();
    assert_eq!((&port["kind"], &port["default"]), (&json!("number"), &json!(0)));
    assert!(SHAPES.iter().all(|shape| !shape.fields.is_empty()));
}

#[test]
fn what_a_person_said_is_written_as_the_defaults_of_its_settings() {
    let text =
        written("shop", "service", "serve", &said(&[("start", json!("npm start")), ("port", json!("8080"))]))
            .unwrap();
    assert!(text.contains(r#""name": "start""#), "{text}");
    assert!(text.contains(r#""default": "npm start""#), "{text}");
    assert!(text.contains(r#""default": 8080"#), "{text}");
    assert!(text.contains(r#"name: "serve""#), "{text}");
    assert!(text.contains(r#"var service = "shop-serve-" + environment;"#), "{text}");
    assert!(
        text.contains(r#"does: ["fs.write","place.checkout","shell","service.stop","service.start"]"#),
        "{text}"
    );
    assert!(text.contains(r#"description: "Starts `npm start` and keeps it running.""#), "{text}");
}

#[test]
fn a_command_with_quotes_stays_a_value() {
    let evil = r#"echo "}); throw 1; ({"#;
    let text = written("shop", "command", "tests", &said(&[("command", json!(evil))])).unwrap();
    let escaped = serde_json::to_string(evil).unwrap();
    assert!(text.contains(&format!(r#""default": {escaped}"#)), "{text}");
    assert!(!text.contains(evil), "written only escaped: {text}");
}

#[test]
fn what_cannot_be_a_builder_is_refused_in_a_sentence() {
    let none = Map::new();
    let refused =
        |shape: &str, name: &str, said: &Map<String, Value>| written("shop", shape, name, said).unwrap_err();
    assert!(refused("rocket", "x", &none).contains("one of command, service, site, image"));
    assert!(refused("command", "Site/Deploy", &none).contains("cannot be a builder's name"));
    assert!(refused("command", "tests", &none).contains("Command is needed"));
    assert!(
        refused("service", "up", &said(&[("start", json!("x")), ("port", json!("lots"))]))
            .contains("Port is a number")
    );
    assert!(refused("image", "img", &none).contains("Image name is needed"));
    assert!(name_refused("std").is_some());
    assert!(name_refused("build-and-serve").is_none());
}

#[test]
fn an_image_and_a_site_say_what_they_would_run() {
    let image = written("shop", "image", "image", &said(&[("image", json!("shop"))])).unwrap();
    assert!(
        image.contains(r#"cmd: [about.program, "build", "-f", about.dockerfile, "-t", tag, "."]"#),
        "{image}"
    );
    assert!(
        image.contains(r#""default": "Dockerfile""#) && image.contains(r#""default": "docker""#),
        "{image}"
    );
    let site = written("shop", "site", "site", &Map::new()).unwrap();
    assert!(site.contains(r#"cli: ["site", "serve", about.folder]"#), "{site}");
    assert!(site.contains(r#""default": "dist""#), "{site}");
    assert!(site.contains(r#"description: "Serves `dist` as plain files.""#), "{site}");
}
