//! The daemon's HTTP API as `docs/api.md` writes it down for a service
//! that connects to it, held to the routes the router serves: each route
//! (its method and path, as served) is found in the code that makes the
//! router, and is named in the guide, and the guide names no other.
//!
//! The routes are read from the source because the router cannot be asked
//! what it holds. A route is a `.route(` call in `crates/api/src`, or in a
//! crate `api` merges whole (`MERGED`), served under `/api` unless its
//! `Router` is merged beside that nest in `routes/mod.rs` (a library's
//! pages, a mockup's way in, `/in/...`); or one in `resources`, served
//! where `routes/mod.rs` mounts the router it is made in (`/api/types`,
//! `/api/resources`, or a path handed to it whole, as a project's
//! telemetry).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

const METHODS: &[&str] = &["get", "post", "put", "patch", "delete"];

/// The crates whose routes `api`'s router serves as they are written, each merged whole under `/api`: its own,
/// and those of its routes that came out of it (`channelled`, `deployed`, `paging`).
const MERGED: &[&str] = &["api", "channelled", "deployed", "paging"];

/// A route whose path is not written where it is routed, by what is
/// written there instead, and the path it comes to as served.
const NAMED: &[(&str, &str)] = &[
    ("under_api(HELLO_PATH)", gateway::wire::HELLO_PATH),
    ("under_api(HELLO2_PATH)", gateway::wire::HELLO2_PATH),
    ("under_api(LINK_PATH)", gateway::wire::LINK_PATH),
    ("under_api(REPORT_PATH)", gateway::wire::REPORT_PATH),
];

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn sources(dir: &Path, found: &mut Vec<(PathBuf, String)>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, found);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            found.push((path.clone(), std::fs::read_to_string(&path).unwrap()));
        }
    }
}

/// What a call's parentheses hold, from just after its `(`.
fn inside(text: &str) -> &str {
    let mut depth = 1;
    for (at, letter) in text.char_indices() {
        match letter {
            '(' => depth += 1,
            ')' if depth == 1 => return &text[..at],
            ')' => depth -= 1,
            _ => {}
        }
    }
    panic!("a `.route(` is not closed: {text}")
}

/// The methods a route's handlers answer: `get(..)`, `.post(..)`,
/// `axum::routing::put(..)`, each where a word begins.
fn methods(handlers: &str) -> Vec<String> {
    let mut found = Vec::new();
    for (at, _) in handlers.char_indices() {
        let before = handlers[..at].chars().last();
        if before.is_some_and(|letter| letter.is_alphanumeric() || letter == '_') {
            continue;
        }
        for method in METHODS {
            if handlers[at..].starts_with(&format!("{method}(")) {
                found.push(method.to_uppercase());
            }
        }
    }
    found
}

/// Each `(file's stem, function)` whose router is served beside `/api`
/// rather than under it: what `routes/mod.rs` merges after the nest.
fn beside_api(mod_rs: &str) -> BTreeSet<(String, String)> {
    let after = mod_rs.split(".nest(\"/api\", api)").nth(1).expect("routes/mod.rs nests the API under /api");
    let merges = after.split(".fallback(").next().unwrap();
    merges
        .split(".merge(")
        .skip(1)
        .map(|merged| {
            let call = merged.split("()").next().unwrap();
            let mut parts = call.rsplit("::");
            let function = parts.next().unwrap().to_string();
            (parts.next().expect("a router merged by its module's path").to_string(), function)
        })
        .collect()
}

