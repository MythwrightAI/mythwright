//! Whose what a service outside sends is (card 1851): a caller is given to a project by whoever describes it, and what
//! it sends is told to whoever opens that project, whatever the service writes. One of no project says so where
//! callers are listed, and the owner is told once, after an update, that there are such. How a call is checked is
//! `outside.rs`'s, and how one sent again is known is `calledagain.rs`'s.
//!
//! The setup: Hal opens `shop` alone and Grace `yard` alone. `payments` signs with a secret of its own, as every
//! caller here does, and says `shop.paid`.

use hmac::{Hmac, KeyInit, Mac};
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};
use sha2::Sha256;

use crate::Rig;
use crate::kept::{Person, Told, person, reads_none};

/// Fills `paid` with a row for each order it hears was paid.
const PAID: &str = "name = \"Paid\"\nfills = \"paid\"\n\n[source]\nkind = \"event\"\ntopic = \"shop.paid\"\n\n\
                    [sync]\nwhen = \"each\"\nkey = \"order\"\n\n[[fields]]\nfrom = \"order\"\nto = \"order\"\nkind = \"text\"\n";

/// Makes a project called `name`, with nothing set up in it, which `opens` alone is given.
async fn project(rig: &Rig, name: &str, opens: &Person) {
    let home = rig.read("/api/workspaces").await["usual"].as_str().unwrap().to_string();
    let made = json!({ "name": name, "workspace": home, "bare": true, "set_up": false });
    let id = rig.send("/api/projects", made).await["id"].as_str().unwrap().to_string();
    for (path, body) in [
        (format!("/api/workspaces/{home}/members/{}", opens.actor), Some(json!({ "reach": "named" }))),
        (format!("/api/projects/{id}/members/{}", opens.actor), None),
    ] {
        let (status, said) = rig.call(Method::PUT, &path, Some(&rig.token), body).await;
        assert_eq!(status, StatusCode::OK, "{path}: {said}");
    }
}

/// The factory, with Hal, who opens `shop`, and Grace, who opens `yard`.
async fn shop_and_yard() -> (Rig, Person, Person) {
    let rig = Rig::new().await;
    let (hal, grace) = (person(&rig, "Hal").await, person(&rig, "Grace").await);
    project(&rig, "Shop", &hal).await;
    project(&rig, "Yard", &grace).await;
    (rig, hal, grace)
}

/// Asks for the caller `name` to be as `said`, as `token`.
async fn set_as(rig: &Rig, token: &str, name: &str, said: Value) -> (StatusCode, Value) {
    rig.call(Method::PUT, &format!("/api/callers/{name}"), Some(token), Some(said)).await
}

/// The same as the owner, taken.
async fn set(rig: &Rig, name: &str, said: Value) -> Value {
    let (status, made) = set_as(rig, &rig.token, name, said).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    made
}

/// What the caller `name` signs with here.
fn signing(name: &str) -> String {
    format!("the secret of {name}")
}

async fn secret(rig: &Rig, name: &str, value: &str) {
    let path = format!("/api/secrets/{name}");
    let (status, kept) =
        rig.call(Method::PUT, &path, Some(&rig.token), Some(json!({ "value": value }))).await;
    assert_eq!(status, StatusCode::OK, "{kept}");
}

/// A description of the caller `name`, whole, with no word of a project.
fn described(name: &str) -> Value {
    json!({ "topic": "shop.paid", "secret": format!("{name}-signing"), "header": "X-Signature", "prefix": "sha256=" })
}

/// Describes the caller `name` as `described`, with a secret of its own and what `more` says beside.
async fn caller(rig: &Rig, name: &str, more: Value) -> Value {
    secret(rig, &format!("{name}-signing"), &signing(name)).await;
    let mut said = described(name);
    said.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
    set(rig, name, said).await
}

