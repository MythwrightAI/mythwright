//! `record`: the records of a collection a behaviour declared, from the terminal.

use crate::Rig;

/// Sprints, and a board whose cards may each be in one.
pub(super) const PLAN: &str = r#"blueprint: plan
permissions: [projects, board]
steps:
  sprints:
    do: collection.ensure
    with:
      name: sprints
      fields:
        title: { type: text, required: true }
        size: { type: number }
        open: { type: flag }
        goals: { type: list }
        code: { type: text }
      history:
        record.commented: "{actor} said: {body}"
        record.*: ""
  board:
    do: collection.ensure
    with:
      name: board
      fields:
        title: { type: text, required: true }
        body: { type: text }
        status: { type: choice, of: [todo, done], required: true }
        labels: { type: list }
        sprint: { type: record, of: sprints }
      views:
        board: { kind: board, by: status }
"#;

#[tokio::test]
async fn records_are_listed_added_shown_changed_and_taken_away_from_the_terminal() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    let file = rig.dir.join("plan.bp");
    std::fs::write(&file, PLAN).unwrap();
    let made = rig.run(&["apply", file.to_str().unwrap(), "--project", "shop"]).await.ok();
    assert!(made.contains(" ok in "), "{made}");

    assert_eq!(
        rig.run(&["record", "list", "shop", "sprints"]).await.ok().trim(),
        "`sprints` has no records yet"
    );
    // Each value is made what its field keeps: a number, a flag, a list; and `42` in words stays words.
    let added = rig
        .run(&[
            "record",
            "add",
            "shop",
            "sprints",
            "title=November",
            "size=5",
            "open=true",
            "goals=ship, rest",
            "code=42",
        ])
        .await
        .ok();
    assert_eq!(added.trim(), "added shop-sprints-1 to sprints");
    rig.run(&["record", "add", "shop", "sprints", "title=December"]).await.ok();
    let listed = rig.run(&["record", "list", "shop", "sprints"]).await.ok();
    assert_eq!(
        listed.trim(),
        "shop-sprints-1  code 42  goals ship, rest  open true  size 5  title November\nshop-sprints-2  title December"
    );
    let json = rig.run(&["record", "show", "shop-sprints-1", "--json"]).await.ok();
    let read: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(
        read["data"],
        serde_json::json!({ "title": "November", "size": 5, "open": true, "goals": ["ship", "rest"], "code": "42" })
    );

    let changed = rig.run(&["record", "set", "shop-sprints-1", "size=8", "code=", "open=false"]).await.ok();
    assert_eq!(changed.trim(), "changed shop-sprints-1");
    let shown = rig.run(&["record", "show", "shop-sprints-1"]).await.ok();
    let (held, stamped) = shown.trim().split_once("\n  created: ").unwrap_or((shown.trim(), ""));
    assert_eq!(
        held,
        "shop-sprints-1  of sprints\n  goals: ship, rest\n  open: false\n  size: 8\n  title: November"
    );
    // When it was made and last edited, and by whom, which nobody writes, after what it holds.
    let (made, edited) = stamped.split_once("\n  last edited: ").unwrap_or_default();
    assert!(made.contains("Z by user:") && edited.contains("Z by user:"), "{shown}");

    // What is not so is said in the daemon's words, and nothing is changed.
    let wrong = rig.run(&["record", "set", "shop-sprints-1", "size=big"]).await;
    assert!(wrong.code != 0 && wrong.err.contains("`size` must be a number"), "{}", wrong.err);
    let stray = rig.run(&["record", "add", "shop", "sprints", "title=January", "goal=ship"]).await;
    assert!(stray.err.contains("`goal` is not a field of `sprints`"), "{}", stray.err);
    let bare = rig.run(&["record", "add", "shop", "sprints", "January"]).await;
    assert!(bare.err.contains("`January` should be `field=value`, as in `title=November`"), "{}", bare.err);
    let none = rig.run(&["record", "add", "shop", "sprints"]).await;
    assert!(none.err.contains("missing what it holds"), "{}", none.err);
    let card = rig.run(&["record", "add", "shop", "board", "title=Till", "status=todo"]).await;
    assert!(card.err.contains("Use `board.add`, `board.update` and `board.move`"), "{}", card.err);
    let unknown = rig.run(&["record", "rename", "shop-sprints-1"]).await;
    assert!(
        unknown.err.contains(
            "try list, add, show, named, set, batch, comment, attach, attachments, detach, title, kept, press, views, filter, share, unshare, draft or remove"
        ),
        "{}",
        unknown.err
    );
    assert!(rig.run(&["record"]).await.err.contains("record list <project> <collection>"));

    // Something is said on a sprint, and is kept in its history, which is
    // read as a card's is.
    let mut written =
        rig.node.as_ref().unwrap().app.journal.follow_every(Default::default(), "collection.history");
    let said = rig.run(&["record", "comment", "shop-sprints-1", "Two", "weeks", "is", "too", "short."]).await;
    assert_eq!(said.ok().trim(), "said on shop-sprints-1");
    crate::soon("what was said to be in the sprint's history", async {
        let last = "Ada said: Two weeks is too short.";
        while !rig.run(&["board", "history", "shop-sprints-1"]).await.ok().trim_end().ends_with(last) {
            written.next().await.unwrap();
        }
    })
    .await;
    let nothing = rig.run(&["record", "comment", "shop-sprints-1"]).await;
    assert!(nothing.code != 0 && nothing.err.contains("missing what to say"), "{}", nothing.err);
    // What is said is private unless it is said with `--public`, which
    // marks it and is no word of it; the history says which it was. A word
    // with one dash is a word, as it was, and so is anything after `--`.
    let said = rig.run(&["record", "comment", "shop-sprints-1", "--public", "Three", "it", "is."]).await;
    assert_eq!(said.ok().trim(), "said publicly on shop-sprints-1");
    let said = rig.run(&["record", "comment", "shop-sprints-1", "-n", "is", "no", "flag"]).await;
    assert_eq!(said.ok().trim(), "said on shop-sprints-1");
    let said =
        rig.run(&["record", "comment", "shop-sprints-1", "--", "say", "--public", "to", "mark", "it"]).await;
    assert_eq!(said.ok().trim(), "said on shop-sprints-1");
    let alone = rig.run(&["record", "comment", "shop-sprints-1", "--public"]).await;
    assert!(alone.code != 0 && alone.err.contains("missing what to say"), "{}", alone.err);
    let kept = crate::soon("each of them to be in the sprint's history", async {
        loop {
            let kept = rig.run(&["board", "history", "shop-sprints-1"]).await.ok();
            if kept.trim_end().ends_with("Ada said: say --public to mark it") {
                return kept;
            }
            written.next().await.unwrap();
        }
    })
    .await;
    let lines: Vec<&str> =
        kept.lines().filter_map(|line| line.split_once("  ").map(|(_, said)| said)).collect();
    let last = &lines[lines.len() - 4..];
    assert_eq!(
        last,
        [
            "Ada said: Two weeks is too short.",
            "Ada said: Three it is. (public)",
            "Ada said: -n is no flag",
            "Ada said: say --public to mark it",
        ],
        "{kept}"
    );
    assert!(rig.run(&["help", "record"]).await.ok().contains(
        "record comment <record> [--public] [--reply-to <seq>] [--on <quote> [--before W] [--after W] [--under H]... [--article <url>] [--resolve | --reopen]] <words...>"
    ));
    // Said with a key somebody made, it is the key that said it: the
    // history names whose key and which, in words.
    let made = rig.run(&["key", "notes", "--scope", "records"]).await.ok();
    let token = made.lines().next().unwrap().to_string();
    let script =
        ["record", "comment", "shop-sprints-1", "--public", "From", "a", "script.", "--token", &token];
    assert_eq!(rig.run(&script).await.ok().trim(), "said publicly on shop-sprints-1");
    crate::soon("what the key said to be in the sprint's history", async {
        let last = "Ada (with the key notes) said: From a script. (public)";
        while !rig.run(&["board", "history", "shop-sprints-1"]).await.ok().trim_end().ends_with(last) {
            written.next().await.unwrap();
        }
    })
    .await;
    // About a few words of it, with those either side and the headings over them: kept with the line.
    let on = [
        "record",
        "comment",
        "shop-sprints-1",
        "--on",
        "too short",
        "--before",
        "is ",
        "--under",
        "Plan",
        "--under",
        "Weeks",
        "Is",
        "it?",
    ];
    assert_eq!(rig.run(&on).await.ok().trim(), "said on shop-sprints-1");
    let told = crate::soon("what was said on a few words to be in the sprint's history", async {
        loop {
            let told = rig.run(&["board", "history", "shop-sprints-1", "--json"]).await.ok();
            if told.contains("Is it?") {
                return told;
            }
            written.next().await.unwrap();
        }
    })
    .await;
    let lines: serde_json::Value = serde_json::from_str(&told).unwrap();
    let line = lines["history"].as_array().unwrap().last().unwrap().clone();
    assert_eq!(
        line["data"]["anchor"],
        serde_json::json!({ "quote": "too short", "before": "is ", "under": ["Plan", "Weeks"] }),
        "{line}"
    );
    // Resolved, with nothing else said: a line of its own on the same words, saying so.
    let resolve =
        ["record", "comment", "shop-sprints-1", "--on", "too short", "--before", "is ", "--resolve"];
    assert_eq!(rig.run(&resolve).await.ok().trim(), "said on shop-sprints-1");
    let told = crate::soon("the words resolved in the sprint's history", async {
        loop {
            let told = rig.run(&["board", "history", "shop-sprints-1", "--json"]).await.ok();
            if told.contains("Resolved.") {
                return told;
            }
            written.next().await.unwrap();
        }
    })
    .await;
    let lines: serde_json::Value = serde_json::from_str(&told).unwrap();
    let line = lines["history"].as_array().unwrap().last().unwrap().clone();
    assert_eq!(line["data"]["resolved"], serde_json::json!(true), "{line}");
    let both =
        rig.run(&["record", "comment", "shop-sprints-1", "--on", "too short", "--resolve", "--reopen"]).await;
    assert!(both.code != 0 && both.err.contains("not both"), "{}", both.err);
    let long = "x".repeat(401);
    let refused = rig.run(&["record", "comment", "shop-sprints-1", "--on", &long, "Hm."]).await;
    assert!(refused.code != 0 && refused.err.contains("400 characters at most"), "{}", refused.err);
    // This board's behaviour keeps no history of its cards, so what was
    // said on one would be kept nowhere: it is refused, with what to do.
    rig.run(&["board", "add", "shop", "Till"]).await.ok();
    let unkept = rig.run(&["record", "comment", "shop-1", "When?"]).await;
    assert!(
        unkept.code != 0
            && unkept.err.contains("what is said on a record of `board` would be kept nowhere")
            && unkept.err.contains("apply its blueprint again"),
        "{}",
        unkept.err
    );
    // And there is one way to say something, whatever it is said on.
    let old = rig.run(&["board", "comment", "shop-1", "When?"]).await;
    assert!(old.code != 0 && old.err.contains("record comment <card> <words...>"), "{}", old.err);

    // A card is in the sprint; the sprint is taken away, and the card still moves.
    rig.run(&["board", "add", "shop", "Basket"]).await.ok();
    let gone = rig.run(&["record", "remove", "shop-sprints-2"]).await.ok();
    assert_eq!(gone.trim(), "took shop-sprints-2 away");
    assert_eq!(
        rig.run(&["record", "list", "shop", "sprints"]).await.ok().lines().count(),
        1,
        "the other is as it was"
    );
    assert!(
        rig.run(&["record", "show", "shop-sprints-2"])
            .await
            .err
            .contains("there is no record `shop-sprints-2`")
    );
    assert!(rig.run(&["board", "move", "shop-2", "done"]).await.ok().contains("shop-2 is now in done"));
    assert!(rig.run(&["help"]).await.ok().contains("record list <project> <collection> | add ..."));
    let help = rig.run(&["help", "record"]).await.ok();
    assert!(help.contains("record add shop sprints title=November size=5"), "{help}");
}

