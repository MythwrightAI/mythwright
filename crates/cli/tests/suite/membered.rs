//! Who opens which project, from the terminal (decision 0012): an
//! invitation that lets its person into one workspace and one project, and
//! `member` naming them on another, putting them in a workspace and closing
//! a project to it, each followed by what that person opens; `member` kept
//! to whoever manages the factory; and an agent narrowed to its own project.

use serde_json::{Value, json};

use crate::{Rig, run_in, scratch};

fn ids(answer: &str) -> Vec<String> {
    let read: Value = serde_json::from_str(answer).unwrap_or_else(|err| panic!("{err}: {answer}"));
    let mut ids: Vec<String> = read["projects"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["id"].as_str().unwrap().to_string())
        .collect();
    ids.sort();
    ids
}

#[tokio::test]
async fn a_person_let_in_to_one_project_opens_it_alone_until_member_says_more() {
    let rig = Rig::signed_in().await;
    rig.run(&["workspace", "create", "Front"]).await.ok();
    for (project, place) in [("shop", None), ("depot", Some("front")), ("books", Some("front"))] {
        let mut asked = vec!["project", "create", project, "--bare"];
        asked.extend(place.map(|place| ["--workspace", place]).into_iter().flatten());
        rig.run(&asked).await.ok();
    }
    let spaces: Value =
        serde_json::from_str(&rig.run(&["api", "GET", "/api/workspaces"]).await.ok()).unwrap();
    let usual = spaces["workspaces"]
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["projects"].as_array().unwrap().iter().any(|project| project == "shop"))
        .map(|one| one["id"].as_str().unwrap().to_string())
        .unwrap();

    // Let in to Front, named on depot alone.
    let invited =
        rig.run(&["invite", "nell@example.com", "--workspace", "front", "--project", "depot"]).await.ok();
    let code = invited.lines().next().unwrap().trim_start_matches("invitation code: ").to_string();
    let home = scratch("nell-membered");
    let nell = async |args: &[&str]| run_in(&home, &rig.url, &[], args).await;
    let registered =
        ["register", "--email", "nell@example.com", "--name", "Nell", "--password", "correct horse"];
    nell(&[&registered[..], &["--invite", &code]].concat()).await.ok();
    let opens = async || ids(&nell(&["api", "GET", "/api/projects"]).await.ok());
    assert_eq!(opens().await, ["depot"]);

    // Named on books, by her email.
    let named = rig.run(&["member", "name", "books", "nell@example.com"]).await.ok();
    assert!(named.contains("named on books"), "{named}");
    assert_eq!(opens().await, ["books", "depot"]);

    // A member of the usual workspace, every project open to it.
    let put = rig.run(&["member", "put", &usual, "nell@example.com"]).await.ok();
    assert!(put.contains(&format!("is in {usual}, whole")), "{put}");
    assert_eq!(opens().await, ["books", "depot", "shop"]);

    // Shop closed to its workspace: only who is named on it opens it.
    let closed = rig.run(&["member", "close", "shop"]).await.ok();
    assert!(closed.contains("closed to its workspace"), "{closed}");
    assert_eq!(opens().await, ["books", "depot"]);
    let listed = rig.run(&["member", "list"]).await.ok();
    assert!(
        listed.contains("workspace front:") && listed.contains("closed to their workspace: shop"),
        "{listed}"
    );

    // Named members only in Front, and taken off books: depot alone again.
    rig.run(&["member", "put", "front", "nell@example.com", "--named"]).await.ok();
    rig.run(&["member", "unname", "books", "nell@example.com"]).await.ok();
    rig.run(&["member", "take", &usual, "nell@example.com"]).await.ok();
    assert_eq!(opens().await, ["depot"]);

    // Who opens what is the manager's to say, and nobody else's.
    let refused = nell(&["member", "name", "books", "nell@example.com"]).await;
    assert_ne!(refused.code, 0, "{}", refused.out);
    assert_eq!(opens().await, ["depot"]);

    // An agent narrowed to its own project, said so.
    rig.run(&["agent", "add", "stocker", "--project", "shop"]).await.ok();
    let narrowed = rig.run(&["agent", "narrow", "stocker"]).await.ok();
    assert!(narrowed.contains("stocker opens shop alone now"), "{narrowed}");
    // Projects or a reach with no workspace are refused, and nothing is made.
    for asked in [&["invite", "--project", "depot"][..], &["invite", "--reach", "named"]] {
        let refused = rig.run(asked).await;
        assert!(
            refused.code != 0 && refused.err.contains("says the workspace they are of"),
            "{}",
            refused.err
        );
    }
    let unknown = rig.run(&["member", "nonesuch"]).await;
    assert!(unknown.code != 0 && unknown.err.contains("help member"), "{}", unknown.err);
}

