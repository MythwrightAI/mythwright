//! A page's visuals in a project with environments (card 1162): what is
//! applied for such a project runs under one of them, so a visual is made
//! under the one named, else under the project's only one, and is refused,
//! naming them, only where it has several and none is named, before
//! anything is kept. Picked as a page is written, where none can be chosen
//! the page says so once among its visuals.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

/// What the stand-in answers: passages where it is asked to pick them, else a page in a block of code.
const PICKS_OR_PAGE: &[&str] = &[
    "read",
    "where",
    "PASSAGE:",
    "(",
    "say",
    "PASSAGE: A matrix moves every point of the plane.",
    "say",
    "SHOWS: Each point slides to where the matrix sends it.",
    ")",
    "say",
    "```html",
    "say",
    "<p>moving</p>",
    "say",
    "```",
];

const BODY: &str = "# Linear maps\n\nA matrix moves every point of the plane.\n";

/// A node whose agents answer as [`PICKS_OR_PAGE`], with the projects `projects`, each with the environments said
/// and a tutor and a writer (made before the environments, so working under none), and a page of each.
async fn rig(label: &str, projects: &[(&str, &[&str])]) -> (Rig, Vec<String>) {
    let rig = Rig::with(label, |config, _| {
        config.adapters.push(("visualiser".into(), crate::standin::argv(PICKS_OR_PAGE)));
    })
    .await;
    let rig = Rig::owned(rig).await;
    let mut pages = Vec::new();
    for (project, environments) in projects {
        rig.send("/api/projects", json!({ "name": project, "set_up": false })).await;
        // A simulation here is its agent's to make in one turn (`std/visualise`), as under its mode `agent` (card 1424).
        let moded = format!("/api/projects/{}/run-mode", project.to_lowercase());
        rig.call(reqwest::Method::PUT, &moded, Some(&rig.token), Some(json!({ "mode": "agent" }))).await;
        for (name, role) in [("tutor", "tutor"), ("writer", "writer")] {
            let agent = json!({
                "name": format!("{project}-{name}"), "adapter": "visualiser", "project": project, "role": role,
                "template": "helper",
            });
            rig.send("/api/agents", agent).await;
        }
        for name in *environments {
            rig.send(&format!("/api/projects/{project}/environments"), json!({ "name": name })).await;
        }
        let page = json!({ "title": format!("Maps of {project}"), "body": BODY, "project": project });
        pages.push(rig.send("/api/pages", page).await["id"].as_str().unwrap().to_string());
    }
    (rig, pages)
}

/// The page's visual `id` once it stands so, as the page reads it.
async fn standing(rig: &Rig, topic: &str, id: &str, status: &str) -> Value {
    loop {
        let mark = rig.mark();
        let read = rig.read(&format!("/api/pages/{topic}")).await;
        let found = read["page"]["data"]["visuals"]
            .as_array()
            .and_then(|all| all.iter().find(|one| one["id"] == id).cloned());
        if let Some(one) = found.filter(|one| one["status"] == status) {
            return one;
        }
        let mut said = rig.follow_after(mark, "topic.visual");
        let heard = async { while said.next().await.is_ok_and(|event| event.data["record"] != topic) {} };
        assert!(
            tokio::time::timeout(crate::PATIENCE, heard).await.is_ok(),
            "{id} never came to stand {status}"
        );
    }
}

/// What each instance of `std/visualise` in `project` runs under, by its key, the oldest first.
async fn under(rig: &Rig, project: &str) -> Vec<(String, String)> {
    let listed =
        rig.read(&format!("/api/processes?blueprint=std/visualise&project={project}&limit=100")).await;
    let mut all: Vec<(String, String)> = listed["instances"]
        .as_array()
        .unwrap_or_else(|| panic!("{listed}"))
        .iter()
        .map(|one| {
            let said = |key: &str| one[key].as_str().unwrap_or_default().to_string();
            (said("key"), said("environment"))
        })
        .collect();
    all.reverse();
    all
}