#[tokio::test]
async fn a_cards_own_review_policy_is_set_from_the_terminal_and_said_a_field_at_a_time_with_where_each_came_from()
 {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "Shop"]).await.ok();
    rig.run(&["board", "add", "shop", "A", "till"]).await.ok();
    let changed = rig.run(&["board", "set", "shop-1", "seats=3", "needed=2", "seating=each"]).await.ok();
    assert_eq!(changed.trim(), "changed shop-1");
    let said = rig.run(&["board", "review", "shop-1"]).await.ok();
    let lines: Vec<Vec<&str>> = said.lines().map(|line| line.split_whitespace().collect()).collect();
    assert_eq!(lines[0], ["shop-1", "is", "reviewed", "in", "review:"], "{said}");
    assert_eq!(
        lines[1..].to_vec(),
        [
            vec!["seats", "3", "this", "card's"],
            vec!["needed", "2", "this", "card's"],
            vec!["picks", "first", "the", "default"],
            vec!["seating", "each", "this", "card's"],
            vec!["decides", "all", "the", "default"],
        ],
        "{said}"
    );
    // Taken away a field at a time, the column's is the card's again.
    rig.run(&["board", "set", "shop-1", "seating="]).await.ok();
    let said = rig.run(&["board", "review", "shop-1"]).await.ok();
    assert!(
        said.lines()
            .any(|line| line.split_whitespace().collect::<Vec<_>>()
                == ["seating", "together", "the", "default"]),
        "{said}"
    );
    let help = rig.run(&["help", "record"]).await.ok();
    assert!(help.contains("board review <card>") || help.contains("seating=each"), "{help}");
}