fn hmac(secret: &[u8], message: &[u8]) -> Vec<u8> {
    let mut signing = Hmac::<Sha256>::new_from_slice(secret).unwrap();
    signing.update(message);
    signing.finalize().into_bytes().to_vec()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Sends `body` to the caller `name` with these headers, as a service does: what it was answered, which is that it
/// was taken.
async fn sent(rig: &Rig, name: &str, headers: &[(&str, String)], body: &str) -> Value {
    let mut request = crate::client().post(format!("{}/in/{name}", rig.url)).body(body.to_string());
    for (header, value) in headers {
        request = request.header(*header, value);
    }
    let response = request.send().await.unwrap();
    let status = response.status();
    let answer: Value = response.json().await.unwrap();
    assert_eq!(status, StatusCode::OK, "a call signed rightly is taken: {answer}");
    answer
}

/// Sends `said` to the caller `name`, signed with its secret, and gives what the event it was said as carries.
async fn calls(rig: &Rig, name: &str, said: Value) -> Value {
    let mark = rig.mark();
    let body = said.to_string();
    let signature = format!("sha256={}", hex(&hmac(signing(name).as_bytes(), body.as_bytes())));
    sent(rig, name, &[("X-Signature", signature)], &body).await;
    let actor = format!("caller:{name}");
    // A topic that says a project's id is carried with it, as that changes.
    let heard = rig.event("shop.paid,argofab.paid", |event| {
        event.seq > mark && event.source.actor.as_deref() == Some(actor.as_str())
    });
    heard.await.data.clone()
}

/// The caller `name`, as callers are listed.
async fn listed(rig: &Rig, name: &str) -> Value {
    let all = rig.read("/api/callers").await;
    let found = all["callers"].as_array().unwrap().iter().find(|one| one["name"] == name);
    found.unwrap_or_else(|| panic!("no caller {name}: {all}")).clone()
}

/// The caller `name`, as it is kept.
async fn kept(rig: &Rig, name: &str) -> Value {
    rig.node().app.journal.kv_get("callers", name).await.unwrap().unwrap()
}

/// The command that gives the caller `name` a project, as it is printed.
fn gives(name: &str) -> String {
    format!("`{} caller set {name} --project <project>`", brand::CLI)
}

/// Says an order of `project` that whoever opens it hears, and waits until `told` has: what was theirs to hear before
/// it has come by then.
async fn until_told(rig: &Rig, told: &mut Told, project: &str, order: &str) {
    rig.send("/api/emit/shop.paid", json!({ "project": project, "order": order })).await;
    told.until(order).await;
}

#[tokio::test]
async fn a_call_to_a_caller_of_a_project_fills_the_table_of_a_member_and_one_of_no_project_does_not() {
    let (rig, hal, grace) = shop_and_yard().await;
    let contract = Some(json!({ "contract": PAID }));
    let (status, made) = rig.call(Method::PUT, "/api/fills/shop", Some(&hal.token), contract).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let made = caller(&rig, "payments", json!({ "project": "shop" })).await;
    assert_eq!((&made["project"], made.get("unplaced")), (&json!("shop"), None), "{made}");
    let of_none = caller(&rig, "refunds", json!({})).await;
    assert!(of_none["unplaced"].as_str().unwrap().contains(&gives("refunds")), "{of_none}");

    let (mut hals, mut graces) = (Told::of(&rig, &hal.token).await, Told::of(&rig, &grace.token).await);
    let mut ended = rig.follow_after(rig.mark(), "run.finished");
    calls(&rig, "refunds", json!({ "order": "medlar" })).await;
    assert_eq!(
        calls(&rig, "payments", json!({ "order": "quince" })).await,
        json!({ "order": "quince", "project": "shop" })
    );
    let round = async { while ended.next().await.unwrap().data["flow"] != "on.heard" {} };
    if tokio::time::timeout(crate::PATIENCE, round).await.is_err() {
        panic!("no round ended; lately:\n{}", rig.lately().await);
    }
    let read = rig.read("/api/collections/shop/paid/records").await;
    let orders: Vec<&Value> =
        read["records"].as_array().unwrap().iter().map(|row| &row["data"]["order"]).collect();
    assert_eq!(orders, ["quince"], "what is of no project was sent first and is no row");

    until_told(&rig, &mut hals, "shop", "sloe").await;
    assert!(hals.heard.contains("quince"), "Hal is told of it: {}", hals.heard);
    reads_none("Hal is told", &hals.heard, &["medlar"]);
    until_told(&rig, &mut graces, "yard", "damson").await;
    reads_none("Grace is told", &graces.heard, &["quince", "medlar"]);

    // And the list says so of the one, with what gives it a project, and nothing of the other.
    let (of_shop, of_none) = (listed(&rig, "payments").await, listed(&rig, "refunds").await);
    assert_eq!((&of_shop["project"], of_shop.get("unplaced")), (&json!("shop"), None), "{of_shop}");
    assert!(of_shop.get("project_made").is_none(), "{of_shop}");
    let says = of_none["unplaced"].as_str().unwrap();
    assert!(says.contains("only whoever opens every project hears it"), "{says}");
    assert!(says.contains(&gives("refunds")), "{says}");
}

#[tokio::test]
async fn what_a_service_writes_as_its_project_decides_nothing_and_is_still_there_to_read() {
    let (rig, hal, grace) = shop_and_yard().await;
    caller(&rig, "payments", json!({ "project": "shop" })).await;
    let (mut hals, mut graces) = (Told::of(&rig, &hal.token).await, Told::of(&rig, &grace.token).await);
    for (written, order) in [(json!({ "id": 7, "name": "yard" }), "quince"), (json!("yard"), "medlar")] {
        assert_eq!(
            calls(&rig, "payments", json!({ "order": order, "project": written })).await,
            json!({ "order": order, "project": "shop", "sent": { "project": written } }),
        );
    }
    until_told(&rig, &mut hals, "shop", "sloe").await;
    assert!(hals.heard.contains("quince") && hals.heard.contains("medlar"), "{}", hals.heard);
    until_told(&rig, &mut graces, "yard", "damson").await;
    reads_none("Grace is told", &graces.heard, &["quince", "medlar"]);
}

#[tokio::test]
async fn a_call_sent_again_is_said_once_though_its_caller_was_given_another_project_between() {
    let (mut rig, ..) = shop_and_yard().await;
    let timed = json!({
        "project": "shop", "prefix": "v1=", "time_prefix": "t=", "signed": "{time}.{body}",
    });
    caller(&rig, "payments", timed).await;
    let at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
    let body = r#"{"order":"quince"}"#;
    let signature = hex(&hmac(signing("payments").as_bytes(), format!("{at}.{body}").as_bytes()));
    let headers = [("X-Signature", format!("t={at},v1={signature}"))];
    let first = sent(&rig, "payments", &headers, body).await;
    assert!(first.get("again").is_none(), "{first}");

    let again = |answer: Value, when: &str| {
        assert_eq!((&answer["again"], &answer["seq"]), (&json!(true), &first["seq"]), "{when}: {answer}");
    };
    again(sent(&rig, "payments", &headers, body).await, "at once");
    set(&rig, "payments", json!({ "project": "yard" })).await;
    again(sent(&rig, "payments", &headers, body).await, "given to another project");
    set(&rig, "payments", json!({ "project": null })).await;
    rig.restart().await;
    again(sent(&rig, "payments", &headers, body).await, "given to none, and started again");
    assert_eq!(rig.count_of("shop.paid").await, 1);
}

/// Waits until a start has looked for callers of no project and told what it had to: whether it kept that there was
/// any.
async fn looked(rig: &Rig) -> bool {
    let journal = &rig.node().app.journal;
    crate::soon("a start to have looked for callers of no project", async {
        loop {
            if let Some(kept) = journal.kv_get("conductor", "left.callers").await.unwrap() {
                return kept["any"].as_bool().unwrap_or_else(|| panic!("{kept}"));
            }
            tokio::task::yield_now().await;
        }
    })
    .await
}

/// Forgets that a start looked for `lists`, as a factory that ran the program from before never kept it.
async fn forgotten(rig: &Rig, lists: &'static [&'static str]) {
    looked(rig).await;
    let forgot = rig.node().app.journal.db().call(|connection| {
        lists.iter().try_fold(0, |all, list| {
            let one = "DELETE FROM kv WHERE namespace = 'conductor' AND key = ?1";
            connection.execute(one, [list]).map(|gone| all + gone)
        })
    });
    assert_eq!(forgot.await.unwrap(), lists.len());
}