/// Each route a file's `.route(` calls write: the function it is written in, its path as written (a literal's text, or
/// the path `NAMED` says it comes to, with `true` for a literal) and the methods its handlers answer.
fn written_routes(path: &Path, text: &str) -> Vec<(String, String, bool, Vec<String>)> {
    let mut found = Vec::new();
    for (at, _) in text.match_indices(".route(") {
        let call = inside(&text[at + ".route(".len()..]);
        let (first, handlers) =
            call.split_once(',').unwrap_or_else(|| panic!("a route with no handler: {call}"));
        let written = first.trim();
        let function = text[..at].rsplit("fn ").next().unwrap();
        let function: String = function.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
        let (route, literal) = match written.strip_prefix('"').and_then(|rest| rest.strip_suffix('"')) {
            Some(literal) => (literal.to_string(), true),
            None => match NAMED.iter().find(|(said, _)| *said == written) {
                Some((_, served)) => (served.to_string(), false),
                None => panic!(
                    "the route at `{written}` in {} is not a written path; add what it is to NAMED in this test",
                    path.display()
                ),
            },
        };
        let methods = methods(handlers);
        assert!(!methods.is_empty(), "no method is read of the route {route} in {}", path.display());
        found.push((function, route, literal, methods));
    }
    found
}

/// How `routes/mod.rs` serves a router of `resources` (through `routes/resourced.rs`): nested under a path
/// (`.nest_service("/types", resourced::types(&app))`), or each of the paths handed to it whole
/// (`.route_service("/workspaces/{id}/tree", resourced::trees(&app))`), by the function of `resourced` that makes it.
#[derive(Default)]
struct Mounted {
    nested: Vec<(String, String)>,
    whole: BTreeSet<(String, String)>,
}

fn mounted(mod_rs: &str) -> Mounted {
    let mut mounted = Mounted::default();
    for (call, whole) in [(".nest_service(", false), (".route_service(", true)] {
        for (at, _) in mod_rs.match_indices(call) {
            let inner = inside(&mod_rs[at + call.len()..]);
            let (path, router) = inner.split_once(',').expect("a router mounted at a path");
            let path = path.trim().trim_matches('"').to_string();
            let function = router
                .trim()
                .strip_prefix("resourced::")
                .unwrap_or_else(|| panic!("a router mounted by a crate this test does not read: {inner}"))
                .split('(')
                .next()
                .unwrap()
                .to_string();
            if whole {
                mounted.whole.insert((function, path));
            } else {
                mounted.nested.push((function, path));
            }
        }
    }
    mounted
}

/// Each function of `resources` that makes a router, by the function of `api`'s `resourced` that serves it, as
/// `(file's stem, function)`: `resourced::types` calls `resources::type_routes()`, which `resources`' lib.rs says is
/// `typeroutes::types`.
fn resourced(resourced_rs: &str, lib_rs: &str) -> Vec<(String, (String, String))> {
    let mut exported = Vec::new();
    for line in lib_rs.lines() {
        let Some(used) = line.trim().strip_prefix("pub use ").and_then(|rest| rest.strip_suffix(';')) else {
            continue;
        };
        let Some((module, names)) = used.split_once("::") else { continue };
        let names = names.trim_start_matches('{').trim_end_matches('}');
        for name in names.split(',') {
            let name = name.trim();
            let (function, as_) = name.split_once(" as ").unwrap_or((name, name));
            exported.push((as_.trim().to_string(), (module.to_string(), function.trim().to_string())));
        }
    }
    let mut found = Vec::new();
    for function in resourced_rs.split("pub fn ").skip(1) {
        let name: String = function.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
        let body = function.split("\n}").next().unwrap();
        let Some(called) = body.split("resources::").nth(1) else { continue };
        let called: String = called.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
        if let Some((_, made)) = exported.iter().find(|(as_, _)| *as_ == called) {
            found.push((name, made.clone()));
        }
    }
    found
}