#[tokio::test]
async fn where_a_cards_worker_asks_is_set_from_the_terminal_and_said_a_field_at_a_time_with_where_each_came_from()
 {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "Shop"]).await.ok();
    rig.run(&["board", "add", "shop", "A", "till"]).await.ok();
    let changed = rig.run(&["board", "set", "shop-1", "asks_wait=never", "asks_lead=off"]).await.ok();
    assert_eq!(changed.trim(), "changed shop-1");
    let said = rig.run(&["board", "asks", "shop-1"]).await.ok();
    let lines: Vec<Vec<&str>> = said.lines().map(|line| line.split_whitespace().collect()).collect();
    assert_eq!(
        lines[1..].to_vec(),
        [
            vec!["asks_first", "card", "the", "default"],
            vec!["asks_wait", "never", "this", "card's"],
            vec!["asks_then", "channel", "the", "default"],
            vec!["asks_lead", "off", "this", "card's"],
            vec!["its", "lead", "is", "nobody"],
        ],
        "{said}"
    );
    let help = rig.run(&["help", "record"]).await.ok();
    assert!(help.contains("board asks <card>") || help.contains("asks_first=channel"), "{help}");
}

#[tokio::test]
async fn what_a_card_waits_on_and_fixes_are_set_from_the_terminal_by_the_ids_of_cards_and_a_card_not_there_is_refused()
 {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "Shop"]).await.ok();
    for title in ["Lay the floor", "Paint the walls", "Put the shelves up", "Hang the lamp"] {
        rig.run(&["board", "add", "shop", title]).await.ok();
    }
    let held = async |name: &str| {
        let json = rig.run(&["record", "show", "shop-3", "--json"]).await.ok();
        serde_json::from_str::<serde_json::Value>(&json).unwrap()["data"][name].clone()
    };
    let changed = rig.run(&["board", "set", "shop-3", "after=shop-1,shop-2", "fixes=shop-2"]).await.ok();
    assert_eq!(changed.trim(), "changed shop-3");
    assert_eq!(held("after").await, serde_json::json!(["shop-1", "shop-2"]));
    assert_eq!(held("fixes").await, serde_json::json!(["shop-2"]));
    // One more, and none.
    rig.run(&["board", "set", "shop-3", "after+=shop-4"]).await.ok();
    assert_eq!(held("after").await, serde_json::json!(["shop-1", "shop-2", "shop-4"]));
    rig.run(&["board", "set", "shop-3", "fixes="]).await.ok();
    assert!(held("fixes").await.as_array().is_none_or(Vec::is_empty));
    // A card that is not on the board is refused, and nothing is changed.
    let stray = rig.run(&["board", "set", "shop-3", "after=shop-9"]).await;
    assert!(stray.code != 0 && stray.err.contains("`shop-9` is not a record of `board`"), "{}", stray.err);
    assert_eq!(held("after").await, serde_json::json!(["shop-1", "shop-2", "shop-4"]));
    let help = rig.run(&["help", "record"]).await.ok();
    assert!(help.contains("after=shop-1,shop-2") && help.contains("fixes=shop-2"), "{help}");
}

