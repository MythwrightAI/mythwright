//! A comment on a library's document asks an agent as one on a page does
//! (card 836, after card 1244's `docasked.rs`): the agent named is told it
//! can ask for a picture or a simulation of the document's section the
//! comment is on, in the words a page's agent is told (card 791); asked so
//! while it answers there, the project's tutor makes it, it is kept with the
//! document, and the factory says under the comment that it is ready. Who
//! may read the document is asked as a page's readers are: one kept from
//! it cannot have an agent read it for them, even one that may read it.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

/// A library of the project's documents, and one of days kept to `private:journal`.
const LIBRARIES: &str = r#"
blueprint: libraries
permissions: [projects]
steps:
  docs:
    do: collection.ensure
    with:
      name: docs
      store: documents
      at: docs
      fields: { title: { type: text, required: true }, body: { type: text }, path: { type: text } }
      history: { record.created: "{actor} wrote it", record.commented: "{actor} said: {body}" }
  days:
    do: collection.ensure
    with:
      name: days
      store: documents
      at: notes/days
      reads: private:journal
      fields: { title: { type: text, required: true }, body: { type: text }, path: { type: text } }
      history: { record.created: "{actor} wrote it", record.commented: "{actor} said: {body}" }
"#;

/// The document of the open library the visual is asked on.
const DOC: &str = "shop-docs:scaling";
/// The document of the library kept private.
const DAY: &str = "shop-days:monday";

