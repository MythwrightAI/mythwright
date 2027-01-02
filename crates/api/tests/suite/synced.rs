//! A file kept in sync over HTTP (card 821, `std/connect` 2): connected to
//! be kept in sync, synced by its key each time somebody asks (Sync now,
//! `/api/fills/<project>/<name>/sync`), a file as it was writing nothing,
//! a row written here overwritten and named, rows the file has not got
//! taken away into the Trash past a guard that asks first, a changed shape
//! writing nothing until its next version is approved, a pipeline that
//! approves every round, one connected once kept in sync, what is refused
//! at the door; and the daemon stopped at each place of a round.

use kernel::Event;
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::connected::{PROPOSES, ended, waiting};
use crate::filled::at_version;
use crate::simulation::{Came, Place, Play, Scenario, simulate};

const CUSTOMERS: &str = "name,email,joined,plan,age
Ada,ada@example.com,30/11/2026,pro,36
Grace,grace@example.com,01/12/2026,free,n/a
Edsger,edsger@example.com,02/12/2026,pro,72
Ada again,ada@example.com,03/12/2026,free,37
";

/// A factory with a project whose file is to be connected; an agent there that proposes, where `agent`.
async fn shop(label: &str, agent: bool) -> Rig {
    let rig = Rig::with(label, |config, _| {
        config.adapters.push(("proposer".into(), crate::standin::argv(PROPOSES)));
    })
    .await;
    let rig = Rig::owned(rig).await;
    rig.send("/api/projects", json!({ "name": "Shop", "bare": true, "set_up": false })).await;
    write(&rig, CUSTOMERS);
    if agent {
        rig.send("/api/agents", json!({ "name": "scout", "adapter": "proposer", "project": "shop" })).await;
    }
    rig
}

fn write(rig: &Rig, text: &str) {
    let dir = rig.node().app.studio.projects.dir_of("shop").unwrap();
    std::fs::create_dir_all(dir.join("data")).unwrap();
    std::fs::write(dir.join("data").join("customers.csv"), text).unwrap();
}

/// The file connected, kept in sync (`sync`) or once, its proposal approved as it is, and loaded.
async fn connected(rig: &Rig, sync: bool) {
    let body = json!({ "project": "shop", "path": "data/customers.csv", "sync": sync });
    let id = rig.send("/api/connect", body).await["instance"].as_str().unwrap().to_string();
    waiting(rig, &id).await;
    rig.send(&format!("/api/connect/{id}"), json!({ "approve": true })).await;
    assert_eq!(ended(rig, &id).await.data["ended"], "loaded");
}

/// Sync now, and the round's id.
async fn sync(rig: &Rig, name: &str) -> String {
    let begun = rig.send(&format!("/api/fills/shop/{name}/sync"), json!({})).await;
    begun["instance"].as_str().unwrap().to_string()
}

/// A round once it waits at `step` for whoever began it, as the door shows it.
async fn waits_at(rig: &Rig, id: &str, step: &str) -> Value {
    let (own, at) = (id.to_string(), step.to_string());
    rig.event("step.started", move |event: &Event| {
        event.source.instance.as_deref() == Some(own.as_str())
            && event.source.step.as_deref() == Some(at.as_str())
    })
    .await;
    let shown = rig.read(&format!("/api/connect/{id}")).await;
    assert_eq!(shown["stage"], "waiting", "{shown}");
    shown
}

/// What a round said as it ended.
async fn came(rig: &Rig, id: &str) -> Value {
    let event = ended(rig, id).await;
    let run = rig.read(&format!("/api/runs/{}", event.source.run.as_deref().unwrap())).await;
    run["outputs"].clone()
}

/// The table `name` of the shop, as it is declared.
async fn table_of(rig: &Rig, name: &str) -> Value {
    let all = rig.read("/api/collections?project=shop").await;
    all["collections"].as_array().unwrap().iter().find(|one| one["name"] == name).cloned().unwrap()
}

