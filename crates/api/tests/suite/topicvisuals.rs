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

#[tokio::test]
async fn a_visual_is_asked_in_a_conversation_of_its_own_which_its_page_follows_and_stopped_its_agents_turn_ends()
 {
    let rig = Rig::with("api-visual-stop", |config, dir| {
        // The tutor says what it plans, and waits there until it is let go: it is stopped before then.
        let at = dir.join("hold").display().to_string();
        let said = [
            "swallow",
            "say",
            "Plan: a grid turns.",
            "held",
            &at,
            "tutor",
            "say",
            "```html",
            "say",
            "<p>late</p>",
            "say",
            "```",
        ];
        config.adapters.push(("visualiser".into(), crate::standin::argv(&said)));
    })
    .await;
    crate::hold(&rig.dir.join("hold"));
    let rig = Rig::owned(rig).await;
    let topic = page(&rig).await;
    rig.send(
        "/api/agents",
        json!({ "name": "tutor", "adapter": "visualiser", "project": "learn", "role": "tutor" }),
    )
    .await;
    let asked = rig
        .send(&format!("/api/topics/{topic}/visuals"), json!({ "passage": "A matrix moves every point." }))
        .await;
    let at = asked["visual"]["at"].as_i64().unwrap();

    // Its turn is of the visual's own conversation, by which the page knows it.
    let thread = format!("visual:{topic}:v1:{at}");
    let started = rig.event("agent.turn.started", |event| event.data["thread"] == thread.as_str()).await;
    let turn = started.data["turn"].as_str().unwrap().to_string();

    // Stopped: the page says so and by whom, and the agent's turn is ended, called off.
    let stopped = rig.send(&format!("/api/topics/{topic}/visuals/v1/stop"), json!({})).await;
    let one = visual_of(&stopped, "v1");
    assert_eq!(one["status"], "failed", "{stopped}");
    assert!(one["why"].as_str().unwrap_or_default().starts_with("Stopped by"), "{one}");
    let finished = rig.event("agent.turn.finished", |event| event.data["turn"] == turn.as_str()).await;
    assert_eq!(
        (finished.data["ok"].as_bool(), finished.data["called_off"].as_bool()),
        (Some(false), Some(true))
    );
    let dir = rig.node().app.studio.projects.dir_of("learn").unwrap();
    assert!(!dir.join("visuals/linear-maps-1.html").exists(), "nothing written of a turn stopped");

    // Nothing is stopped that is not being made.
    let (status, again) = rig
        .call(
            Method::POST,
            &format!("/api/topics/{topic}/visuals/v1/stop"),
            Some(&rig.token),
            Some(json!({})),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{again}");
    assert!(again.to_string().contains("nothing to stop"), "{again}");
}

/// The visual `id` of a page as an answer holds it.
fn visual_of(page: &Value, id: &str) -> Value {
    page["data"]["visuals"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|one| one.as_str().map_or(one.clone(), |text| serde_json::from_str(text).unwrap_or_default()))
        .find(|one| one["id"] == id)
        .unwrap_or_default()
}

/// Every agent of the projects: names two passages where it is asked to name some, and answers with a page where it
/// is asked for one.
const PICKS_OR_PAGE: &[&str] = &[
    "read",
    "where",
    "PASSAGE:",
    "(",
    "say",
    "PASSAGE: A matrix **moves** every point of the plane.",
    "say",
    "SHOWS: Each point slides to where the matrix sends it.",
    "say",
    "PASSAGE: Each column says where one of the unit steps lands.",
    "say",
    "SHOWS: The unit steps move first, and the rest follow.",
    ")",
    "say",
    "```html",
    "say",
    "<p>moving</p>",
    "say",
    "```",
];

#[tokio::test]
async fn an_agent_that_writes_a_page_names_its_passages_and_each_is_made_a_visual_while_its_project_says_so()
{
    let rig = Rig::with("api-visual-picks", |config, _| {
        config.adapters.push(("visualiser".into(), crate::standin::argv(PICKS_OR_PAGE)));
    })
    .await;
    let rig = Rig::owned(rig).await;
    for name in ["Learn", "Quiet"] {
        rig.send("/api/projects", json!({ "name": name })).await;
    }
    // The factory's topics are set up by whoever manages it, with its first page.
    rig.send("/api/topics", json!({ "title": "Notes", "body": "First.", "project": "learn" })).await;
    for (name, project, role) in
        [("tutor", "learn", "tutor"), ("writer", "learn", "writer"), ("scribe", "quiet", "writer")]
    {
        rig.send(
            "/api/agents",
            json!({ "name": name, "adapter": "visualiser", "project": project, "role": role }),
        )
        .await;
    }
    // Given as pages are written unless a project says not, three at most a page.
    assert_eq!(rig.read("/api/projects/learn/visuals").await, json!({ "on": true, "most": 3 }));
    let (status, quiet) = rig
        .call(Method::PUT, "/api/projects/quiet/visuals", Some(&rig.token), Some(json!({ "on": false })))
        .await;
    assert_eq!((status, quiet), (StatusCode::OK, json!({ "on": false, "most": 3 })));
    rig.event("topic.visuals.written", |event| event.data["project"] == "quiet" && event.data["on"] == false)
        .await;
    let (status, refused) = rig
        .call(Method::PUT, "/api/projects/learn/visuals", Some(&rig.token), Some(json!({ "most": 11 })))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");

    // Each agent writes a page of its project: the one whose project says not first.
    let token_of = |agent: &str| {
        std::fs::read_to_string(rig.dir.join(format!("data/slots/{agent}/token"))).unwrap().trim().to_string()
    };
    let body = "# Linear maps\n\nA matrix **moves** every point of the plane.\n\nEach column says where one of the unit steps lands.";
    // What is printed as a turn goes is passed on and never kept: followed from before it is asked.
    let mut printed = rig.follow_after(rig.mark(), "agent.output");
    let mut pages = Vec::new();
    for (agent, project) in [("scribe", "quiet"), ("writer", "learn")] {
        let made = json!({ "title": format!("Maps of {project}"), "body": body, "project": project });
        let (status, page) = rig.call(Method::POST, "/api/topics", Some(&token_of(agent)), Some(made)).await;
        assert_eq!(status, StatusCode::OK, "{page}");
        pages.push(page["id"].as_str().unwrap().to_string());
    }
    let (quiet, learn) = (&pages[0], &pages[1]);

    // Its writer named two passages, and each is made, of its words as the page reads them, saying what it shows.
    let first = standing(&rig, learn, "v1", "made").await;
    let second = standing(&rig, learn, "v2", "made").await;
    assert_eq!(first["on"], json!({ "quote": "A matrix moves every point of the plane." }), "{first}");
    assert_eq!(
        (first["heading"].as_str(), first["shows"].as_str()),
        (Some("Linear maps"), Some("Each point slides to where the matrix sends it."))
    );
    assert_eq!(second["passage"], "Each column says where one of the unit steps lands.");
    // The page of the project that says not, written before it, was given none.
    let none = rig.read(&format!("/api/topics/{quiet}")).await;
    assert!(none["topic"]["data"]["visuals"].as_array().is_none_or(Vec::is_empty), "{none}");
    // What a turn printed says the conversation it is of: a visual's, by which its page follows it.
    let heard = async {
        while printed.next().await.is_ok_and(|event| {
            !event.data["thread"].as_str().unwrap_or_default().starts_with(&format!("visual:{learn}:"))
        }) {}
    };
    assert!(
        tokio::time::timeout(crate::PATIENCE, heard).await.is_ok(),
        "what a visual's turn printed, of its conversation"
    );

    // Asked by hand, as many as the page lacks of the most; then none, and none where its project says not.
    let picked = rig.send(&format!("/api/topics/{learn}/visuals/pick"), json!({})).await;
    assert_eq!(picked["most"], 1);
    standing(&rig, learn, "v3", "made").await;
    let read = rig.read(&format!("/api/topics/{learn}")).await;
    assert_eq!(
        read["topic"]["data"]["visuals"].as_array().map(Vec::len),
        Some(3),
        "only as many as it lacked"
    );
    for (page, says) in [(learn, "the 3 visuals"), (quiet, "given no visuals")] {
        let (status, refused) = rig
            .call(
                Method::POST,
                &format!("/api/topics/{page}/visuals/pick"),
                Some(&rig.token),
                Some(json!({})),
            )
            .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
        assert!(refused.to_string().contains(says), "{refused}");
    }
}
