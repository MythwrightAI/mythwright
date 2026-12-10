//! A private note on a member (`people::noted`): kept by its writer, a
//! person or an agent, and read by nobody else by any way there is (the
//! member, another person, whoever manages the factory, an agent), not even
//! as a note that is there; two writers' notes on one member are two; it
//! is kept across a restart, and goes with an agent taken away.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::kept::{Told, key, person};

/// What `token` is answered, which is to go well.
async fn asks(rig: &Rig, token: &str, method: Method, path: &str, body: Option<Value>) -> Value {
    let (status, answer) = rig.call(method.clone(), path, Some(token), body).await;
    assert_eq!(status, StatusCode::OK, "{method} {path}: {answer}");
    answer
}

/// What `token` keeps on `member`, as the route answers it.
async fn note(rig: &Rig, token: &str, member: &str) -> Value {
    asks(rig, token, Method::GET, &format!("/api/notes/{member}"), None).await
}

/// Keeps `words` as `token`'s note on `member`.
async fn keep(rig: &Rig, token: &str, member: &str, words: &str) -> Value {
    asks(rig, token, Method::PUT, &format!("/api/notes/{member}"), Some(json!({ "note": words }))).await
}

/// An agent that joined the factory holding `scopes`: its token.
async fn agent(rig: &Rig, name: &str, scopes: &[&str]) -> String {
    let invited = rig.send("/api/agent/invite", json!({ "name": name, "scopes": scopes })).await;
    let body = json!({ "invitation": invited["invitation"] });
    let (status, joined) = rig.call(Method::POST, "/api/agent/join", None, Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{joined}");
    joined["token"].as_str().unwrap().to_string()
}

/// A factory people are invited to.
async fn factory() -> Rig {
    let rig = Rig::new().await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    rig
}

/// What somebody who keeps no note on `member` is answered: nothing, and nothing to say one was ever kept.
fn none(member: &str) -> Value {
    json!({ "member": member, "note": null, "nth": 0, "changed": null })
}

#[tokio::test]
async fn a_private_note_is_kept_changed_and_cleared_by_its_writer_and_said_without_its_words() {
    let rig = factory().await;
    let (mira, theo) = (person(&rig, "Mira").await, person(&rig, "Theo").await);
    let at = theo.actor.as_str();
    assert_eq!(note(&rig, &mira.token, at).await, none(at));

    let kept = keep(&rig, &mira.token, at, "Prefers mornings.\nAsk about the greengage order.").await;
    assert_eq!(
        (&kept["note"], &kept["nth"]),
        (&json!("Prefers mornings.\nAsk about the greengage order."), &json!(1))
    );
    assert_eq!(note(&rig, &mira.token, at).await, kept);
    // Found by the handle as by the actor, and listed with the rest of hers.
    assert_eq!(note(&rig, &mira.token, "theo").await["note"], kept["note"]);
    let all = asks(&rig, &mira.token, Method::GET, "/api/notes", None).await;
    assert_eq!(all["notes"], json!([kept]));

    // What says it was kept is hers alone to hear, and carries no word of it.
    let said = rig.event("note.kept", |event| event.data["kept"] == true).await;
    assert_eq!(said.source.takes.as_deref(), Some(kernel::principal::own(&mira.actor).as_str()));
    assert_eq!(said.data, json!({ "owner": mira.actor, "member": at, "kept": true, "nth": 1 }));

    // Changed, it is the new words; the same words again are no write.
    let changed = keep(&rig, &mira.token, at, "Prefers afternoons.").await;
    assert_eq!((&changed["note"], &changed["nth"]), (&json!("Prefers afternoons."), &json!(2)));
    assert_eq!(keep(&rig, &mira.token, at, "Prefers afternoons.").await["nth"], 2);

    // Too long, or not text, it is refused and what was kept stays. The help of `note` and the client's field say the
    // same length.
    assert_eq!(people::noted::LONGEST, 4000);
    for refused in ["x".repeat(people::noted::LONGEST + 1), "a\u{7}bell".to_string()] {
        let body = Some(json!({ "note": refused }));
        let (status, answer) =
            rig.call(Method::PUT, &format!("/api/notes/{at}"), Some(&mira.token), body).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{answer}");
    }
    assert_eq!(note(&rig, &mira.token, at).await["note"], "Prefers afternoons.");

    // Cleared, it is gone: deleted, and nothing of it put in the Trash.
    let cleared = asks(&rig, &mira.token, Method::DELETE, &format!("/api/notes/{at}"), None).await;
    assert_eq!((&cleared["note"], &cleared["cleared"]), (&Value::Null, &json!(true)));
    assert_eq!(note(&rig, &mira.token, at).await, none(at));
    let again = asks(&rig, &mira.token, Method::DELETE, &format!("/api/notes/{at}"), None).await;
    assert_eq!(again["cleared"], false);
    let trash = asks(&rig, &rig.token, Method::GET, "/api/trash", None).await;
    assert!(!trash.to_string().contains("afternoons"), "{trash}");
    // Emptied as it is typed, it is cleared the same way.
    keep(&rig, &mira.token, at, "Back again").await;
    assert_eq!(keep(&rig, &mira.token, at, "  \n").await, none(at));
    assert_eq!(note(&rig, &mira.token, at).await, none(at));
    // A note is on a person or an agent, and on nothing else.
    let body = Some(json!({ "note": "a channel?" }));
    let (status, _) = rig.call(Method::PUT, "/api/notes/channel:shop", Some(&mira.token), body).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn nobody_but_its_writer_reads_a_private_note_not_the_member_an_admin_another_person_or_an_agent() {
    let rig = factory().await;
    let (mira, theo, iris) =
        (person(&rig, "Mira").await, person(&rig, "Theo").await, person(&rig, "Iris").await);
    let scout = agent(&rig, "scout", &["channels", "agents:read", "notes"]).await;
    let mut told: Vec<Told> = Vec::new();
    for token in [&theo.token, &rig.token, &iris.token, &scout] {
        told.push(Told::of(&rig, token).await);
    }
    let at = theo.actor.as_str();
    keep(&rig, &mira.token, at, "damson jam").await;
    keep(&rig, &mira.token, "agent:scout", "quiet in the mornings").await;

    // The member, the factory's owner (who holds everything), another person and an agent each read nothing:
    // answered as one who keeps none, so not even that a note is there.
    for token in [&theo.token, &rig.token, &iris.token, &scout] {
        for member in [at, "agent:scout"] {
            assert_eq!(note(&rig, token, member).await, none(member));
        }
        let all = asks(&rig, token, Method::GET, "/api/notes", None).await;
        assert_eq!(all["notes"], json!([]), "{token}");
    }
    // Nor are they told of it: each hears a note of their own, and nothing of hers before it.
    for (token, mut stream) in [&theo.token, &rig.token, &iris.token, &scout].into_iter().zip(told) {
        let mark = format!("mark-{}", &token[..6]);
        keep(&rig, token, &mira.actor, &mark).await;
        stream.until("note.kept").await;
        assert!(!stream.heard.contains(&format!("\"owner\":\"{}\"", mira.actor)), "{}", stream.heard);
        assert!(!stream.heard.contains("damson") && !stream.heard.contains("mark-"), "{}", stream.heard);
    }
    // She reads hers still, and none of theirs on her.
    assert_eq!(note(&rig, &mira.token, at).await["note"], "damson jam");
    assert_eq!(note(&rig, &mira.token, &mira.actor).await, none(&mira.actor));

    // What does not hold the scope is refused: an agent as usual, and a key of hers without it.
    let usual = agent(&rig, "walls", kernel::principal::AGENT_SCOPES).await;
    let narrow = key(&rig, &mira.token, &["channels:read"]).await;
    for token in [&usual, &narrow] {
        let (status, answer) = rig.call(Method::GET, &format!("/api/notes/{at}"), Some(token), None).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{answer}");
        assert!(!answer.to_string().contains("damson"));
    }
}

#[tokio::test]
async fn two_writers_notes_on_the_same_member_are_each_their_own_and_go_with_an_agent_taken_away() {
    let rig = factory().await;
    let (mira, theo, iris) =
        (person(&rig, "Mira").await, person(&rig, "Theo").await, person(&rig, "Iris").await);
    let scout = agent(&rig, "scout", &["channels", "notes"]).await;
    let at = theo.actor.as_str();
    keep(&rig, &mira.token, at, "Mira's word").await;
    keep(&rig, &iris.token, at, "Iris's word").await;
    keep(&rig, &scout, at, "the agent's word").await;
    assert_eq!(note(&rig, &mira.token, at).await["note"], "Mira's word");
    assert_eq!(note(&rig, &iris.token, at).await["note"], "Iris's word");
    assert_eq!(note(&rig, &scout, at).await["note"], "the agent's word");

    // One cleared leaves the others as they were.
    asks(&rig, &mira.token, Method::DELETE, &format!("/api/notes/{at}"), None).await;
    assert_eq!(note(&rig, &mira.token, at).await, none(at));
    assert_eq!(note(&rig, &iris.token, at).await["note"], "Iris's word");
    assert_eq!(note(&rig, &scout, at).await["note"], "the agent's word");

    // An agent taken away takes its notes and those on it: a later agent of the name is heir to neither.
    keep(&rig, &iris.token, "scout", "on the agent").await;
    asks(&rig, &rig.token, Method::POST, "/api/agents/scout/remove", None).await;
    assert_eq!(note(&rig, &iris.token, "agent:scout").await, none("agent:scout"));
    let later = agent(&rig, "scout", &["notes"]).await;
    assert_eq!(note(&rig, &later, at).await, none(at));
    assert_eq!(note(&rig, &iris.token, at).await["note"], "Iris's word");
}

#[tokio::test]
async fn a_private_note_is_kept_across_a_restart() {
    let mut rig = factory().await;
    let (mira, theo) = (person(&rig, "Mira").await, person(&rig, "Theo").await);
    let kept = keep(&rig, &mira.token, &theo.actor, "Still here after the start.").await;
    rig.restart().await;
    assert_eq!(note(&rig, &mira.token, &theo.actor).await, kept);
    assert_eq!(note(&rig, &theo.token, &theo.actor).await, none(&theo.actor));
}
