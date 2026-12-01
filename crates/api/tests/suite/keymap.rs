//! The keys somebody bound to the client's commands themselves, kept with
//! their account (`people::keymap`), by the routes that read and change it.
//!
//! One journey in one factory, with its owner, a person, and keys of
//! theirs that hold less: a keymap kept, written one way, and there for
//! the same person signed in again, as in another browser; refused in a
//! sentence where it is not one; nobody else reading or hearing it, the
//! owner of the factory included; and Vim mode turned on beside it.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::kept::{Told, asked, key, person, reads_none, signed_in};

/// What `token` is handed of its keymap.
async fn keymap(rig: &Rig, token: &str) -> Value {
    let (status, kept) = rig.call(Method::GET, "/api/keymap", Some(token), None).await;
    assert_eq!(status, StatusCode::OK, "{kept}");
    kept
}

/// Keeps `body` as `token`'s keymap, which is to go well: the answer.
async fn keeps(rig: &Rig, token: &str, body: Value) -> Value {
    let (status, kept) = rig.call(Method::PUT, "/api/keymap", Some(token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{kept}");
    kept
}

#[tokio::test]
async fn the_keys_somebody_bound_are_theirs_wherever_they_sign_in_and_nobody_elses() {
    let owned = Rig::new().await;
    let rig = &owned;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let mira = person(rig, "Mira").await;
    let narrow = key(rig, &mira.token, &["channels"]).await;
    let reads = key(rig, &mira.token, &["themes:read"]).await;
    let (mut to_mira, mut to_owner) = (Told::of(rig, &mira.token).await, Told::of(rig, &rig.token).await);

    // 1: nothing is kept for anybody yet.
    assert_eq!(
        keymap(rig, &mira.token).await,
        json!({ "keymap": null, "vim": false, "nth": 0, "changed": null })
    );

    // 2: what is not a keymap is refused in a sentence, and nothing is kept.
    for (body, says) in [
        (json!({ "ctrl+k": "search.everything" }), "a list of sections"),
        (json!([{ "context": "nowhere", "bindings": {} }]), "is no context keys are bound in"),
        (json!([{ "bindings": { "ctrl+hyper+k": "search.everything" } }]), "is no keys to press"),
        (json!([{ "bindings": { "ctrl+k": "Search" } }]), "is no command"),
    ] {
        let (status, refused) = asked(rig, &mira.token, Method::PUT, "/api/keymap", Some(body.clone())).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{body}: {refused}");
        assert!(refused.contains(says), "{body}: {refused}");
    }
    assert_eq!(keymap(rig, &mira.token).await["keymap"], Value::Null);

    // 3: kept, written one way, it is hers, said to her alone and whole,
    // and there for her signed in again and for a key of hers that reads it.
    let asked_for = json!([
        { "context": "selection", "bindings": { "Ctrl+Alt+B": "format.bold", "ctrl+b": null } },
        { "context": "anywhere", "bindings": { "shift+ctrl+o": "palette.show" } },
    ]);
    let kept = keeps(rig, &mira.token, asked_for.clone()).await;
    let hers = json!([
        { "context": "anywhere", "bindings": { "ctrl+shift+o": "palette.show" } },
        { "context": "selection", "bindings": { "ctrl+alt+b": "format.bold", "ctrl+b": null } },
    ]);
    assert_eq!((&kept["keymap"], &kept["nth"]), (&hers, &json!(1)));
    to_mira.until("ctrl+shift+o").await;
    let elsewhere = signed_in(rig, "Mira").await;
    assert_eq!(keymap(rig, &elsewhere).await, kept);
    assert_eq!(keymap(rig, &reads).await, kept);
    assert_eq!(keeps(rig, &elsewhere, asked_for).await["nth"], 1, "the same again is no write");

    // 4: nobody else reads it, the owner of the factory included, and a
    // key that holds less is refused for the scope it lacks.
    assert_eq!(keymap(rig, &rig.token).await["keymap"], Value::Null);
    let (status, refused) = asked(rig, &narrow, Method::GET, "/api/keymap", None).await;
    assert!(status == StatusCode::FORBIDDEN && refused.contains("needs `themes:read`"), "{refused}");
    reads_none("by a key that holds nothing of it", &refused, &["ctrl+shift+o"]);
    let (status, refused) = asked(rig, &reads, Method::PUT, "/api/keymap", Some(hers)).await;
    assert!(status == StatusCode::FORBIDDEN && refused.contains("needs `themes:write`"), "{refused}");

    // 5: what the owner was told is theirs alone, and what Mira was told hers.
    keeps(rig, &rig.token, json!([{ "bindings": { "f2": "shortcuts.show" } }])).await;
    to_owner.until("shortcuts.show").await;
    keeps(rig, &mira.token, json!([{ "context": "board", "bindings": { "g g": "page.up" } }])).await;
    to_mira.until("page.up").await;
    reads_none("on what the owner is told", &to_owner.heard, &["ctrl+shift+o", "page.up"]);
    reads_none("on what Mira is told", &to_mira.heard, &["shortcuts.show"]);

    // 6: Vim mode, off until she turns it on, kept beside her keymap and
    // said to her alone; asked for without saying on or off, refused.
    let (status, refused) =
        asked(rig, &mira.token, Method::PUT, "/api/keymap/vim", Some(json!({ "vim": "yes" }))).await;
    assert!(status == StatusCode::BAD_REQUEST && refused.contains("Say whether Vim mode is on"), "{refused}");
    let (status, on) =
        rig.call(Method::PUT, "/api/keymap/vim", Some(&mira.token), Some(json!({ "vim": true }))).await;
    assert_eq!(status, StatusCode::OK, "{on}");
    assert_eq!(
        (&on["vim"], &on["keymap"]),
        (&json!(true), &json!([{ "context": "board", "bindings": { "g g": "page.up" } }]))
    );
    to_mira.until("\"vim\":true").await;
    assert_eq!(keymap(rig, &elsewhere).await["vim"], true, "on wherever she signs in");
    assert_eq!(keymap(rig, &rig.token).await["vim"], false, "and nobody else's");
    let (status, refused) =
        asked(rig, &reads, Method::PUT, "/api/keymap/vim", Some(json!({ "vim": false }))).await;
    assert!(status == StatusCode::FORBIDDEN && refused.contains("needs `themes:write`"), "{refused}");
}