#[tokio::test]
async fn events_says_nothing_of_a_workspaces_channel_to_somebody_outside_it_and_all_of_it_to_its_members() {
    let rig = Rig::signed_in().await;
    for made in [
        &["workspace", "create", "Front"][..],
        &["workspace", "create", "Back"],
        &["project", "create", "depot", "--bare", "--workspace", "front"],
    ] {
        rig.run(made).await.ok();
    }
    // Nell is let in to the one, and Bo to the other.
    let mut homes = Vec::new();
    for (name, workspace) in [("nell", "front"), ("bo", "back")] {
        let email = format!("{name}@example.com");
        let invited = rig.run(&["invite", &email, "--workspace", workspace]).await.ok();
        let code = invited.lines().next().unwrap().trim_start_matches("invitation code: ").to_string();
        let home = scratch(&format!("{name}-told"));
        let asked =
            ["register", "--email", &email, "--name", name, "--password", "correct horse", "--invite", &code];
        run_in(&home, &rig.url, &[], &asked).await.ok();
        homes.push(home);
    }
    let made = json!({ "name": "backroom", "workspace": "back" }).to_string();
    rig.run(&["api", "POST", "/api/channels", "--body", &made]).await.ok();
    rig.run(&["post", "backroom", "the medlar ledger"]).await.ok();
    for (home, hears) in [(&homes[0], false), (&homes[1], true)] {
        let told = run_in(home, &rig.url, &[], &["events", "--limit", "500"]).await.ok();
        assert!(
            told.contains("client.") || told.contains("system.started"),
            "what is the factory's is told: {told}"
        );
        let whole = run_in(home, &rig.url, &[], &["--json", "events", "--limit", "500"]).await.ok();
        for word in ["backroom", "medlar"] {
            assert_eq!(whole.contains(word), hears, "`{word}`: {whole}");
        }
        assert_eq!(told.contains("channel.message"), hears, "{told}");
    }
}

#[tokio::test]
async fn adding_somebody_to_a_channel_they_cannot_open_yet_says_so_in_the_terminal() {
    let rig = Rig::signed_in().await;
    rig.run(&["workspace", "create", "Front"]).await.ok();
    for project in ["shop", "depot"] {
        rig.run(&["project", "create", project, "--bare", "--workspace", "front"]).await.ok();
    }
    let invited =
        rig.run(&["invite", "nell@example.com", "--workspace", "front", "--project", "depot"]).await.ok();
    let code = invited.lines().next().unwrap().trim_start_matches("invitation code: ").to_string();
    let home = scratch("nell-unopened");
    let nell = async |args: &[&str]| run_in(&home, &rig.url, &[], args).await;
    let registered =
        ["register", "--email", "nell@example.com", "--name", "Nell", "--password", "correct horse"];
    nell(&[&registered[..], &["--invite", &code]].concat()).await.ok();
    for (channel, project, opened) in [("counter", "shop", false), ("yard", "depot", true)] {
        rig.run(&["channel", "create", channel, "--project", project]).await.ok();
        let added = rig.run(&["channel", "add", channel, "Nell"]).await.ok();
        assert!(added.contains(&format!(" is in #{channel}")), "{added}");
        assert_eq!(!added.contains(&format!("Nell cannot open #{channel} yet")), opened, "{added}");
        assert_eq!(nell(&["inbox"]).await.ok().contains(&format!("#{channel}")), opened);
    }
}

#[tokio::test]
async fn an_event_said_of_no_project_says_in_the_terminal_that_few_are_told_of_it() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "shop", "--bare"]).await.ok();
    let of_none = rig.run(&["emit", "shop.paid", "order=o-17"]).await.ok();
    assert!(of_none.starts_with("said shop.paid (") && of_none.contains("it names no project"), "{of_none}");
    let of_shop = rig.run(&["emit", "shop.paid", "project=shop", "order=o-17"]).await.ok();
    assert!(of_shop.starts_with("said shop.paid (") && !of_shop.contains("names no project"), "{of_shop}");
}
