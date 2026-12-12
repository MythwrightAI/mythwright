//! An agent named in what is said on a library's document, opened as a page
//! (card 1244): asked as one named in a page's reply is (`agents::topical`),
//! given the document as its context, and answering under what asked it, in
//! the document's own thread; on a few of its words as on the page as a
//! whole; one that may not read the document is not asked and the document
//! says why, as its comment box does as it is named; and stopped anywhere in the asking, it answers once.

use kernel::Event;
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::found::Grain;
use crate::observed::node_with_stand_ins;
use crate::simulation::{Came, Place, Play, Scenario, simulate};

/// The document every test here asks on.
const DOC: &str = "shop-docs:howto";

/// A project `shop` whose `docs` library holds a how-to, its discussion on.
pub(crate) async fn shop(rig: &Rig) {
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let dir = rig.node().app.studio.projects.dir_of("shop").unwrap();
    let _ = std::fs::remove_dir_all(dir.join("docs"));
    std::fs::create_dir_all(dir.join("docs")).unwrap();
    std::fs::write(dir.join("docs/howto.md"), "# How to\n\nThe ways of selling mugs.\n").unwrap();
    let asked = json!({ "blueprint": "std/docs", "project": "shop", "wait": true });
    assert_eq!(rig.send("/api/apply", asked).await["finished"]["status"], "ok");
    let on = json!({ "fields": { "discussion": true } });
    let (status, said) =
        rig.call(Method::PATCH, &format!("/api/records/{DOC}"), Some(&rig.token), Some(on)).await;
    assert_eq!(status, StatusCode::OK, "{said}");
}

/// The document's replies, once there are `count`.
async fn replies(rig: &Rig, count: usize) -> Vec<Value> {
    loop {
        let mark = rig.mark();
        let read = rig.read(&format!("/api/pages/{DOC}")).await;
        let replies = read["replies"].as_array().cloned().unwrap_or_default();
        if replies.len() >= count {
            return replies;
        }
        rig.event("collection.history", |event| event.seq > mark).await;
    }
}

#[tokio::test]
async fn an_agent_named_in_a_documents_comment_is_asked_once_and_answers_under_it_in_the_documents_thread() {
    let rig = Rig::with("api-docasked", |config, _| {
        // Says back what it was handed: what it was given is what it answers.
        config.adapters.push(("echo".into(), crate::standin::argv(&["cat"])));
    })
    .await;
    let rig = Rig::owned(rig).await;
    rig.send("/api/agents", json!({ "name": "scout", "adapter": "echo", "template": "helper" })).await;
    shop(&rig).await;
    let asked = rig
        .send(&format!("/api/pages/{DOC}/replies"), json!({ "body": "@scout make a sample post of it" }))
        .await;
    rig.event("agent.turn.finished", |event| event.data["slot"] == "scout").await;
    let replies = replies(&rig, 2).await;
    let answer = replies.iter().find(|reply| reply["by"] == json!("agent:scout")).expect("scout answered");
    assert_eq!(answer["parent"], asked["seq"], "under the reply that asked it");
    let said = answer["body"].as_str().unwrap();
    for given in ["The ways of selling mugs.", "make a sample post of it"] {
        assert!(said.contains(given), "it was given {given}: {said}");
    }
    assert_eq!(rig.count_of("agent.turn.queued").await, 1, "asked once, and not by its own answer");

    // On a few of its words, as on the page as a whole.
    let anchor = json!({ "quote": "selling mugs", "before": "The ways of ", "after": "." });
    let on_words = json!({ "body": "@scout which mugs?", "anchor": anchor });
    rig.send(&format!("/api/records/{DOC}/comments"), on_words).await;
    rig.event("agent.turn.finished", |event| {
        event.data["slot"] == "scout" && event.data["reply_to"] != Value::Null
    })
    .await;
    let replies = self::replies(&rig, 4).await;
    let asking = replies.iter().find(|reply| reply["body"] == json!("@scout which mugs?")).unwrap();
    let answered = replies.iter().filter(|reply| reply["by"] == json!("agent:scout")).collect::<Vec<_>>();
    assert!(answered.iter().any(|reply| reply["parent"] == asking["seq"]), "{replies:?}");
    assert_eq!(rig.count_of("agent.turn.queued").await, 2);
}