#[tokio::test]
async fn what_a_card_holds_is_set_from_the_terminal_and_where_it_is_and_whose_it_is_are_not() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    let file = rig.dir.join("plan.bp");
    std::fs::write(&file, PLAN).unwrap();
    rig.run(&["apply", file.to_str().unwrap(), "--project", "shop"]).await.ok();
    rig.run(&["record", "add", "shop", "sprints", "title=November"]).await.ok();
    let added = rig.run(&["board", "add", "shop", "A", "till", "--status", "todo"]).await.ok();
    assert_eq!(added.trim(), "added shop-1 to todo: A till");
    let held = async || {
        let json = rig.run(&["record", "show", "shop-1", "--json"]).await.ok();
        serde_json::from_str::<serde_json::Value>(&json).unwrap()["data"].clone()
    };

    // A card's own, and what its board keeps of a card beyond that, each
    // made what its field keeps.
    let set =
        ["title=A till that opens", "body=With a key.", "labels=front, urgent", "sprint=shop-sprints-1"];
    let changed = rig.run(&[&["board", "set", "shop-1"][..], &set[..]].concat()).await.ok();
    assert_eq!(changed.trim(), "changed shop-1");
    let now = held().await;
    assert_eq!(now["title"], "A till that opens");
    assert_eq!(now["body"], "With a key.");
    assert_eq!(now["labels"], serde_json::json!(["front", "urgent"]));
    assert_eq!(now["sprint"], "shop-sprints-1");
    assert_eq!(now["status"], "todo", "and it is where it was");

    // With nothing after the `=`, a field is cleared.
    rig.run(&["board", "set", "shop-1", "sprint=", "labels=", "body="]).await.ok();
    let now = held().await;
    assert!(now["sprint"].is_null(), "{now}");
    assert!(now["labels"].as_array().is_none_or(Vec::is_empty), "{now}");
    assert!(now["body"].as_str().is_none_or(str::is_empty), "{now}");
    assert_eq!(now["title"], "A till that opens");

    // Where a card is and whose it is are events of their own, and each
    // has its command: neither is set as a field, and nothing is changed.
    let moved = rig.run(&["board", "set", "shop-1", "status=done"]).await;
    assert!(moved.code != 0 && moved.err.contains("board move shop-1 <column>"), "{}", moved.err);
    let given = rig.run(&["board", "set", "shop-1", "title=Another", "assignee=agent:till"]).await;
    assert!(
        given.code != 0 && given.err.contains("board give shop-1 <agent>|<person>|nobody"),
        "{}",
        given.err
    );
    let unnamed = rig.run(&["board", "set", "shop-1", "title="]).await;
    assert!(unnamed.err.contains("a card is called something"), "{}", unnamed.err);
    let stray = rig.run(&["board", "set", "shop-1", "colour=red"]).await;
    assert!(stray.code != 0 && stray.err.contains("colour"), "{}", stray.err);
    let bare = rig.run(&["board", "set", "shop-1", "urgent"]).await;
    assert!(bare.err.contains("`urgent` should be `field=value`"), "{}", bare.err);
    let none = rig.run(&["board", "set", "shop-1"]).await;
    assert!(none.err.contains("missing what it holds"), "{}", none.err);
    let now = held().await;
    assert_eq!(
        (&now["title"], &now["status"]),
        (&serde_json::json!("A till that opens"), &serde_json::json!("todo"))
    );
    assert!(now["assignee"].is_null(), "{now}");
}

#[tokio::test]
async fn a_card_added_or_changed_from_the_terminal_with_a_key_is_said_to_be_the_keys_doing() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    rig.run(&["apply", "std/board", "--project", "shop"]).await.ok();
    let made = rig.run(&["key", "cards", "--scope", "board"]).await.ok();
    let token = made.lines().next().unwrap().to_string();

    // With the key, and then as whoever is signed in.
    let mut written =
        rig.node.as_ref().unwrap().app.journal.follow_every(Default::default(), "collection.history");
    rig.run(&["board", "add", "shop", "Sell mugs", "--token", &token]).await.ok();
    rig.run(&["board", "set", "shop-1", "labels=out", "--token", &token]).await.ok();
    rig.run(&["board", "set", "shop-1", "labels=out,soon"]).await.ok();
    let kept = crate::soon("the card's history", async {
        loop {
            let kept = rig.run(&["board", "history", "shop-1"]).await.ok();
            if kept.lines().count() >= 3 {
                return kept;
            }
            written.next().await.unwrap();
        }
    })
    .await;
    let lines: Vec<&str> =
        kept.lines().filter_map(|line| line.split_once("  ").map(|(_, said)| said)).collect();
    assert_eq!(
        lines,
        [
            "Ada (with the key cards) added it to backlog",
            "Ada (with the key cards) added the label out",
            "Ada added the label soon",
        ],
        "{kept}"
    );
}

