//! Smart connect over HTTP (`/api/connect`, `std/connect`, card 808): a
//! file of a project made a table once, from a contract a stand-in agent
//! proposes and the person who asked approves (as it is, or changed), or
//! declines; with no agent, the factory's own guess; what is refused at
//! the door, and in which words; the pipeline kept as where the table
//! came from; and the daemon stopped at each stage and started again.

use std::sync::Arc;

use kernel::Event;
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::simulation::{Came, Place, Play, Scenario, simulate};

/// Four customers: one whose age is no number, and one whose email the first says already.
const CUSTOMERS: &str = "name,email,joined,plan,age
Ada,ada@example.com,30/11/2026,pro,36
Grace,grace@example.com,01/12/2026,free,n/a
Edsger,edsger@example.com,02/12/2026,pro,72
Ada again,ada@example.com,03/12/2026,free,37
";

/// What the stand-in agent answers: a line of why, and the contract in a block marked `toml`.
pub(crate) const PROPOSES: &[&str] = &[
    "swallow",
    "say",
    "The plan is one of a few, and a customer is known by their email.",
    "say",
    "```toml",
    "say",
    "name = \"Clients\"",
    "say",
    "fills = \"clients\"",
    "say",
    "[source]",
    "say",
    "kind = \"file\"",
    "say",
    "[sync]",
    "say",
    "when = \"once\"",
    "say",
    "key = \"email\"",
    "say",
    "[[fields]]",
    "say",
    "from = \"name\"",
    "say",
    "to = \"name\"",
    "say",
    "kind = \"text\"",
    "say",
    "[[fields]]",
    "say",
    "from = \"email\"",
    "say",
    "to = \"email\"",
    "say",
    "kind = \"text\"",
    "say",
    "[[fields]]",
    "say",
    "from = \"joined\"",
    "say",
    "to = \"joined\"",
    "say",
    "kind = \"date\"",
    "say",
    // The stand-in reads `%NAME%` as a variable, and `%%` as a `%`.
    "change = \"date:%%d/%%m/%%Y\"",
    "say",
    "[[fields]]",
    "say",
    "from = \"plan\"",
    "say",
    "to = \"plan\"",
    "say",
    "kind = \"choice\"",
    "say",
    "of = [\"free\", \"pro\"]",
    "say",
    "[[fields]]",
    "say",
    "from = \"age\"",
    "say",
    "to = \"age\"",
    "say",
    "kind = \"number\"",
    "say",
    "```",
];

/// A factory with a project whose file is to be connected, and an agent there that proposes.
async fn shop(label: &str, agent: bool) -> Rig {
    let rig = Rig::with(label, |config, _| {
        config.adapters.push(("proposer".into(), crate::standin::argv(PROPOSES)));
    })
    .await;
    let rig = Rig::owned(rig).await;
    rig.send("/api/projects", json!({ "name": "Shop", "bare": true, "set_up": false })).await;
    let dir = rig.node().app.studio.projects.dir_of("shop").unwrap();
    std::fs::create_dir_all(dir.join("data")).unwrap();
    std::fs::write(dir.join("data").join("customers.csv"), CUSTOMERS).unwrap();
    if agent {
        rig.send("/api/agents", json!({ "name": "scout", "adapter": "proposer", "project": "shop" })).await;
    }
    rig
}

/// The connect `id` once it waits for a decision, as the door shows it.
pub(crate) async fn waiting(rig: &Rig, id: &str) -> Value {
    let own = id.to_string();
    rig.event("step.started", move |event: &Event| {
        event.source.instance.as_deref() == Some(own.as_str())
            && event.source.step.as_deref() == Some("decided")
    })
    .await;
    let shown = rig.read(&format!("/api/connect/{id}")).await;
    assert_eq!(shown["stage"], "waiting", "{shown}");
    shown
}

pub(crate) async fn ended(rig: &Rig, id: &str) -> Arc<Event> {
    let own = id.to_string();
    rig.event("run.finished", move |event: &Event| event.source.instance.as_deref() == Some(own.as_str()))
        .await
}