#[tokio::test]
async fn a_visual_asked_of_a_page_of_a_project_with_one_environment_is_made_under_it_without_naming_it() {
    let (rig, pages) = rig("api-visual-under-one", &[("bigleagues", &["dev"])]).await;
    let page = &pages[0];
    let visuals = format!("/api/pages/{page}/visuals");
    let (status, asked) = rig
        .call(
            Method::POST,
            &visuals,
            Some(&rig.token),
            Some(json!({ "kind": "simulation", "heading": "Linear maps", "asked": "Show it." })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{asked}");
    standing(&rig, page, "v1", "made").await;
    // Made again, with changes, under the same; and picked by hand, under it too.
    let (status, again) = rig
        .call(Method::POST, &visuals, Some(&rig.token), Some(json!({ "again": "v1", "asked": "Slower." })))
        .await;
    assert_eq!(status, StatusCode::OK, "{again}");
    standing(&rig, page, "v1", "made").await;
    let picked = rig.send(&format!("{visuals}/pick"), json!({})).await;
    assert_eq!(picked["most"], 2, "{picked}");
    standing(&rig, page, "v2", "made").await;
    let all = under(&rig, "bigleagues").await;
    assert!(all.len() >= 4, "two visuals, one made again and a pick: {all:?}");
    assert!(all.iter().all(|(_, environment)| environment == "dev"), "{all:?}");
}

#[tokio::test]
async fn with_several_environments_a_visual_naming_none_is_refused_naming_them_and_one_named_is_made_under_it()
 {
    let (rig, pages) = rig("api-visual-under-several", &[("shop", &["dev", "prod"])]).await;
    let page = &pages[0];
    let visuals = format!("/api/pages/{page}/visuals");
    let asked = json!({ "kind": "simulation", "heading": "Linear maps" });
    let (status, refused) = rig.call(Method::POST, &visuals, Some(&rig.token), Some(asked.clone())).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(
        refused.to_string().contains(
            "shop runs everything under one of its environments, and this names none: say one of dev, prod \
             (`--environment dev`)"
        ),
        "{refused}"
    );
    let (status, picking) =
        rig.call(Method::POST, &format!("{visuals}/pick"), Some(&rig.token), Some(json!({}))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{picking}");
    assert!(picking.to_string().contains("say one of dev, prod"), "{picking}");
    let (status, missing) = rig
        .call(
            Method::POST,
            &visuals,
            Some(&rig.token),
            Some(json!({ "kind": "simulation", "heading": "Linear maps", "environment": "staging" })),
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{missing}");
    let untouched = rig.read(&format!("/api/pages/{page}")).await;
    assert!(
        untouched["page"]["data"]["visuals"].as_array().is_none_or(Vec::is_empty),
        "nothing kept of what was refused: {untouched}"
    );

    let named = json!({ "kind": "simulation", "heading": "Linear maps", "environment": "prod" });
    let (status, made) = rig.call(Method::POST, &visuals, Some(&rig.token), Some(named)).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    standing(&rig, page, "v1", "made").await;
    let all = under(&rig, "shop").await;
    assert_eq!(
        all.iter().map(|(_, environment)| environment.as_str()).collect::<Vec<_>>(),
        ["prod"],
        "{all:?}"
    );
}

#[tokio::test]
async fn pages_an_agent_writes_have_visuals_picked_under_a_projects_one_environment_and_say_once_where_none_can_be_chosen()
 {
    let (rig, _) =
        rig("api-visual-under-written", &[("bigleagues", &["dev"]), ("shop", &["dev", "prod"])]).await;
    let token_of = |agent: &str| {
        std::fs::read_to_string(rig.dir.join(format!("data/slots/{agent}/token"))).unwrap().trim().to_string()
    };
    let mut written = Vec::new();
    for project in ["bigleagues", "shop"] {
        let made = json!({ "title": format!("Written in {project}"), "body": BODY, "project": project });
        let writer = token_of(&format!("{project}-writer"));
        let (status, page) = rig.call(Method::POST, "/api/pages", Some(&writer), Some(made)).await;
        assert_eq!(status, StatusCode::OK, "{page}");
        written.push(page["id"].as_str().unwrap().to_string());
    }
    let (one, several) = (&written[0], &written[1]);

    // Under the one environment: its writer named a passage, made a visual under it.
    let made = standing(&rig, one, "v1", "made").await;
    assert_eq!(made["kind"], "passage", "{made}");
    let all = under(&rig, "bigleagues").await;
    assert!(all.len() >= 2 && all.iter().all(|(_, environment)| environment == "dev"), "{all:?}");

    // With several, nothing asked, and the page says why among its visuals, once however often it is written.
    let note = standing(&rig, several, "v1", "failed").await;
    let cli = brand::CLI;
    assert_eq!(
        (note["kind"].as_str(), note["why"].as_str()),
        (
            Some("pick"),
            Some(
                format!(
                    "No visuals were picked as this page was written: shop runs everything under one of its \
                     environments (dev, prod), and none could be chosen by itself. Ask for them under one with \
                     `{cli} page visualise {several} --pick --environment dev`, or turn picking off with `{cli} page \
                     visuals shop off`"
                )
                .as_str()
            )
        ),
        "{note}"
    );
    let mark = rig.mark();
    let writer = token_of("shop-writer");
    let again = json!({ "fields": { "body": format!("{BODY}\nMore.") } });
    let (status, changed) =
        rig.call(Method::PATCH, &format!("/api/records/{several}"), Some(&writer), Some(again)).await;
    assert_eq!(status, StatusCode::OK, "{changed}");
    rig.event("topic.revised", |event| event.seq > mark && event.data["record"] == several.as_str()).await;
    // Pages written are heard one after another: one written after it says so once it was heard.
    let third = json!({ "title": "Third in shop", "body": BODY, "project": "shop" });
    let (status, third) = rig.call(Method::POST, "/api/pages", Some(&writer), Some(third)).await;
    assert_eq!(status, StatusCode::OK, "{third}");
    standing(&rig, third["id"].as_str().unwrap(), "v1", "failed").await;
    // Asked under one by hand, its passages are picked.
    let picked =
        rig.send(&format!("/api/pages/{several}/visuals/pick"), json!({ "environment": "prod" })).await;
    assert_eq!(picked["most"], 3, "{picked}");
    standing(&rig, several, "v2", "made").await;
    let read = rig.read(&format!("/api/pages/{several}")).await;
    let kinds: Vec<&str> = read["page"]["data"]["visuals"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|one| one["kind"].as_str())
        .collect();
    assert_eq!(kinds, ["pick", "passage"], "said once: {read}");
    assert!(under(&rig, "shop").await.iter().all(|(_, environment)| environment == "prod"));
    // It is no visual to make again.
    let (status, refused) = rig
        .call(
            Method::POST,
            &format!("/api/pages/{several}/visuals"),
            Some(&rig.token),
            Some(json!({ "again": "v1" })),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
}
