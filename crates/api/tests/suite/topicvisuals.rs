//! A page's visuals over HTTP (`/api/topics/{id}/visuals`): asked for on a
//! page of a project, made by the project's tutor through `std/visualise`,
//! kept with the page as it comes out and written as a file of the
//! project; asked for again with changes; taken away into the Trash; and
//! said not to be made, with why, where there is no tutor.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

/// What the stand-in tutor answers: a page in a block of code, with words around it.
const ANSWER: &[&str] = &[
    "swallow",
    "say",
    "Here is the visual.",
    "say",
    "```html",
    "say",
    "<!doctype html><title>Grid</title><p>A grid turns.</p>",
    "say",
    "```",
];

async fn page(rig: &Rig) -> String {
    rig.send("/api/projects", json!({ "name": "Learn" })).await;
    let made = rig
        .send("/api/topics", json!({ "title": "Linear maps", "body": "A matrix moves every point of the plane.", "project": "learn" }))
        .await;
    made["id"].as_str().unwrap().to_string()
}

/// The page's visual `id` once it stands so, as the page reads it.
async fn standing(rig: &Rig, topic: &str, id: &str, status: &str) -> Value {
    loop {
        let mark = rig.mark();
        let read = rig.read(&format!("/api/topics/{topic}")).await;
        let found = read["topic"]["data"]["visuals"]
            .as_array()
            .and_then(|all| all.iter().find(|one| one["id"] == id).cloned());
        if let Some(one) = found.filter(|one| one["status"] == status) {
            return one;
        }
        // What was said of it after the mark, whenever it was said: the page read before, and changed since.
        let mut said = rig.follow_after(mark, "topic.visual");
        let heard = async { while said.next().await.is_ok_and(|event| event.data["record"] != topic) {} };
        assert!(
            tokio::time::timeout(crate::PATIENCE, heard).await.is_ok(),
            "{id} never came to stand {status}"
        );
    }
}

#[tokio::test]
async fn a_visual_is_made_by_the_projects_tutor_kept_with_the_page_and_written_as_a_file_of_the_project() {
    let rig = Rig::with("api-visuals", |config, _| {
        config.adapters.push(("visualiser".into(), crate::standin::argv(ANSWER)));
    })
    .await;
    let rig = Rig::owned(rig).await;
    let topic = page(&rig).await;
    rig.send(
        "/api/agents",
        json!({ "name": "tutor", "adapter": "visualiser", "project": "learn", "role": "tutor" }),
    )
    .await;
    let on = json!({ "quote": "moves every point", "before": "A matrix ", "after": " of the plane." });
    let asked = rig
        .send(
            &format!("/api/topics/{topic}/visuals"),
            json!({ "kind": "passage", "passage": "A matrix moves every point of the plane.", "on": on }),
        )
        .await;
    assert_eq!(
        (
            asked["visual"]["id"].as_str(),
            asked["visual"]["status"].as_str(),
            asked["visual"]["file"].as_str(),
            asked["project"].as_str()
        ),
        (Some("v1"), Some("making"), Some("visuals/linear-maps-1.html"), Some("learn")),
        "{asked}"
    );
    assert_eq!(asked["visual"]["on"], on);

    let made = standing(&rig, &topic, "v1", "made").await;
    assert!(made["made_by"].as_str().unwrap_or_default().contains("tutor"), "{made}");
    let dir = rig.node().app.studio.projects.dir_of("learn").unwrap();
    let file = std::fs::read_to_string(dir.join("visuals/linear-maps-1.html")).unwrap();
    assert_eq!(
        file, "<!doctype html><title>Grid</title><p>A grid turns.</p>\n",
        "the page alone, out of the answer"
    );

    // Asked for again with changes: being made, as asked now, and made again.
    let again = rig
        .send(&format!("/api/topics/{topic}/visuals"), json!({ "again": "v1", "asked": "Slower, please." }))
        .await;
    assert_eq!(
        (again["visual"]["status"].as_str(), again["visual"]["asked"].as_str()),
        (Some("making"), Some("Slower, please."))
    );
    let (status, twice) = rig
        .call(
            Method::POST,
            &format!("/api/topics/{topic}/visuals"),
            Some(&rig.token),
            Some(json!({ "again": "v1" })),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "not asked twice while it is made: {twice}");
    standing(&rig, &topic, "v1", "made").await;

    // Taken away: the page keeps nothing of it, and its file is in the Trash.
    let (status, gone) =
        rig.call(Method::DELETE, &format!("/api/topics/{topic}/visuals/v1"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{gone}");
    assert_eq!(gone["data"]["visuals"], json!([]));
    assert!(!dir.join("visuals/linear-maps-1.html").exists(), "its file taken away");
    let next = rig
        .send(
            &format!("/api/topics/{topic}/visuals"),
            json!({ "kind": "simulation", "heading": "Linear maps" }),
        )
        .await;
    assert_eq!(
        (next["visual"]["kind"].as_str(), next["visual"]["status"].as_str()),
        (Some("simulation"), Some("making")),
        "{next}"
    );
}

#[tokio::test]
async fn with_no_tutor_a_visual_is_said_not_made_and_why_and_a_page_of_no_project_is_refused() {
    let rig = Rig::new().await;
    let topic = page(&rig).await;
    rig.send(&format!("/api/topics/{topic}/visuals"), json!({ "passage": "A matrix moves every point." }))
        .await;
    let failed = standing(&rig, &topic, "v1", "failed").await;
    assert!(failed["why"].as_str().unwrap_or_default().contains("no tutor"), "{failed}");

    let loose = rig.send("/api/topics", json!({ "title": "Loose page", "body": "Words." })).await;
    let loose = loose["id"].as_str().unwrap();
    for (path, body, says) in [
        (format!("/api/topics/{loose}/visuals"), json!({ "passage": "Words." }), "of no project"),
        (format!("/api/topics/{topic}/visuals"), json!({ "kind": "film", "passage": "Words." }), "`film`"),
        (format!("/api/topics/{topic}/visuals"), json!({ "kind": "passage" }), "say which"),
    ] {
        let (status, answer) = rig.call(Method::POST, &path, Some(&rig.token), Some(body)).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{answer}");
        assert!(answer.to_string().contains(says), "{answer}");
    }
}