/// The table's rows by their email: each its id and age.
async fn rows(rig: &Rig, table: &str) -> Vec<(String, Value, Value)> {
    let read = rig.read(&format!("/api/collections/shop/{table}/records")).await;
    let mut rows: Vec<(String, Value, Value)> = read["records"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|row| {
            (
                row["data"]["email"].as_str().unwrap_or_default().to_string(),
                row["id"].clone(),
                row["data"]["age"].clone(),
            )
        })
        .collect();
    rows.sort_by(|a, b| a.0.cmp(&b.0));
    rows
}

#[tokio::test]
async fn a_file_kept_in_sync_is_synced_by_its_key_each_round_keeping_what_it_added_changed_and_removed() {
    let rig = shop("api-synced", true).await;
    connected(&rig, true).await;
    let fills = rig.read("/api/fills?project=shop").await;
    let one = &fills["pipelines"][0];
    assert_eq!(
        (one["contract"]["sync"]["when"].as_str(), one["contract"]["sync"]["key"].as_str()),
        (Some("asked"), Some("email")),
        "{one}"
    );
    let table = table_of(&rig, "clients").await;
    assert!(table.to_string().contains("Kept in sync with data/customers.csv by `email`"), "{table}");

    // Read again as it was: nothing is written, and the round says so.
    let same = came(&rig, &sync(&rig, "Clients").await).await;
    assert_eq!((same["came"].as_str(), same["written"].as_u64()), (Some("same"), Some(0)), "{same}");

    // A row mended here by hand (nobody else writes one) is made what the file says, and named; a row
    // the file adds is added.
    let had = rows(&rig, "clients").await;
    let edsger =
        had.iter().find(|row| row.0 == "edsger@example.com").unwrap().1.as_str().unwrap().to_string();
    let (status, _) = rig
        .call(
            Method::PATCH,
            &format!("/api/records/{edsger}?override=true"),
            Some(&rig.token),
            Some(json!({ "fields": { "age": 99 } })),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    write(
        &rig,
        &CUSTOMERS
            .replace("pro,36", "pro,40")
            .replace("Ada again,", "Barbara,barbara@example.com,03/12/2026,free,51\nAda again,"),
    );
    let synced = came(&rig, &sync(&rig, "Clients").await).await;
    assert_eq!(
        (
            synced["came"].as_str(),
            synced["added"].as_u64(),
            synced["changed"].as_u64(),
            synced["removed"].as_u64()
        ),
        (Some("synced"), Some(1), Some(2), Some(0)),
        "{synced}"
    );
    assert_eq!(synced["overwritten"], json!([edsger]), "{synced}");
    let ages: Vec<(Value, Value, Value)> = synced["diff"]["changed"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| {
            (one["id"].clone(), one["fields"]["age"]["was"].clone(), one["fields"]["age"]["now"].clone())
        })
        .collect();
    let ada = had.iter().find(|row| row.0 == "ada@example.com").unwrap().1.clone();
    assert_eq!(ages, [(ada, json!(36), json!(40)), (json!(edsger), json!(99), json!(72))], "{synced}");
    assert_eq!(synced["diff"]["added"][0]["fields"]["email"], "barbara@example.com", "{synced}");
    let ages: Vec<Value> = rows(&rig, "clients").await.into_iter().map(|row| row.2).collect();
    assert_eq!(
        ages,
        [json!(40), json!(51), json!(72), Value::Null],
        "Ada, Barbara, Edsger, and Grace's left out"
    );

    // Half the table gone from the file waits for whoever began the round; approved, it goes into the Trash.
    write(
        &rig,
        "name,email,joined,plan,age\nAda,ada@example.com,30/11/2026,pro,40\nEdsger,edsger@example.com,02/12/2026,pro,72\n",
    );
    let id = sync(&rig, "Clients").await;
    let shown = waits_at(&rig, &id, "guarded").await;
    assert_eq!(
        (shown["asks"].as_str(), shown["plan"]["removes"].as_u64()),
        (Some("removals"), Some(2)),
        "{shown}"
    );
    let lines = rig.read("/api/inbox?all=true").await.to_string();
    assert!(lines.contains("Clients: 2 of the table's 4 rows would go"), "{lines}");
    rig.send(&format!("/api/connect/{id}"), json!({ "approve": true })).await;
    let removed = came(&rig, &id).await;
    assert_eq!(removed["removed"], 2, "{removed}");
    let gone = removed["diff"]["removed"].as_array().unwrap();
    assert!(gone.iter().all(|row| row["trash"].is_string()), "{removed}");
    assert_eq!(rows(&rig, "clients").await.len(), 2);
    // What a round took away is put back from its diff.
    rig.send(&format!("/api/trash/{}/restore", gone[0]["trash"].as_str().unwrap()), json!({})).await;
    assert_eq!(rows(&rig, "clients").await.len(), 3);

    // Its rounds are the pipeline's, each with what it wrote.
    let shown = rig.read("/api/fills/shop/Clients").await;
    let rounds: Vec<(Value, Value)> = shown["rounds"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| (one["came"].clone(), one["written"].clone()))
        .collect();
    assert_eq!(
        rounds,
        [
            (json!("synced"), json!(2)),
            (json!("synced"), json!(3)),
            (json!("same"), json!(0)),
            (json!("loaded"), Value::Null)
        ],
        "{shown}"
    );
    assert_eq!(shown["steps"]["writes"]["removed"], 2, "{shown}");
}

#[tokio::test]
async fn removals_declined_stay_and_a_pipeline_that_approves_every_round_writes_nothing_declined() {
    let rig = shop("api-synced-declined", true).await;
    connected(&rig, true).await;
    write(&rig, "name,email,joined,plan,age\nAda,ada@example.com,30/11/2026,pro,41\n");
    let id = sync(&rig, "Clients").await;
    waits_at(&rig, &id, "guarded").await;
    rig.send(&format!("/api/connect/{id}"), json!({ "decline": true })).await;
    let kept = came(&rig, &id).await;
    assert_eq!(
        (
            kept["changed"].as_u64(),
            kept["removed"].as_u64(),
            kept["kept"].as_u64(),
            kept["complete"].as_bool()
        ),
        (Some(1), Some(0), Some(2), Some(false)),
        "{kept}"
    );
    assert_eq!(rows(&rig, "clients").await.len(), 3);

    // Approving every round is a setting of the pipeline's contract, changed as any is.
    let text = rig.read("/api/fills/shop/Clients").await["text"]
        .as_str()
        .unwrap()
        .replace("approve = \"shape\"", "approve = \"every\"");
    rig.call(Method::PUT, "/api/fills/shop", Some(&rig.token), Some(json!({ "contract": text }))).await;
    write(&rig, "name,email,joined,plan,age\nAda,ada@example.com,30/11/2026,pro,42\n");
    let id = sync(&rig, "Clients").await;
    let shown = waits_at(&rig, &id, "allowed").await;
    assert_eq!(
        (shown["asks"].as_str(), shown["plan"]["changes"].as_u64()),
        (Some("changes"), Some(1)),
        "{shown}"
    );
    rig.send(&format!("/api/connect/{id}"), json!({ "decline": true, "why": "not today" })).await;
    let declined = came(&rig, &id).await;
    assert_eq!(
        (declined["came"].as_str(), declined["written"].as_u64()),
        (Some("declined"), Some(0)),
        "{declined}"
    );
    let ages: Vec<Value> = rows(&rig, "clients").await.into_iter().map(|row| row.2).collect();
    assert_eq!(ages[0], json!(41), "nothing of the declined round is written");
}

#[tokio::test]
async fn a_changed_shape_writes_nothing_until_the_next_version_is_approved_and_the_round_goes_on_with_it() {
    let rig = shop("api-synced-reshaped", false).await;
    connected(&rig, true).await;
    let pipeline = rig.read("/api/fills?project=shop").await["pipelines"][0].clone();
    let (name, table) = (
        pipeline["name"].as_str().unwrap().to_string(),
        pipeline["contract"]["fills"].as_str().unwrap().to_string(),
    );
    let before = rows(&rig, &table).await;
    let city = CUSTOMERS
        .replace("plan,age", "plan,age,city")
        .replace(",36\n", ",36,Paris\n")
        .replace(",72\n", ",72,Delft\n");
    write(&rig, &city);
    let id = sync(&rig, &name).await;
    let shown = waits_at(&rig, &id, "decided").await;
    assert_eq!(shown["asks"], "contract", "{shown}");
    assert_eq!(shown["reshaped"], json!(["The column `city` is new."]), "{shown}");
    assert!(shown["text"].as_str().unwrap().contains("from = \"city\""), "{shown}");
    assert_eq!(rows(&rig, &table).await, before, "nothing is written while it waits");
    rig.send(&format!("/api/connect/{id}"), json!({ "approve": true })).await;
    let synced = came(&rig, &id).await;
    assert_eq!((synced["came"].as_str(), synced["changed"].as_u64()), (Some("synced"), Some(2)), "{synced}");
    let fields = table_of(&rig, &table).await["fields"].to_string();
    assert!(fields.contains("\"city\""), "{fields}");
    assert_eq!(at_version(&rig, &format!("/api/fills/shop/{name}"), 2).await["version"], 2);
    // Read again as it is now, the shape approved is the file's: nothing is asked.
    let same = came(&rig, &sync(&rig, &name).await).await;
    assert_eq!(same["came"], "same", "{same}");
}

/// `std/connect` as it ships, with one wait more: what connects a file goes on past the row it keeps only once
/// `test.told` is said. Loaded as the factory's own, at a version of its own.
async fn held_past_its_row(rig: &Rig) {
    let (_, ships) = behaviours::SCRIPTS.iter().find(|(name, _)| *name == "std/connect").unwrap();
    let (version, told) = ("version: \"3\",", "  if (!s.need(\"told\", \"inbox.tell\", { to: \"applier\"");
    let first = ships.find(told).filter(|_| ships.matches(version).count() == 1);
    let (before, after) =
        ships.split_at(first.expect("std/connect tells whoever asked once its row is kept"));
    // Its own cases are of `in_c1`, and say nothing of the wait.
    let held =
        "  if (me !== \"in_c1\" && !s.need(\"held\", \"wait\", { event: \"test.told\" })) return s.answer();";
    let source = format!("{}{held}\n{after}", before.replace(version, "version: \"3-held\","));
    let loaded = rig.send("/api/blueprints", json!({ "source": source })).await;
    assert_eq!(loaded["version"], "3-held", "{loaded}");
}

#[tokio::test]
async fn a_round_asked_for_before_the_connecting_has_ended_asks_neither_an_agent_nor_the_person_again() {
    let rig = shop("api-synced-connecting", true).await;
    held_past_its_row(&rig).await;
    let body = json!({ "project": "shop", "path": "data/customers.csv", "sync": true });
    let id = rig.send("/api/connect", body).await["instance"].as_str().unwrap().to_string();
    waiting(&rig, &id).await;
    rig.send(&format!("/api/connect/{id}"), json!({ "approve": true })).await;
    let own = id.clone();
    rig.event("step.waiting", move |event: &Event| {
        event.source.instance.as_deref() == Some(own.as_str()) && event.source.step.as_deref() == Some("held")
    })
    .await;

    // Its row is there, and it has not ended. A round begun now knew none of the columns the contract was approved
    // with: each was new, an agent was asked for the next version, and the person to approve it.
    let (status, said) = rig.post("/api/fills/shop/Clients/sync", json!({})).await;
    let asked = match said["instance"].as_str() {
        Some(round) => {
            let shown = waits_at(&rig, round, "decided").await;
            json!([shown["agent"], shown["asks"], shown["reshaped"]])
        }
        None => Value::Null,
    };
    assert_eq!((status, asked), (StatusCode::CONFLICT, Value::Null), "{said}");
    assert!(said.to_string().contains("a round of Clients is under way already: it ends first"), "{said}");

    rig.send("/api/emit/test.told", json!({ "project": "shop" })).await;
    assert_eq!(ended(&rig, &id).await.data["ended"], "loaded");
    let same = came(&rig, &sync(&rig, "Clients").await).await;
    assert_eq!(same["came"], "same", "{same}");
}

#[tokio::test]
async fn a_file_connected_once_is_kept_in_sync_by_a_field_no_two_rows_share_and_what_cannot_be_synced_is_refused()
 {
    let rig = shop("api-synced-refused", true).await;
    connected(&rig, false).await;
    let refused = |status: StatusCode, said: Value, want: StatusCode, says: &str| {
        assert_eq!(status, want, "{said}");
        assert!(said.to_string().contains(says), "{says}: {said}");
    };
    let (status, said) = rig.post("/api/fills/shop/Clients/sync", json!({})).await;
    refused(status, said, StatusCode::CONFLICT, "was connected once, and is not kept in sync");
    let (status, said) = rig.post("/api/fills/shop/Clients/keep", json!({ "key": "plan" })).await;
    refused(status, said, StatusCode::CONFLICT, "say the same of `plan`");
    let (status, said) = rig.post("/api/fills/shop/Clients/keep", json!({ "key": "nope" })).await;
    refused(status, said, StatusCode::BAD_REQUEST, "is none of the fields Clients writes");
    rig.send("/api/fills/shop/Clients/keep", json!({ "key": "email" })).await;
    let kept = at_version(&rig, "/api/fills/shop/Clients", 2).await;
    assert_eq!(
        (kept["version"].as_u64(), kept["contract"]["sync"]["key"].as_str()),
        (Some(2), Some("email")),
        "{kept}"
    );
    // Its first round reads the file as it was connected: nothing to write.
    let same = came(&rig, &sync(&rig, "Clients").await).await;
    assert_eq!(same["came"], "same", "{same}");

    rig.call(Method::PUT, "/api/fills/shop/Clients/on", Some(&rig.token), Some(json!({ "on": false }))).await;
    let (status, said) = rig.post("/api/fills/shop/Clients/sync", json!({})).await;
    refused(status, said, StatusCode::CONFLICT, "Clients is paused: resume it to sync it");
    let (status, said) = rig.post("/api/fills/shop/Nothing/sync", json!({})).await;
    refused(status, said, StatusCode::NOT_FOUND, "has no pipeline called `Nothing`");

    // A contract kept in sync with no key is refused as it is approved.
    write(&rig, &CUSTOMERS.replace("Ada again", "Alan"));
    let dir = rig.node().app.studio.projects.dir_of("shop").unwrap();
    std::fs::copy(dir.join("data").join("customers.csv"), dir.join("data").join("people.csv")).unwrap();
    let body = json!({ "project": "shop", "path": "data/people.csv", "sync": true });
    let id = rig.send("/api/connect", body).await["instance"].as_str().unwrap().to_string();
    let shown = waiting(&rig, &id).await;
    let keyless: String = shown["text"]
        .as_str()
        .unwrap()
        .lines()
        .filter(|line| !line.starts_with("key = "))
        .map(|line| format!("{line}\n"))
        .collect();
    let (status, said) =
        rig.post(&format!("/api/connect/{id}"), json!({ "approve": true, "contract": keyless })).await;
    refused(status, said, StatusCode::BAD_REQUEST, "a file kept in sync knows each row by a key");
}

#[tokio::test]
async fn take_them_away_and_keep_them_sent_at_once_are_said_once_and_the_other_refused() {
    let rig = shop("api-synced-at-once", true).await;
    connected(&rig, true).await;
    write(&rig, "name,email,joined,plan,age\nAda,ada@example.com,30/11/2026,pro,36\n");
    let id = sync(&rig, "Clients").await;
    waits_at(&rig, &id, "guarded").await;

    let at = format!("/api/connect/{id}");
    let (gone, kept) =
        tokio::join!(rig.post(&at, json!({ "approve": true })), rig.post(&at, json!({ "decline": true })));
    let answers = [gone, kept];
    let said: Vec<&Value> =
        answers.iter().filter(|(status, _)| *status == StatusCode::OK).map(|(_, body)| body).collect();
    let refused: Vec<&Value> =
        answers.iter().filter(|(status, _)| *status == StatusCode::CONFLICT).map(|(_, body)| body).collect();
    assert_eq!((said.len(), refused.len()), (1, 1), "{answers:?}");
    let first = said[0]["approved"] == json!(true);
    let sentence = refused[0]["error"]["message"].as_str().unwrap_or_default();
    let was = if first { "let go" } else { "kept" };
    assert_eq!(
        sentence,
        format!("the rows `data/customers.csv` has not got were {was} already: a decision is made once")
    );

    // Said once, and what the round came to is the answer that was.
    let query =
        journal::EventQuery { topics: "project.connect.decided".into(), limit: 10, ..Default::default() };
    let told = rig.node().app.journal.read_every(query).await.unwrap();
    let told: Vec<_> = told.iter().filter(|event| event.data["instance"] == json!(id)).collect();
    assert_eq!(told.len(), 1, "{told:?}");
    let came = came(&rig, &id).await;
    assert_eq!(
        (came["removed"].as_u64(), came["kept"].as_u64()),
        if first { (Some(2), Some(0)) } else { (Some(0), Some(2)) },
        "{came}"
    );
    assert_eq!(rows(&rig, "clients").await.len(), if first { 1 } else { 3 });
    // Answered, it waits for no other answer.
    let (status, again) = rig.post(&at, json!({ "approve": true })).await;
    assert_eq!(status, StatusCode::CONFLICT, "{again}");
}

/// A file kept in sync, changed, synced and a removal approved, with the daemon stopped at each place of the round.
#[derive(Clone)]
struct Synced;

impl Scenario for Synced {
    const ACTS: usize = 2;

    async fn stage(&self) -> Play {
        let mut at = None;
        let rig = Rig::with("api-synced-played", |config, dir| {
            config.adapters.push(("proposer".into(), crate::standin::argv(PROPOSES)));
            at = Some(dir.to_path_buf());
        })
        .await;
        let rig = Rig::owned(rig).await;
        rig.send("/api/projects", json!({ "name": "Shop", "bare": true, "set_up": false })).await;
        write(&rig, CUSTOMERS);
        rig.send("/api/agents", json!({ "name": "scout", "adapter": "proposer", "project": "shop" })).await;
        connected(&rig, true).await;
        // Ada older, Grace gone (a third of the table, past the guard), Barbara new.
        write(
            &rig,
            &CUSTOMERS.replace("pro,36", "pro,40").replace(
                "Grace,grace@example.com,01/12/2026,free,n/a",
                "Barbara,barbara@example.com,03/12/2026,free,51",
            ),
        );
        Play::on(rig, &at.unwrap()).await
    }

    /// Looking first at what is there: synced once, its removal approved once.
    async fn act(&self, nth: usize, play: &mut Play) {
        let listed = play.rig.read("/api/connect?project=shop").await;
        let round = listed["connects"]
            .as_array()
            .and_then(|all| all.iter().find(|one| one["round"] == true).cloned());
        match (nth, round) {
            (0, None) => {
                let (status, came) = play.rig.post("/api/fills/shop/Clients/sync", json!({})).await;
                assert_eq!(status, StatusCode::OK, "{came}");
            }
            (0, Some(_)) => {}
            (_, Some(one)) if one["stage"] == "waiting" => {
                let id = one["instance"].as_str().unwrap();
                let (status, came) =
                    play.rig.post(&format!("/api/connect/{id}"), json!({ "approve": true })).await;
                // Approved before a stop, and heard as the round is taken up again: it waits no more, and says so.
                let said = came.to_string();
                let heard = status == StatusCode::CONFLICT
                    && (said.contains("a decision is made once")
                        || said.contains("does not wait for a decision now"));
                assert!(status == StatusCode::OK || heard, "{came}");
            }
            (_, one) => {
                assert!(one.is_some_and(|one| one["stage"] != "reading"), "nothing waits to be approved")
            }
        }
    }

    fn heard(&self, nth: usize, _: &Play, event: &Event) -> bool {
        match nth {
            0 => event.topic == "step.started" && event.source.step.as_deref() == Some("guarded"),
            _ => event.topic == "run.finished" && event.data["ended"] == "synced",
        }
    }

    async fn came_to(&self, play: &Play) -> Came {
        let rig = &play.rig;
        let table: Vec<Value> =
            rows(rig, "clients").await.into_iter().map(|row| json!([row.0, row.1, row.2])).collect();
        let fills = rig.read("/api/fills?project=shop").await;
        let writes = fills["pipelines"][0]["steps"]["writes"].clone();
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
        let trash = rig.read("/api/trash").await.to_string().matches("grace@example.com").count();
        Came::default()
            .with("rows", json!(table))
            .with("writes", writes)
            .with("lines", json!(lines))
            .with("trash", json!(trash))
    }
}

/// Where a round reads, plans, writes, waits and takes rows away: whatever its run says, and what is said of it.
fn in_the_round(place: &Place) -> bool {
    place.topic.starts_with("project.connect")
        || place.behaviour.starts_with("std/connect")
        || place.topic == "inbox.told"
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_round_is_written_once_and_told_once_wherever_the_daemon_is_stopped_in_it() {
    let grain = crate::found::Grain::asked_or(crate::found::Grain::Where(in_the_round));
    simulate("a file synced", Synced, grain).await.holds();
}

/// Every run of the shop that has ended packed into its archive, whatever its days (`runs::archive`).
async fn packed(rig: &Rig) -> runs::archive::Packed {
    let journal = rig.node().app.journal.clone();
    let (archive, cut) = (runs::archive::Archive::of(&journal), journal.now_ms() + 2 * 86_400_000);
    archive.pack(&journal.of(Some("shop")), ("shop", &runs::archive::Days::utc()), cut, None).await.unwrap()
}

#[tokio::test]
async fn a_file_whose_rounds_were_packed_is_synced_from_them_and_one_whose_parts_are_gone_is_asked_about_again()
 {
    let rig = shop("api-synced-packed", true).await;
    connected(&rig, true).await;
    let name =
        rig.read("/api/fills?project=shop").await["pipelines"][0]["name"].as_str().unwrap().to_string();
    // What connected it, packed: its approved columns and the file's fingerprint are read from its part.
    assert!(packed(&rig).await.runs >= 1);
    let same = came(&rig, &sync(&rig, &name).await).await;
    assert_eq!((same["came"].as_str(), same["written"].as_u64()), (Some("same"), Some(0)), "{same}");

    // Its parts taken away by hand, and the file changed: no round can be compared with, and the person is asked
    // again.
    assert!(packed(&rig).await.runs >= 1);
    let folder = rig.dir.join("data").join("archive").join("runs").join("shop");
    for part in std::fs::read_dir(&folder).unwrap().flatten() {
        std::fs::remove_file(part.path()).unwrap();
    }
    write(&rig, &format!("{CUSTOMERS}Barbara,barbara@example.com,04/12/2026,pro,40\n"));
    let id = sync(&rig, &name).await;
    let shown = waits_at(&rig, &id, "decided").await;
    assert_eq!(shown["asks"], "contract", "{shown}");
    rig.event("runs.unread", |event| event.data["project"] == "shop").await;
}