#[tokio::test]
async fn a_file_is_made_a_table_from_the_agents_contract_once_the_person_who_asked_approves_it() {
    let rig = shop("api-connect", true).await;
    let asked = rig.send("/api/connect", json!({ "project": "shop", "path": "data/customers.csv" })).await;
    let id = asked["instance"].as_str().unwrap().to_string();
    assert_eq!(asked["rows"], 4, "{asked}");

    let shown = waiting(&rig, &id).await;
    assert_eq!((shown["agent"].as_str(), shown["floor"].as_bool()), (Some("scout"), Some(false)), "{shown}");
    assert_eq!((shown["pipeline"].as_str(), shown["table"].as_str()), (Some("Clients"), Some("clients")));
    let changed: Vec<&str> = shown["changed"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    assert!(changed.contains(&"Called it Clients (the guess was Customers)."), "{changed:?}");
    assert!(changed.contains(&"Takes `plan` as a choice of free, pro (the guess was text)."), "{changed:?}");
    assert!(changed.contains(&"Knows a row by `email`."), "{changed:?}");
    let text = shown["text"].as_str().unwrap();
    assert!(
        text.contains("path = \"data/customers.csv\""),
        "its source is the file's, whatever it said: {text}"
    );
    // What the agent was told: the names and the rows, never where the file is.
    let engine = &rig.node().app.engine;
    let main = engine.runs(&id, 5).await.unwrap().into_iter().find(|run| run.flow == "main").unwrap();
    let run = engine.run(&main.id).await.unwrap();
    let asks = run.steps.iter().find(|step| step.step == "asks").unwrap();
    let prompt = asks.output["text"].as_str().unwrap_or_default().to_string();
    assert!(prompt.contains("`plan`") && prompt.contains("Edsger"), "{prompt}");
    assert!(!prompt.contains("customers.csv"), "the path is in no word the agent is sent: {prompt}");
    // The person told in their inbox.
    let inbox = rig.read("/api/inbox?all=true").await;
    assert!(inbox.to_string().contains("scout's contract for data/customers.csv waits for you"), "{inbox}");

    // Somebody else may not decide it, and an approval that does not check is refused in a sentence.
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let grace = crate::kept::person(&rig, "Grace").await;
    let (status, refused) = rig
        .call(
            Method::POST,
            &format!("/api/connect/{id}"),
            Some(&grace.token),
            Some(json!({ "approve": true })),
        )
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    let wrong = text.replace("kind = \"number\"", "kind = \"amount\"");
    let (status, refused) = rig
        .call(
            Method::POST,
            &format!("/api/connect/{id}"),
            Some(&rig.token),
            Some(json!({ "approve": true, "contract": wrong })),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(refused.to_string().contains("which is none of"), "{refused}");

    let approved = rig.send(&format!("/api/connect/{id}"), json!({ "approve": true })).await;
    assert_eq!(approved["approved"], true);
    let finished = ended(&rig, &id).await;
    assert_eq!(finished.data["status"], "ok", "{:?}", finished.data);

    let rows = rig.read("/api/collections/shop/clients/records").await;
    let rows: Vec<Value> = rows["records"].as_array().cloned().unwrap_or_default();
    let names: Vec<&str> = rows.iter().filter_map(|row| row["data"]["name"].as_str()).collect();
    assert_eq!(names, ["Ada", "Grace", "Edsger"], "the row whose email was said before is left out");
    assert_eq!(rows[0]["data"]["joined"], "2026-11-30");
    assert_eq!(
        rows[1]["data"]["age"],
        Value::Null,
        "a value that is no number left out, the rest of its row kept"
    );
    let tables = rig.read("/api/collections?project=shop").await;
    let table = tables["collections"]
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["name"] == "clients")
        .unwrap()
        .clone();
    assert_ne!(table["by_hand"], false, "a table connected once is its people's to write: {table}");
    // A row is known by the file's first column, `name`, and not by the first text by name, `email`.
    let calling: Vec<(&str, &Value)> = table["fields"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|field| !field["calls"].is_null())
        .map(|field| (field["name"].as_str().unwrap(), &field["calls"]))
        .collect();
    assert_eq!(calling, [("name", &json!(1))], "{table}");

    let shown = rig.read(&format!("/api/connect/{id}")).await;
    assert_eq!(
        (shown["stage"].as_str(), shown["came"]["added"].as_u64()),
        (Some("loaded"), Some(3)),
        "{shown}"
    );
    assert_eq!(shown["came"]["refused_count"], 2);
    let fills = rig.read("/api/fills?project=shop").await;
    let pipeline = &fills["pipelines"][0];
    assert_eq!(
        (pipeline["name"].as_str(), pipeline["origin"].as_str(), pipeline["runs"].as_bool()),
        (Some("Clients"), Some("connect"), Some(false)),
        "{fills}"
    );
    assert_eq!(
        pipeline["steps"]["writes"]["added"], 3,
        "its one round is the run that connected it: {pipeline}"
    );
    let inbox = rig.read("/api/inbox?all=true").await;
    assert!(
        inbox.to_string().contains("Clients is made: 3 rows from data/customers.csv (2 values left out)."),
        "{inbox}"
    );

    // Connected once, the file is where the table came from, and is not connected again.
    let (status, again) =
        rig.post("/api/connect", json!({ "project": "shop", "path": "data/customers.csv" })).await;
    assert_eq!(status, StatusCode::CONFLICT, "{again}");
    assert!(again.to_string().contains("where the pipeline Clients"), "{again}");
}

#[tokio::test]
async fn with_no_agent_the_factorys_own_guess_is_offered_and_declined_nothing_is_made() {
    let rig = shop("api-connect-floor", false).await;
    let asked = rig.send("/api/connect", json!({ "project": "shop", "path": "data/customers.csv" })).await;
    let id = asked["instance"].as_str().unwrap().to_string();
    // Asked again while it goes, it is refused.
    let (status, twice) =
        rig.post("/api/connect", json!({ "project": "shop", "path": "data/customers.csv" })).await;
    assert_eq!(status, StatusCode::CONFLICT, "{twice}");

    let shown = waiting(&rig, &id).await;
    assert_eq!(
        (shown["floor"].as_bool(), shown["table"].as_str()),
        (Some(true), Some("customers")),
        "{shown}"
    );
    let read = &shown["read"];
    let kinds: Vec<(&str, &str)> = read["columns"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| (one["name"].as_str().unwrap(), one["guess"]["kind"].as_str().unwrap()))
        .collect();
    assert_eq!(
        kinds,
        [("name", "text"), ("email", "text"), ("joined", "date"), ("plan", "text"), ("age", "text")]
    );
    let inbox = rig.read("/api/inbox?all=true").await;
    assert!(inbox.to_string().contains("No agent proposed a contract for data/customers.csv"), "{inbox}");

    rig.send(&format!("/api/connect/{id}"), json!({ "decline": true, "why": "the wrong export" })).await;
    // Decided, it waits for no second decision, whether or not its run has
    // heard the first yet (card 820): a second would never be heard.
    let shown = rig.read(&format!("/api/connect/{id}")).await;
    assert_eq!(
        (shown["stage"].as_str(), shown["waits"].as_bool()),
        (Some("declined"), Some(false)),
        "{shown}"
    );
    let (status, again) = rig.post(&format!("/api/connect/{id}"), json!({ "approve": true })).await;
    assert_eq!(status, StatusCode::CONFLICT, "{again}");
    assert!(again.to_string().contains("was declined already"), "{again}");
    let finished = ended(&rig, &id).await;
    assert_eq!(finished.data["ended"], "declined", "{:?}", finished.data);
    let tables = rig.read("/api/collections?project=shop").await;
    assert!(!tables.to_string().contains("\"customers\""), "nothing is made: {tables}");
    // Ended, it does not wait for anybody, and a decision is refused.
    let (status, late) = rig.post(&format!("/api/connect/{id}"), json!({ "approve": true })).await;
    assert_eq!(status, StatusCode::CONFLICT, "{late}");
}

/// Approved and declined at the same instant, one decision is said and the
/// other refused in a sentence: each is checked and said with the connect
/// held, so the second finds the first said (card 820).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn two_decisions_sent_at_once_are_said_once_and_the_other_refused() {
    let rig = shop("api-connect-at-once", false).await;
    let asked = rig.send("/api/connect", json!({ "project": "shop", "path": "data/customers.csv" })).await;
    let id = asked["instance"].as_str().unwrap().to_string();
    waiting(&rig, &id).await;

    let at = format!("/api/connect/{id}");
    let (approved, declined) = tokio::join!(
        rig.post(&at, json!({ "approve": true })),
        rig.post(&at, json!({ "decline": true, "why": "the wrong export" })),
    );
    let answers = [approved, declined];
    let said: Vec<&Value> =
        answers.iter().filter(|(status, _)| *status == StatusCode::OK).map(|(_, body)| body).collect();
    let refused: Vec<&Value> =
        answers.iter().filter(|(status, _)| *status == StatusCode::CONFLICT).map(|(_, body)| body).collect();
    assert_eq!((said.len(), refused.len()), (1, 1), "{answers:?}");
    let sentence = refused[0]["error"]["message"].as_str().unwrap_or_default();
    let first = if said[0]["approved"] == json!(true) { "approved" } else { "declined" };
    assert_eq!(sentence, format!("`data/customers.csv` was {first} already: a decision is made once"));

    // Kept once, and what the run came to is the decision that was.
    let query =
        journal::EventQuery { topics: "project.connect.decided".into(), limit: 10, ..Default::default() };
    let kept = rig.node().app.journal.read_every(query).await.unwrap();
    let kept: Vec<_> = kept.iter().filter(|event| event.data["instance"] == json!(id)).collect();
    assert_eq!(kept.len(), 1, "{kept:?}");
    let finished = ended(&rig, &id).await;
    assert_eq!(
        finished.data["ended"],
        if first == "approved" { "loaded" } else { "declined" },
        "{:?}",
        finished.data
    );
}