/// Every route served, as `METHOD /path`.
pub(crate) fn served() -> BTreeSet<String> {
    let mut files = Vec::new();
    for crate_ in MERGED {
        sources(&repo().join("crates").join(crate_).join("src"), &mut files);
    }
    let mod_rs = files.iter().find(|(path, _)| path.ends_with("routes/mod.rs")).unwrap();
    let beside = beside_api(&mod_rs.1);
    let mounts = mounted(&mod_rs.1);
    let mut served = BTreeSet::new();
    for (path, text) in &files {
        let stem = path.file_stem().unwrap().to_string_lossy().to_string();
        for (function, route, literal, methods) in written_routes(path, text) {
            let route = if !literal || beside.contains(&(stem.clone(), function)) {
                route
            } else {
                format!("/api{route}")
            };
            served.extend(methods.into_iter().map(|method| format!("{method} {route}")));
        }
    }
    // The routers of `resources`, which `api` serves through `routes/resourced.rs` at the paths `routes/mod.rs`
    // mounts them at.
    let read = |path: &str| std::fs::read_to_string(repo().join(path)).unwrap();
    let makers = resourced(&read("crates/api/src/routes/resourced.rs"), &read("crates/resources/src/lib.rs"));
    let mut resources = Vec::new();
    sources(&repo().join("crates/resources/src"), &mut resources);
    let mut mounted_and_routed = BTreeSet::new();
    for (path, text) in &resources {
        let stem = path.file_stem().unwrap().to_string_lossy().to_string();
        for (function, route, _, methods) in written_routes(path, text) {
            let Some((maker, _)) = makers.iter().find(|(_, made)| *made == (stem.clone(), function.clone()))
            else {
                continue;
            };
            mounted_and_routed.insert(maker.clone());
            let mut at = Vec::new();
            for (nested, under) in &mounts.nested {
                if nested == maker {
                    at.push(format!("/api{under}{}", if route == "/" { "" } else { &route }));
                }
            }
            if mounts.whole.contains(&(maker.clone(), route.clone())) {
                at.push(format!("/api{route}"));
            }
            for route in at {
                served.extend(methods.iter().map(|method| format!("{method} {route}")));
            }
        }
    }
    let mounted_makers: BTreeSet<&String> = mounts
        .nested
        .iter()
        .map(|(maker, _)| maker)
        .chain(mounts.whole.iter().map(|(maker, _)| maker))
        .collect();
    for maker in mounted_makers {
        assert!(
            mounted_and_routed.contains(maker),
            "routes/mod.rs serves `resourced::{maker}`, and no route of `resources` is read as its: say how this test \
             finds it"
        );
    }
    for (maker, route) in &mounts.whole {
        assert!(
            served.iter().any(|served| served.ends_with(&format!(" /api{route}"))),
            "routes/mod.rs hands `/api{route}` to `resourced::{maker}`, whose router has no such route"
        );
    }
    served
}

/// Every route the guide names: `` `METHOD /path` `` quoted in a line of
/// it outside a block of code (where what came back is written as it
/// came), what follows a `?` in the path not counted.
fn written(guide: &str, written: &mut BTreeSet<String>) {
    let mut in_code = false;
    for line in guide.lines() {
        if line.trim_start().starts_with("```") {
            in_code = !in_code;
            continue;
        }
        if in_code {
            continue;
        }
        for quoted in line.split('`').skip(1).step_by(2) {
            let Some((method, path)) = quoted.split_once(' ') else { continue };
            if METHODS.iter().any(|one| one.to_uppercase() == method) && path.starts_with('/') {
                written.insert(format!("{method} {}", path.split('?').next().unwrap()));
            }
        }
    }
}

/// The guide and the pages beside it (`docs/api/`).
fn guide() -> BTreeSet<String> {
    let docs = repo().join("docs");
    let mut found = BTreeSet::new();
    written(&std::fs::read_to_string(docs.join("api.md")).unwrap(), &mut found);
    for entry in std::fs::read_dir(docs.join("api")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|ext| ext == "md") {
            written(&std::fs::read_to_string(path).unwrap(), &mut found);
        }
    }
    found
}

