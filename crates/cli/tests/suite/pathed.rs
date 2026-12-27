//! `board path`: where a card has been and where it is expected to go,
//! written down from the terminal, with a field of how it is worked tried
//! over it and nothing changed.

use crate::Rig;

#[tokio::test]
async fn a_cards_path_is_said_from_the_terminal_with_each_step_under_the_one_it_follows() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "Shop"]).await.ok();
    rig.run(&["board", "add", "shop", "A", "till"]).await.ok();
    let said = rig.run(&["board", "path", "shop-1"]).await.ok();
    let lines: Vec<&str> = said.lines().collect();
    assert_eq!(lines[0], "shop-1 has been:", "{said}");
    assert!(lines[1].trim_start().starts_with("Backlog") && lines[1].contains("now · added by"), "{said}");
    let ahead: Vec<&str> =
        lines.iter().skip_while(|line| !line.ends_with("is expected to go:")).skip(1).copied().collect();
    assert_eq!(ahead[0], "  Backlog: waits for a person to move it on", "{said}");
    assert_eq!(ahead[1], "    a person moves it to Ready → Ready: waits its turn", "{said}");
    assert_eq!(ahead[2], "      when a worker is free → Doing: worked by a worker", "{said}");
    // The fleet that ships has nobody in its reviewer role: the card waits in review for a person.
    assert!(
        ahead.iter().any(|line| line.trim()
            == "once it is worked → Review: waits for a person: nobody is in the reviewer role"),
        "{said}"
    );
    assert!(ahead.last().unwrap().trim().ends_with("→ Done: finished"), "{said}");

    // Its own policy tried over it: still nobody to seat it, and nothing is changed.
    let tried = rig.run(&["board", "path", "shop-1", "seats=2", "asks_first=channel"]).await.ok();
    assert!(tried.contains("Doing: asks in the channel at once"), "{tried}");
    let review = rig.run(&["board", "review", "shop-1"]).await.ok();
    let seats = review.lines().find(|line| line.trim_start().starts_with("seats")).unwrap_or_default();
    assert!(seats.ends_with("the default"), "trying changes nothing: {review}");
    let refused = rig.run(&["board", "path", "shop-1", "title=Other"]).await.err;
    assert!(refused.contains("`title` is not tried over a card's path"), "{refused}");
    let refused = rig.run(&["board", "path", "shop-1", "seats"]).await.err;
    assert!(refused.contains("`seats` is no field to try"), "{refused}");
    let json = rig.run(&["board", "path", "shop-1", "--json"]).await.ok();
    let laid: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(laid["past"][0]["column"], "backlog");
    assert!(rig.run(&["help", "path"]).await.ok().contains("board path <card> [field=value]..."));
    assert!(rig.run(&["help"]).await.ok().contains("board path <card>"));
}

#[tokio::test]
async fn a_card_of_a_stopped_project_is_said_to_wait_for_that_with_who_stopped_it_and_since_when() {
    // A project kept in the factory's own journal is not stopped alone.
    if std::env::var("PROJECT_JOURNALS").is_ok_and(|apart| apart == "one") {
        return;
    }
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "Shop"]).await.ok();
    rig.run(&["board", "add", "shop", "A", "till"]).await.ok();
    rig.run(&["work", "stop", "shop", "--terminate"]).await.ok();
    let laid = rig.run(&["board", "path", "shop-1", "--json"]).await.ok();
    let laid: serde_json::Value = serde_json::from_str(&laid).unwrap();
    assert_eq!(laid["waits"]["for"], "stopped", "{laid}");
    let by = laid["waits"]["by_name"].as_str().unwrap();
    let since = kernel::flags::moment_of(laid["waits"]["since"].as_i64().unwrap());
    let (day, time) = since.split_once('T').unwrap();
    let said = rig.run(&["board", "path", "shop-1"]).await.ok();
    let line = format!(
        "  Backlog: waits: the project's work is stopped, by {by} since {day} {} UTC",
        time.get(..5).unwrap()
    );
    assert!(said.lines().any(|one| one == line), "{line}\n{said}");

    rig.run(&["work", "start", "shop"]).await.ok();
    let said = rig.run(&["board", "path", "shop-1"]).await.ok();
    assert!(said.contains("  Backlog: waits for a person to move it on"), "{said}");
}