#[tokio::test]
async fn an_agent_that_cannot_answer_leaves_the_factorys_own_guess_offered_and_says_why() {
    let rig = Rig::with("api-connect-signed-out", |config, _| {
        config.adapters.push((
            "signed-out".into(),
            crate::standin::argv(&["swallow", "err", "You are signed out.", "exit", "1"]),
        ));
    })
    .await;
    let rig = Rig::owned(rig).await;
    rig.send("/api/projects", json!({ "name": "Shop", "bare": true, "set_up": false })).await;
    let dir = rig.node().app.studio.projects.dir_of("shop").unwrap();
    std::fs::write(dir.join("customers.csv"), CUSTOMERS).unwrap();
    rig.send("/api/agents", json!({ "name": "scout", "adapter": "signed-out", "project": "shop" })).await;
    let asked = rig.send("/api/connect", json!({ "project": "shop", "path": "customers.csv" })).await;
    let id = asked["instance"].as_str().unwrap().to_string();
    let shown = waiting(&rig, &id).await;
    assert_eq!(shown["floor"], true, "{shown}");
    let wrong = shown["wrong"].to_string();
    assert!(wrong.contains("the agent could not answer") && wrong.contains("signed out"), "{wrong}");
    rig.send(&format!("/api/connect/{id}"), json!({ "approve": true })).await;
    assert_eq!(ended(&rig, &id).await.data["ended"], "loaded");
}

