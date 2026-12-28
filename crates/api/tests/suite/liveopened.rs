//! The doors that read a project's files for whoever asks and are told the project in a body, a query or an address
//! outside `/api`, where the layer before the routes (`api::doors`) does not see it: a live page, a site, a page's code
//! and a mockup (decision 0012, card 1900). Whoever does not open the project is answered word for word as for one that
//! is not there, and nothing is made, run or written; whoever opens it is given what they always were.
//!
//! Grace opens `a` alone (`opening::given_a`), and so does its agent, `builder-a`. Each of `a` and `b` has a page, a
//! site, a mockup and a document with a block; `c` has none of them.

use reqwest::{Method, StatusCode, header};
use serde_json::{Value, json};

use crate::Rig;
use crate::asked::token_of;
use crate::following::{grace, membership};

/// A site as one was written while pages were called topics: read on, its file is written again (`page`).
const SITE: &str =
    "{ \"title\": \"Site\", \"pages\": [{ \"route\": \"/about\", \"topic\": \"@-topics-1\" }] }\n";
const NOTE: &str = "# Rates\n\n```python tests=rate\nprint('ran')\n```\n";

/// Gives `a` and `b` the same things, each saying whose it is.
async fn filled(rig: &Rig) {
    for project in ["a", "b"] {
        let asked = json!({ "blueprint": "std/mockups", "project": project, "wait": true });
        let applied = rig.send("/api/apply", asked).await;
        assert_eq!(applied["finished"]["status"], "ok", "{applied}");
        let dir = rig.node().app.studio.projects.dir_of(project).unwrap();
        for (path, text) in [
            ("web/index.html", format!("<p>the page of {project}</p>\n")),
            ("web/prices.json", format!("{{ \"of\": \"{project}\" }}\n")),
            ("design/site.json", SITE.to_string()),
            ("mockups/pricing/index.html", format!("<p>the prices of {project}</p>\n")),
            ("docs/rates.md", NOTE.to_string()),
        ] {
            let file = dir.join(path);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, text).unwrap();
        }
    }
}

fn site_file(rig: &Rig, project: &str) -> String {
    let dir = rig.node().app.studio.projects.dir_of(project).unwrap();
    std::fs::read_to_string(dir.join("design/site.json")).unwrap()
}