/// The project `shop` with both libraries, a document in each, their discussions on.
async fn shop(rig: &Rig) {
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    // A simulation here is its agent's to make in one turn (`std/visualise`), as under its mode `agent` (card 1424).
    rig.call(
        reqwest::Method::PUT,
        "/api/projects/shop/run-mode",
        Some(&rig.token),
        Some(json!({ "mode": "agent" })),
    )
    .await;
    let applied =
        rig.send("/api/apply", json!({ "source": LIBRARIES, "project": "shop", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    for (path, content) in [
        (
            "docs/scaling.md",
            "# Scaling out\n\n## Load\n\nRequests queue when load rises past what one machine serves.\n",
        ),
        ("notes/days/monday.md", "# Monday\n\nThe spare key is under the mat.\n"),
    ] {
        let written = Some(json!({ "path": path, "content": content }));
        let (status, answer) =
            rig.call(Method::PUT, "/api/projects/shop/file", Some(&rig.token), written).await;
        assert_eq!(status, StatusCode::OK, "{answer}");
    }
    for doc in [DOC, DAY] {
        rig.discussed(doc).await;
    }
}

/// The credential an agent's program reads each time it asks the factory anything.
fn token_of(rig: &Rig, agent: &str) -> String {
    std::fs::read_to_string(rig.dir.join(format!("data/slots/{agent}/token"))).unwrap().trim().to_string()
}

#[tokio::test]
async fn an_agent_asked_on_a_documents_comment_to_show_something_has_a_simulation_made_and_said_in_its_thread()
 {
    let rig = Rig::with("api-docvisual", |config, dir| {
        // The helper waits, once told how to ask for a visual of the document, while the test asks as it would.
        let hold = dir.join("hold").display().to_string();
        let helper = [
            "read",
            "where",
            "page visualise shop-docs:scaling --heading \"Load\" --simulation --changes",
            "(",
            "held",
            &hold,
            "helper",
            "say",
            "A simulation of Load is being made.",
            ")",
            "say",
            "Nothing was offered to show it with.",
        ];
        let tutor = ["swallow", "say", "```html", "say", "<!doctype html><title>Load</title>", "say", "```"];
        config.adapters.push(("helper".into(), crate::standin::argv(&helper)));
        config.adapters.push(("tutor".into(), crate::standin::argv(&tutor)));
    })
    .await;
    crate::hold(&rig.dir.join("hold"));
    let rig = Rig::owned(rig).await;
    shop(&rig).await;
    for (name, role) in [("helper", ""), ("tutor", "tutor")] {
        let agent =
            json!({ "name": name, "adapter": name, "project": "shop", "role": role, "template": "helper" });
        rig.send("/api/agents", agent).await;
    }

    // A comment on words of the document's section, naming the helper and asking in plain words.
    let anchor =
        json!({ "quote": "Requests queue", "after": " when load rises", "under": ["Scaling out", "Load"] });
    let comment = json!({ "body": "@helper show me what happens as load rises", "anchor": anchor });
    rig.send(&format!("/api/records/{DOC}/comments"), comment).await;
    rig.event("agent.turn.started", |event| event.data["slot"] == "helper").await;
    let turns = rig.read("/api/agents/helper/turns").await;
    let prompt = turns["turns"][0]["prompt"].as_str().unwrap().to_string();
    let reply: u64 =
        turns["turns"][0]["reply_to"].as_str().unwrap().rsplit_once('#').unwrap().1.parse().unwrap();
    let cli = brand::CLI;
    for told in [
        "Requests queue when load rises past what one machine serves.".to_string(),
        "The reply is on the section \"Load\", so ask for it so:".to_string(),
        format!(
            "    {cli} page visualise {DOC} --heading \"Load\" --simulation --changes \"<what they asked to see>\""
        ),
        "appears in the page \"Scaling out\" beside that".to_string(),
    ] {
        assert!(prompt.contains(&told), "{told}\nnot in:\n{prompt}");
    }

    // Asked as `page visualise` asks, with its own key, while it answers there: the visual is that comment's.
    let asked =
        json!({ "kind": "simulation", "heading": "Load", "asked": "Show what happens as load rises." });
    let helper = token_of(&rig, "helper");
    let visuals = format!("/api/pages/{DOC}/visuals");
    let (status, made) = rig.call(Method::POST, &visuals, Some(&helper), Some(asked)).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    assert_eq!((&made["visual"]["reply"], &made["project"]), (&json!(reply), &json!("shop")), "{made}");
    crate::let_go("the helper to be waiting", &rig.dir.join("hold")).await;

    // Made, the factory says so under the comment, linking the document (card 1352: a topic: link names one); the helper's answer is there too.
    let ready = rig
        .event("record.commented", |event| {
            event.data["by"] == "system"
                && event.data["body"].as_str().is_some_and(|body| body.contains("is ready"))
        })
        .await;
    assert_eq!(
        ready.data["body"],
        "The simulation of \"Load\" asked for here is ready in [Scaling out](topic:shop-docs:scaling), beside that \
         section and in the Visual tab of the page's drawer."
    );
    rig.event("agent.turn.finished", |event| event.data["slot"] == "helper").await;
    let read = rig.read(&format!("/api/pages/{DOC}")).await;
    let under: Vec<(String, String)> = read["replies"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|one| one["parent"].as_u64() == Some(reply))
        .map(|one| {
            (one["by"].as_str().unwrap_or_default().into(), one["body"].as_str().unwrap_or_default().into())
        })
        .collect();
    let by = |who: &str| under.iter().filter(|(by, _)| by == who).count();
    assert_eq!((by("agent:helper"), by("system")), (1, 1), "{under:?}");
    let visual = &read["page"]["data"]["visuals"][0];
    assert_eq!(
        (visual["status"].as_str(), visual["asked"].as_str(), visual["by"].as_str()),
        (Some("made"), Some("Show what happens as load rises."), Some("agent:helper")),
        "{visual}"
    );
    // Kept as a file of the document's project, as a page's of a project is.
    let file = visual["file"].as_str().unwrap();
    let dir = rig.node().app.studio.projects.dir_of("shop").unwrap();
    let kept = std::fs::read_to_string(dir.join(file)).unwrap();
    assert!(kept.contains("<title>Load</title>"), "{file}: {kept}");
}

#[tokio::test]
async fn one_kept_from_a_document_cannot_have_an_agent_that_may_read_it_read_it_for_them() {
    let rig = Rig::with("api-docvisual-kept", |config, _| {
        // Says back what it was handed: what it was given is what it answers.
        config.adapters.push(("echo".into(), crate::standin::argv(&["cat"])));
    })
    .await;
    let rig = Rig::owned(rig).await;
    shop(&rig).await;
    // An agent given the days to read, beside what every agent holds.
    let mut scopes: Vec<&str> = kernel::principal::AGENT_SCOPES.to_vec();
    scopes.push("private:journal");
    let agent = json!({ "name": "scribe", "adapter": "echo", "template": "helper", "scopes": scopes });
    rig.send("/api/agents", agent).await;
    let pages = format!("/api/pages/{DAY}/replies");
    let comments = format!("/api/records/{DAY}/comments");

    // Somebody who may comment and ask agents everywhere but in the days: refused by every door, and nobody asked.
    let made = rig
        .send(
            "/api/credentials",
            json!({ "name": "outsider", "scopes": ["projects", "records", "agents", "channels"] }),
        )
        .await;
    let outsider = made["token"].as_str().unwrap().to_string();
    let asked = json!({ "body": "@scribe what does it say?" });
    let anchor = json!({ "quote": "spare key", "before": "The ", "after": " is under" });
    let on_words = json!({ "body": "@scribe where is it?", "anchor": anchor });
    let agents = format!("/api/pages/{DAY}/agents");
    let page = format!("/api/pages/{DAY}");
    // The pages' doors answer it as no page, as a page kept from them is; a record's says the table is kept private.
    let (gone, kept) = (StatusCode::NOT_FOUND, StatusCode::FORBIDDEN);
    let doors = [
        (Method::POST, &pages, Some(&asked), gone),
        (Method::POST, &comments, Some(&asked), kept),
        (Method::POST, &comments, Some(&on_words), kept),
        (Method::GET, &agents, None, kept),
        (Method::GET, &page, None, gone),
    ];
    for (method, path, body, refused_so) in doors {
        let (status, refused) = rig.call(method.clone(), path, Some(&outsider), body.cloned()).await;
        assert_eq!(status, refused_so, "{method} {path}: {refused}");
        assert!(!refused.to_string().contains("spare key"), "{refused}");
    }

    // Whoever may read the days asks it, and it answers with what the document says, under what asked it.
    let said = rig.send(&pages, asked.clone()).await;
    let answered = rig.event("agent.turn.finished", |event| event.data["slot"] == "scribe").await;
    assert_eq!(answered.data["reply_to"], format!("{DAY}#{}", said["seq"]), "{answered:?}");
    let read = rig.read(&format!("/api/pages/{DAY}")).await;
    let answer = read["replies"]
        .as_array()
        .unwrap()
        .iter()
        .find(|reply| reply["by"] == json!("agent:scribe"))
        .cloned()
        .unwrap_or(Value::Null);
    assert_eq!(answer["parent"], said["seq"], "{read}");
    assert!(
        answer["body"].as_str().unwrap_or_default().contains("The spare key is under the mat."),
        "{answer}"
    );
    assert_eq!(rig.count_of("agent.turn.queued").await, 1, "the outsider asked nobody");
}