#[tokio::test]
async fn an_agent_that_may_not_read_a_document_named_in_its_comments_is_not_asked_and_the_document_says_why()
{
    let rig = Rig::with("api-docasked-not", |config, _| {
        config.adapters.push(("echo".into(), crate::standin::argv(&["cat"])));
    })
    .await;
    let rig = Rig::owned(rig).await;
    shop(&rig).await;
    rig.send("/api/projects", json!({ "name": "Shed", "set_up": false })).await;
    // An agent of another project, narrowed to open that project alone.
    rig.send("/api/agents", json!({ "name": "shedder", "adapter": "echo", "project": "shed" })).await;
    rig.send("/api/agents/shedder/narrow", json!({})).await;
    rig.send("/api/agents", json!({ "name": "scout", "adapter": "echo", "template": "helper" })).await;
    // What the box says of each as it is named, before anything is said.
    let offered = rig.read(&format!("/api/pages/{DOC}/agents")).await["agents"].clone();
    let of =
        |name: &str| offered.as_array().unwrap().iter().find(|one| one["name"] == name).cloned().unwrap();
    assert_eq!(of("scout")["asked"], true, "{offered}");
    assert_eq!(of("shedder")["asked"], false, "{offered}");
    assert!(of("shedder")["why"].as_str().unwrap().starts_with("it may not read this page"), "{offered}");
    rig.send(&format!("/api/pages/{DOC}/replies"), json!({ "body": "@shedder anything?" })).await;
    let replies = replies(&rig, 2).await;
    let note = replies.iter().find(|reply| reply["by"] != replies[0]["by"]).expect("the document says why");
    let said = note["body"].as_str().unwrap();
    assert!(said.starts_with("shedder was not asked:"), "{said}");
    assert_eq!(note["parent"], replies[0]["seq"], "under what named it");
    assert_eq!(rig.count_of("agent.turn.queued").await, 0);
}

/// What asks the agent on the document.
const ASKED: &str = "@helper what is missing here?";

/// A person names an agent in the document's discussion, which answers there.
#[derive(Clone)]
struct DocAsked;

impl Scenario for DocAsked {
    const ACTS: usize = 1;

    async fn stage(&self) -> Play {
        let (rig, at) = node_with_stand_ins("api-docasked-stops").await;
        rig.send("/api/agents", json!({ "name": "helper", "adapter": "critic", "template": "helper" })).await;
        shop(&rig).await;
        Play::on(rig, &at).await
    }

    /// Looking first, as a person does: what they said as the daemon went is there.
    async fn act(&self, _: usize, play: &mut Play) {
        let read = play.rig.read(&format!("/api/pages/{DOC}")).await;
        let there = read["replies"].as_array().into_iter().flatten().any(|reply| reply["body"] == ASKED);
        if !there {
            play.rig.send(&format!("/api/pages/{DOC}/replies"), json!({ "body": ASKED })).await;
        }
    }

    fn heard(&self, _: usize, _: &Play, event: &Event) -> bool {
        event.topic == "record.commented" && event.data["by"] == "agent:helper"
    }

    async fn came_to(&self, play: &Play) -> Came {
        let read = play.rig.read(&format!("/api/pages/{DOC}")).await;
        let replies = read["replies"].as_array().cloned().unwrap_or_default();
        let asked = replies.iter().find(|reply| reply["body"] == ASKED).map(|reply| reply["seq"].clone());
        // Who said what, and whether it answers what asked it.
        let said: Vec<Value> = replies
            .iter()
            .map(|reply| {
                let by = reply["by"].as_str().unwrap_or_default();
                let who = if by.starts_with("user:") { "a person" } else { by };
                let under = asked.is_some() && reply["parent"] == *asked.as_ref().unwrap();
                json!([who, reply["body"], under])
            })
            .collect();
        Came::default().with("said", json!(said))
    }
}

/// As the reply is said, as the agent's turn is queued, begun and ended,
/// as its answer is said, and as each line of the document's history is written.
fn in_the_asking(place: &Place) -> bool {
    matches!(place.topic.as_str(), "record.commented" | "collection.history")
        || place.topic.starts_with("agent.turn.")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_agent_named_on_a_document_answers_once_under_it_wherever_the_daemon_is_stopped_in_the_asking() {
    let found =
        simulate("an agent named on a document", DocAsked, Grain::asked_or(Grain::Where(in_the_asking)))
            .await;
    found.holds();
}