#[test]
fn every_route_the_daemon_serves_is_written_down_in_the_api_guide_and_the_guide_names_no_other() {
    let served = served();
    let written = guide();
    assert!(served.len() > 200, "the routes are read from the source: {} found", served.len());
    let unwritten: Vec<&String> = served.difference(&written).collect();
    let unserved: Vec<&String> = written.difference(&served).collect();
    assert!(
        unwritten.is_empty() && unserved.is_empty(),
        "docs/api.md (with docs/api/) is what a service that connects to the daemon reads of its HTTP API, so it \
         names every route the daemon serves and none it does not.\nServed and not written down (add a row for each \
         to its area's table in docs/api/routes.md, with the scope it takes and what it does): {unwritten:?}\n\
         Written down and not served (take it out of the guide, or write it as it is now served): {unserved:?}"
    );
}

#[tokio::test]
async fn the_daemon_answers_every_route_it_serves_with_its_scope_and_the_guide_s_worked_example_to_whoever_is_signed_in()
 {
    let rig = crate::Rig::new().await;
    let told = rig.read("/api/routes").await;
    let routes = told["routes"].as_array().unwrap();
    // What the guide sends its requests with, which the client copies a request as.
    assert!(!told["sender"].as_str().unwrap().is_empty(), "{}", told["sender"]);
    let listed: BTreeSet<String> = routes
        .iter()
        .map(|route| format!("{} {}", route["method"].as_str().unwrap(), route["path"].as_str().unwrap()))
        .collect();
    assert_eq!(listed.len(), routes.len(), "each route is listed once");
    let served = served();
    let unlisted: Vec<&String> = served.difference(&listed).collect();
    let unserved: Vec<&String> = listed.difference(&served).collect();
    assert!(
        unlisted.is_empty() && unserved.is_empty(),
        "`GET /api/routes` lists every route served, from the tables of docs/api/routes.md, and none other.\n\
         Served and not listed (give each a row of its area's table): {unlisted:?}\nListed and not served: {unserved:?}"
    );
    // Each says the scope it takes and what it does, under an area the answer names, in the guide's order.
    let areas: Vec<&str> =
        told["areas"].as_array().unwrap().iter().map(|area| area.as_str().unwrap()).collect();
    assert_eq!(areas.first(), Some(&"Signing in, and who is asking"), "{areas:?}");
    for route in routes {
        assert!(areas.contains(&route["area"].as_str().unwrap()), "{route}");
        assert!(
            !route["scope"].as_str().unwrap().is_empty() && !route["does"].as_str().unwrap().is_empty(),
            "{route}"
        );
    }
    let find = |method: &str, path: &str| {
        routes
            .iter()
            .find(|route| route["method"] == method && route["path"] == path)
            .unwrap_or_else(|| panic!("{method} {path}"))
    };
    // The scopes a route names are each one there is, as it is held.
    let moved = find("PATCH", "/api/board/items/{id}");
    assert_eq!(moved["scopes"], serde_json::json!(["board:write"]), "{moved}");
    assert_eq!(find("GET", "/api/meta")["scopes"], serde_json::json!([]));
    // Where the guide writes a request out, it is the route's example: the path and body as sent, and what came back.
    let example = &moved["example"];
    assert_eq!(example["path"], "/api/board/items/shop-1", "{moved}");
    assert_eq!(example["body"], serde_json::json!({ "status": "ready" }), "{moved}");
    let answer: serde_json::Value = serde_json::from_str(example["answer"].as_str().unwrap()).unwrap();
    assert_eq!(answer["status"], "ready", "{answer}");
    let added = &find("POST", "/api/board/{project}/items")["example"];
    assert_eq!(added["body"]["title"], "Write a README for the shop", "{added}");
    // One written out only as a shell works it out (a body made by `jq`), or a stream followed, is no example.
    assert!(find("POST", "/api/blueprints").get("example").is_none());
    assert!(find("GET", "/api/events").get("example").is_none());
    // A route the guide writes no request for has none.
    assert!(find("DELETE", "/api/groups/{group}").get("example").is_none());
    // Nobody who is not signed in is told.
    let (status, refused) = rig.call(reqwest::Method::GET, "/api/routes", None, None).await;
    assert_eq!(status, reqwest::StatusCode::UNAUTHORIZED, "{refused}");
}