#[tokio::test]
async fn one_thing_of_a_list_that_holds_a_comma_is_said_whole_with_a_plus() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    let file = rig.dir.join("plan.bp");
    std::fs::write(&file, PLAN).unwrap();
    rig.run(&["apply", file.to_str().unwrap(), "--project", "shop"]).await.ok();
    let goals = async |id: &str| {
        let json = rig.run(&["record", "show", id, "--json"]).await.ok();
        serde_json::from_str::<serde_json::Value>(&json).unwrap()["data"]["goals"].clone()
    };

    // `=` is the things between commas, as it always was; `+=` is one thing more, as it is written.
    let said = ["title=November", "goals=ship, rest", "goals+=Look at it, then say"];
    rig.run(&[&["record", "add", "shop", "sprints"][..], &said[..]].concat()).await.ok();
    assert_eq!(goals("shop-sprints-1").await, serde_json::json!(["ship", "rest", "Look at it, then say"]));
    rig.run(&["record", "add", "shop", "sprints", "title=December", "goals+=a, b", "goals+=c"]).await.ok();
    assert_eq!(goals("shop-sprints-2").await, serde_json::json!(["a, b", "c"]));

    // Said of a record that is there, it adds to what the record holds; after `=`, to what that said.
    rig.run(&["record", "set", "shop-sprints-2", "goals+=d, e"]).await.ok();
    assert_eq!(goals("shop-sprints-2").await, serde_json::json!(["a, b", "c", "d, e"]));
    rig.run(&["record", "set", "shop-sprints-2", "goals=", "goals+=only, this"]).await.ok();
    assert_eq!(goals("shop-sprints-2").await, serde_json::json!(["only, this"]));
    let unlisted = rig.run(&["record", "set", "shop-sprints-2", "title+=, again"]).await;
    assert!(unlisted.code != 0 && unlisted.err.contains("`title` is no list"), "{}", unlisted.err);

    // A card's labels the same way, and what its board keeps beside them.
    rig.run(&["board", "add", "shop", "A", "till", "--status", "todo", "--label", "front"]).await.ok();
    rig.run(&["board", "set", "shop-1", "labels+=back, then front"]).await.ok();
    let json = rig.run(&["record", "show", "shop-1", "--json"]).await.ok();
    let card = serde_json::from_str::<serde_json::Value>(&json).unwrap()["data"].clone();
    assert_eq!(card["labels"], serde_json::json!(["front", "back, then front"]), "{card}");

    let help = rig.run(&["help", "record"]).await.ok();
    assert!(help.contains("goals+="), "{help}");
}

#[tokio::test]
async fn a_file_is_attached_to_a_card_listed_read_back_and_taken_away_from_the_terminal_as_whoever_may() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    let file = rig.dir.join("plan.bp");
    std::fs::write(&file, PLAN).unwrap();
    rig.run(&["apply", file.to_str().unwrap(), "--project", "shop"]).await.ok();
    rig.run(&["record", "add", "shop", "sprints", "title=November"]).await.ok();
    let log = rig.dir.join("tests.log");
    std::fs::write(&log, "12 passed\n").unwrap();

    let attached = rig.run(&["record", "attach", "shop-sprints-1", log.to_str().unwrap()]).await.ok();
    assert!(attached.starts_with("attached tests.log (10 bytes) to shop-sprints-1 as ratt_"), "{attached}");
    let id = attached.trim().rsplit(' ').next().unwrap().to_string();
    let listed = rig.run(&["record", "attachments", "shop-sprints-1"]).await.ok();
    assert!(listed.contains(&id) && listed.contains("tests.log") && listed.contains("10 bytes"), "{listed}");
    // Read back to standard output as it is, and into a file.
    assert_eq!(rig.run(&["attachment", &id]).await.ok(), "12 passed\n");
    let out = rig.dir.join("read.log");
    let wrote = rig.run(&["attachment", &id, "--out", out.to_str().unwrap()]).await.ok();
    assert!(wrote.contains("wrote 10 bytes"), "{wrote}");
    assert_eq!(std::fs::read_to_string(&out).unwrap(), "12 passed\n");

    // A key that may read records reads it, and attaches nothing.
    let key = rig.run(&["key", "ci", "--scope", "records:read"]).await.ok();
    let key = key.split_whitespace().find(|word| word.starts_with("key_")).unwrap().to_string();
    let token = brand::env_var("TOKEN");
    let read = rig.run_with(&[(token.as_str(), key.clone())], &["attachment", &id]).await.ok();
    assert_eq!(read, "12 passed\n");
    let refused = rig
        .run_with(&[(token.as_str(), key)], &["record", "attach", "shop-sprints-1", log.to_str().unwrap()])
        .await;
    assert!(refused.code != 0 && refused.err.contains("records:write"), "{}", refused.err);

    let gone = rig.run(&["record", "detach", "shop-sprints-1", &id]).await.ok();
    assert!(gone.starts_with("moved tests.log of shop-sprints-1 to the Trash as `trash_"), "{gone}");
    let trash = gone.split('`').nth(1).unwrap().to_string();
    let listed = rig.run(&["record", "attachments", "shop-sprints-1"]).await.ok();
    assert_eq!(listed.trim(), "nothing is attached to shop-sprints-1");
    let missing = rig.run(&["attachment", &id]).await;
    assert!(missing.code != 0, "{}", missing.out);
    // Given back from the Trash, whole.
    rig.run(&["trash", "restore", &trash]).await.ok();
    assert_eq!(rig.run(&["attachment", &id]).await.ok(), "12 passed\n");
}

