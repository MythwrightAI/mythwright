//! The commands an agent may run unasked on `edit` (card 483): named in a
//! fleet's row, put to its program by its package (`turn.commands`) each
//! turn on `edit` and on no other mode, refused where a command could be
//! widened into another or where its program cannot be held to a list, and
//! named only by whoever may run commands here. Played with a package whose
//! program is the stand-in, which writes down what its package started it
//! with where a real program would take it.

use std::path::Path;

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::{add, change, shop};
use crate::held::{key, said};
use crate::lanes::{move_card, moved};

/// A package for a product there is not, whose program writes down its mode
/// and each command it is let run, a line each, in `started`, and changes a
/// file; and one whose program is handed no list (its `args` never read it).
fn packages(at: &Path) -> [String; 2] {
    let started = json!(at.join("started").to_string_lossy());
    let done = json!(json!({ "text": "I changed a file." }).to_string());
    let held = format!(
        "extension: holder\ntitle: Holder\ndescription: Not a real agent.\nagent:\n  models:\n    list:\n      - {{ id: quick, default: true }}\n  program: {program}\n  \
         commands: 'Holder runs each command named unasked.'\n  args:\n    - [\"swallow\", \"append\", {started}, \
         \"as ${{ turn.permission }}\"]\n    - each: ${{ turn.commands }}\n      args: [\"append\", {started}, \
         \"may run ${{ item }}\"]\n    - when: ${{ turn.commands[0] == \"make\" }}\n      \
         args: [\"tell\", {began}, \"started\", \"held\", {hold}, \"worker\"]\n    \
         - when: ${{ turn.commands[0] == \"git config\" }}\n      \
         args: [\"run\", \"(\", \"git\", \"config\", \"--file\", {ran}, \"test.ran\", \"yes\", \")\"]\n    \
         - [\"append\", \"CHANGES.md\", \"changed\", \"say\", {done}]\n  \
         input: ${{ turn.prompt }}\n  output:\n    - when: ${{ event.text != null }}\n      reply: ${{ event.text }}\n",
        program = json!(crate::STANDIN),
        ran = json!(at.join("ran")),
        began = json!(at.join("began")),
        hold = json!(at.join("hold")),
    );
    let loose = format!(
        "extension: loose\ntitle: Loose\ndescription: Not a real agent.\nagent:\n  models:\n    list:\n      - {{ id: quick, default: true }}\n  program: {program}\n  \
         commands: 'Loose runs any command unasked, so it cannot be held to a list of commands'\n  args:\n    \
         - [\"swallow\", \"say\", {done}]\n  input: ${{ turn.prompt }}\n  output:\n    \
         - when: ${{ event.text != null }}\n      reply: ${{ event.text }}\n",
        program = json!(crate::STANDIN),
    );
    [held, loose]
}

/// A factory with both packages and the fleet that ships in `shop`, whose
/// worker's row says `row` beside running on the first.
async fn factory(row: Value) -> Rig {
    let rig = Rig::owned(Rig::with("api-commanded", |_, _| {}).await).await;
    for source in packages(&rig.dir) {
        rig.send("/api/packages", json!({ "source": source })).await;
    }
    let mut worker = json!({ "title": "worker", "role": "worker", "count": 1, "adapter": "holder" });
    worker.as_object_mut().unwrap().extend(row.as_object().unwrap().clone());
    let rows = json!([worker, { "title": "reviewer", "role": "reviewer", "count": 0 }]);
    shop(&rig, json!({ "agents": rows })).await;
    rig
}

/// The worker's slot as the factory lists it.
async fn worker(rig: &Rig) -> Value {
    let all = rig.read("/api/agents").await;
    let found =
        all["agents"].as_array().unwrap().iter().find(|agent| agent["name"] == "shop-worker-1").cloned();
    found.unwrap_or_else(|| panic!("there is no shop-worker-1: {all}"))
}

/// A card made ready and worked, come to review: what its worker's program
/// wrote down of how it was started, from its mode on.
async fn worked(rig: &Rig, title: &str) -> Vec<String> {
    let id = add(rig, title, &[]).await;
    let before = rig.mark();
    move_card(rig, &id, "ready", None).await;
    moved(rig, &id, "review", before).await;
    let started = std::fs::read_to_string(rig.dir.join("started")).unwrap_or_default();
    let lines: Vec<String> = started.lines().map(str::to_string).collect();
    let from = lines.iter().rposition(|line| line.starts_with("as ")).expect("it wrote its mode");
    lines[from..].to_vec()
}

