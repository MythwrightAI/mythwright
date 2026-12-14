//! A visual of a page of no project (card 870, A2): made by an agent of
//! the factory's (a tutor of no project, or one named), with `std/visualise`
//! applied in no project; kept as an attachment of the page, since it has
//! no folder, and played at that attachment's view; made again, the one
//! before goes to the Trash; removed, into the Trash and given back from
//! there as an attachment that is no visual's. A tutor the asker may not ask
//! is passed over, before the factory's rule for who work goes to sees it,
//! and said where nobody is left. A project's page is as before
//! (`topicvisuals.rs`).

use kernel::Principal;
use kernel::topics::visual::Outcome;
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

/// What the factory's tutor answers: a page in a block of code.
const MADE: &[&str] = &[
    "swallow",
    "say",
    "Plan: a frog leaps.",
    "say",
    "```html",
    "say",
    "<!doctype html><p>A frog leaps.</p>",
    "say",
    "```",
];

/// What a project's tutor answers, so that its page is known from the factory's.
const THE_PROJECTS: &[&str] = &["swallow", "say", "```html", "say", "<p>the project's</p>", "say", "```"];

/// A page of no project, by its id.
async fn loose(rig: &Rig) -> String {
    let made = rig.send("/api/pages", json!({ "title": "Loose page", "body": "A frog leaps far." })).await;
    made["id"].as_str().unwrap().to_string()
}

/// The page's visual `id` once it stands so.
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

/// What is attached to the page, each by its name.
async fn attached(rig: &Rig, topic: &str) -> Vec<(String, String)> {
    let listed = rig.read(&format!("/api/records/{topic}/attachments")).await;
    let all =
        listed.as_array().cloned().or_else(|| listed["attachments"].as_array().cloned()).unwrap_or_default();
    all.iter()
        .map(|one| (one["id"].as_str().unwrap().to_string(), one["name"].as_str().unwrap().to_string()))
        .collect()
}

/// The view of an attachment: its status and its page.
async fn view(rig: &Rig, id: &str, query: &str) -> (StatusCode, String) {
    let url = format!("{}/api/attachments/{id}/view{query}", rig.url);
    let response = rig.client.get(url).bearer_auth(&rig.token).send().await.unwrap();
    (response.status(), response.text().await.unwrap())
}

/// The Trash's entries of attachments, each by the name it had.
async fn trashed(rig: &Rig) -> Vec<(String, String)> {
    let trash = rig.read("/api/trash").await;
    let all = trash["trash"].as_array().cloned().unwrap_or_default();
    all.iter()
        .filter(|one| one["kind"] == "attachment")
        .map(|one| {
            (one["id"].as_str().unwrap().to_string(), one["called"].as_str().unwrap_or_default().to_string())
        })
        .collect()
}

async fn factory(label: &str) -> Rig {
    let rig = Rig::with(label, |config, _| {
        config.adapters.push(("visualiser".into(), crate::standin::argv(MADE)));
        config.adapters.push(("projects".into(), crate::standin::argv(THE_PROJECTS)));
    })
    .await;
    Rig::owned(rig).await
}

