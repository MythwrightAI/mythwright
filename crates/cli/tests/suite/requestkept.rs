//! `api save` and `api change`: a request of the API saved in a project and changed from the terminal, as the
//! client's API page saves one from Try, then sent by `api run` with its checks; the daemon's sentence where it
//! refuses what one says.

use crate::Rig;

#[tokio::test]
async fn a_request_is_saved_changed_and_sent_with_its_checks_from_the_terminal() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "shop"]).await.ok();
    let card = rig.run(&["board", "add", "shop", "Pack an order", "--json"]).await.ok();
    let card: serde_json::Value = serde_json::from_str(&card).unwrap();
    let path = format!("/api/records/{}", card["id"].as_str().unwrap());

    let saved = rig
        .run(&[
            "api",
            "save",
            "shop",
            "GET",
            &path,
            "--title",
            "The card",
            "--folder",
            "Cards",
            "--check",
            "status is 200",
            "--check",
            "$.data.title equals \"Pack an order\"",
        ])
        .await
        .ok();
    assert!(saved.starts_with("saved shop-requests-1: GET ") && saved.contains("(The card)"), "{saved}");
    let listed = rig.run(&["api", "requests", "shop"]).await.ok();
    assert!(listed.contains("Cards\n  shop-requests-1  GET /api/records/"), "{listed}");
    let sent = rig.run(&["api", "run", "shop", "the card"]).await.ok();
    assert!(sent.starts_with("200 OK"), "{sent}");

    // Changed one thing, the rest kept: its title, and a check it now fails.
    let changed = rig.run(&["api", "change", "shop", "the card", "--title", "Our card"]).await.ok();
    assert!(changed.contains("(Our card)") && changed.contains(&path), "{changed}");
    rig.run(&["api", "change", "shop", "shop-requests-1", "--check", "status is 404"]).await.ok();
    let failed = rig.run(&["api", "run", "shop", "our card"]).await;
    assert!(failed.code != 0, "a failed check fails the run: {}", failed.out);

    // What a saved request may say is the daemon's to check.
    let wrong = rig.run(&["api", "save", "shop", "FETCH", "/api/meta"]).await;
    assert!(wrong.code != 0 && !wrong.err.is_empty(), "{}", wrong.out);
    let nothing = rig.run(&["api", "change", "shop", "shop-requests-1"]).await;
    assert!(nothing.code != 0 && nothing.err.contains("say what changes"), "{}", nothing.err);
}
