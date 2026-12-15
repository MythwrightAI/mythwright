//! A comment on a page that asks, in plain words, to see something is
//! answered with a visual: the agent named in it is told it can ask for a
//! picture or a simulation of the section the comment is on, and the
//! command that does; it runs that command, as the real binary, signed in
//! as its own slot (which holds no `blueprints:run`: it is let ask on the
//! page it answers on); the project's tutor makes the visual; and once it
//! is made the factory says so under the comment, linking to the page.

use api::{Config, Node};
use serde_json::Value;

use crate::fleets::{event_after, now};
use crate::{BINARY, Rig};

/// What the comment asks, in plain words, and what the agent asks the visual with.
const ASKED: &str = "Show what happens as load rises.";

/// A node with two programs to run agents on: `helper`, which answers on a page and, told it can ask for a
/// simulation of the section it is asked on with the command, does with what it was asked; and `tutor`, which
/// makes a visual.
async fn rig() -> Rig {
    let dir = crate::scratch("visualised");
    // The page by its title: its number comes after its project's parts' rows where the keeper made them first.
    let visualise = [BINARY, "page", "visualise", "Scaling out", "--heading", "Load", "--simulation"];
    let helper = [
        &["read", "where", "--heading \"Load\" --simulation", "("][..],
        &["where", "a line that links to\nit is said under the reply for you once it is ready", "("],
        &["run", "("],
        &visualise,
        &["--changes", ASKED, ")", "say", "A simulation of Load is being made.", ")", ")"],
        &["say", "Nothing was offered to show it with."],
    ]
    .concat();
    let tutor = [
        "swallow",
        "say",
        "```html",
        "say",
        "<!doctype html><title>Load</title><p>Load rises.</p>",
        "say",
        "```",
    ];
    let order = std::sync::Arc::new(journal::Order::default());
    let mut config = Config {
        listen: "127.0.0.1:0".parse().unwrap(),
        device: Some("test-device".into()),
        default_adapter: Some("builtin".into()),
        walls: Some(api::Walls::Open),
        stands_between: true,
        disk: journal::Disk::Unwaited,
        order: Some(order.clone()),
        ..Config::new(dir.join("data"))
    };
    config.adapters.push(("helper".into(), crate::standin::argv(&helper)));
    config.adapters.push(("tutor".into(), crate::standin::argv(&tutor)));
    let node = Node::start(config).await.unwrap();
    let rig = Rig { url: node.url(), node: Some(node), dir, order };
    rig.run(&["register", "--email", "ada@example.com", "--name", "Ada", "--password", "correct horse"])
        .await
        .ok();
    rig
}

/// What was said on the page, as `page show --json` hands it.
async fn replies(rig: &Rig) -> (Value, Vec<Value>) {
    let shown: Value =
        serde_json::from_str(&rig.run(&["page", "show", "Scaling out", "--json"]).await.ok()).unwrap();
    let replies = shown["replies"].as_array().cloned().unwrap_or_default();
    (shown, replies)
}

#[tokio::test(flavor = "multi_thread")]
async fn a_comment_asking_in_plain_words_to_see_something_gets_a_simulation_made_and_linked_from_its_thread()
{
    let rig = rig().await;
    rig.run(&["project", "create", "--bare", "Learn"]).await.ok();
    // A simulation here is its agent's to make in one turn (`std/visualise`), as under its mode `agent` (card 1424).
    rig.run(&["project", "mode", "learn", "agent"]).await.ok();
    let body = "# Scaling out\n\n## Load\n\nRequests queue when load rises past what one machine serves.\n";
    let made = rig.run(&["page", "make", "Scaling", "out", "--body", body, "--project", "learn"]).await.ok();
    let id = made.split_whitespace().nth(1).expect(&made).to_string();
    rig.run(&[
        "agent",
        "add",
        "helper",
        "--adapter",
        "helper",
        "--project",
        "learn",
        "--template",
        "helper",
        "--yes",
    ])
    .await
    .ok();
    rig.run(&[
        "agent",
        "add",
        "tutor",
        "--adapter",
        "tutor",
        "--project",
        "learn",
        "--role",
        "tutor",
        "--template",
        "helper",
        "--yes",
    ])
    .await
    .ok();

    // A comment on the words of the section, naming the helper, asking in plain words.
    let before = now(&rig);
    let asking =
        ["record", "comment", &id, "@helper", "show", "me", "what", "happens", "as", "load", "rises"];
    let on = ["--on", "Requests queue", "--under", "Scaling out", "--under", "Load"];
    rig.run(&[&asking[..], &on[..]].concat()).await.ok();
    let asked = event_after(&rig, before.clone(), "record.commented", |event| {
        event.data["by"].as_str().is_some_and(|by| by.starts_with("user:"))
    })
    .await;
    let seq = asked.seq;
    let ready = event_after(&rig, before, "record.commented", |event| {
        event.data["by"] == "system"
            && event.data["body"].as_str().is_some_and(|body| body.contains("is ready"))
    })
    .await;

    // The agent answered that it is being made, under the comment; the factory said it is ready, under it too.
    let (shown, replies) = replies(&rig).await;
    let under: Vec<(&str, &str)> = replies
        .iter()
        .filter(|reply| reply["parent"].as_u64() == Some(seq))
        .map(|reply| (reply["by"].as_str().unwrap_or_default(), reply["body"].as_str().unwrap_or_default()))
        .collect();
    assert!(
        under
            .iter()
            .any(|(by, body)| *by == "agent:helper" && body.contains("A simulation of Load is being made.")),
        "{under:?}"
    );
    let line = ready.data["body"].as_str().unwrap();
    assert_eq!(
        line,
        format!(
            "The simulation of \"Load\" asked for here is ready in [Scaling out](topic:{id}), beside that section \
             and in the Visual tab of the page's drawer."
        )
    );
    assert!(under.iter().any(|(by, body)| *by == "system" && *body == line), "{under:?}");

    // The visual is the comment's: of the section, with what was asked, made by the tutor and written.
    let visual = &shown["page"]["data"]["visuals"][0];
    assert_eq!(
        (
            visual["kind"].as_str(),
            visual["heading"].as_str(),
            visual["asked"].as_str(),
            visual["status"].as_str(),
            visual["reply"].as_u64(),
            visual["by"].as_str()
        ),
        (Some("simulation"), Some("Load"), Some(ASKED), Some("made"), Some(seq), Some("agent:helper")),
        "{visual}"
    );
    let file = std::fs::read_to_string(rig.project("learn").join("visuals/scaling-out-1.html")).unwrap();
    assert!(file.contains("Load rises."), "{file}");
}