/// The lines of `token`'s inbox that say there are such callers.
async fn told(rig: &Rig, token: &str) -> Vec<Value> {
    let (status, inbox) = rig.call(Method::GET, "/api/inbox?all=true", Some(token), None).await;
    assert_eq!(status, StatusCode::OK, "{inbox}");
    let mut lines = inbox["lines"].as_array().unwrap().clone();
    let command = format!("`{} caller list`", brand::CLI);
    lines.retain(|line| line["says"].as_str().unwrap_or_default().contains(&command));
    lines
}

#[tokio::test]
async fn an_owner_whose_caller_is_of_no_project_is_told_once_after_an_update_in_words_that_name_nothing() {
    let (mut rig, hal, _) = shop_and_yard().await;
    assert!(!looked(&rig).await, "a factory started new has none");
    caller(&rig, "payments", json!({})).await;
    forgotten(&rig, &["left.callers"]).await;
    rig.restart().await;
    assert!(looked(&rig).await);
    let lines = told(&rig, &rig.token).await;
    assert_eq!(lines.len(), 1, "{lines:?}");
    let says = lines[0]["says"].as_str().unwrap();
    assert!(!says.contains(|one: char| one.is_ascii_digit()), "it says how many there are: {says}");
    reads_none("of the line", &lines[0].to_string(), &["payments", "shop", "yard"]);
    assert_eq!(told(&rig, &hal.token).await, Vec::<Value>::new());

    // Told already, a start says nothing more, though the caller is as it was.
    rig.restart().await;
    set(&rig, "payments", json!({ "project": "shop" })).await;
    assert_eq!(told(&rig, &rig.token).await.len(), 1, "it was said again");
}

