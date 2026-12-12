//! The conductor naming an agent on a card (decision 0024, card 1151):
//! what a blueprint's step says there with nobody asking at that moment,
//! such as a gate sending a card back, is the conductor's own, and an agent
//! the factory runs that it names with @ is asked there as a person's
//! naming asks it, credited to the conductor. It asks on the leave the
//! step acts on, no further than the blueprint holds; and it asks each
//! agent once between two comments by people, so that an agent and what
//! its acts set off never go back and forth.

use serde_json::{Value, json};

use crate::Rig;

/// A blueprint of shop's own, `name`, that says `body` on the card `card`
/// as one step and ends, holding `holds`.
fn saying(name: &str, holds: &[&str]) -> String {
    format!(
        r#"
var meta = {{
  name: "{name}",
  description: "Says something on a card, as a gate sending it back does.",
  does: ["record.comment"],
  holds: {holds},
  takes: [
    {{ name: "card", kind: "text", default: "", sentence: "The card it says it on." }},
    {{ name: "body", kind: "text", default: "", sentence: "What it says." }},
  ],
  ends: ["said"],
}};
function next(view) {{
  var done = (view.done || [])[0];
  if (!done || done.status === "in hand") {{
    return {{ do: [{{ key: "said", do: "record.comment", with: {{ id: view.about.card, body: view.about.body }} }}] }};
  }}
  return {{ end: "said", said: {{ status: done.status }} }};
}}
"#,
        holds = json!(holds)
    )
}