#[tokio::test]
async fn what_is_attached_to_a_message_is_read_through_the_command_as_whoever_may_read_the_channel() {
    let rig = Rig::signed_in().await;
    rig.run(&["channel", "create", "general"]).await.ok();
    let plan = rig.dir.join("plan.txt");
    std::fs::write(&plan, "the plan").unwrap();
    rig.run(&["post", "general", "here", "--attach", plan.to_str().unwrap()]).await.ok();
    let read: serde_json::Value =
        serde_json::from_str(&rig.run(&["read", "general", "--json"]).await.ok()).unwrap();
    let id = read["messages"][0]["attachments"][0]["id"].as_str().unwrap().to_string();
    assert_eq!(rig.run(&["attachment", &id]).await.ok(), "the plan");
    let key = rig.run(&["key", "ci", "--scope", "records:read"]).await.ok();
    let key = key.split_whitespace().find(|word| word.starts_with("key_")).unwrap().to_string();
    let refused = rig.run_with(&[(brand::env_var("TOKEN").as_str(), key)], &["attachment", &id]).await;
    assert!(refused.code != 0 && refused.err.contains("channels:read"), "{}", refused.err);
}

#[tokio::test]
async fn a_comment_is_replied_to_by_its_number_and_the_history_says_whom_the_reply_answers() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    let file = rig.dir.join("plan.bp");
    std::fs::write(&file, PLAN).unwrap();
    rig.run(&["apply", file.to_str().unwrap(), "--project", "shop"]).await.ok();
    rig.run(&["record", "add", "shop", "sprints", "title=November"]).await.ok();
    let mut written =
        rig.node.as_ref().unwrap().app.journal.follow_every(Default::default(), "collection.history");
    rig.run(&["record", "comment", "shop-sprints-1", "Two", "weeks?"]).await.ok();
    // Its number is said in the history, after when it was said and before what was said.
    let number = crate::soon("what was said to be in the sprint's history", async {
        loop {
            let kept = rig.run(&["board", "history", "shop-sprints-1"]).await.ok();
            if let Some(line) = kept.lines().find(|line| line.ends_with("Ada said: Two weeks?")) {
                let (head, _) = line.split_once("  ").unwrap();
                return head.rsplit_once('#').unwrap().1.to_string();
            }
            written.next().await.unwrap();
        }
    })
    .await;
    let replied = rig.run(&["record", "comment", "shop-sprints-1", "--reply-to", &number, "Three."]).await;
    assert_eq!(replied.ok().trim(), format!("replied to {number} on shop-sprints-1"));
    crate::soon("the reply to be in the sprint's history", async {
        while !rig
            .run(&["board", "history", "shop-sprints-1"])
            .await
            .ok()
            .trim_end()
            .ends_with("Ada replied to Ada: Three.")
        {
            written.next().await.unwrap();
        }
    })
    .await;
    let kept = rig.run(&["board", "history", "shop-sprints-1", "--json"]).await.ok();
    let kept: serde_json::Value = serde_json::from_str(&kept).unwrap();
    let reply = kept["history"].as_array().unwrap().last().unwrap().clone();
    assert_eq!(reply["data"]["parent"].as_u64().map(|parent| parent.to_string()), Some(number), "{reply}");
    // A number of nothing said there is refused, saying so.
    let none = rig.run(&["record", "comment", "shop-sprints-1", "--reply-to", "999999", "Hm."]).await;
    assert!(
        none.code != 0 && none.err.contains("nothing was said on `shop-sprints-1` at 999999"),
        "{}",
        none.err
    );
    let word = rig.run(&["record", "comment", "shop-sprints-1", "--reply-to", "first", "Hm."]).await;
    assert!(word.code != 0 && word.err.contains("`--reply-to` takes the number"), "{}", word.err);
}

#[tokio::test]
async fn a_tables_views_are_listed_with_who_sees_each_and_ones_own_is_shared_from_the_terminal() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    let file = rig.dir.join("plan.bp");
    std::fs::write(&file, PLAN).unwrap();
    rig.run(&["apply", file.to_str().unwrap(), "--project", "shop"]).await.ok();
    assert_eq!(
        rig.run(&["record", "views", "shop", "sprints"]).await.ok().trim(),
        "no views are kept of it: it is shown as it is"
    );
    // A view made is its maker's alone; one they changed of a shared view is said to be theirs, unsaved.
    let body = r#"{"name": "Soon", "kind": "table"}"#;
    rig.run(&["api", "POST", "/api/collections/shop/sprints/views", "--body", body]).await.ok();
    let shared = r#"{"name": "Open", "kind": "list"}"#;
    rig.run(&["api", "POST", "/api/collections/shop/sprints/views", "--body", shared]).await.ok();
    rig.run(&["record", "share", "shop", "sprints", "Open"]).await.ok();
    let draft = r#"{"kind": "table"}"#;
    rig.run(&["api", "PUT", "/api/collections/shop/sprints/views/Open/draft", "--body", draft]).await.ok();
    let listed = rig.run(&["record", "views", "shop", "sprints"]).await.ok();
    let lines: Vec<String> =
        listed.lines().map(|line| line.split_whitespace().collect::<Vec<_>>().join(" ")).collect();
    assert_eq!(
        lines,
        ["Soon table private: only you", "Open list shared: everybody changed by you, not saved"],
        "{listed}"
    );
    // Shared, it is everybody's; one there is not is said to be missing.
    let said = rig.run(&["record", "share", "shop", "sprints", "Soon"]).await.ok();
    assert_eq!(said.trim(), "`Soon` of `sprints` is shared: everybody who may read the table sees it now");
    let listed = rig.run(&["record", "views", "shop", "sprints"]).await.ok();
    assert!(
        listed.split_whitespace().collect::<Vec<_>>().join(" ").contains("Soon table shared: everybody"),
        "{listed}"
    );
    // Even the last shared view can go back to being the owner's alone.
    for view in ["Soon", "Open"] {
        rig.run(&["record", "unshare", "shop", "sprints", view]).await.ok();
    }
    let listed = rig.run(&["record", "views", "shop", "sprints"]).await.ok();
    let lines: Vec<String> =
        listed.lines().map(|line| line.split_whitespace().collect::<Vec<_>>().join(" ")).collect();
    assert_eq!(
        lines,
        ["Soon table private: only you", "Open list private: only you changed by you, not saved"]
    );
    let missing = rig.run(&["record", "share", "shop", "sprints", "Later"]).await;
    assert!(missing.err.contains("has no view called `Later`"), "{}", missing.err);
}

