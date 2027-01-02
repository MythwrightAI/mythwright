//! A page's visuals over HTTP (`/api/pages/{id}/visuals`): asked for on a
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
    rig.send("/api/projects", json!({ "name": "Learn", "set_up": false })).await;
    // A simulation here is its agent's to make in one turn (`std/visualise`), as under its mode `agent` (card 1424).
    rig.call(
        reqwest::Method::PUT,
        "/api/projects/learn/run-mode",
        Some(&rig.token),
        Some(json!({ "mode": "agent" })),
    )
    .await;
    let made = rig
        .send("/api/pages", json!({ "title": "Linear maps", "body": "A matrix moves every point of the plane.", "project": "learn" }))
        .await;
    made["id"].as_str().unwrap().to_string()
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
            &format!("/api/pages/{topic}/visuals"),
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
        .send(&format!("/api/pages/{topic}/visuals"), json!({ "again": "v1", "asked": "Slower, please." }))
        .await;
    assert_eq!(
        (again["visual"]["status"].as_str(), again["visual"]["asked"].as_str()),
        (Some("making"), Some("Slower, please."))
    );
    let (status, twice) = rig
        .call(
            Method::POST,
            &format!("/api/pages/{topic}/visuals"),
            Some(&rig.token),
            Some(json!({ "again": "v1" })),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "not asked twice while it is made: {twice}");
    standing(&rig, &topic, "v1", "made").await;

    // Taken away: the page keeps nothing of it, and its file is in the Trash.
    let (status, gone) =
        rig.call(Method::DELETE, &format!("/api/pages/{topic}/visuals/v1"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{gone}");
    assert_eq!(gone["data"]["visuals"], json!([]));
    assert!(!dir.join("visuals/linear-maps-1.html").exists(), "its file taken away");
    let next = rig
        .send(
            &format!("/api/pages/{topic}/visuals"),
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
async fn with_no_tutor_a_visual_is_said_not_made_and_why_and_what_is_asked_is_checked() {
    let rig = Rig::new().await;
    let topic = page(&rig).await;
    rig.send(&format!("/api/pages/{topic}/visuals"), json!({ "passage": "A matrix moves every point." }))
        .await;
    let failed = standing(&rig, &topic, "v1", "failed").await;
    assert!(failed["why"].as_str().unwrap_or_default().contains("no tutor"), "{failed}");

    // A page of no project is no longer refused: its visual is the factory's agents' (`factoryvisuals.rs`).
    for (path, body, says) in [
        (format!("/api/pages/{topic}/visuals"), json!({ "kind": "film", "passage": "Words." }), "`film`"),
        (format!("/api/pages/{topic}/visuals"), json!({ "kind": "passage" }), "say which"),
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
        .send(&format!("/api/pages/{topic}/visuals"), json!({ "passage": "A matrix moves every point." }))
        .await;
    let at = asked["visual"]["at"].as_i64().unwrap();

    // Its turn is of the visual's own conversation, by which the page knows it.
    let thread = format!("visual:{topic}:v1:{at}");
    let started = rig.event("agent.turn.started", |event| event.data["thread"] == thread.as_str()).await;
    let turn = started.data["turn"].as_str().unwrap().to_string();

    // Stopped: the page says so and by whom, and the agent's turn is ended, called off.
    let stopped = rig.send(&format!("/api/pages/{topic}/visuals/v1/stop"), json!({})).await;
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
        .call(Method::POST, &format!("/api/pages/{topic}/visuals/v1/stop"), Some(&rig.token), Some(json!({})))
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
        rig.send("/api/projects", json!({ "name": name, "set_up": false })).await;
    }
    // The factory's topics are set up by whoever manages it, with its first page.
    rig.send("/api/pages", json!({ "title": "Notes", "body": "First.", "project": "learn" })).await;
    for (name, project, role) in
        [("tutor", "learn", "tutor"), ("writer", "learn", "writer"), ("scribe", "quiet", "writer")]
    {
        rig.send(
            "/api/agents",
            json!({ "name": name, "adapter": "visualiser", "project": project, "role": role , "template": "helper" }),
        )
        .await;
    }
    // Given as pages are written unless a project says not, three at most a page.
    assert_eq!(rig.read("/api/projects/learn/visuals").await, json!({ "on": true, "most": 3 }));
    let (status, quiet) = rig
        .call(Method::PUT, "/api/projects/quiet/visuals", Some(&rig.token), Some(json!({ "on": false })))
        .await;
    assert_eq!((status, quiet), (StatusCode::OK, json!({ "on": false, "most": 3 })));
    rig.event("record.updated", |event| {
        event.data["project"] == "quiet" && event.data["collection"] == "page-visuals"
    })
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
        let (status, page) = rig.call(Method::POST, "/api/pages", Some(&token_of(agent)), Some(made)).await;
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
    let none = rig.read(&format!("/api/pages/{quiet}")).await;
    assert!(none["page"]["data"]["visuals"].as_array().is_none_or(Vec::is_empty), "{none}");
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
    let picked = rig.send(&format!("/api/pages/{learn}/visuals/pick"), json!({})).await;
    assert_eq!(picked["most"], 1);
    standing(&rig, learn, "v3", "made").await;
    let read = rig.read(&format!("/api/pages/{learn}")).await;
    assert_eq!(
        read["page"]["data"]["visuals"].as_array().map(Vec::len),
        Some(3),
        "only as many as it lacked"
    );
    for (page, says) in [(learn, "the 3 visuals"), (quiet, "no visuals are picked")] {
        let (status, refused) = rig
            .call(Method::POST, &format!("/api/pages/{page}/visuals/pick"), Some(&rig.token), Some(json!({})))
            .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
        assert!(refused.to_string().contains(says), "{refused}");
    }
}

/// The one row of `project`'s setting of visuals picked as its pages are written, once its board has given it.
async fn picked_row(rig: &Rig, project: &str) -> Value {
    rig.event("record.created", |event| {
        event.data["project"] == project && event.data["collection"] == "page-visuals"
    })
    .await;
    let rows = rig.read(&format!("/api/collections/{project}/page-visuals/records")).await;
    let rows = rows["records"].as_array().cloned().unwrap_or_default();
    assert_eq!(rows.len(), 1, "{rows:?}");
    rows[0].clone()
}

#[tokio::test]
async fn visuals_picked_as_a_page_is_written_are_a_row_of_the_projects_settings_mirrored_in_its_file_and_checked_at_every_door()
 {
    let rig = Rig::with("api-visual-setting", |config, _| {
        config.adapters.push(("visualiser".into(), crate::standin::argv(PICKS_OR_PAGE)));
    })
    .await;
    let rig = Rig::owned(rig).await;
    let made = rig.send("/api/projects", json!({ "name": "Learn", "set_up": false })).await;
    let dir = std::path::PathBuf::from(made["path"].as_str().unwrap());
    rig.board("learn").await;
    rig.send("/api/pages", json!({ "title": "Notes", "body": "First.", "project": "learn" })).await;
    for (name, role) in [("tutor", "tutor"), ("writer", "writer")] {
        rig.send(
            "/api/agents",
            json!({ "name": name, "adapter": "visualiser", "project": "learn", "role": role , "template": "helper" }),
        )
        .await;
    }

    // Given beside its board as the board is made: on, three, called what it is.
    let row = picked_row(&rig, "learn").await;
    assert_eq!(
        (&row["data"]["title"], &row["data"]["on"], &row["data"]["most"]),
        (&json!("Visuals picked as a page is written"), &json!(true), &json!(3))
    );
    let tables = rig.read("/api/collections?project=learn").await;
    let table =
        tables["collections"].as_array().unwrap().iter().find(|one| one["name"] == "page-visuals").cloned();
    assert_eq!(table.as_ref().map(|one| one["beside"].clone()), Some(json!("board")), "{tables}");
    assert_eq!(rig.read("/api/projects/learn/visuals").await, json!({ "on": true, "most": 3 }));

    // Mirrored in the project's `pages` settings file, which says it is never a limit on asking.
    let text = rig.send("/api/projects/learn/settings/pages/export", json!({})).await["text"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(text.contains("never limited"), "{text}");
    assert!(
        text.contains(
            "[[page-visuals]]\ntitle = \"Visuals picked as a page is written\"\nmost = 3\non = true\n"
        ),
        "{text}"
    );
    // The file applied with another most sets it; the route, the CLI's door, says so.
    let fewer = text.replacen("most = 3", "most = 1", 1);
    let body = json!({ "text": fewer, "over": false });
    let (status, applied) = rig
        .call(Method::POST, "/api/projects/learn/settings/pages/apply", Some(&rig.token), Some(body))
        .await;
    assert_eq!(status, StatusCode::OK, "{applied}");
    assert_eq!(rig.read("/api/projects/learn/visuals").await, json!({ "on": true, "most": 1 }));
    // Past ten is refused by the file, naming its line, and by a cell written as the client writes one.
    let many = fewer.replacen("most = 1", "most = 11", 1);
    // Named by the row it is a cell of.
    let line = many.lines().position(|line| line == "[[page-visuals]]").unwrap() + 1;
    let body = json!({ "text": many, "over": true });
    let (status, refused) = rig
        .call(Method::POST, "/api/projects/learn/settings/pages/apply", Some(&rig.token), Some(body))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    let why = refused["error"]["message"].as_str().unwrap_or_default();
    assert!(why.contains(&format!("line {line}")) && why.contains("from 0 to 10"), "{why}");
    let id = row["id"].as_str().unwrap();
    let cell = json!({ "fields": { "most": 12 } });
    let (status, refused) =
        rig.call(Method::PATCH, &format!("/api/records/{id}"), Some(&rig.token), Some(cell)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert_eq!(rig.read("/api/projects/learn/visuals").await, json!({ "on": true, "most": 1 }));
    // A whole number written as the client may write one is that number; the route, the CLI's door, writes the row.
    let cell = json!({ "fields": { "most": 2.0 } });
    let mark = rig.mark();
    let (status, two) =
        rig.call(Method::PATCH, &format!("/api/records/{id}"), Some(&rig.token), Some(cell)).await;
    assert_eq!(status, StatusCode::OK, "{two}");
    assert_eq!(rig.read("/api/projects/learn/visuals").await, json!({ "on": true, "most": 2 }));
    rig.event("settings.written", |event| event.seq > mark && event.data["kind"] == "pages").await;
    let mark = rig.mark();
    let (status, set) = rig
        .call(Method::PUT, "/api/projects/learn/visuals", Some(&rig.token), Some(json!({ "most": 1 })))
        .await;
    assert_eq!((status, set), (StatusCode::OK, json!({ "on": true, "most": 1 })));
    rig.event("settings.written", |event| event.seq > mark && event.data["kind"] == "pages").await;
    let file = std::fs::read_to_string(dir.join(brand::ID).join("pages/learn.toml")).unwrap_or_default();
    assert!(file.contains("most = 1\non = true\n"), "{file}");

    // A writer's page is then given one visual, the first it names of two.
    let token = std::fs::read_to_string(rig.dir.join("data/slots/writer/token")).unwrap().trim().to_string();
    let body = "# Linear maps\n\nA matrix **moves** every point of the plane.\n\nEach column says where one of the unit steps lands.";
    let write = |title: &str| json!({ "title": title, "body": body, "project": "learn" });
    let mark = rig.mark();
    let (status, page) = rig.call(Method::POST, "/api/pages", Some(&token), Some(write("Maps"))).await;
    assert_eq!(status, StatusCode::OK, "{page}");
    let one = page["id"].as_str().unwrap().to_string();
    let picked = format!("pick-{one}");
    rig.event("instance.finished", |event| event.seq > mark && event.data["key"] == picked.as_str()).await;
    standing(&rig, &one, "v1", "made").await;
    let read = rig.read(&format!("/api/pages/{one}")).await;
    assert_eq!(read["page"]["data"]["visuals"].as_array().map(Vec::len), Some(1), "{read}");

    // Off, a writer's page is given none; asking for one at will is never limited.
    rig.call(Method::PUT, "/api/projects/learn/visuals", Some(&rig.token), Some(json!({ "on": false })))
        .await;
    let mark = rig.mark();
    let (_, page) = rig.call(Method::POST, "/api/pages", Some(&token), Some(write("More maps"))).await;
    let none = page["id"].as_str().unwrap().to_string();
    let asked = rig
        .send(&format!("/api/pages/{none}/visuals"), json!({ "passage": "A matrix moves every point." }))
        .await;
    assert_eq!(asked["visual"]["id"], "v1", "{asked}");
    standing(&rig, &none, "v1", "made").await;
    let started = rig
        .said(journal::EventQuery { after: mark, topics: "instance.started".into(), ..Default::default() })
        .await;
    assert!(
        !started.iter().any(|event| event.data["key"] == format!("pick-{none}").as_str()),
        "no writer asked to pick: {started:?}"
    );
    let read = rig.read(&format!("/api/pages/{none}")).await;
    assert_eq!(read["page"]["data"]["visuals"].as_array().map(Vec::len), Some(1), "only the one asked for");
}

/// A package whose program is the stand-in, which reads what it is asked and then says it cannot, in two lines, as
/// an agent's program out of what its account may spend says so.
fn spent() -> String {
    let said = json!({ "error": "You have hit your spend limit.\nIt resets at 5pm." }).to_string();
    let args: Vec<String> =
        ["swallow", "say", said.as_str(), "exit", "1"].iter().map(|word| json!(word).to_string()).collect();
    format!(
        "extension: spent\ntitle: spent\ndescription: Not a real agent.\nagent:\n  models:\n    list:\n      - {{ id: quick, default: true }}\n  program: {program}\n  args:\n    \
         - [{args}]\n  input: ${{ turn.prompt }}\n  output:\n    - when: ${{ event.text != null }}\n      reply: \
         ${{ event.text }}\n    - when: ${{ event.error != null }}\n      failed: true\n      error: ${{ event.error }}\n",
        program = json!(crate::STANDIN),
        args = args.join(", "),
    )
}

/// A page of the project Learn, whose tutor's program says it has hit its spend limit.
async fn spent_tutor(rig: &Rig) -> String {
    rig.send("/api/packages", json!({ "source": spent() })).await;
    let topic = page(rig).await;
    rig.send(
        "/api/agents",
        json!({ "name": "tutor", "adapter": "spent", "project": "learn", "role": "tutor" }),
    )
    .await;
    topic
}

/// What the stand-in's first line comes to as why a visual was not made.
const SPENT: &str = " could not do it: You have hit your spend limit.";

#[tokio::test]
async fn a_visual_whose_tutor_fails_its_turn_is_not_made_and_why_is_the_first_line_of_what_its_program_said()
{
    let rig = Rig::new().await;
    let topic = spent_tutor(&rig).await;
    rig.send(&format!("/api/pages/{topic}/visuals"), json!({ "passage": "A matrix moves every point." }))
        .await;
    let failed = standing(&rig, &topic, "v1", "failed").await;
    let why = failed["why"].as_str().unwrap_or_default();
    assert!(why.ends_with(SPENT) && !why.contains("resets") && !why.contains("step `"), "{failed}");
    // Asked for again, it is made again, and fails again the same way.
    rig.send(&format!("/api/pages/{topic}/visuals"), json!({ "again": "v1" })).await;
    let again = standing(&rig, &topic, "v1", "failed").await;
    assert!(again["at"].as_i64() > failed["at"].as_i64(), "{again}");
}

#[tokio::test]
async fn a_visual_whose_blueprint_is_stopped_by_its_id_is_not_made_and_said_stopped() {
    let rig = Rig::with("api-visual-stopped", |config, dir| {
        let at = dir.join("hold").display().to_string();
        let said = ["swallow", "say", "Plan: a grid turns.", "held", &at, "tutor", "say", "<p>late</p>"];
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
        .send(&format!("/api/pages/{topic}/visuals"), json!({ "passage": "A matrix moves every point." }))
        .await;
    let thread = format!("visual:{topic}:v1:{}", asked["visual"]["at"]);
    rig.event("agent.turn.started", |event| event.data["thread"] == thread.as_str()).await;
    let instances = rig.read("/api/processes?blueprint=std/visualise").await;
    let running = instances["instances"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|one| ["starting", "active"].contains(&one["status"].as_str().unwrap_or_default()))
        .unwrap_or_else(|| panic!("the visual's blueprint, running: {instances}"));
    assert_eq!(running["blueprint"], "std/visualise@7", "{running}");
    let id = running["id"].as_str().unwrap();
    rig.send(&format!("/api/processes/{id}/stop"), json!({})).await;
    let stopped = standing(&rig, &topic, "v1", "failed").await;
    assert_eq!(stopped["why"], "Stopped.", "{stopped}");
}

/// Takes the page's visual `id` back to being made, in the database of a daemon that is away: as a blueprint from
/// before its failure was said (`std/visualise` 4) left it.
fn said_making(file: &std::path::Path, topic: &str, id: &str) {
    let db = rusqlite::Connection::open(file).unwrap();
    let data: String =
        db.query_row("SELECT data FROM records WHERE id = ?1", [topic], |row| row.get(0)).unwrap();
    let mut data: Value = serde_json::from_str(&data).unwrap();
    for held in data["visuals"].as_array_mut().unwrap() {
        let mut one: Value = serde_json::from_str(held.as_str().unwrap()).unwrap();
        if one["id"] == id {
            one["status"] = json!("making");
            one["why"] = json!("");
            *held = json!(one.to_string());
        }
    }
    db.execute("UPDATE records SET data = ?1 WHERE id = ?2", [data.to_string(), topic.to_string()]).unwrap();
}

#[tokio::test]
async fn a_daemon_started_with_a_visual_being_made_whose_blueprint_failed_says_it_not_made_once_with_why() {
    let mut rig = Rig::new().await;
    let topic = spent_tutor(&rig).await;
    rig.send(&format!("/api/pages/{topic}/visuals"), json!({ "passage": "A matrix moves every point." }))
        .await;
    standing(&rig, &topic, "v1", "failed").await;
    let file = rig.kept_in(kernel::place::FACTORY);
    rig.stop().await;
    said_making(&file, &topic, "v1");
    rig.start().await;
    let read = rig.read(&format!("/api/pages/{topic}")).await;
    let one = visual_of(&read["page"], "v1");
    assert_eq!(one["status"], "failed", "said so as the daemon started: {read}");
    assert!(one["why"].as_str().unwrap_or_default().ends_with(SPENT), "{one}");
    // Started again, there is nothing left to say: the page is not written again.
    let updated = read["page"]["updated"].clone();
    rig.restart().await;
    let again = rig.read(&format!("/api/pages/{topic}")).await;
    assert_eq!(again["page"]["updated"], updated, "written once: {again}");
    assert_eq!(visual_of(&again["page"], "v1")["status"], "failed");
}

/// A blueprint that asks for a visual as it is told: `with` handed to `topic.visualise` whole, and what it gave, or
/// why it was refused, said as it ends.
const ASKER: &str = r#"
var meta = {
  name: "asker",
  takes: [{ name: "with", kind: "any", sentence: "What it asks with." }],
  does: ["topic.visualise"],
  ends: ["asked", "refused"],
};
function next(view) {
  var decided = [{ key: "ask", do: "topic.visualise", with: view.about["with"] }];
  var one = (view.done || [])[0];
  if (!one || one.status === "in hand") return { do: decided };
  if (one.status === "failed") return { end: "refused", said: { why: one.why } };
  return { end: "asked", said: { visual: one.output.visual } };
}
"#;

#[tokio::test]
async fn a_blueprint_asks_for_a_simulation_of_a_section_by_its_heading_and_a_visual_of_words_as_a_person_does()
 {
    let rig = Rig::with("api-visual-asked", |config, _| {
        config.adapters.push(("visualiser".into(), crate::standin::argv(ANSWER)));
    })
    .await;
    let rig = Rig::owned(rig).await;
    rig.send("/api/projects", json!({ "name": "Learn", "set_up": false })).await;
    // A simulation here is its agent's to make in one turn (`std/visualise`), as under its mode `agent` (card 1424).
    rig.call(
        reqwest::Method::PUT,
        "/api/projects/learn/run-mode",
        Some(&rig.token),
        Some(json!({ "mode": "agent" })),
    )
    .await;
    let body = "# Caching\n\nKeep what is read often.\n\n## Write **back**\n\nA write lands in the cache first, and \
                later in memory.\n\n```python\n# not a heading\n```\n\n## Write through\n\nA write lands in both.";
    let made = rig.send("/api/pages", json!({ "title": "Caching", "body": body, "project": "learn" })).await;
    let topic = made["id"].as_str().unwrap().to_string();
    rig.send(
        "/api/agents",
        json!({ "name": "tutor", "adapter": "visualiser", "project": "learn", "role": "tutor" }),
    )
    .await;
    rig.send("/api/blueprints", json!({ "source": ASKER, "file": "asker.js" })).await;
    let held = &rig;
    let ask = |key: &'static str, with: Value| async move {
        let asked = json!({ "blueprint": "asker", "key": key, "params": { "with": with }, "wait": true });
        let applied = held.send("/api/apply", asked).await;
        assert_eq!(applied["finished"]["status"], "ok", "{applied}");
        applied["finished"]["outputs"].clone()
    };

    // A simulation of a section, by its heading whatever its capitals and marks: its words what the section says.
    let said = ask("first", json!({ "topic": "caching", "simulation": true, "heading": "write back" })).await;
    let visual = &said["visual"];
    assert_eq!((visual["id"].as_str(), visual["status"].as_str()), (Some("v1"), Some("making")), "{said}");
    let made = standing(&rig, &topic, "v1", "made").await;
    assert_eq!(
        (made["kind"].as_str(), made["heading"].as_str(), made["on"].clone()),
        (Some("simulation"), Some("Write back"), Value::Null),
        "{made}"
    );
    assert_eq!(
        made["passage"],
        "A write lands in the cache first, and later in memory.\n\n```python\n# not a heading\n```"
    );

    // Of words said as a comment on words keeps them: marked beside them, under the heading over them.
    let on = json!({ "quote": "A write lands in both" });
    let said = ask("second", json!({ "topic": topic, "on": on })).await;
    assert_eq!(said["visual"]["id"], "v2", "{said}");
    let made = standing(&rig, &topic, "v2", "made").await;
    assert_eq!(
        (made["kind"].as_str(), made["heading"].as_str(), made["passage"].as_str()),
        (Some("passage"), Some("Write through"), Some("A write lands in both"))
    );
    assert_eq!(made["on"]["quote"], "A write lands in both", "{made}");

    // A heading the page has not is refused, naming those it has; nothing is asked of the tutor.
    let said = ask("third", json!({ "topic": topic, "simulation": true, "heading": "Write around" })).await;
    let why = said["why"].as_str().unwrap_or_default();
    assert!(
        why.contains("no heading `Write around`; its headings are: Caching, Write back, Write through"),
        "{said}"
    );
    let read = rig.read(&format!("/api/pages/{topic}")).await;
    assert_eq!(read["page"]["data"]["visuals"].as_array().map(Vec::len), Some(2), "{read}");
}