#[tokio::test]
async fn an_owner_whose_every_caller_is_of_a_project_is_told_nothing_after_an_update() {
    let (mut rig, ..) = shop_and_yard().await;
    caller(&rig, "payments", json!({ "project": "shop" })).await;
    forgotten(&rig, &["left.callers"]).await;
    rig.restart().await;
    assert!(!looked(&rig).await);
    assert_eq!(told(&rig, &rig.token).await, Vec::<Value>::new());
}

#[tokio::test]
async fn a_list_that_cannot_be_looked_through_keeps_no_owner_from_being_told_of_callers() {
    let (mut rig, ..) = shop_and_yard().await;
    caller(&rig, "payments", json!({})).await;
    crate::updateleft::staged(&rig, "shop", "nothing").await;
    forgotten(&rig, &["left.callers", "left.blueprints"]).await;
    crate::updateleft::holds(&rig, true).await;
    rig.restart().await;
    assert!(looked(&rig).await);
    let journal = &rig.node().app.journal;
    assert!(
        journal.kv_get("conductor", "left.blueprints").await.unwrap().is_none(),
        "the first list was not looked through, so this test shows nothing"
    );
    assert_eq!(told(&rig, &rig.token).await.len(), 1);
}

/// `payments` with every option there is said, and made good for longer than it was, so that what the daemon keeps of
/// that itself (`not_before`) is there too: what it is described as.
async fn with_every_option(rig: &Rig) -> Value {
    secret(rig, "pay-signing", &hex(b"a key of bytes")).await;
    let mut every = json!({
        "topic": "shop.paid", "secret": "pay-signing", "header": "Pay-Signature", "prefix": "v1=",
        "encoding": "base64", "key": "hex", "signed": "{time}.{header:Pay-Id}.{body}", "time_header": "Pay-Time",
        "time_prefix": "at=", "within": "5m",
    });
    set(rig, "payments", every.clone()).await;
    every["within"] = json!("1h");
    set(rig, "payments", every.clone()).await;
    every
}

/// Sends `order` as a service signs it that is described so, now: what its event carries.
async fn calls_with_every_option(rig: &Rig, order: &str) -> Value {
    use base64::Engine;
    let mark = rig.mark();
    let at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
    let body = json!({ "order": order }).to_string();
    let proof = hmac(b"a key of bytes", format!("{at}.{order}.{body}").as_bytes());
    let signature = base64::engine::general_purpose::STANDARD.encode(proof);
    let headers = [
        ("Pay-Signature", format!("v1={signature}")),
        ("Pay-Time", format!("at={at}")),
        ("Pay-Id", order.to_string()),
    ];
    sent(rig, "payments", &headers, &body).await;
    rig.event("shop.paid", |event| event.seq > mark).await.data.clone()
}

