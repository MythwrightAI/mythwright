//! The helpers a turn started (card 1324): an agent's program that says it handed pieces of its work to helpers, read
//! by its package's `helper` rules, has its turn kept with how many it started, what each was given to do and what
//! each took; the agent's page (its turns), the Agent requests table and the turn's end say so, and a card's measures
//! add up those of all its turns. Played by the stand-in, which says what a program would, as a package reads it.

use serde_json::{Value, json};

use crate::Rig;
use crate::agentrequests::row_at;
use crate::fleets::{add, shop};
use crate::lanes::move_card;

/// A line the stand-in says: a helper started, under what it was given to do.
fn started(id: &str, words: &str) -> String {
    json!({ "helper": id, "words": words }).to_string()
}

/// A line the stand-in says: all a helper has taken so far.
fn took(id: &str, tokens: u64) -> String {
    json!({ "helper": id, "tokens": tokens }).to_string()
}

fn answer(text: &str) -> String {
    json!({ "text": text, "in": 100, "out": 10 }).to_string()
}

/// A package for a program there is not, whose program is the stand-in doing `words`, read as a program that says
/// the helpers it starts and what each took.
fn package(name: &str, words: &[&str]) -> String {
    let args: Vec<String> = words.iter().map(|word| json!(word).to_string()).collect();
    format!(
        r#"extension: {name}
title: {name}
description: Not a real agent: it says the helpers it starts.
agent:
  models:
    list:
      - {{ id: quick, default: true }}
  program: {program}
  args:
    - [{args}]
  input: ${{ turn.prompt }}
  output:
    - when: ${{ event.text != null }}
      reply: ${{ event.text }}
      input_tokens: ${{ event.in }}
      output_tokens: ${{ event.out }}
    - when: ${{ event.helper != null }}
      helper:
        id: ${{ event.helper }}
        words: ${{ event.words }}
        tokens: ${{ event.tokens }}
"#,
        program = json!(crate::STANDIN),
        args = args.join(", "),
    )
}

/// The helpers of a turn, as what hands it out says them: what each was given to do, and what it took.
fn helpers(said: &Value) -> Vec<(String, Option<u64>)> {
    said.as_array()
        .into_iter()
        .flatten()
        .map(|one| (one["words"].as_str().unwrap_or_default().to_string(), one["tokens"].as_u64()))
        .collect()
}

#[tokio::test]
async fn a_turn_whose_program_started_two_helpers_is_kept_with_both_on_the_agents_page_and_in_agent_requests()
{
    let rig = Rig::new().await;
    let words = [
        "swallow".to_string(),
        "say".into(),
        started("h1", "Read the cart"),
        "say".into(),
        started("h2", "Check the prices"),
        "say".into(),
        took("h1", 210),
        "say".into(),
        took("h2", 900),
        "say".into(),
        answer("The cart is right."),
    ];
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    rig.send("/api/packages", json!({ "source": package("helping", &words) })).await;
    rig.send("/api/channels", json!({ "name": "general" })).await;
    rig.send("/api/channels/general/agents", json!({ "name": "lead", "adapter": "helping" })).await;
    rig.send("/api/channels/general/messages", json!({ "body": "@lead is the cart right?" })).await;

    // The turn's end says them.
    let ended = rig.event("agent.turn.finished", |event| event.data["slot"] == "lead").await;
    let both = vec![("Read the cart".to_string(), Some(210)), ("Check the prices".to_string(), Some(900))];
    assert_eq!(helpers(&ended.data["helpers"]), both, "{}", ended.data);

    // The agent's page reads its turns: the turn is kept with both, and with its own tokens apart from theirs.
    let turns = rig.read("/api/agents/lead/turns").await;
    let turn = turns["turns"].as_array().unwrap().iter().find(|one| one["id"] == ended.data["turn"]).unwrap();
    assert_eq!(helpers(&turn["helpers"]), both, "{turn}");
    assert_eq!((&turn["input_tokens"], &turn["output_tokens"]), (&json!(100), &json!(10)), "{turn}");

    // And so after a restart, read from its row.
    let mut rig = rig;
    rig.restart().await;
    let turns = rig.read("/api/agents/lead/turns").await;
    assert_eq!(helpers(&turns["turns"][0]["helpers"]), both, "{turns}");

    // The Agent requests row of the ask says how many, and what each was given to do.
    let row = row_at(&rig, "answered", |row| row["agent"] == "agent:lead").await;
    assert_eq!(
        (&row["helpers"], &row["helped"]),
        (&json!(2), &json!("Read the cart; Check the prices")),
        "{row}"
    );
}

