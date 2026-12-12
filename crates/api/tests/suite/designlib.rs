//! A project's design library (`design/`): its tokens and components are
//! files of the project, read and written through the routes every file
//! is, and held to their form as they are written; a project is given the
//! library that ships by asking (`std/design-library`).

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

const TOKENS: &str = r##"{
  "color": { "$type": "color", "accent": { "$value": "#4f46e5", "$extensions": { "modes": { "dark": "#818cf8" } } } },
  "space": { "$type": "dimension", "2": { "$value": "8px" } }
}"##;

async fn put(rig: &Rig, path: &str, content: &str) -> (StatusCode, Value) {
    let body = json!({ "path": path, "content": content });
    rig.call(Method::PUT, "/api/projects/shop/file", Some(&rig.token), Some(body)).await
}

fn said(body: &Value) -> String {
    body["error"]["message"].as_str().unwrap_or_default().to_string()
}

async fn read(rig: &Rig, path: &str) -> String {
    rig.read(&format!("/api/projects/shop/file?path={path}")).await["content"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn tokens_that_check_are_written_and_said_and_tokens_that_do_not_are_refused_naming_the_token() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let mark = rig.mark();
    let (status, body) = put(&rig, "design/tokens.json", TOKENS).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    // Whoever has the library open hears that it changed, as of any file.
    let heard = rig
        .event("project.file.changed", |event| event.seq > mark && event.data["path"] == "design/tokens.json")
        .await;
    assert_eq!(heard.data["project"], "shop");

    let wrong = TOKENS.replace("\"8px\"", "\"8\"");
    let (status, body) = put(&rig, "design/tokens.json", &wrong).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert_eq!(
        said(&body),
        "`space.2` is a dimension, and `8` is not one: write a number with `px`, `rem`, `em` or `%`, like `16px`."
    );
    let (status, body) = put(
        &rig,
        "design/tokens.json",
        r#"{ "color": { "$type": "color", "link": { "$value": "{color.accent}" } } }"#,
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert_eq!(said(&body), "`color.link` refers to `color.accent`, which is no token.");
    let (status, body) = put(&rig, "design/tokens.json", "{ \"color\": ").await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert!(said(&body).starts_with("The tokens are not JSON:"), "{body}");
    assert_eq!(read(&rig, "design/tokens.json").await, TOKENS, "what was refused was not written");
}

#[tokio::test]
async fn a_component_is_held_to_its_form_and_to_the_tokens_of_its_project() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    put(&rig, "design/tokens.json", TOKENS).await;
    let chip = json!({
        "name": "chip",
        "props": [{ "name": "label", "type": "text", "default": "New" }],
        "variants": [{ "name": "Plain", "props": {} }],
        "root": { "id": "root", "kind": "frame", "style": { "background": "{color.accent}", "padding": "{space.2}" },
                  "children": [{ "id": "label", "kind": "text", "binds": { "text": "label" } }] }
    });
    let (status, body) = put(&rig, "design/components/chip.json", &chip.to_string()).await;
    assert_eq!(status, StatusCode::OK, "{body}");

    let mut gone = chip.clone();
    gone["root"]["style"]["padding"] = json!("{space.9}");
    let (status, body) = put(&rig, "design/components/chip.json", &gone.to_string()).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert_eq!(said(&body), "`root`'s `padding` refers to `space.9`, which is no token.");
    let (status, body) = put(&rig, "design/components/pill.json", &chip.to_string()).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert_eq!(said(&body), "The component is called `chip` and is kept as `pill`: its name is its file's.");
    // Tokens that would leave it naming what is gone are refused, naming it; changed, they are written.
    let (status, body) = put(
        &rig,
        "design/tokens.json",
        r##"{ "color": { "$type": "color", "accent": { "$value": "#000000" } } }"##,
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert_eq!(
        said(&body),
        "These tokens would leave the component `chip` wrong: `root`'s `padding` refers to `space.2`, which is no token. \
         Change `chip` first, or keep the token."
    );
    assert_eq!(read(&rig, "design/tokens.json").await, TOKENS, "what was refused was not written");
    let darker = TOKENS.replace("#4f46e5", "#111111");
    let (status, body) = put(&rig, "design/tokens.json", &darker).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    // What is beside the components and is none of them is anybody's to write.
    let (status, body) = put(&rig, "design/components/readme.md", "Notes, not a component.\n").await;
    assert_eq!(status, StatusCode::OK, "{body}");
}

#[tokio::test]
async fn a_project_given_the_design_library_has_its_files_and_asked_again_keeps_what_it_changed() {
    let rig = Rig::new().await;
    let made = rig.send("/api/projects", json!({ "name": "Shop", "set_up": ["design"] })).await;
    assert!(made["set_up"]["design"].is_string() && made["set_up"]["left"].is_null(), "{made}");
    let tree = rig.read("/api/projects/shop/tree").await;
    let mut paths: Vec<&str> = tree["entries"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|entry| entry["path"].as_str())
        .filter(|path| {
            path.starts_with("design/") && path.ends_with(".json") && *path != "design/canvas.json"
        })
        .collect();
    paths.sort();
    assert_eq!(
        paths,
        [
            "design/blocks.json",
            "design/components/article-page.json",
            "design/components/button.json",
            "design/components/card.json",
            "design/components/input.json",
            "design/components/nav-bar.json",
            "design/screens/sign-in.json",
            "design/tokens.json"
        ]
    );
    // Tokens that would take away what the components name are refused, naming the first of them.
    let (status, body) = put(&rig, "design/tokens.json", TOKENS).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert!(
        said(&body).starts_with("These tokens would leave the component `article-page` wrong:"),
        "{body}"
    );
    // Changed here, and one taken away: asked again, only what is missing is written.
    let mine = read(&rig, "design/tokens.json").await.replace("#4f46e5", "#123456");
    let (status, body) = put(&rig, "design/tokens.json", &mine).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, body) = rig
        .call(
            Method::DELETE,
            "/api/projects/shop/file?path=design/components/card.json",
            Some(&rig.token),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let applied = rig
        .send("/api/apply", json!({ "blueprint": "std/design-library", "project": "shop", "wait": true }))
        .await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    assert_eq!(applied["finished"]["outputs"], json!({ "written": 1, "kept": 8 }), "{applied}");
    assert_eq!(read(&rig, "design/tokens.json").await, mine);
    assert!(read(&rig, "design/components/card.json").await.contains("\"name\": \"card\""));
}

#[tokio::test]
async fn a_screen_is_held_to_its_form_and_the_canvas_to_the_screens_there_are() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    put(&rig, "design/tokens.json", TOKENS).await;
    let home = json!({
        "name": "home", "title": "Home", "device": "tablet",
        "root": { "id": "root", "kind": "frame", "style": { "background": "{color.accent}", "padding": "{space.2}" } }
    });
    let (status, body) = put(&rig, "design/screens/home.json", &home.to_string()).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let mut odd = home.clone();
    odd["device"] = json!("watch");
    let (status, body) = put(&rig, "design/screens/home.json", &odd.to_string()).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert_eq!(
        said(&body),
        "The screen's device is `watch`, which is none here: it is `phone`, `tablet`, `desktop`, or its `width` and `height`."
    );
    let mut unknown = home.clone();
    unknown["root"]["style"]["background"] = json!("{color.gone}");
    let (status, body) = put(&rig, "design/screens/home.json", &unknown.to_string()).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert_eq!(said(&body), "`root`'s `background` refers to `color.gone`, which is no token.");

    let canvas = json!({ "pages": [{ "id": "screens", "name": "Screens", "frames": [{ "screen": "home", "x": 40, "y": -20 }] }] });
    let (status, body) = put(&rig, "design/canvas.json", &canvas.to_string()).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let mut elsewhere = canvas.clone();
    elsewhere["pages"][0]["frames"][0]["screen"] = json!("about");
    let (status, body) = put(&rig, "design/canvas.json", &elsewhere.to_string()).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert_eq!(said(&body), "The page `screens` places `about`, which is no screen of the project.");
    assert_eq!(
        read(&rig, "design/canvas.json").await,
        canvas.to_string(),
        "what was refused was not written"
    );
}

#[tokio::test]
async fn a_component_that_would_hold_itself_through_others_is_refused_naming_the_loop_and_instances_carry_overrides()
 {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    put(&rig, "design/tokens.json", TOKENS).await;
    let instance = |id: &str, of: &str| json!({ "id": id, "kind": "instance", "props": { "component": of } });
    let component = |name: &str, children: Value| {
        json!({ "name": name, "root": { "id": "root", "kind": "frame", "children": children } }).to_string()
    };
    let (status, body) = put(&rig, "design/components/badge.json", &component("badge", json!([]))).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, body) =
        put(&rig, "design/components/card.json", &component("card", json!([instance("b", "badge")]))).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    // The badge given a card, which holds a badge: the loop is named, and nothing is written.
    let (status, body) =
        put(&rig, "design/components/badge.json", &component("badge", json!([instance("c", "card")]))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert_eq!(
        said(&body),
        "The component `badge` would hold itself: `badge` → `card` → `badge`. An instance cannot be inside the component it is an instance of."
    );
    let (status, body) =
        put(&rig, "design/components/badge.json", &component("badge", json!([instance("me", "badge")])))
            .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert!(said(&body).contains("`badge` → `badge`"), "{body}");

    // An instance's overrides are held to their form, their style to the tokens; one naming a node gone is kept.
    let mut given = instance("plan", "card");
    given["props"]["overrides"] =
        json!({ "b/root": { "style": { "background": "{color.accent}" } }, "gone": { "text": "Kept" } });
    let screen = json!({ "name": "home", "device": "phone", "root": { "id": "root", "kind": "frame", "children": [given] } });
    let (status, body) = put(&rig, "design/screens/home.json", &screen.to_string()).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let mut wrong = screen.clone();
    wrong["root"]["children"][0]["props"]["overrides"]["b/root"]["style"]["background"] =
        json!("{color.gone}");
    let (status, body) = put(&rig, "design/screens/home.json", &wrong.to_string()).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert_eq!(said(&body), "`plan/b/root`'s `background` refers to `color.gone`, which is no token.");

    // A main component is a frame of the canvas, as a screen is; one the project has not is refused.
    let canvas = json!({ "pages": [{ "id": "p", "name": "Page", "frames": [
        { "screen": "home", "x": 0, "y": 0 }, { "component": "card", "x": 500, "y": 0 }
    ] }] });
    let (status, body) = put(&rig, "design/canvas.json", &canvas.to_string()).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let mut missing = canvas.clone();
    missing["pages"][0]["frames"][1]["component"] = json!("chip");
    let (status, body) = put(&rig, "design/canvas.json", &missing.to_string()).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert_eq!(
        said(&body),
        "The page `p` places the component `chip`, which is no component of the project."
    );
}

#[tokio::test]
async fn what_an_interaction_goes_to_is_held_to_the_screens_there_are_and_a_flow_starts_on_its_page() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    put(&rig, "design/tokens.json", TOKENS).await;
    let screen = |name: &str, acts: Value| {
        json!({ "name": name, "device": "phone", "root": { "id": "root", "kind": "frame", "children": [
            { "id": "go", "kind": "frame", "props": { "tag": "button" }, "interactions": acts }
        ] } })
        .to_string()
    };
    let tap = |to: &str| json!([{ "on": "tap", "do": "navigate", "to": to, "transition": { "type": "dissolve", "duration": 300 } }]);
    // A screen going to itself as it is first written is let through; to one the project has not, refused naming it.
    let (status, body) = put(&rig, "design/screens/home.json", &screen("home", tap("home"))).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, body) = put(&rig, "design/screens/home.json", &screen("home", tap("pricing"))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert_eq!(said(&body), "`go`'s interaction 1 goes to `pricing`, which is no screen of the project.");
    let (status, body) = put(&rig, "design/screens/pricing.json", &screen("pricing", tap("home"))).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, body) = put(&rig, "design/screens/home.json", &screen("home", tap("pricing"))).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    // Its form is held as a node's is: a transition that is none is refused in its sentence.
    let mut odd = tap("pricing");
    odd[0]["transition"]["type"] = json!("fade");
    let (status, body) = put(&rig, "design/screens/home.json", &screen("home", odd)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert!(
        said(&body).starts_with("`go`'s interaction 1's transition is `fade`, which is none here"),
        "{body}"
    );

    // A flow starts at a screen framed on its page.
    let canvas = json!({ "pages": [{ "id": "p", "name": "Page", "frames": [
        { "screen": "home", "x": 0, "y": 0 }, { "screen": "pricing", "x": 500, "y": 0 }
    ], "flows": [{ "name": "Buying", "start": "home" }] }] });
    let (status, body) = put(&rig, "design/canvas.json", &canvas.to_string()).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let mut elsewhere = canvas.clone();
    elsewhere["pages"][0]["frames"] = json!([{ "screen": "pricing", "x": 0, "y": 0 }]);
    let (status, body) = put(&rig, "design/canvas.json", &elsewhere.to_string()).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert_eq!(said(&body), "The flow `Buying` starts at `home`, which is no screen on the page `p`.");
}