/// The folder the file is in, kept to those who hold `private:journal` by a
/// table whose records are files there.
const KEPT: &str = r#"
blueprint: kept-data
permissions: [projects]
steps:
  notes:
    do: collection.ensure
    with:
      name: notes
      store: documents
      at: data
      reads: private:journal
      fields: { title: { type: text, required: true }, body: { type: text }, path: { type: text } }
"#;

#[tokio::test]
async fn a_file_kept_private_being_connected_is_read_only_by_whoever_asked_and_whoever_may_read_the_file() {
    let rig = shop("api-connect-kept", true).await;
    let applied = rig.send("/api/apply", json!({ "source": KEPT, "project": "shop", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let asked = rig.send("/api/connect", json!({ "project": "shop", "path": "data/customers.csv" })).await;
    let id = asked["instance"].as_str().unwrap().to_string();
    // Whoever asked reads all of it, the file's columns among it.
    let shown = waiting(&rig, &id).await;
    assert_eq!(shown["read"]["private"], true, "{shown}");
    assert!(shown.to_string().contains("joined"), "{shown}");
    let engine = &rig.node().app.engine;
    let main = engine.runs(&id, 5).await.unwrap().into_iter().find(|run| run.flow == "main").unwrap();
    let read = |path: String, token: String| {
        let rig = &rig;
        async move { rig.call(Method::GET, &path, Some(&token), None).await }
    };

    // A key that may read runs and not the file is shown none of it, though
    // it is of whoever asked: not listed, not there alone, its run kept.
    let member = crate::told::key(&rig, kernel::principal::MEMBER_SCOPES).await;
    let (status, listed) = read("/api/connect?project=shop".into(), member.clone()).await;
    assert_eq!((status, &listed["connects"]), (StatusCode::OK, &json!([])), "{listed}");
    let (status, alone) = read(format!("/api/connect/{id}"), member.clone()).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{alone}");
    let (status, run) = read(format!("/api/runs/{}", main.id), member.clone()).await;
    assert_eq!((status, &run["kept_from"]), (StatusCode::OK, &json!(true)), "{run}");
    assert!(!run.to_string().contains("joined"), "{run}");

    // One who holds what the file is kept under reads it as whoever asked does.
    let holds: Vec<&str> =
        kernel::principal::MEMBER_SCOPES.iter().copied().chain(["private:journal"]).collect();
    let trusted = crate::told::key(&rig, &holds).await;
    let (_, listed) = read("/api/connect?project=shop".into(), trusted.clone()).await;
    assert_eq!(listed["connects"].as_array().map(Vec::len), Some(1), "{listed}");
    let (_, run) = read(format!("/api/runs/{}", main.id), trusted).await;
    assert!(run.get("kept_from").is_none() && run.to_string().contains("joined"), "{run}");
}

#[tokio::test]
async fn what_cannot_be_connected_is_refused_at_the_door_in_a_sentence() {
    let rig = shop("api-connect-refused", false).await;
    let dir = rig.node().app.studio.projects.dir_of("shop").unwrap();
    std::fs::write(dir.join("data").join("empty.csv"), "name,age\n").unwrap();
    std::fs::write(dir.join("data").join("big.csv"), vec![b'a'; 16 * 1024 * 1024 + 1]).unwrap();
    let cases = [
        ("data/missing.csv", StatusCode::NOT_FOUND, "there is no `data/missing.csv`"),
        ("data/empty.csv", StatusCode::BAD_REQUEST, "has no rows to make a table of"),
        ("data/big.csv", StatusCode::BAD_REQUEST, "a file connected once is 16 MB at most"),
        ("data", StatusCode::BAD_REQUEST, "is a folder"),
    ];
    for (path, want, says) in cases {
        let (status, refused) = rig.post("/api/connect", json!({ "project": "shop", "path": path })).await;
        assert_eq!(status, want, "{path}: {refused}");
        assert!(refused.to_string().contains(says), "{path}: {refused}");
    }
    // A contract from a file is not set by hand: smart connect makes it.
    let contract = "name = \"C\"\nfills = \"c\"\n[source]\nkind = \"file\"\npath = \"data/customers.csv\"\nformat = \"csv\"\nseparator = \",\"\n[sync]\nwhen = \"once\"\n[[fields]]\nfrom = \"name\"\nto = \"name\"\nkind = \"text\"\n";
    let (status, refused) = rig
        .call(Method::PUT, "/api/fills/shop", Some(&rig.token), Some(json!({ "contract": contract })))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(refused.to_string().contains("connect shop data/customers.csv"), "{refused}");
}

/// Asked for and approved, with the daemon stopped at each place of it:
/// of the four customers, or of 2,500 rows, laid in three windows.
#[derive(Clone)]
struct Connected {
    many: bool,
}

/// 2,500 customers, each their own email: three windows of rows.
fn many() -> String {
    let mut text = String::from("name,email,joined,plan,age\n");
    for n in 1..=2_500 {
        text.push_str(&format!(
            "Customer {n},c{n}@example.com,01/12/2026,{},{n}\n",
            if n % 2 == 0 { "pro" } else { "free" }
        ));
    }
    text
}

impl Scenario for Connected {
    const ACTS: usize = 2;

    async fn stage(&self) -> Play {
        let mut at = None;
        let rig = Rig::with("api-connect-played", |config, dir| {
            config.adapters.push(("proposer".into(), crate::standin::argv(PROPOSES)));
            at = Some(dir.to_path_buf());
        })
        .await;
        let rig = Rig::owned(rig).await;
        rig.send("/api/projects", json!({ "name": "Shop", "bare": true, "set_up": false })).await;
        let dir = rig.node().app.studio.projects.dir_of("shop").unwrap();
        std::fs::create_dir_all(dir.join("data")).unwrap();
        let file = if self.many { many() } else { CUSTOMERS.to_string() };
        std::fs::write(dir.join("data").join("customers.csv"), file).unwrap();
        rig.send("/api/agents", json!({ "name": "scout", "adapter": "proposer", "project": "shop" })).await;
        Play::on(rig, &at.unwrap()).await
    }

    /// Looking first at what is there: asked once, approved once.
    async fn act(&self, nth: usize, play: &mut Play) {
        let listed = play.rig.read("/api/connect?project=shop").await;
        let one = listed["connects"].as_array().and_then(|all| all.first().cloned());
        match (nth, one) {
            (0, None) => {
                let body = json!({ "project": "shop", "path": "data/customers.csv" });
                let (status, came) = play.rig.post("/api/connect", body).await;
                assert_eq!(status, StatusCode::OK, "{came}");
            }
            (0, Some(_)) => {}
            (_, Some(one)) if one["stage"] == "waiting" => {
                let id = one["instance"].as_str().unwrap();
                let (status, came) =
                    play.rig.post(&format!("/api/connect/{id}"), json!({ "approve": true })).await;
                assert_eq!(status, StatusCode::OK, "{came}");
            }
            (_, one) => {
                assert!(one.is_some_and(|one| one["stage"] != "proposing"), "nothing waits to be approved")
            }
        }
    }

    fn heard(&self, nth: usize, _: &Play, event: &Event) -> bool {
        match nth {
            0 => event.topic == "step.started" && event.source.step.as_deref() == Some("decided"),
            _ => event.topic == "run.finished" && event.data["ended"] == "loaded",
        }
    }

    async fn came_to(&self, play: &Play) -> Came {
        let rig = &play.rig;
        // Looked at in every quiet moment of a play the daemon was stopped
        // in, before the person has approved as well as after: a table not
        // made yet has no rows, which is no failure of the look. A play
        // that comes to rest so is still held to the rows that were meant.
        let (status, rows) = rig.get("/api/collections/shop/clients/records").await;
        let not_made = status == StatusCode::NOT_FOUND
            && rows["error"]["message"]
                .as_str()
                .is_some_and(|said| said.contains("no collection called `clients`"));
        assert!(status == StatusCode::OK || not_made, "GET the table's rows: {status} {rows}");
        let rows: Vec<Value> = rows["records"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|row| json!([row["id"], row["data"]["name"], row["data"]["email"], row["data"]["age"]]))
            .collect();
        let fills = rig.read("/api/fills?project=shop").await;
        let pipelines: Vec<Value> = fills["pipelines"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|one| json!([one["name"], one["origin"], one["steps"]["writes"]["added"]]))
            .collect();
        let (_, inbox) = rig.call(Method::GET, "/api/inbox?all=true", Some(&rig.token), None).await;
        let lines: Vec<Value> = inbox["lines"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|line| {
                line["why"]
                    .as_str()
                    .is_some_and(|why| why.starts_with("asked") || why.starts_with("connected"))
            })
            .map(|line| json!([line["says"], line["count"]]))
            .collect();
        Came::default()
            .with("rows", json!(rows))
            .with("pipelines", json!(pipelines))
            .with("lines", json!(lines))
    }
}

/// Where a connect reads, proposes, waits, makes, loads and keeps: whatever its run says, and what is said of it.
fn in_the_connecting(place: &Place) -> bool {
    place.topic.starts_with("project.connect")
        || place.behaviour.starts_with("std/connect")
        || ["inbox.told", "agent.turn.started", "agent.turn.finished"].contains(&place.topic.as_str())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_file_connected_is_made_once_and_told_once_wherever_the_daemon_is_stopped_in_it() {
    let grain = crate::found::Grain::asked_or(crate::found::Grain::Where(in_the_connecting));
    simulate("a file connected", Connected { many: false }, grain).await.holds();
}

/// Where a window of rows has been laid, and the next not yet.
fn between_the_windows(place: &Place) -> bool {
    place.topic == "project.connect.loaded" || (place.topic == "step.started" && place.step == "rows")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_file_of_several_windows_stopped_between_them_lays_each_row_once() {
    let grain = crate::found::Grain::asked_or(crate::found::Grain::Where(between_the_windows));
    simulate("a file of several windows connected", Connected { many: true }, grain).await.holds();
}