#[tokio::test]
async fn a_fleets_worker_on_edit_is_let_run_the_commands_its_row_names_and_on_read_or_full_none() {
    let rig = factory(json!({ "permission": "edit", "commands": ["npm test", "  node   --test "] })).await;
    assert_eq!(worker(&rig).await["commands"], json!(["npm test", "node --test"]), "each said as its words");
    assert_eq!(worked(&rig, "Run the tests").await, ["as edit", "may run npm test", "may run node --test"]);

    // On another mode they are kept, and its program is let run none of them.
    for permission in ["read", "full"] {
        change(&rig, "agents", "worker", json!({ "permission": permission })).await;
        assert_eq!(worker(&rig).await["commands"], json!(["npm test", "node --test"]), "{permission}");
        assert_eq!(worked(&rig, &format!("Work it as {permission}")).await, [format!("as {permission}")]);
    }
    // Named none, it is started as it always was.
    change(&rig, "agents", "worker", json!({ "permission": "edit", "commands": [] })).await;
    assert_eq!(worker(&rig).await["commands"], json!([]));
    assert_eq!(worked(&rig, "Work it with none").await, ["as edit"]);
}

#[tokio::test]
async fn a_command_that_could_be_more_than_it_names_or_a_program_that_cannot_be_held_to_a_list_is_refused_with_why()
 {
    let rig = factory(json!({ "permission": "edit" })).await;
    let ask = |body: Value| {
        let rig = &rig;
        async move { rig.call(Method::POST, "/api/agents", Some(&rig.token), Some(body)).await }
    };
    let (status, made) =
        ask(json!({ "name": "tester", "adapter": "holder", "commands": ["cargo test"] })).await;
    assert_eq!((status, &made["commands"]), (StatusCode::OK, &json!(["cargo test"])), "{made}");

    let (status, refused) = ask(json!({ "name": "tester", "commands": ["cargo test; rm -rf ~"] })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(
        said(&refused)
            .contains("`cargo test; rm -rf ~` cannot be a command an agent may run unasked: it has `;`")
    );

    // A program that cannot be held to a list: refused, with what its package says, and nothing is kept.
    let (status, refused) = ask(json!({ "name": "lax", "adapter": "loose", "commands": ["npm test"] })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(
        said(&refused).starts_with(
            "Loose runs any command unasked, so it cannot be held to a list of commands: a list of commands it may \
             run unasked would have no effect on its agents, and is not kept"
        ),
        "{refused}"
    );
    // Nor moved onto one with its list.
    let (status, refused) = ask(json!({ "name": "tester", "adapter": "loose" })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    let (status, made) = ask(json!({ "name": "tester", "adapter": "loose", "commands": [] })).await;
    assert_eq!((status, &made["commands"]), (StatusCode::OK, &json!([])), "{made}");

    // Kept off `edit`, what changing it answers says they have no effect there.
    let body =
        json!({ "name": "tester", "adapter": "holder", "permission_mode": "read", "commands": ["make"] });
    let (status, made) = ask(body).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    assert!(said_of(&made).contains("used only on `edit`: on `read` they have no effect"), "{made}");
}

#[tokio::test]
async fn naming_a_command_an_agent_may_run_unasked_takes_shell_and_taking_one_away_takes_no_more() {
    let rig = factory(json!({ "permission": "edit" })).await;
    let holds: Vec<&str> =
        kernel::principal::AGENT_SCOPES.iter().copied().chain(["agents", "blueprints:run"]).collect();
    let narrow = key(&rig, &holds).await;
    let ask = |token: String, body: Value| {
        let rig = &rig;
        async move { rig.call(Method::POST, "/api/agents", Some(&token), Some(body)).await }
    };
    let body = json!({ "name": "tester", "adapter": "holder", "commands": ["npm test"] });
    let (status, refused) = ask(narrow.clone(), body.clone()).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(said(&refused).contains("takes `shell`, which narrow does not hold"), "{refused}");
    let (status, _) = ask(
        rig.token.clone(),
        json!({ "name": "tester", "adapter": "holder", "commands": ["npm test", "npm run lint"] }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    // Saying another thing of it, or taking one away, is theirs.
    let (status, made) =
        ask(narrow.clone(), json!({ "name": "tester", "instructions": "Mind the tests." })).await;
    assert_eq!((status, &made["commands"]), (StatusCode::OK, &json!(["npm test", "npm run lint"])), "{made}");
    let (status, made) = ask(narrow.clone(), json!({ "name": "tester", "commands": ["npm test"] })).await;
    assert_eq!((status, &made["commands"]), (StatusCode::OK, &json!(["npm test"])), "{made}");
    // And a fleet's row that names one takes it of whoever writes it.
    let id = crate::fleets::row(&rig, "agents", "worker").await;
    let (status, refused) = rig
        .call(
            Method::PATCH,
            &format!("/api/records/{id}"),
            Some(&narrow),
            Some(json!({ "fields": { "commands": ["npm test"] } })),
        )
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
}

/// What a change of an agent came to, as its answer says.
fn said_of(answer: &Value) -> String {
    answer["said"].as_str().unwrap_or_default().to_string()
}

async fn both(rig: &Rig, field: &str, expected: &Value) {
    let all = rig.read("/api/agents").await;
    for name in ["shop-worker-1", "shop-worker-2"] {
        let slot = all["agents"].as_array().unwrap().iter().find(|a| a["name"] == name).unwrap();
        assert_eq!(&slot[field], expected, "{name} {field}: {slot}");
    }
}

#[tokio::test]
async fn both_workers_follow_each_program_cell_from_their_next_turn() {
    let rig = factory(json!({"count": 2})).await;
    both(&rig, "commands", &json!([])).await;
    let commands = json!(["node --test", "node scripts/courses.mjs"]);
    let id = crate::fleets::row(&rig, "agents", "worker").await;
    let (status, answer) = rig
        .call(
            Method::PATCH,
            &format!("/api/records/{id}"),
            Some(&rig.token),
            Some(json!({"fields":{"commands":commands}})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert!(answer.get("untaken").is_none(), "{answer}");
    both(&rig, "commands", &commands).await;
    assert_eq!(
        worked(&rig, "Run the course tests").await,
        ["as edit", "may run node --test", "may run node scripts/courses.mjs"]
    );
    change(&rig, "agents", "worker", json!({"commands":["git config"]})).await;
    assert_eq!(worked(&rig, "Run an allowed command").await, ["as edit", "may run git config"]);
    assert!(std::fs::read_to_string(rig.dir.join("ran")).unwrap().contains("ran = yes"));
    let folder = json!([rig.dir.canonicalize().unwrap()]);
    for (cell, value, field, expected) in [
        ("permission", json!("read"), "permission_mode", json!("read")),
        ("model", json!("smaller"), "model", json!("smaller")),
        ("steps", json!("on"), "steps", json!(true)),
        ("web", json!("on"), "web", json!(true)),
        ("outlives", json!("on"), "outlives", json!(true)),
        ("git", json!("commit"), "git", json!("commit")),
        ("reads", folder.clone(), "reads", folder.clone()),
        ("changes", folder.clone(), "changes", folder),
        ("wall", json!("off"), "wall", json!(false)),
        ("commands", json!([]), "commands", json!([])),
        ("adapter", json!("loose"), "adapter", json!("loose")),
    ] {
        change(&rig, "agents", "worker", json!({(cell):value})).await;
        both(&rig, field, &expected).await;
        println!("both took {cell}");
    }
}

#[tokio::test]
async fn counting_the_row_again_repairs_the_workers_set_by_hand() {
    let rig = factory(json!({"count": 2, "commands":["node --test"]})).await;
    rig.send("/api/agents", json!({"name":"shop-worker-1","commands":[]})).await;
    assert_eq!(worker(&rig).await["commands"], json!([]));
    let before = rig.mark();
    change(&rig, "agents", "worker", json!({"count":3})).await;
    both(&rig, "commands", &json!(["node --test"])).await;
    let set = rig
        .said(journal::EventQuery {
            topics: "agent.slot.set_again".into(),
            after: before,
            ..Default::default()
        })
        .await;
    assert_eq!(set.len(), 1, "{set:?}");
    assert_eq!(set[0].data["differed"], json!(["commands"]));
    assert_eq!(set[0].data["row"], crate::fleets::row(&rig, "agents", "worker").await);
    rig.send("/api/agents", json!({"name":"shop-worker-1","commands":[]})).await;
    let before = rig.mark();
    change(&rig, "agents", "worker", json!({"model":"new"})).await;
    both(&rig, "commands", &json!(["node --test"])).await;
    let changed =
        rig.event("agent.slot.updated", |e| e.seq > before && e.data["slot"] == "shop-worker-1").await;
    assert_eq!(changed.data["changed"], json!(["model", "commands"]));
    assert_eq!(changed.data["instance"], set[0].data["instance"]);
}

#[tokio::test]
async fn a_start_repairs_program_settings_once_even_if_the_adapter_changed() {
    let mut rig = factory(json!({"count":2,"steps":"on","model":"small","commands":["node --test"]})).await;
    for name in ["shop-worker-1", "shop-worker-2"] {
        rig.send(
            "/api/agents",
            json!({"name":name,"adapter":"loose","commands":[],"model":"other","steps":false}),
        )
        .await;
    }
    for count in [2, 0] {
        let before = rig.mark();
        rig.restart().await;
        both(&rig, "adapter", &json!("holder")).await;
        both(&rig, "commands", &json!(["node --test"])).await;
        both(&rig, "steps", &json!(true)).await;
        both(&rig, "model", &json!("small")).await;
        let set = rig
            .said(journal::EventQuery {
                topics: "agent.slot.set_again".into(),
                after: before,
                ..Default::default()
            })
            .await;
        assert_eq!(set.len(), count, "{set:?}");
    }
}

#[tokio::test]
async fn a_row_whose_package_cannot_take_commands_says_so_in_the_answer() {
    let rig = factory(json!({"count":2,"adapter":"loose"})).await;
    let id = crate::fleets::row(&rig, "agents", "worker").await;
    let (status, answer) = rig
        .call(
            Method::PATCH,
            &format!("/api/records/{id}"),
            Some(&rig.token),
            Some(json!({"fields":{"commands":["node --test"]}})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert!(
        answer["untaken"].as_str().is_some_and(|why| why.contains("commands") && why.contains("adapter")),
        "{answer}"
    );
}

#[tokio::test]
async fn a_program_edit_leaves_the_turn_in_hand_alone() {
    let rig = factory(json!({"count":2,"commands":["make"]})).await;
    let mut began = crate::Listening::at(&rig.dir.join("began"));
    let hold = crate::fleets::hold(&rig.dir);
    let id = add(&rig, "In hand", &[]).await;
    let before = rig.mark();
    move_card(&rig, &id, "ready", None).await;
    crate::soon("worker to start", async {
        assert_eq!(began.next_line().await.unwrap().as_deref(), Some("started"));
    })
    .await;
    change(&rig, "agents", "worker", json!({"commands":["node --test"]})).await;
    both(&rig, "commands", &json!(["node --test"])).await;
    crate::let_go("worker to be waiting", &hold).await;
    moved(&rig, &id, "review", before).await;
    let started = std::fs::read_to_string(rig.dir.join("started")).unwrap();
    assert_eq!(started.lines().collect::<Vec<_>>(), ["as edit", "may run make"]);
    assert_eq!(worked(&rig, "After the change").await, ["as edit", "may run node --test"]);
}

#[tokio::test]
async fn local_launches_follow_the_authenticated_slot_and_denials_are_counted() {
    let rig = factory(json!({"permission":"edit","commands":["npm test"]})).await;
    let token = std::fs::read_to_string(rig.dir.join("data/slots/shop-worker-1/token")).unwrap();
    let check =
        async |argv: Value| rig.call(Method::POST, "/api/me/launch", Some(token.trim()), Some(argv)).await.0;
    assert_eq!(check(json!(["npm", "test", "--all"])).await, StatusCode::OK);
    for denied in
        [json!(["npm", "testing"]), json!(["npm test"]), json!(["sh", "-c", "npm test"]), Value::Null]
    {
        assert_eq!(check(denied).await, StatusCode::FORBIDDEN);
    }
    let events = rig.said(journal::EventQuery { topics: "agent.refused".into(), ..Default::default() }).await;
    assert_eq!(events.iter().filter(|ev| ev.data["slot"] == "shop-worker-1").count(), 4);
    for (permission, expected) in [("read", StatusCode::FORBIDDEN), ("full", StatusCode::OK)] {
        change(&rig, "agents", "worker", json!({"permission":permission})).await;
        assert_eq!(check(json!(["npm", "test"])).await, expected);
    }
    change(&rig, "agents", "worker", json!({"adapter":"loose","permission":"edit","commands":[]})).await;
    assert_eq!(check(json!(["another"])).await, StatusCode::OK);
}
