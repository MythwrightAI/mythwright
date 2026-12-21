//! Grants from the terminal (decision 0029): given to an agent in a channel,
//! listed by its giver and by the agent, shown, and withdrawn; refused to
//! the agent itself.

use crate::Rig;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_grant_is_given_listed_shown_and_withdrawn_from_the_terminal_and_never_given_by_an_agent() {
    let rig = Rig::signed_in().await;
    rig.run(&["channel", "create", "orchard"]).await.ok();
    for name in ["helper", "reviewer"] {
        let body = format!(r#"{{"name": "{name}"}}"#);
        rig.run(&["api", "POST", "/api/channels/orchard/agents", "--body", &body]).await.ok();
    }
    let given = rig
        .run(&[
            "grant",
            "give",
            "helper",
            "--channel",
            "#orchard",
            "--to",
            "@reviewer",
            "--days",
            "3",
            "--why",
            "ask it",
        ])
        .await
        .ok();
    assert!(
        given.starts_with("gave helper leave to post to @reviewer in #orchard, for you, until "),
        "{given}"
    );
    let id = given.split("grant ").nth(1).unwrap().split_whitespace().next().unwrap().to_string();
    assert!(id.starts_with("grt_"), "{given}");

    let listed = rig.run(&["grant", "list"]).await.ok();
    assert!(listed.starts_with(&format!("{id}  helper to @reviewer in #orchard, for ")), "{listed}");
    assert!(listed.trim_end().ends_with("0 uses"), "{listed}");
    let helper = std::fs::read_to_string(rig.dir.join("data/slots/helper/token")).unwrap();
    let theirs = rig.run(&["grant", "list", "--token", helper.trim()]).await.ok();
    assert!(theirs.starts_with(&id), "the agent lists the grant given to it: {theirs}");
    let refused = rig
        .run(&[
            "grant",
            "give",
            "reviewer",
            "--channel",
            "orchard",
            "--to",
            "helper",
            "--token",
            helper.trim(),
        ])
        .await;
    assert!(refused.code != 0 && refused.err.contains("never by an agent"), "{}", refused.err);

    let shown = rig.run(&["grant", "show", &id]).await.ok();
    assert!(shown.contains("why: ask it"), "{shown}");
    let withdrawn = rig.run(&["grant", "withdraw", &id]).await.ok();
    assert_eq!(withdrawn.trim_end(), format!("{id}: withdrawn"));
    assert!(rig.run(&["grant", "list", "--agent", "helper"]).await.ok().contains("withdrawn"));
    let told = rig.run(&["help", "grant"]).await.ok();
    assert!(told.contains("grant give <agent> --channel C --to <member>"), "{told}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_agent_posts_under_a_grant_from_the_terminal_and_read_says_whom_it_was_for() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "Shop"]).await.ok();
    rig.run(&["channel", "create", "orchard", "--project", "shop"]).await.ok();
    for name in ["helper", "reviewer"] {
        let body = format!(
            r#"{{"name": "{name}", "project": "shop", "channel": "orchard", "scopes": ["channels", "projects:read"]}}"#
        );
        rig.run(&["api", "POST", "/api/agents", "--body", &body]).await.ok();
    }
    let given = rig
        .run(&["grant", "give", "helper", "--channel", "orchard", "--to", "reviewer", "--json"])
        .await
        .ok();
    let id = serde_json::from_str::<serde_json::Value>(&given).unwrap()["id"].as_str().unwrap().to_string();
    let helper = std::fs::read_to_string(rig.dir.join("data/slots/helper/token")).unwrap();
    let token = helper.trim();
    let posted = rig
        .run(&["post", "orchard", "@reviewer", "a", "look,", "please", "--grant", &id, "--token", token])
        .await;
    assert_eq!(posted.code, 0, "{}", posted.err);
    let refused =
        rig.run(&["post", "orchard", "@reviewer", "and", "@helper", "--grant", &id, "--token", token]).await;
    assert!(
        refused.code != 0 && refused.err.contains("addresses @reviewer and nobody else"),
        "{}",
        refused.err
    );
    let read = rig.run(&["read", "orchard"]).await.ok();
    assert!(read.contains("[Ada (through helper)] @reviewer a look, please"), "{read}");
    let shown = rig.run(&["grant", "show", &id]).await.ok();
    assert!(
        shown.contains(" made msg_") && shown.contains(" refused: a message under this grant"),
        "{shown}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_grant_given_from_the_terminal_ends_when_its_card_reaches_a_value() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "Shop"]).await.ok();
    rig.run(&["board", "add", "shop", "Mugs", "--body", "What it is for."]).await.ok();
    rig.run(&["channel", "create", "orchard", "--project", "shop"]).await.ok();
    for name in ["helper", "reviewer"] {
        let body = format!(r#"{{"name": "{name}", "project": "shop", "channel": "orchard"}}"#);
        rig.run(&["api", "POST", "/api/agents", "--body", &body]).await.ok();
    }
    let wrong = rig
        .run(&[
            "grant",
            "give",
            "helper",
            "--channel",
            "orchard",
            "--to",
            "reviewer",
            "--ends-when",
            "shop-1",
        ])
        .await;
    assert!(wrong.code != 0 && wrong.err.contains("`shop-12:status=done`"), "{}", wrong.err);
    let given = rig
        .run(&[
            "grant",
            "give",
            "helper",
            "--channel",
            "orchard",
            "--to",
            "reviewer",
            "--ends-when",
            "shop-1:status=done",
            "--json",
        ])
        .await
        .ok();
    let given: serde_json::Value = serde_json::from_str(&given).unwrap();
    assert_eq!(
        given["ends_when"],
        serde_json::json!({ "record": "shop-1", "field": "status", "value": "done" })
    );
    rig.run(&["board", "move", "shop-1", "done"]).await.ok();
    let id = given["id"].as_str().unwrap();
    let shown = rig.run(&["grant", "show", id]).await.ok();
    assert!(shown.contains("ended: its condition"), "{shown}");
}