/// A factory whose agents run on the stand-in `does`, with shop, its board
/// as it ships, an agent the factory runs called `worker` holding the board
/// and records, a card, and shop's own blueprint `name` holding `holds`.
async fn shop(label: &str, does: &[&str], (name, holds): (&str, &[&str])) -> (Rig, String) {
    let adapters = vec![("standin".to_string(), crate::standin::argv(does))];
    let rig = Rig::with(label, move |config, _| config.adapters.extend(adapters)).await;
    let rig = Rig::owned(rig).await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let applied =
        rig.send("/api/apply", json!({ "blueprint": "std/board", "project": "shop", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let worker =
        json!({ "name": "worker", "adapter": "standin", "project": "shop", "scopes": ["board", "records"] });
    rig.send("/api/agents", worker).await;
    let made = rig.send("/api/board/shop/items", json!({ "title": "Fix the till" })).await;
    let card = made["id"].as_str().unwrap().to_string();
    let loaded = json!({ "source": saying(name, holds), "file": format!("{name}.js"), "project": "shop" });
    rig.send("/api/blueprints", loaded).await;
    (rig, card)
}

/// `name` applied by the owner under `key`, saying `body` on `card`.
async fn sent(rig: &Rig, (name, key): (&str, &str), card: &str, body: &str) {
    let apply = json!({
        "blueprint": name, "project": "shop", "key": key, "params": { "card": card, "body": body }, "wait": true,
    });
    let applied = rig.send("/api/apply", apply).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
}

/// What was said on `card`, oldest first, once something said there satisfies `found`.
async fn said_until(rig: &Rig, card: &str, found: impl Fn(&[Value]) -> bool) -> Vec<Value> {
    loop {
        let mark = rig.mark();
        let history = rig.read(&format!("/api/records/{card}/history")).await;
        let said: Vec<Value> = history["history"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|line| line["topic"] == "record.commented")
            .cloned()
            .collect();
        if found(&said) {
            return said;
        }
        rig.event("collection.history", |event| event.seq > mark).await;
    }
}

fn by(line: &Value) -> &str {
    line["data"]["by"].as_str().unwrap_or_default()
}

fn body(line: &Value) -> &str {
    line["data"]["body"].as_str().unwrap_or_default()
}

/// The answer `agent` said under the comment `line`, where there is one.
fn answer_to<'a>(rig: &Rig, said: &'a [Value], line: &Value, agent: &str) -> Option<&'a Value> {
    let number = rig.number(line["seq"].as_u64().unwrap());
    said.iter()
        .find(|one| by(one) == format!("agent:{agent}") && one["data"]["parent"].as_u64() == Some(number))
}

/// How many turns `slot` has been given.
async fn turns_of(rig: &Rig, slot: &str) -> usize {
    let query = journal::EventQuery { topics: "agent.turn.queued".into(), limit: 1000, ..Default::default() };
    rig.said(query).await.iter().filter(|event| event.data["slot"] == slot).count()
}

#[tokio::test]
async fn an_agent_the_factory_runs_named_by_a_blueprints_comment_on_a_card_is_asked_there_as_by_the_conductor()
 {
    // Says back what it was handed: what it was given is what it answers.
    let (rig, card) = shop("api-conductor-named", &["cat"], ("sendback", &["board", "records"])).await;
    let words = "@worker: this went back to doing. Add the evidence, then move it again.";
    sent(&rig, ("sendback", "first"), &card, words).await;
    let said = said_until(&rig, &card, |said| said.iter().any(|one| by(one) == "agent:worker")).await;
    let asking = said.iter().find(|one| body(one) == words).unwrap_or_else(|| panic!("{said:?}"));
    assert_eq!(asking["data"]["through"], "sendback", "said through the blueprint: {asking}");
    let answer =
        answer_to(&rig, &said, asking, "worker").unwrap_or_else(|| panic!("under what asked it: {said:?}"));
    let given = body(answer);
    assert!(
        given.contains(&format!("The newest comment, from the conductor of shop, is for you:\n{words}")),
        "credited to the conductor: {given}"
    );
    assert!(given.contains(&format!("board move {card} <column>")), "on what it holds: {given}");
    assert_eq!(turns_of(&rig, "worker").await, 1, "one turn, and none for its own answer");
}

#[tokio::test]
async fn the_conductor_asks_an_agent_no_further_than_the_blueprint_that_names_it_holds() {
    // A blueprint that holds the board alone may not start an agent that holds records as well.
    let (rig, card) =
        shop("api-conductor-held", &["swallow", "say", "Seen."], ("sendback", &["board"])).await;
    sent(&rig, ("sendback", "narrow"), &card, "@worker: this went back.").await;
    let said = said_until(&rig, &card, |said| said.len() >= 2).await;
    assert_eq!(by(&said[1]), "system", "{said:?}");
    assert!(
        body(&said[1])
            .starts_with("worker was not asked: it holds `records`, which the conductor of shop does not"),
        "{said:?}"
    );
    assert_eq!(turns_of(&rig, "worker").await, 0);
}

#[tokio::test]
async fn the_conductor_asks_an_agent_once_between_two_comments_by_people_so_nothing_goes_back_and_forth() {
    let (rig, card) =
        shop("api-conductor-once", &["swallow", "say", "Seen."], ("sendback", &["board", "records"])).await;
    sent(&rig, ("sendback", "first"), &card, "@worker: this went back.").await;
    said_until(&rig, &card, |said| said.iter().any(|one| by(one) == "agent:worker")).await;
    // Its acts set the gate off again before anybody speaks: it is not asked a second time.
    sent(&rig, ("sendback", "second"), &card, "@worker: this went back again.").await;
    rig.send(&format!("/api/records/{card}/comments"), json!({ "body": "@worker what is missing?" })).await;
    let said = said_until(&rig, &card, |said| {
        said.iter().any(|one| body(one) == "@worker what is missing?")
            && said.iter().filter(|one| by(one) == "agent:worker").count() >= 2
    })
    .await;
    let person = said.iter().find(|one| body(one) == "@worker what is missing?").unwrap();
    assert!(answer_to(&rig, &said, person, "worker").is_some(), "the person's naming asks it: {said:?}");
    let again = said.iter().find(|one| body(one) == "@worker: this went back again.").unwrap();
    assert!(answer_to(&rig, &said, again, "worker").is_none(), "{said:?}");
    assert_eq!(turns_of(&rig, "worker").await, 2, "the gate's second word started nothing: {said:?}");
    // A person having spoken, the conductor may ask it again.
    sent(&rig, ("sendback", "third"), &card, "@worker: back once more.").await;
    let said =
        said_until(&rig, &card, |said| said.iter().filter(|one| by(one) == "agent:worker").count() >= 3)
            .await;
    let third = said.iter().find(|one| body(one) == "@worker: back once more.").unwrap();
    assert!(answer_to(&rig, &said, third, "worker").is_some(), "{said:?}");
}