#[tokio::test]
async fn an_agent_whose_package_says_no_helpers_is_kept_with_none() {
    let rig = Rig::new().await;
    let words = ["swallow", "say", &started("h1", "Read the cart"), "say", &answer("Done.")];
    let mut source = package("plain", &words);
    // The same program, read by a package that says nothing of helpers.
    source = source.split("    - when: ${ event.helper != null }").next().unwrap().to_string();
    rig.send("/api/packages", json!({ "source": source })).await;
    rig.send("/api/channels", json!({ "name": "general" })).await;
    rig.send("/api/channels/general/agents", json!({ "name": "solo", "adapter": "plain" })).await;
    rig.send("/api/channels/general/messages", json!({ "body": "@solo anything?" })).await;
    let ended = rig.event("agent.turn.finished", |event| event.data["slot"] == "solo").await;
    assert!(ended.data.get("helpers").is_none(), "{}", ended.data);
    let turns = rig.read("/api/agents/solo/turns").await;
    assert!(turns["turns"][0].get("helpers").is_none(), "{turns}");
}

#[tokio::test]
async fn card_measures_add_up_the_helpers_of_every_turn_on_the_card() {
    let (rig, _at) = crate::fleets::rig().await;
    let works = [
        "swallow".to_string(),
        "append".into(),
        "CHANGES.md".into(),
        "changed".into(),
        "say".into(),
        started("w1", "Read the cart"),
        "say".into(),
        started("w2", "Check the prices"),
        "say".into(),
        took("w1", 210),
        "say".into(),
        took("w2", 900),
        "say".into(),
        answer("I changed a file."),
    ];
    let looks = [
        "swallow".to_string(),
        "say".into(),
        started("r1", "Look over the change"),
        "say".into(),
        took("r1", 50),
        "say".into(),
        answer("It does what the card asks.\nDECISION: approve"),
    ];
    let as_words = |all: &[String]| all.to_vec();
    let (works, looks) = (as_words(&works), as_words(&looks));
    let maker = package("maker", &works.iter().map(String::as_str).collect::<Vec<_>>());
    let looker = package("looker", &looks.iter().map(String::as_str).collect::<Vec<_>>());
    for source in [maker, looker] {
        rig.send("/api/packages", json!({ "source": source })).await;
    }
    let rows = json!([
        { "title": "worker", "role": "worker", "count": 1, "adapter": "maker" },
        { "title": "reviewer", "role": "reviewer", "count": 1, "adapter": "looker", "permission": "read" },
    ]);
    shop(&rig, json!({ "agents": rows })).await;
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/insights");
    let contract = std::fs::read_to_string(folder.join("card-measures.toml")).unwrap();
    rig.call(
        reqwest::Method::PUT,
        "/api/fills/shop",
        Some(&rig.token),
        Some(json!({ "contract": contract })),
    )
    .await;

    let id = add(&rig, "Add a cart", &[]).await;
    move_card(&rig, &id, "ready", None).await;
    let card = id.clone();
    let measured = rig.event("cards.measured", move |event| event.data["card"] == card.as_str()).await;
    // Worked with two helpers and reviewed with one.
    assert_eq!(
        (&measured.data["helpers"], &measured.data["helper_tokens"]),
        (&json!(3), &json!(1160)),
        "{}",
        measured.data
    );
    // As the card's cost lays them out.
    let cost = rig.read(&format!("/api/board/items/{id}/cost")).await;
    assert_eq!(cost["spent"]["helpers"], json!(3), "{cost}");

    // And kept as its row by the example's contract.
    let made = rig.event("record.created", |event| event.data["collection"] == "card-measures").await;
    let row = rig.read(&format!("/api/records/{}", made.data["id"].as_str().unwrap())).await;
    assert_eq!((&row["data"]["helpers"], &row["data"]["helper_tokens"]), (&json!(3), &json!(1160)), "{row}");
}