#[tokio::test]
async fn a_views_filter_is_written_from_the_terminal_with_conditions_joined_by_or_and_said_back() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    let file = rig.dir.join("plan.bp");
    std::fs::write(&file, PLAN).unwrap();
    rig.run(&["apply", file.to_str().unwrap(), "--project", "shop"]).await.ok();
    for (title, size) in [("Small", "1"), ("Large", "8"), ("Middle", "4")] {
        rig.run(&["record", "add", "shop", "sprints", &format!("title={title}"), &format!("size={size}")])
            .await
            .ok();
    }
    let body = r#"{"name": "Ends", "kind": "table"}"#;
    rig.run(&["api", "POST", "/api/collections/shop/sprints/views", "--body", body]).await.ok();
    let said = rig.run(&["record", "filter", "shop", "sprints", "Ends"]).await.ok();
    assert_eq!(said.trim(), "`Ends` of `sprints` is filtered by nothing");
    // Where any of: at most two, or at least six.
    let any = r#"[{"any": [{"field": "size", "is": "le", "value": 2}, {"field": "size", "is": "ge", "value": 6}]}]"#;
    let said = rig.run(&["record", "filter", "shop", "sprints", "Ends", any]).await.ok();
    assert_eq!(said.trim(), "`Ends` of `sprints` is filtered as you said");
    let rows = rig.run(&["api", "GET", "/api/collections/shop/sprints/rows?view=Ends"]).await.ok();
    let rows: serde_json::Value = serde_json::from_str(&rows).unwrap();
    let mut titles: Vec<&str> =
        rows["rows"].as_array().unwrap().iter().filter_map(|row| row["data"]["title"].as_str()).collect();
    titles.sort();
    assert_eq!(titles, ["Large", "Small"], "{rows}");
    let said = rig.run(&["record", "filter", "shop", "sprints", "Ends", "--json"]).await.ok();
    let filter: serde_json::Value = serde_json::from_str(&said).unwrap();
    assert_eq!(filter, serde_json::from_str::<serde_json::Value>(any).unwrap());
    // What cannot be is refused, a sentence that says what it takes; `--none` takes it away.
    let wrong = rig.run(&["record", "filter", "shop", "sprints", "Ends", r#"{"any": []}"#]).await;
    assert!(wrong.code != 0 && wrong.err.contains("a list of conditions and groups"), "{}", wrong.err);
    let deep = r#"[{"any": [{"all": [{"any": [{"all": [{"field": "size", "is": "ge", "value": 1}]}]}]}]}]"#;
    let wrong = rig.run(&["record", "filter", "shop", "sprints", "Ends", deep]).await;
    assert!(wrong.code != 0 && wrong.err.contains("at most 3 deep"), "{}", wrong.err);
    let said = rig.run(&["record", "filter", "shop", "sprints", "Ends", "--none"]).await.ok();
    assert_eq!(said.trim(), "`Ends` of `sprints` is filtered by nothing now");
}

/// A table of notes people write, and one of runs its blueprint declares written by what keeps it.
const KEPT: &str = "blueprint: kept
permissions: [projects]
steps:
  notes:
    do: collection.ensure
    with:
      name: notes
      fields: { title: { type: text, required: true } }
  runs:
    do: collection.ensure
    with:
      name: runs
      by_hand: false
      fields: { title: { type: text, required: true } }
";

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_tables_rows_are_said_from_a_terminal_to_be_written_by_what_keeps_it_and_by_hand_again() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    let file = rig.dir.join("kept.bp");
    std::fs::write(&file, KEPT).unwrap();
    rig.run(&["apply", file.to_str().unwrap(), "--project", "shop"]).await.ok();
    let kept = rig.run(&["record", "kept", "shop", "notes", "kept"]).await.ok();
    assert!(kept.contains("the rows of `notes` of `shop` are written by what keeps it"), "{kept}");
    // Its rows are no longer added from here, but mended in by somebody who may change its columns.
    let refused = rig.run(&["record", "add", "shop", "notes", "title=Shelving"]).await;
    assert!(refused.code != 0 && refused.err.contains("as somebody said in its Details"), "{}", refused.err);
    let added = rig.run(&["record", "add", "shop", "notes", "--override", "title=Shelving"]).await.ok();
    assert!(added.contains("shop-notes-1"), "{added}");
    let back = rig.run(&["record", "kept", "shop", "notes", "by-hand"]).await.ok();
    assert!(back.contains("the rows of `notes` of `shop` are written by hand"), "{back}");
    // A word that is neither is refused before anything is asked; a table its blueprint declares kept stays so.
    let neither = rig.run(&["record", "kept", "shop", "notes", "sometimes"]).await;
    assert!(neither.code != 0 && neither.err.contains("`sometimes` is neither"), "{}", neither.err);
    let declared = rig.run(&["record", "kept", "shop", "runs", "by-hand"]).await;
    assert!(
        declared.code != 0 && declared.err.contains("declared by the blueprint `kept`"),
        "{}",
        declared.err
    );
}

