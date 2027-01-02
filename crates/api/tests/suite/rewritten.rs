//! A turn whose program met a file of its own as something else wrote it
//! is tried once more (card 644): what such a failure reads as is the
//! package's (`agent.retry`). A stand-in worker that ends at once saying
//! its configuration file is empty, the first time it is asked, and works
//! after: its card is worked and goes to review, and its history says it
//! was tried again. One that fails so every time is tried once more and
//! then left for a person, as any failure is; and one whose package says
//! nothing of it is not tried again at all.

use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::{add, card, shop};
use crate::lanes::{history, move_card};

/// What the worker says where it works.
const WORKED: &str = r#"{"text":"I changed a file."}"#;

/// What it says where it met its file being written.
const EMPTY: &str = "error: the configuration file .flaky.json is empty";

/// What its package says of such a failure, where it says anything.
const RETRY: &str = "  retry:\n    files: [\".flaky.json\"]\n    says: [\"is empty\"]\n    after: 10ms\n";

/// A package for a product there is not, whose program is the stand-in
/// doing `words`; with `retry`, what it says of a turn to try again.
fn package(name: &str, words: &[&str], retry: &str) -> String {
    let args: Vec<String> = words.iter().map(|word| json!(word).to_string()).collect();
    format!(
        "extension: {name}\ntitle: {name}\ndescription: Not a real agent.\nagent:\n  models:\n    list:\n      - {{ id: quick, default: true }}\n  program: {program}\n  \
         args:\n    - [{args}]\n  input: ${{ turn.prompt }}\n  output:\n    - when: ${{ event.text != null }}\n      \
         reply: ${{ event.text }}\n{retry}",
        program = json!(crate::STANDIN),
        args = args.join(", "),
    )
}

/// A factory whose worker runs `worker` (said with `retry`) and whose
/// reviewer passes everything, with a card moved to ready: its id.
async fn worked(rig: &Rig, worker: &[&str], retry: &str) -> String {
    let approves = r#"{"text":"It does what the card asks.\nDECISION: approve"}"#;
    for source in [package("flaky", worker, retry), package("looker", &["swallow", "say", approves], "")] {
        rig.send("/api/packages", json!({ "source": source })).await;
    }
    let rows = json!([
        { "title": "worker", "role": "worker", "count": 1, "adapter": "flaky" },
        { "title": "reviewer", "role": "reviewer", "count": 1, "adapter": "looker", "permission": "read" },
    ]);
    shop(rig, json!({ "agents": rows })).await;
    let id = add(rig, "Write the README", &[]).await;
    move_card(rig, &id, "ready", None).await;
    id
}

/// Waits for the card to be in `column`, or left for a person: the event that said which.
async fn until(rig: &Rig, id: &str, column: &'static str) -> Value {
    let id = id.to_string();
    let came = rig
        .event("card.left,board.item.moved", move |event| {
            let of = event.data["card"] == id.as_str() || event.data["id"] == id.as_str();
            of && (event.topic == "card.left" || event.data["to"] == column)
        })
        .await;
    came.data.clone()
}

/// How many times a turn was said to be tried again.
async fn tried_again(rig: &Rig) -> usize {
    let query = journal::EventQuery { topics: "agent.turn.again".into(), limit: 100, ..Default::default() };
    rig.said(query).await.len()
}

#[tokio::test]
async fn a_turn_that_met_its_file_being_written_is_tried_once_more_and_its_card_says_so() {
    let rig = Rig::owned(Rig::with("api-rewritten", |_, _| {}).await).await;
    let tried = rig.dir.join("tried").to_string_lossy().into_owned();
    let worker = [
        "swallow",
        "there",
        &tried,
        "(",
        "append",
        "CHANGES.md",
        "changed",
        "say",
        WORKED,
        ")",
        "write",
        &tried,
        "once",
        "err",
        EMPTY,
        "exit",
        "1",
    ];
    let id = worked(&rig, &worker, RETRY).await;
    let came = until(&rig, &id, "review").await;
    assert_eq!(came["to"], "review", "worked the second time, and not left for a person: {came}");
    assert_eq!(card(&rig, &id).await["status"], "review");
    let line =
        "shop-worker-1's program met .flaky.json as it was being written, and was tried again a moment later";
    let said = history(&rig, &id, line).await;
    assert_eq!(said.iter().filter(|one| one.contains("tried again")).count(), 1, "{said:#?}");
    assert_eq!(tried_again(&rig).await, 1);
    let again = rig.event("agent.turn.again", |_| true).await;
    assert_eq!(
        (again.data["card"].as_str(), again.data["file"].as_str()),
        (Some(id.as_str()), Some(".flaky.json"))
    );
    assert!(again.data["error"].as_str().unwrap().contains(".flaky.json is empty"), "{}", again.data);
}

