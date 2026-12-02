//! How somebody arranged the side panel for themselves, kept with their
//! account (`people::arranged`), by the routes that read and change it.
//!
//! One journey in one factory, with its owner, a person, and keys of
//! theirs that hold less: an arrangement kept and there for the same
//! person signed in again, as in another browser; refused in a sentence
//! where it is not one; what a browser kept before handed over first and
//! taken only where nothing was kept; nobody else reading or hearing it,
//! the owner of the factory included; and a copy of the factory keeping
//! what each had.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::kept::{Told, asked, key, person, reads_none, signed_in};
use crate::snapshots::{Shared, taken};

/// What `token` is handed of its arrangement.
async fn arranged(rig: &Rig, token: &str) -> Value {
    let (status, kept) = rig.call(Method::GET, "/api/arranged", Some(token), None).await;
    assert_eq!(status, StatusCode::OK, "{kept}");
    kept
}

/// Keeps `body` as `token`'s arrangement, which is to go well: the answer.
async fn keeps(rig: &Rig, token: &str, path: &str, body: Value) -> Value {
    let method = if path.ends_with("first") { Method::POST } else { Method::PUT };
    let (status, kept) = rig.call(method, path, Some(token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{kept}");
    kept
}

fn hers() -> Value {
    json!({ "groups": [{ "id": "g1", "name": "Quince", "channels": ["ch_greengage", "ch_medlar"] }],
            "pinned": ["ch_damson"], "things": ["/board/sloe"], "hidden": ["sloe/blueprints"] })
}

#[tokio::test]
async fn how_somebody_arranged_the_side_panel_is_theirs_wherever_they_sign_in_and_nobody_elses() {
    let shared = Shared::new();
    let registry = shared.registry();
    let rig = Rig::with("api-arranged", move |config, _| {
        config.profile = Some("prod".into());
        config.registry = Some(registry);
    })
    .await;
    let owned = Rig::owned(rig).await;
    let rig = &owned;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let mira = person(rig, "Mira").await;
    let narrow = key(rig, &mira.token, &["channels"]).await;
    let reads = key(rig, &mira.token, &["arranged:read"]).await;
    let (mut to_mira, mut to_owner) = (Told::of(rig, &mira.token).await, Told::of(rig, &rig.token).await);

    // 1: nothing is kept for anybody yet.
    assert_eq!(arranged(rig, &mira.token).await, json!({ "arrangement": null, "nth": 0, "changed": null }));

    // 2: what is not an arrangement is refused in a sentence, and nothing is kept.
    for (body, says) in [
        (json!({ "folds": {} }), "nothing an arrangement says"),
        (json!({ "groups": [{ "id": "g1", "name": "" }] }), "is called something"),
        (json!({ "pinned": ["ch_a", "ch_a"] }), "said twice"),
    ] {
        let (status, refused) =
            asked(rig, &mira.token, Method::PUT, "/api/arranged", Some(body.clone())).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{body}: {refused}");
        assert!(refused.contains(says), "{body}: {refused}");
    }
    assert_eq!(arranged(rig, &mira.token).await["arrangement"], Value::Null);

    // 3: kept, it is hers, said to her alone and whole (the lines she hid
    // from a project's tree with it), and there for her signed in again,
    // as in another browser, and for a key of hers that reads it.
    let kept = keeps(rig, &mira.token, "/api/arranged", hers()).await;
    assert_eq!((&kept["arrangement"], &kept["nth"]), (&hers(), &json!(1)));
    to_mira.until("ch_greengage").await;
    let elsewhere = signed_in(rig, "Mira").await;
    assert_eq!(arranged(rig, &elsewhere).await, kept);
    assert_eq!(arranged(rig, &reads).await, kept);
    // The same again is no write and nothing said.
    assert_eq!(keeps(rig, &elsewhere, "/api/arranged", hers()).await["nth"], 1);

    // 4: what a browser kept before is handed over first: taken only where
    // nothing is kept, and answered with what is kept either way.
    let before = json!({ "pinned": ["ch_bullace"] });
    assert_eq!(keeps(rig, &mira.token, "/api/arranged/first", before.clone()).await, kept);
    let owners = keeps(rig, &rig.token, "/api/arranged/first", before.clone()).await;
    assert_eq!((&owners["arrangement"]["pinned"], &owners["nth"]), (&json!(["ch_bullace"]), &json!(1)));

    // 5: nobody else reads it, the owner of the factory included, and a
    // key that holds less is refused for the scope it lacks.
    assert_eq!(arranged(rig, &rig.token).await, owners);
    let (status, refused) = asked(rig, &narrow, Method::GET, "/api/arranged", None).await;
    assert!(status == StatusCode::FORBIDDEN && refused.contains("needs `arranged:read`"), "{refused}");
    reads_none("by a key that holds nothing of it", &refused, &["Quince", "greengage"]);
    let (status, refused) = asked(rig, &reads, Method::PUT, "/api/arranged", Some(json!({}))).await;
    assert!(status == StatusCode::FORBIDDEN && refused.contains("needs `arranged:write`"), "{refused}");

    // 6: what the owner was told is theirs alone, and what Mira was told hers.
    keeps(rig, &rig.token, "/api/arranged", json!({ "pinned": ["ch_mirabelle"] })).await;
    to_owner.until("ch_mirabelle").await;
    let marker = json!({ "groups": [{ "id": "g1", "name": "Quince", "channels": ["ch_marker"] }] });
    keeps(rig, &mira.token, "/api/arranged", marker).await;
    to_mira.until("ch_marker").await;
    reads_none("on what the owner is told", &to_owner.heard, &["Quince", "greengage", "medlar"]);
    reads_none("on what Mira is told", &to_mira.heard, &["mirabelle", "bullace"]);

    // 7: a copy of the factory keeps what each had.
    let to = shared.snapshot("copy");
    taken(rig, &to).await;
    let copy = shared.copy("dev1", &to).await;
    let mira_there = signed_in(&copy, "Mira").await;
    assert_eq!(arranged(&copy, &mira_there).await, arranged(rig, &mira.token).await);
    assert_eq!(arranged(&copy, &copy.token).await, arranged(rig, &rig.token).await);
}

#[tokio::test]
async fn no_group_or_workspace_is_named_so_that_two_read_the_same_from_any_door() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Orchard" })).await;
    rig.send("/api/channels", json!({ "name": "orchard", "project": "orchard" })).await;
    // A group called after a project, whose channels the panel heads with that name, is refused in a sentence.
    let named = |name: &str| json!({ "groups": [{ "id": "g1", "name": name, "channels": ["ch_a"] }] });
    let (status, refused) =
        asked(&rig, &rig.token, Method::PUT, "/api/arranged", Some(named("orchard"))).await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    assert!(
        refused.contains("the channels of the project Orchard are listed under that name already"),
        "{refused}"
    );
    assert_eq!(arranged(&rig, &rig.token).await["nth"], 0, "nothing was kept");
    assert_eq!(keeps(&rig, &rig.token, "/api/arranged", named("Work")).await["nth"], 1);
    // A workspace called as another reads is refused the same way, as the command line and the client ask.
    let made = rig.send("/api/workspaces", json!({ "name": "Annex" })).await;
    let listed = rig.read("/api/workspaces").await;
    let other =
        listed["workspaces"].as_array().unwrap().iter().find(|one| one["id"] != made["id"]).unwrap().clone();
    let path = format!("/api/workspaces/{}", made["id"].as_str().unwrap());
    let body = json!({ "name": format!(" {} ", other["name"].as_str().unwrap().to_uppercase()) });
    let (status, refused) = asked(&rig, &rig.token, Method::PATCH, &path, Some(body)).await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    assert!(refused.contains("there is already a workspace called"), "{refused}");
}

/// An answer with when it was written, which is the moment it was asked, left out.
fn timeless(answer: &(StatusCode, String)) -> (StatusCode, String) {
    let mut said: Value = serde_json::from_str(&answer.1).unwrap();
    said["changed"] = Value::Null;
    (answer.0, said.to_string())
}

/// A name that only what is kept from somebody has is as free to them as
/// any: the same calls, by somebody in the private channel and by two
/// who are not, one of them before it was there.
#[tokio::test]
async fn a_name_only_what_is_kept_from_somebody_has_is_free_to_them_and_nothing_they_are_answered_says_otherwise()
 {
    let shared = Shared::new();
    let registry = shared.registry();
    let rig = Rig::with("api-unseen", move |config, _| {
        config.profile = Some("prod".into());
        config.registry = Some(registry);
    })
    .await;
    let owned = Rig::owned(rig).await;
    let rig = &owned;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let (mira, noor, ola) = (person(rig, "Mira").await, person(rig, "Noor").await, person(rig, "Ola").await);
    for name in ["Quince", "Medlar"] {
        rig.send("/api/projects", json!({ "name": name })).await;
    }
    let named = |name: &str| json!({ "groups": [{ "id": "g1", "name": name, "channels": [] }] });
    let reads =
        ["/api/channels", "/api/arranged", "/api/workspaces", "/api/projects", "/api/search?q=sorbus"];
    async fn every(rig: &Rig, token: &str, reads: &[&str]) -> Vec<(StatusCode, String)> {
        let mut answers = Vec::new();
        for path in reads {
            let (status, said) = asked(rig, token, Method::GET, path, None).await;
            // But for how far the search's index has come (`index`), which counts everything there is, whoever may read
            // it, and grows behind the request: that count is the search's, and is no part of what is held here.
            let mut said: Value = serde_json::from_str(&said).unwrap();
            if path.starts_with("/api/search") {
                said.as_object_mut().unwrap().remove("index");
            }
            answers.push((status, said.to_string()));
        }
        answers
    }

    // Before Quince has any channel, its name is free: to Mira, who is answered what is kept.
    let free = asked(rig, &mira.token, Method::PUT, "/api/arranged", Some(named("quince"))).await;
    assert_eq!(free.0, StatusCode::OK, "{}", free.1);
    let before = every(rig, &mira.token, &reads).await;
    let mut to_mira = Told::of(rig, &mira.token).await;

    // Then it has one, kept to Noor and whoever makes it.
    let body = json!({ "name": "Sorbus", "project": "quince", "kept": true, "members": [noor.actor] });
    let made = rig.send("/api/channels", body).await;
    assert_eq!(made["kept"], true, "{made}");

    // Nothing Mira reads is another, to the letter, and nothing was said to her of it.
    assert_eq!(every(rig, &mira.token, &reads).await, before);
    // To Ola, who comes to it after, the name is as free as it was to Mira before: the same answer, the same kept.
    let after = asked(rig, &ola.token, Method::PUT, "/api/arranged", Some(named("quince"))).await;
    assert_eq!(timeless(&after), timeless(&free));
    // And is answered as the name of a project with no channel at all is, kept first or after.
    let empty = asked(rig, &ola.token, Method::PUT, "/api/arranged", Some(named("medlar"))).await;
    let again = asked(rig, &ola.token, Method::PUT, "/api/arranged", Some(named("quince"))).await;
    let as_medlar = |answer: &(StatusCode, String)| {
        let mut said: Value = serde_json::from_str(&answer.1).unwrap();
        (said["changed"], said["nth"]) = (Value::Null, Value::Null);
        (answer.0, said.to_string().replace("quince", "medlar"))
    };
    assert_eq!(as_medlar(&again), as_medlar(&empty));

    // Noor, who is in it, is refused the name and told which has it; and is free to call one what nobody listed has.
    let refused = asked(rig, &noor.token, Method::PUT, "/api/arranged", Some(named("quince"))).await;
    assert_eq!(refused.0, StatusCode::CONFLICT, "{}", refused.1);
    assert!(refused.1.contains("the channels of the project Quince are listed under that name already"));
    keeps(rig, &noor.token, "/api/arranged", named("Medlar")).await;

    // A workspace called by the private channel's name, or the group's, is as free as any.
    let space = rig.send("/api/workspaces", json!({ "name": "Sorbus" })).await;
    assert_eq!(space["name"], "Sorbus", "{space}");

    // Everything said to Mira until now: nothing of it, its id or its name.
    keeps(rig, &mira.token, "/api/arranged", json!({ "pinned": ["ch_marker"] })).await;
    to_mira.until("ch_marker").await;
    let id = made["id"].as_str().unwrap();
    reads_none("on what Mira is told", &to_mira.heard, &[id]);
}