#[tokio::test]
async fn a_caller_given_a_project_alone_is_otherwise_as_it_was_and_keeps_it_until_it_is_taken_away() {
    let (rig, ..) = shop_and_yard().await;
    let every = with_every_option(&rig).await;
    let before = kept(&rig, "payments").await;
    assert!(before["not_before"].is_i64(), "{before}");
    assert_eq!(calls_with_every_option(&rig, "o-1").await, json!({ "order": "o-1" }));

    let made = set(&rig, "payments", json!({ "project": "shop" })).await;
    assert!(made.get("unplaced").is_none(), "{made}");
    let mut after = kept(&rig, "payments").await;
    let said = after.as_object_mut().unwrap();
    assert_eq!(said.remove("project"), Some(json!("shop")));
    assert!(said.remove("project_made").is_some_and(|made| made.is_i64()));
    assert_eq!(after, before, "all the rest of it is as it was");
    assert_eq!(calls_with_every_option(&rig, "o-2").await, json!({ "order": "o-2", "project": "shop" }));
    // Whoever hears that callers are described is not told whose this one is.
    let mut all = rig.said(journal::EventQuery { topics: "caller.set".into(), ..Default::default() }).await;
    let last = all.pop().unwrap();
    assert_eq!(last.data, json!({ "name": "payments", "topic": "shop.paid", "by_name": "Ada" }));

    // Described whole with no word of a project, it has the one it had, and the answer says which.
    let made = set(&rig, "payments", every.clone()).await;
    assert_eq!((&made["project"], made.get("unplaced")), (&json!("shop"), None), "{made}");
    assert_eq!(calls_with_every_option(&rig, "o-3").await, json!({ "order": "o-3", "project": "shop" }));

    // Taken away, with everything else said again.
    let mut none = every;
    none["project"] = Value::Null;
    let made = set(&rig, "payments", none).await;
    assert!(made["unplaced"].as_str().unwrap().contains(&gives("payments")), "{made}");
    assert_eq!(kept(&rig, "payments").await, before);
    assert_eq!(calls_with_every_option(&rig, "o-4").await, json!({ "order": "o-4" }));
}