#[tokio::test]
async fn a_turn_that_meets_it_again_is_left_for_a_person_and_one_whose_package_says_nothing_is_not_tried_again()
 {
    // Every time: tried once more, and then left as any failure is.
    let rig = Rig::owned(Rig::with("api-rewritten-always", |_, _| {}).await).await;
    let id = worked(&rig, &["swallow", "err", EMPTY, "exit", "1"], RETRY).await;
    let came = until(&rig, &id, "review").await;
    assert!(
        came["why"].as_str().is_some_and(|why| why.contains(".flaky.json is empty")),
        "left with the reason: {came}"
    );
    assert_eq!(tried_again(&rig).await, 1, "tried again once and no more");

    // A package that says nothing of it: left at once, as before.
    let rig = Rig::owned(Rig::with("api-rewritten-unsaid", |_, _| {}).await).await;
    let id = worked(&rig, &["swallow", "err", EMPTY, "exit", "1"], "").await;
    let came = until(&rig, &id, "review").await;
    assert!(came["why"].as_str().is_some_and(|why| why.contains(".flaky.json is empty")), "{came}");
    assert_eq!(tried_again(&rig).await, 0);
}

const RENEWAL: &str = "  retry:\n    renewal: [\"could not renew\"]\n    after: 10ms\n";
const EXPIRED: &str = "Session expired and could not renew";

#[tokio::test]
async fn two_agents_race_to_renew_one_sign_in_and_both_turns_finish_well() {
    let rig = Rig::owned(Rig::with("api-renewal", |_, _| {}).await).await;
    let file = |name: &str| rig.dir.join(name).to_string_lossy().into_owned();
    let fresh = file("renewed");
    let hold = rig.dir.join("renew");
    crate::hold(&hold);
    let mut began = crate::Listening::at(&rig.dir.join("began"));
    // Both start with the old sign-in. Only the first renewal can work.
    // A fresh process sees the new sign-in before it needs to renew.
    let words = [
        "swallow",
        "there",
        &fresh,
        "(",
        "holds",
        &fresh,
        "fresh",
        "say",
        WORKED,
        ")",
        "tell",
        &file("began"),
        "expired",
        "held",
        &file("renew"),
        "renew",
        "there",
        &fresh,
        "(",
        "err",
        EXPIRED,
        "exit",
        "1",
        ")",
        "write",
        &fresh,
        "fresh",
        "say",
        WORKED,
    ];
    rig.send("/api/packages", json!({"source": package("shared", &words, RENEWAL)})).await;
    rig.send("/api/channels", json!({"name":"talk"})).await;
    for name in ["ann", "bo"] {
        rig.send("/api/agents", json!({"name":name,"adapter":"shared","channel":"talk"})).await;
        rig.send("/api/channels/talk/messages", json!({"body":format!("@{name} begin")})).await;
    }
    crate::soon("both agents to read the old sign-in", async {
        began.next_line().await.unwrap();
        began.next_line().await.unwrap();
    })
    .await;
    crate::pass(&hold, 1);
    let first = rig.event("agent.turn.finished", |_| true).await;
    assert_eq!(first.data["ok"], true, "{}", first.data);
    crate::let_go("the other agent to renew", &hold).await;
    let second = rig.event("agent.turn.finished", |event| event.seq > first.seq).await;
    assert_eq!(second.data["ok"], true, "{}", second.data);
    assert_ne!(first.data["slot"], second.data["slot"]);
    assert_eq!(tried_again(&rig).await, 1);
    let again = rig.event("agent.turn.again", |_| true).await;
    assert_eq!(again.data["turn"], second.data["turn"]);
    assert_eq!(again.data["renewal"], true);
}

#[tokio::test]
async fn a_second_failed_renewal_asks_a_person_to_sign_in_again() {
    let rig = Rig::owned(Rig::with("api-renewal-twice", |_, _| {}).await).await;
    let id = worked(&rig, &["swallow", "err", EXPIRED, "exit", "1"], RENEWAL).await;
    let came = until(&rig, &id, "review").await;
    assert!(came["why"].as_str().is_some_and(|why| why.contains("must sign in again")), "{came}");
    assert_eq!(tried_again(&rig).await, 1);
    history(
        &rig,
        &id,
        "shop-worker-1's program met its shared sign-in as it was being written, and was tried again a moment later",
    )
    .await;
}