/// Grace's session, and the credential of the agent whose project is `a`, given what an agent usually holds: added by
/// hand it holds nothing, and would be refused for that before anything asks whose the project is.
async fn who_open_a_alone(rig: &Rig) -> [(&'static str, String); 2] {
    let grace = grace(rig).await.token;
    let holds = json!({ "scopes": kernel::principal::AGENT_SCOPES });
    let (status, said) =
        rig.call(Method::PATCH, "/api/agents/builder-a", Some(&rig.token), Some(holds)).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    [("Grace", grace), ("a's agent", token_of(rig, "builder-a"))]
}

/// What `path` answers `token`, followed nowhere: its status, where it sends, and what it says.
async fn at(rig: &Rig, token: Option<&str>, path: &str) -> (StatusCode, String, String) {
    let plain = crate::client_builder().redirect(reqwest::redirect::Policy::none()).build().unwrap();
    let asked = plain.get(format!("{}{path}", rig.url));
    let asked = match token {
        Some(token) => asked.bearer_auth(token),
        None => asked,
    };
    let answer = asked.send().await.unwrap();
    let to = answer.headers().get(header::LOCATION).map(|to| to.to_str().unwrap().to_string());
    (answer.status(), to.unwrap_or_default(), answer.text().await.unwrap())
}

fn missing(what: String) -> Value {
    json!({ "error": { "kind": "not_found", "message": what } })
}

/// That an address answers `token` as for a project that is not there.
async fn is_nowhere(rig: &Rig, token: &str, path: &str, project: &str) {
    let (status, _, said) = at(rig, Some(token), path).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{path}: {said}");
    let said: Value = serde_json::from_str(&said).unwrap();
    assert_eq!(said, missing(format!("there is no project `{project}`")), "{path}");
}

#[tokio::test]
async fn a_live_page_of_an_unopened_project_answers_as_of_a_missing_one_by_its_route_and_by_its_address() {
    let rig = Rig::new().await;
    let askers = who_open_a_alone(&rig).await;
    filled(&rig).await;
    let paths =
        ["web/index.html", "web/gone.html", "web/prices.json", ".git/index.html", "node_modules/x.html"];
    for (who, token) in &askers {
        for project in ["b", "c", "nowhere"] {
            for path in paths {
                let body = json!({ "project": project, "path": path });
                let answer = rig.call(Method::POST, "/api/livepages/way", Some(token), Some(body)).await;
                let nowhere = missing(format!("there is no project `{project}`"));
                assert_eq!(answer, (StatusCode::NOT_FOUND, nowhere), "{who}: {path}");
                is_nowhere(&rig, token, &format!("/pages/{project}/{path}"), project).await;
            }
        }
    }
    let now = rig.node().app.journal.now_ms();
    assert_eq!(rig.node().app.ways.paged(now), Vec::<String>::new(), "no way in was made");

    // In `a` they are given it, and the owner in both, by the route and by the address.
    let owner = ("the owner", rig.token.clone());
    for ((who, token), project) in askers.iter().map(|one| (one, "a")).chain([(&owner, "a"), (&owner, "b")]) {
        let body = json!({ "project": project, "path": "web/index.html" });
        let (status, way) = rig.call(Method::POST, "/api/livepages/way", Some(token), Some(body)).await;
        assert_eq!(status, StatusCode::OK, "{who}, {project}: {way}");
        let page = way["path"].as_str().unwrap();
        let (status, _, html) = at(&rig, None, page).await;
        assert_eq!(status, StatusCode::OK, "{who}, {project}: {html}");
        assert!(html.contains(&format!("the page of {project}")), "{who}: {html}");
        let (status, to, _) = at(&rig, Some(token), &format!("/pages/{project}/web/index.html")).await;
        assert_eq!((status, to.as_str()), (StatusCode::SEE_OTHER, page), "{who}, {project}");
        // What is wrong with a path is said there, as it was.
        let body = json!({ "project": project, "path": "web/prices.json" });
        let (status, said) = rig.call(Method::POST, "/api/livepages/way", Some(token), Some(body)).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{who}, {project}: {said}");
    }
    let body = json!({ "project": "nowhere", "path": "web/prices.json" });
    let answer = rig.post("/api/livepages/way", body).await;
    assert_eq!(answer, (StatusCode::NOT_FOUND, missing("there is no project `nowhere`".into())), "the owner");
}

#[tokio::test]
async fn a_way_in_is_not_kept_on_for_somebody_taken_out_of_its_project() {
    let rig = Rig::new().await;
    let grace = grace(&rig).await;
    filled(&rig).await;
    let ask = json!({ "project": "a", "path": "web/index.html" });
    let (status, way) =
        rig.call(Method::POST, "/api/livepages/way", Some(&grace.token), Some(ask.clone())).await;
    assert_eq!(status, StatusCode::OK, "{way}");
    let mut keep = ask;
    keep["holds"] = way["path"].clone();
    let (status, kept) =
        rig.call(Method::POST, "/api/livepages/way", Some(&grace.token), Some(keep.clone())).await;
    assert_eq!((status, &kept["path"]), (StatusCode::OK, &way["path"]), "{kept}");

    membership(&rig, &grace, "a", Method::DELETE).await;
    let refused = rig.call(Method::POST, "/api/livepages/way", Some(&grace.token), Some(keep)).await;
    assert_eq!(refused, (StatusCode::NOT_FOUND, missing("there is no project `a`".into())));
}

#[tokio::test]
async fn the_site_of_an_unopened_project_answers_as_of_a_missing_one_and_its_file_is_left_as_it_was() {
    let rig = Rig::new().await;
    let askers = who_open_a_alone(&rig).await;
    filled(&rig).await;
    for (who, token) in &askers {
        // `b` has a site, `c` has none.
        for project in ["b", "c", "nowhere"] {
            let body = json!({ "project": project });
            let answer = rig.call(Method::POST, "/api/sites/way", Some(token), Some(body)).await;
            let nowhere = missing(format!("there is no project `{project}`"));
            assert_eq!(answer, (StatusCode::NOT_FOUND, nowhere), "{who}");
            is_nowhere(&rig, token, &format!("/sites/{project}"), project).await;
        }
    }
    assert_eq!(site_file(&rig, "b"), SITE, "nobody who opens it asked, so it is not written again");

    let owner = ("the owner", rig.token.clone());
    for ((who, token), project) in askers.iter().map(|one| (one, "a")).chain([(&owner, "a"), (&owner, "b")]) {
        let body = json!({ "project": project });
        let (status, way) = rig.call(Method::POST, "/api/sites/way", Some(token), Some(body)).await;
        assert_eq!(status, StatusCode::OK, "{who}, {project}: {way}");
        let (status, to, _) = at(&rig, Some(token), &format!("/sites/{project}")).await;
        assert_eq!((status, Some(to.as_str())), (StatusCode::SEE_OTHER, way["path"].as_str()), "{who}");
        assert_eq!(site_file(&rig, project), SITE.replace("\"topic\"", "\"page\""), "{who}, {project}");
    }
    // The owner, who opens everything, is told which it is: no site, or no project.
    let (status, none) = rig.post("/api/sites/way", json!({ "project": "c" })).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{none}");
    assert!(none["error"]["message"].as_str().unwrap().contains("`c` has no site"), "{none}");
    let answer = rig.post("/api/sites/way", json!({ "project": "nowhere" })).await;
    assert_eq!(answer, (StatusCode::NOT_FOUND, missing("there is no project `nowhere`".into())));
}

#[tokio::test]
async fn a_site_one_opens_hands_out_no_file_of_a_project_one_does_not() {
    let rig = Rig::new().await;
    let askers = who_open_a_alone(&rig).await;
    filled(&rig).await;
    let site = async |token: &str| {
        let body = json!({ "project": "a" });
        let (status, way) = rig.call(Method::POST, "/api/sites/way", Some(token), Some(body)).await;
        assert_eq!(status, StatusCode::OK, "{way}");
        way["path"].as_str().unwrap().to_string()
    };
    // A page run in a frame, and a model a page draws: each by its project and path, under any site's way in.
    for under in ["_frames/", design::publish::MODELS] {
        for (who, token) in &askers {
            let way = site(token).await;
            for path in ["web/index.html", "web/prices.json", "web/gone.html"] {
                let (status, _, hidden) = at(&rig, None, &format!("{way}{under}b/{path}")).await;
                assert_eq!(status, StatusCode::NOT_FOUND, "{who}: {under}{path}: {hidden}");
                let (status, _, nowhere) = at(&rig, None, &format!("{way}{under}nowhere/{path}")).await;
                assert_eq!(status, StatusCode::NOT_FOUND, "{who}: {under}{path}: {nowhere}");
                assert_eq!(hidden.replace("`b`", "`nowhere`"), nowhere, "{who}: {under}{path}");
            }
            let (status, _, own) = at(&rig, None, &format!("{way}{under}a/web/prices.json")).await;
            assert_eq!((status, own.as_str()), (StatusCode::OK, "{ \"of\": \"a\" }\n"), "{who}: {under}");
        }
        let way = site(&rig.token).await;
        let (status, _, theirs) = at(&rig, None, &format!("{way}{under}b/web/prices.json")).await;
        assert_eq!((status, theirs.as_str()), (StatusCode::OK, "{ \"of\": \"b\" }\n"), "the owner: {under}");
    }
}

/// A page's code, which only a system that can hold a wall runs (`coderuns`).
#[cfg(unix)]
mod code {
    use reqwest::{Method, StatusCode};
    use serde_json::{Value, json};

    use super::{filled, missing};
    use crate::Rig;
    use crate::coderuns::{factory, ready, turned_on};
    use crate::following::grace;

    const TESTS: &str = "assert True, 'kept from readers'\n";

    /// A document of `project`, as a page whose blocks are run is named.
    fn document(project: &str, path: &str) -> String {
        format!("file:{project}:{path}")
    }

    async fn keep(rig: &Rig, token: &str, page: &str, tests: &str) -> (StatusCode, Value) {
        let body = json!({ "page": page, "name": "rate", "tests": tests });
        rig.call(Method::PUT, "/api/code/tests", Some(token), Some(body)).await
    }

    #[tokio::test]
    async fn the_code_of_a_document_of_an_unopened_project_answers_every_door_as_of_a_missing_one() {
        let rig = factory().await;
        turned_on(&rig).await;
        let grace = grace(&rig).await;
        filled(&rig).await;
        for project in ["a", "b"] {
            let (status, kept) = keep(&rig, &rig.token, &document(project, "docs/rates.md"), TESTS).await;
            assert_eq!(status, StatusCode::OK, "{kept}");
        }
        let said = (rig.count_of("code.tests").await, rig.count_of("code.ran").await);
        for project in ["b", "c", "nowhere"] {
            for path in ["docs/rates.md", "docs/gone.md"] {
                let page = document(project, path);
                let run = json!({ "page": page, "block": 0, "allow": ["open", "theirs"] });
                let typed = json!({ "page": page, "block": 0, "language": "python", "code": "print(1)", "allow": ["open"] });
                let token = Some(grace.token.as_str());
                for (door, answer) in [
                    (
                        "runs",
                        rig.call(Method::GET, &format!("/api/code/runs?page={page}"), token, None).await,
                    ),
                    ("run", rig.call(Method::POST, "/api/code/run", token, Some(run)).await),
                    ("typed", rig.call(Method::POST, "/api/code/run", token, Some(typed)).await),
                    (
                        "tests",
                        rig.call(Method::GET, &format!("/api/code/tests?page={page}"), token, None).await,
                    ),
                    ("kept", keep(&rig, &grace.token, &page, "assert False\n").await),
                    ("taken away", keep(&rig, &grace.token, &page, "").await),
                ] {
                    let nowhere = missing(format!("there is no project `{project}`"));
                    assert_eq!(answer, (StatusCode::NOT_FOUND, nowhere), "{door}: {page}");
                }
            }
        }
        assert_eq!(
            (rig.count_of("code.tests").await, rig.count_of("code.ran").await),
            said,
            "nothing is said"
        );
        let page = document("b", "docs/rates.md");
        assert_eq!(
            rig.read(&format!("/api/code/runs?page={page}")).await["runs"],
            json!([]),
            "nothing is run"
        );
        let read = rig.read(&format!("/api/code/tests?page={page}")).await;
        assert_eq!((read["tests"].as_array().unwrap().len(), &read["tests"][0]["tests"]), (1, &json!(TESTS)));

        // In `a` she reads and changes them, as before.
        let page = document("a", "docs/rates.md");
        for door in ["runs", "tests"] {
            let path = format!("/api/code/{door}?page={page}");
            let (status, answer) = rig.call(Method::GET, &path, Some(&grace.token), None).await;
            assert_eq!(status, StatusCode::OK, "{door}: {answer}");
        }
        let (status, kept) = keep(&rig, &grace.token, &page, "assert 1\n").await;
        assert_eq!(status, StatusCode::OK, "{kept}");
    }

    #[tokio::test]
    async fn a_block_of_a_document_is_run_for_whoever_opens_its_project() {
        let Some(rig) = ready(&["python"]).await else { return };
        let grace = grace(&rig).await;
        filled(&rig).await;
        for (token, project) in [(&grace.token, "a"), (&rig.token, "a"), (&rig.token, "b")] {
            let page = document(project, "docs/rates.md");
            let body = json!({ "page": page, "block": 0, "allow": ["theirs"] });
            let (status, ran) = rig.call(Method::POST, "/api/code/run", Some(token), Some(body)).await;
            assert_eq!(status, StatusCode::OK, "{ran}");
            assert_eq!(ran["run"]["outcome"]["output"], "ran\n", "{ran}");
            let path = format!("/api/code/runs?page={page}");
            let (status, kept) = rig.call(Method::GET, &path, Some(token), None).await;
            assert_eq!(status, StatusCode::OK, "{kept}");
            assert!(kept["runs"].as_array().is_some_and(|runs| !runs.is_empty()), "{kept}");
        }
    }
}

#[tokio::test]
async fn a_mockup_of_an_unopened_project_answers_as_one_that_is_not_there() {
    let rig = Rig::new().await;
    let askers = who_open_a_alone(&rig).await;
    filled(&rig).await;
    for (who, token) in &askers {
        for id in ["b-mockups:pricing", "b-mockups:gone", "nowhere-mockups:pricing"] {
            let nowhere = missing(format!("there is no record `{id}`"));
            let body = json!({ "id": id });
            let answer = rig.call(Method::POST, "/api/mockups/way", Some(token), Some(body)).await;
            assert_eq!(answer, (StatusCode::NOT_FOUND, nowhere.clone()), "{who}");
            let (status, _, said) = at(&rig, Some(token), &format!("/mockups/{id}")).await;
            assert_eq!(
                (status, serde_json::from_str(&said).unwrap()),
                (StatusCode::NOT_FOUND, nowhere),
                "{who}"
            );
        }
    }
    let owner = ("the owner", rig.token.clone());
    for ((who, token), project) in askers.iter().map(|one| (one, "a")).chain([(&owner, "a"), (&owner, "b")]) {
        let body = json!({ "id": format!("{project}-mockups:pricing") });
        let (status, way) = rig.call(Method::POST, "/api/mockups/way", Some(token), Some(body)).await;
        assert_eq!(status, StatusCode::OK, "{who}, {project}: {way}");
        let (status, _, html) = at(&rig, None, way["path"].as_str().unwrap()).await;
        assert_eq!(status, StatusCode::OK, "{who}, {project}: {html}");
        assert!(html.contains(&format!("the prices of {project}")), "{who}: {html}");
    }
}