#[tokio::test]
async fn a_button_is_added_through_the_api_command_and_pressed_from_the_terminal() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    let file = rig.dir.join("plan.bp");
    std::fs::write(&file, PLAN).unwrap();
    rig.run(&["apply", file.to_str().unwrap(), "--project", "shop"]).await.ok();
    let body = r#"{"label": "Close", "kind": "button", "button": {"do": {"do": "set", "field": "open", "to": false}}}"#;
    rig.run(&["api", "POST", "/api/collections/shop/sprints/fields", "--body", body]).await.ok();
    rig.run(&["record", "add", "shop", "sprints", "title=November", "open=true"]).await.ok();
    let pressed = rig.run(&["record", "press", "shop-sprints-1", "close"]).await.ok();
    assert!(pressed.contains("`close` of `shop-sprints-1` was pressed"), "{pressed}");
    let shown = rig.run(&["record", "show", "shop-sprints-1"]).await.ok();
    assert!(shown.contains("open: false") || shown.contains("open = false"), "{shown}");
    // One that opens something is opened in the client, and says so.
    let body = r#"{"label": "Look", "kind": "button"}"#;
    rig.run(&["api", "POST", "/api/collections/shop/sprints/fields", "--body", body]).await.ok();
    let refused = rig.run(&["record", "press", "shop-sprints-1", "look"]).await;
    assert!(refused.err.contains("opened where it is pressed"), "{}", refused.err);
    // A column of several buttons, said with `table column --button` as a list: each pressed by which it is.
    let both = r#"[{"label": "Reopen", "icon": "rotate-ccw", "shows": "icon", "do": {"do": "set", "field": "open", "to": true}}, {"label": "Close", "do": {"do": "set", "field": "open", "to": false}}]"#;
    rig.run(&["table", "column", "shop", "sprints", "close", "--button", both]).await.ok();
    rig.run(&["record", "press", "shop-sprints-1", "close", "1"]).await.ok();
    let shown = rig.run(&["record", "show", "shop-sprints-1"]).await.ok();
    assert!(shown.contains("open: true") || shown.contains("open = true"), "{shown}");
    rig.run(&["record", "press", "shop-sprints-1", "close", "2"]).await.ok();
    let shown = rig.run(&["record", "show", "shop-sprints-1"]).await.ok();
    assert!(shown.contains("open: false") || shown.contains("open = false"), "{shown}");
    let refused = rig.run(&["record", "press", "shop-sprints-1", "close", "second"]).await;
    assert!(refused.err.contains("say its number, counted from 1"), "{}", refused.err);
}

#[tokio::test]
async fn a_view_changed_from_the_terminal_keeps_its_width_and_total_when_shown_as_a_table_again() {
    use serde_json::{Value, json};

    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    let file = rig.dir.join("plan.bp");
    std::fs::write(&file, PLAN).unwrap();
    rig.run(&["apply", file.to_str().unwrap(), "--project", "shop"]).await.ok();

    let path = "/api/collections/shop/sprints/views";
    let mut view = json!({"name": "Sizes", "widths": {"size": 120}, "figures": {"size": "sum"}});
    for kind in ["table", "gallery", "list", "calendar", "table"] {
        view["kind"] = json!(kind);
        rig.run(&["api", "POST", path, "--body", &view.to_string()]).await.ok();
        let read = rig.run(&["api", "GET", path]).await.ok();
        let loaded: Value = serde_json::from_str(&read).unwrap();
        let saved = &loaded["views"][0];
        assert_eq!(saved["kind"], kind);
        assert_eq!(saved["widths"]["size"], 120);
        assert_eq!(saved["figures"]["size"], "sum");
        view["widths"] = saved["widths"].clone();
        view["figures"] = saved["figures"].clone();
    }
}

#[tokio::test]
async fn marked_log_and_raw_bytes_at_the_terminal() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    let plan = rig.dir.join("plan.bp");
    std::fs::write(&plan, PLAN).unwrap();
    rig.run(&["apply", plan.to_str().unwrap(), "--project", "shop"]).await.ok();
    rig.run(&["record", "add", "shop", "sprints", "title=November"]).await.ok();
    let file = rig.dir.join("check.log");
    let log = "before\nA\nB\nafter\nend";
    std::fs::write(&file, log).unwrap();
    let kept = rig
        .run(&[
            "record",
            "attach",
            "shop-sprints-1",
            file.to_str().unwrap(),
            "--mark",
            "2-3=both rows",
            "--mark",
            "5=last",
            "--says",
            "two passed",
        ])
        .await
        .ok();
    let id = kept.split_whitespace().last().unwrap();
    let shown = rig.run(&["attachment", id, "--marked"]).await.ok();
    assert!(
        shown.starts_with("two passed")
            && shown.contains("2  A  — both rows")
            && shown.contains("5  end  — last")
            && !shown.contains("before"),
        "{shown}"
    );
    assert_eq!(rig.run(&["attachment", id, "--lines", "3-4"]).await.ok(), "3  B\n4  after\n");
    assert_eq!(rig.run(&["attachment", id]).await.ok(), log);
    rig.run(&["attachment", "mark", id, "1", "setup"]).await.ok();
    rig.run(&["attachment", "unmark", id, "2-3"]).await.ok();
    let shown = rig.run(&["attachment", id, "--marked"]).await.ok();
    assert!(shown.contains("setup") && !shown.contains("both rows"), "{shown}");
    let line = format!("{id}:4");
    rig.run(&["record", "comment", "shop-sprints-1", "--line", &line, "what came after?"]).await.ok();
    rig.run(&["record", "comment", "shop-sprints-1", "--line", &line, "--resolve"]).await.ok();
    rig.run(&["record", "comment", "shop-sprints-1", "--line", &line, "--reopen"]).await.ok();
}