#[tokio::test]
async fn a_page_of_no_project_gets_its_visual_from_the_factorys_tutor_kept_as_an_attachment_of_the_page() {
    let rig = factory("api-factory-visuals").await;
    rig.send("/api/projects", json!({ "name": "Learn", "set_up": false })).await;
    // A project's tutor is not asked for a page of no project: only the factory's.
    let learn = json!({ "name": "learn-tutor", "adapter": "projects", "project": "learn", "role": "tutor", "template": "helper" });
    rig.send("/api/agents", learn).await;
    let maker = rig
        .send("/api/agents", json!({ "name": "maker", "adapter": "visualiser", "template": "visual-maker" }))
        .await;
    assert!(maker["project"].is_null(), "the template makes it the factory's: {maker}");
    let topic = loose(&rig).await;

    let asked =
        rig.send(&format!("/api/pages/{topic}/visuals"), json!({ "passage": "A frog leaps far." })).await;
    assert_eq!(
        (asked["project"].clone(), asked["kept"].clone()),
        (Value::Null, json!("an attachment of its page")),
        "{asked}"
    );
    let made = standing(&rig, &topic, "v1", "made").await;
    assert_eq!(made["made_by"], "maker", "{made}");
    let first = made["attached"].as_str().unwrap().to_string();
    let at = made["at"].as_i64().unwrap();
    assert_eq!(attached(&rig, &topic).await, [(first.clone(), format!("loose-page-1@{at}.html"))]);

    // Played at its view, held to the box every attached page is; filling its frame, with no padding of its own.
    let (status, page) = view(&rig, &first, "").await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        page.ends_with("<!doctype html><p>A frog leaps.</p>\n") && page.contains("padding:12px"),
        "{page}"
    );
    let (_, whole) = view(&rig, &first, "?whole=1").await;
    assert!(whole.contains("padding:0") && !whole.contains("padding:12px"), "{whole}");

    // Asked for changes: made again from it, attached anew, and the one before in the Trash.
    rig.send(&format!("/api/pages/{topic}/visuals"), json!({ "again": "v1", "asked": "Slower." })).await;
    let again = loop {
        let one = standing(&rig, &topic, "v1", "made").await;
        if one["attached"] != first.as_str() {
            break one;
        }
    };
    let second = again["attached"].as_str().unwrap().to_string();
    let names = attached(&rig, &topic).await;
    assert_eq!(names.len(), 1, "one attachment for it: {names:?}");
    assert_eq!(names[0].0, second);
    let gone = trashed(&rig).await;
    assert_eq!(gone.len(), 1, "{gone:?}");
    assert_eq!(gone[0].1, format!("loose-page-1@{at}.html"));

    // Removed: what the page keeps of it, and its attachment, into the Trash; given back, it is an attachment of the
    // page again, and no visual's.
    let (status, removed) =
        rig.call(Method::DELETE, &format!("/api/pages/{topic}/visuals/v1"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{removed}");
    assert_eq!(removed["data"]["visuals"], json!([]));
    assert!(attached(&rig, &topic).await.is_empty());
    let entry = trashed(&rig).await.into_iter().find(|(_, name)| *name == names[0].1).unwrap();
    rig.send(&format!("/api/trash/{}/restore", entry.0), json!({})).await;
    assert_eq!(attached(&rig, &topic).await, names);
    let read = rig.read(&format!("/api/pages/{topic}")).await;
    assert_eq!(read["page"]["data"]["visuals"], json!([]));

    // Named, a project's agent makes one for a page of no project.
    rig.send(
        &format!("/api/pages/{topic}/visuals"),
        json!({ "passage": "A frog leaps far.", "agent": "learn-tutor" }),
    )
    .await;
    let named = standing(&rig, &topic, "v1", "made").await;
    assert_eq!(named["made_by"], "learn-tutor", "{named}");
    let (_, page) = view(&rig, named["attached"].as_str().unwrap(), "").await;
    assert!(page.ends_with("<p>the project's</p>\n"), "{page}");
}

#[tokio::test]
async fn a_visual_of_a_page_of_no_project_with_no_tutor_of_the_factorys_or_none_the_asker_may_ask_says_why() {
    let rig = factory("api-factory-visuals-none").await;
    rig.send("/api/projects", json!({ "name": "Learn", "set_up": false })).await;
    let learn = json!({ "name": "learn-tutor", "adapter": "projects", "project": "learn", "role": "tutor", "template": "helper" });
    rig.send("/api/agents", learn).await;
    let topic = loose(&rig).await;
    rig.send(&format!("/api/pages/{topic}/visuals"), json!({ "passage": "A frog leaps far." })).await;
    let failed = standing(&rig, &topic, "v1", "failed").await;
    assert_eq!(
        failed["why"],
        "No agent of the factory's is a tutor to make it: add one from the template Visual maker, or ask one by its name."
    );

    // A tutor of the factory's holding the board, which whoever asks does not: passed over, and said so.
    let wide = json!({ "name": "wide-tutor", "adapter": "visualiser", "role": "tutor", "scopes": ["records", "board"] });
    rig.send("/api/agents", wide).await;
    let narrow = crate::held::key(&rig, &["records", "blueprints", "agents", "projects"]).await;
    let ask = |body: Value| {
        let (rig, narrow, topic) = (&rig, narrow.clone(), topic.clone());
        async move {
            rig.call(Method::POST, &format!("/api/pages/{topic}/visuals"), Some(&narrow), Some(body)).await
        }
    };
    let (status, asked) = ask(json!({ "again": "v1" })).await;
    assert_eq!(status, StatusCode::OK, "{asked}");
    let passed = standing(&rig, &topic, "v1", "failed").await;
    assert_eq!(
        passed["why"],
        "The factory's tutors hold what you do not, so you cannot ask them: `wide-tutor` holds `board`. Ask somebody \
         who holds it, or ask another agent by its name."
    );

    // The factory's rule for who work goes to is shown only those the asker may ask: it would take `wide-tutor`.
    let rule = r#"
var meta = { name: "dispatch", version: 1, ends: ["said"] };
function next(view) {
  var agents = view.about.agents;
  var wide = agents.filter(function (one) { return one.name === "wide-tutor"; })[0];
  return { end: "said", said: { take: (wide || agents[0]).name } };
}
"#;
    rig.send("/api/blueprints", json!({ "source": rule, "file": "dispatch.js" })).await;
    rig.send("/api/agents", json!({ "name": "maker", "adapter": "visualiser", "template": "visual-maker" }))
        .await;
    let (status, asked) = ask(json!({ "again": "v1" })).await;
    assert_eq!(status, StatusCode::OK, "{asked}");
    let made = standing(&rig, &topic, "v1", "made").await;
    assert_eq!(made["made_by"], "maker", "{made}");
    // Whoever holds the board asks it, as the rule says.
    rig.send(&format!("/api/pages/{topic}/visuals"), json!({ "again": "v1" })).await;
    let made = loop {
        let one = standing(&rig, &topic, "v1", "made").await;
        if one["made_by"] != "maker" {
            break one;
        }
    };
    assert_eq!(made["made_by"], "wide-tutor", "{made}");
}

#[tokio::test]
async fn a_visual_of_a_page_of_no_project_is_attached_once_whatever_stops_and_its_attachment_taken_away_is_said()
 {
    let rig = Rig::with("api-factory-visuals-once", |config, dir| {
        let at = dir.join("hold").display().to_string();
        let said = ["swallow", "held", &at, "maker", "say", "```html", "say", "<p>late</p>", "say", "```"];
        config.adapters.push(("visualiser".into(), crate::standin::argv(&said)));
    })
    .await;
    crate::hold(&rig.dir.join("hold"));
    let rig = Rig::owned(rig).await;
    rig.send("/api/agents", json!({ "name": "maker", "adapter": "visualiser", "template": "visual-maker" }))
        .await;
    let topic = loose(&rig).await;
    let asked =
        rig.send(&format!("/api/pages/{topic}/visuals"), json!({ "passage": "A frog leaps far." })).await;
    let at = asked["visual"]["at"].as_i64().unwrap();
    let app = &rig.node().app;
    let keeper = topics::Topics::new(app.journal.clone(), app.studio.clone(), None);
    let system = Principal::system();
    let made = |asked_at: i64| Outcome {
        status: "made".into(),
        made_by: "maker".into(),
        asked_at: Some(asked_at),
        ..Outcome::default()
    };

    // An outcome that no longer counts (to an asking before this one) attaches nothing.
    keeper.made_attached(&topic, "v1", made(at - 1), "<p>stale</p>", &system).await.unwrap();
    assert!(attached(&rig, &topic).await.is_empty());
    // Attached, and stopped before the visual said so: the step asked again finds it and attaches nothing more.
    let name = format!("loose-page-1@{at}.html");
    let first = app
        .studio
        .records
        .attach(&topic, (&name, Some("text/html")), b"<p>first</p>".to_vec(), &system, None)
        .await
        .unwrap();
    let shown = keeper.made_attached(&topic, "v1", made(at), "<p>first</p>", &system).await.unwrap();
    assert!(shown.to_string().contains(&first.id), "{shown}");
    assert_eq!(attached(&rig, &topic).await, [(first.id.clone(), name.clone())]);
    // The agent's answer, late now that it is made, attaches nothing either.
    crate::let_go("the tutor to be waiting", &rig.dir.join("hold")).await;
    let visualise =
        |event: &kernel::Event| event.data["key"].as_str().is_some_and(|key| key.starts_with("visual-"));
    rig.event("instance.finished", visualise).await;
    assert_eq!(attached(&rig, &topic).await, [(first.id.clone(), name)]);

    // Its attachment taken away by hand: there is nothing to make changes from, and Remove still works.
    let (status, _) = rig
        .call(
            Method::DELETE,
            &format!("/api/records/{topic}/attachments/{}", first.id),
            Some(&rig.token),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(keeper.made_before(&topic, "v1", &system).await.unwrap(), None);
    let (status, view) = view(&rig, &first.id, "").await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{view}");
    let (status, removed) =
        rig.call(Method::DELETE, &format!("/api/pages/{topic}/visuals/v1"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{removed}");
}

/// One project page's visual made, asked for changes and made again, in a factory of its own whose comparison of
/// `std/visualise` has the one way `way`: 6 as it last shipped (`raced/visualise6.js`, loaded as the factory's own), or
/// 7 as it ships. What it came to: the versions its instances ran, each run's steps in order, how the visual stands,
/// and its file.
async fn raced(way: &str) -> (Vec<String>, Vec<Vec<String>>, Value, String) {
    let rig = factory(&format!("api-visualise-raced-{way}")).await;
    rig.send("/api/projects", json!({ "name": "Learn", "set_up": false })).await;
    let tutor = json!({ "name": "tutor", "adapter": "visualiser", "project": "learn", "role": "tutor", "template": "helper" });
    rig.send("/api/agents", tutor).await;
    let version = match way {
        "6" => {
            let source = include_str!("raced/visualise6.js").replacen("  version: 6,\n", "", 1);
            let loaded = rig.send("/api/blueprints", json!({ "source": source })).await;
            loaded["version"].as_str().unwrap_or_else(|| panic!("{loaded}")).to_string()
        }
        _ => way.to_string(),
    };
    let one = json!({ "name": format!("v{way}"), "blueprint": "std/visualise", "version": version });
    let asked = json!({ "name": "visuals", "project": "learn", "of": "std/visualise", "per": "topic", "ways": [one] });
    assert_eq!(rig.send("/api/comparisons", asked).await["of"], "std/visualise");
    let made = rig
        .send("/api/pages", json!({ "title": "Linear maps", "body": "A matrix moves.", "project": "learn" }))
        .await;
    let topic = made["id"].as_str().unwrap().to_string();
    rig.send(&format!("/api/pages/{topic}/visuals"), json!({ "passage": "A matrix moves." })).await;
    let first = standing(&rig, &topic, "v1", "made").await;
    rig.send(&format!("/api/pages/{topic}/visuals"), json!({ "again": "v1", "asked": "Slower." })).await;
    let visual = loop {
        let one = standing(&rig, &topic, "v1", "made").await;
        if one["at"] != first["at"] {
            break one;
        }
    };
    let instances = rig.read("/api/processes?project=learn&limit=100").await;
    let mut ran = Vec::new();
    let mut steps = Vec::new();
    for one in instances["instances"].as_array().unwrap() {
        let blueprint = one["blueprint"].as_str().unwrap_or_default();
        if kernel::worded::bare(blueprint) != "std/visualise" {
            continue;
        }
        ran.push(blueprint.to_string());
        let listed = rig.read(&format!("/api/runs?instance={}&limit=10", one["id"].as_str().unwrap())).await;
        for run in listed["runs"].as_array().unwrap() {
            let whole = rig.read(&format!("/api/runs/{}", run["id"].as_str().unwrap())).await;
            let keys = whole["steps"].as_array().into_iter().flatten();
            steps.push(keys.map(|step| step["step"].as_str().unwrap_or_default().to_string()).collect());
        }
    }
    steps.sort();
    let file = std::fs::read_to_string(
        rig.node().app.studio.projects.dir_of("learn").unwrap().join("visuals/linear-maps-1.html"),
    )
    .unwrap();
    let kept = json!({ "status": visual["status"], "made_by": visual["made_by"], "file": visual["file"], "attached": visual["attached"] });
    (ran, steps, kept, file)
}

#[tokio::test]
async fn std_visualise_7_makes_a_projects_page_its_visual_as_6_did() {
    let (ran6, steps6, kept6, file6) = raced("6").await;
    let (ran7, steps7, kept7, file7) = raced("7").await;
    assert_eq!(ran6.len(), 2, "two askings each: {ran6:?}");
    assert!(ran7.iter().all(|one| !ran6.contains(one)), "each way ran its own version: {ran6:?} {ran7:?}");
    assert_eq!(steps6, steps7, "the same steps, run for run");
    assert_eq!(kept6, kept7);
    assert_eq!(file6, file7);
}

#[tokio::test]
async fn a_visual_made_again_whose_daemon_stopped_before_the_one_before_went_to_the_trash_sends_it_there_once_back()
 {
    let rig = Rig::with("api-factory-visuals-stopped", |config, dir| {
        // It waits only while the test holds it: the first making goes straight through.
        let at = dir.join("hold").display().to_string();
        let said = ["swallow", "held", &at, "maker", "say", "```html", "say", "<p>again</p>", "say", "```"];
        config.adapters.push(("visualiser".into(), crate::standin::argv(&said)));
    })
    .await;
    let mut rig = Rig::owned(rig).await;
    rig.send("/api/agents", json!({ "name": "maker", "adapter": "visualiser", "template": "visual-maker" }))
        .await;
    let topic = loose(&rig).await;
    rig.send(&format!("/api/pages/{topic}/visuals"), json!({ "passage": "A frog leaps far." })).await;
    let first = standing(&rig, &topic, "v1", "made").await;
    let before = first["attached"].as_str().unwrap().to_string();

    // Made again, its agent held at work.
    crate::hold(&rig.dir.join("hold"));
    let again =
        rig.send(&format!("/api/pages/{topic}/visuals"), json!({ "again": "v1", "asked": "Slower." })).await;
    let at = again["visual"]["at"].as_i64().unwrap();
    let thread = format!("visual:{topic}:v1:{at}");
    rig.event("agent.turn.started", |event| event.data["thread"] == thread.as_str()).await;
    // What a daemon stopped between the two writes leaves: the new page attached and the visual said made with it, the
    // one before still attached and in no Trash.
    let (app, system) = (&rig.node().app, Principal::system());
    let name = format!("loose-page-1@{at}.html");
    let now = app.studio.records.attach(
        &topic,
        (&name, Some("text/html")),
        b"<p>again</p>".to_vec(),
        &system,
        None,
    );
    let now = now.await.unwrap();
    let keeper = topics::Topics::new(app.journal.clone(), app.studio.clone(), None);
    let outcome = Outcome {
        status: "made".into(),
        made_by: "maker".into(),
        asked_at: Some(at),
        attached: Some(now.id.clone()),
        ..Outcome::default()
    };
    keeper.came_out(&topic, "v1", outcome, &system).await.unwrap();
    assert_eq!(attached(&rig, &topic).await.len(), 2);

    // Started again, its blueprint asks again and says it made, and the one before goes to the Trash.
    rig.restart().await;
    crate::let_go("the tutor to be waiting again", &rig.dir.join("hold")).await;
    let key = format!("visual-{topic}-v1-{at}");
    rig.event("instance.finished", |event| event.data["key"] == key.as_str()).await;
    assert_eq!(attached(&rig, &topic).await, [(now.id.clone(), name)]);
    let gone = trashed(&rig).await;
    assert_eq!(
        gone.iter().map(|(_, called)| called.as_str()).collect::<Vec<_>>(),
        [format!("loose-page-1@{}.html", first["at"])]
    );
    assert!(!attached(&rig, &topic).await.iter().any(|(id, _)| *id == before));
    let read = rig.read(&format!("/api/pages/{topic}")).await;
    assert!(read.to_string().contains(&now.id), "the visual names the one kept: {read}");
}