#[tokio::test]
async fn a_call_of_a_project_that_is_gone_is_taken_and_no_project_made_since_under_its_id_hears_it() {
    let (rig, hal, _) = shop_and_yard().await;
    caller(&rig, "payments", json!({ "project": "shop" })).await;
    let mut hals = Told::of(&rig, &hal.token).await;
    let gone = async || {
        let (status, gone) = rig.call(Method::DELETE, "/api/projects/shop", Some(&rig.token), None).await;
        assert_eq!(status, StatusCode::OK, "{gone}");
        gone["trash"].as_str().unwrap_or_else(|| panic!("{gone}")).to_string()
    };
    // Whatever it says itself of whom it is for.
    let sends = async |order: &str| {
        let place = json!({ "workspace": rig.read("/api/workspaces").await["usual"] });
        let said = json!({ "order": order, "project": "@", "place": place, "workspace": place["workspace"] });
        calls(&rig, "payments", said).await
    };

    let trash = gone().await;
    let said = sends("quince").await;
    assert_eq!((&said["project"], &said["order"]), (&json!("@"), &json!("quince")), "{said}");
    assert!(said.get("place").is_none() && said["sent"]["place"].is_object(), "{said}");
    let one = listed(&rig, "payments").await;
    assert_eq!(one["project"], "shop", "{one}");
    let says = one["unplaced"].as_str().unwrap();
    assert!(says.contains("that is not there now") && says.contains(&gives("payments")), "{says}");

    // Given back, it has its caller again.
    rig.send(&format!("/api/trash/{trash}/restore"), json!({})).await;
    assert_eq!(sends("sloe").await["project"], "shop");
    assert!(listed(&rig, "payments").await.get("unplaced").is_none());
    until_told(&rig, &mut hals, "shop", "damson").await;
    assert!(hals.heard.contains("sloe"), "{}", hals.heard);
    reads_none("Hal is told", &hals.heard, &["quince"]);

    // Deleted for good, and another made under its id, which Hal opens too.
    let trash = gone().await;
    let (status, forgot) =
        rig.call(Method::DELETE, &format!("/api/trash/{trash}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{forgot}");
    assert_eq!(sends("medlar").await["project"], "@");
    let _ = std::fs::remove_dir_all(rig.dir.join("data/projects/shop"));
    project(&rig, "Shop", &hal).await;
    let mut hals = Told::of(&rig, &hal.token).await;
    assert_eq!(sends("bullace").await["project"], "@");
    until_told(&rig, &mut hals, "shop", "mirabelle").await;
    reads_none("Hal is told", &hals.heard, &["medlar", "bullace"]);
    let one = listed(&rig, "payments").await;
    assert!(one["unplaced"].as_str().unwrap().contains("that is not there now"), "{one}");

    // It has it once somebody says so.
    set(&rig, "payments", json!({ "project": "shop" })).await;
    assert_eq!(sends("greengage").await["project"], "shop");
}

#[tokio::test]
async fn a_project_given_another_id_has_its_callers_under_it() {
    let (mut rig, ..) = shop_and_yard().await;
    caller(&rig, "payments", json!({ "project": "shop" })).await;
    let renamed = Some(json!({ "id": "argofab" }));
    let (status, asked) = rig.call(Method::PATCH, "/api/projects/shop", Some(&rig.token), renamed).await;
    assert_eq!(status, StatusCode::OK, "{asked}");
    rig.restart().await;
    let one = listed(&rig, "payments").await;
    assert_eq!((&one["project"], one.get("unplaced")), (&json!("argofab"), None), "{one}");
    assert_eq!(calls(&rig, "payments", json!({ "order": "o-1" })).await["project"], "argofab");
}

#[tokio::test]
async fn a_caller_is_given_only_by_an_administrator_and_only_to_a_project_there_is_that_they_open() {
    let (rig, hal, _) = shop_and_yard().await;
    caller(&rig, "payments", json!({})).await;
    let before = kept(&rig, "payments").await;
    let gives = async |token: &str, name: &str, project: Value| {
        let (status, refused) = set_as(&rig, token, name, json!({ "project": project })).await;
        (status, refused["error"]["message"].as_str().unwrap_or_default().to_string())
    };

    // Hal opens the shop and administers nothing.
    let (status, why) = gives(&hal.token, "payments", json!("shop")).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{why}");
    assert_eq!(rig.call(Method::GET, "/api/callers", Some(&hal.token), None).await.0, StatusCode::FORBIDDEN);
    assert_eq!(kept(&rig, "payments").await, before);

    for (name, project, status, says) in [
        ("payments", json!("nowhere"), StatusCode::NOT_FOUND, "there is no project `nowhere`"),
        ("payments", json!(7), StatusCode::BAD_REQUEST, "`project` is the id"),
        ("payments", json!(""), StatusCode::BAD_REQUEST, "`project` is the id"),
        ("nobody", json!("shop"), StatusCode::NOT_FOUND, "there is no caller called `nobody`"),
    ] {
        let refused = gives(&rig.token, name, project).await;
        assert!(refused.0 == status && refused.1.contains(says), "{refused:?}");
    }
    assert_eq!(kept(&rig, "payments").await, before);

    // Administering it, Hal gives one to the shop, and a project they do not open is one that is not there.
    let id = hal.actor.trim_start_matches("user:");
    let path = format!("/api/accounts/{id}/given/admin");
    let (status, said) = rig.call(Method::PUT, &path, Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let hidden = gives(&hal.token, "payments", json!("yard")).await;
    assert_eq!(hidden, (StatusCode::NOT_FOUND, "there is no project `yard`".into()));
    assert_eq!(kept(&rig, "payments").await, before);
    assert_eq!(gives(&hal.token, "payments", json!("shop")).await.0, StatusCode::OK);
    assert_eq!(kept(&rig, "payments").await["project"], "shop");
}

#[tokio::test]
async fn a_caller_kept_by_a_later_program_is_listed_and_is_not_written_over_by_half() {
    let (rig, ..) = shop_and_yard().await;
    caller(&rig, "payments", json!({})).await;
    let mut later = kept(&rig, "payments").await;
    later["of_a_later_program"] = json!(true);
    rig.node().app.journal.kv_set("callers", "payments", &later).await.unwrap();
    let (status, refused) = set_as(&rig, &rig.token, "payments", json!({ "project": "shop" })).await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    assert_eq!(kept(&rig, "payments").await, later);
    let one = listed(&rig, "payments").await;
    assert!(one["unplaced"].as_str().unwrap().contains("cannot read"), "{one}");
}
