//! A line of a record's history says what each field a change changed was
//! and came to, in the words the client shows each value in: a person or an
//! agent by name, a card it waits on by its title, a day as the client
//! writes one, nothing as nothing (nobody for a person). A list says what
//! came into it and went; a long text says only that it changed. The event
//! of the change carries what each short field was and is, small, so that
//! the line says what was true as it was made; a table's own words for a
//! change still say it, and may say `{was}` and `{now}`.

use reqwest::Method;
use serde_json::{Value, json};

use crate::Rig;

/// Every line of `record`'s history, once it has `count` of them.
async fn lines(rig: &Rig, record: &str, count: usize) -> Vec<String> {
    let mut written = rig.follow("collection.history");
    crate::soon("the record's history", async {
        loop {
            let kept = rig.read(&format!("/api/records/{record}/history")).await;
            let said: Vec<String> = kept["history"]
                .as_array()
                .unwrap()
                .iter()
                .map(|line| line["said"].as_str().unwrap().to_string())
                .collect();
            if said.len() >= count {
                return said;
            }
            written.next().await.unwrap();
        }
    })
    .await
}

/// Changes `card` as `change` says, and waits for its line: what the
/// event of it said, and the line.
async fn changed(rig: &Rig, card: &str, change: Value, count: usize) -> (Value, String) {
    let mut told = rig.follow_after(rig.mark(), "board.item.updated");
    let (status, answer) =
        rig.call(Method::PATCH, &format!("/api/board/items/{card}"), Some(&rig.token), Some(change)).await;
    assert!(status.is_success(), "{answer}");
    let event = loop {
        let event = told.next().await.unwrap();
        if event.data["id"] == card {
            break event.data.clone();
        }
    };
    let line = lines(rig, card, count).await.pop().unwrap();
    (event, line)
}

#[tokio::test]
async fn a_cards_history_says_what_each_field_it_changed_was_and_came_to() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let board = json!({ "blueprint": "std/board", "project": "shop", "wait": true });
    assert_eq!(rig.send("/api/apply", board).await["finished"]["status"], "ok");
    rig.send("/api/agents", json!({ "name": "builder", "project": "shop" })).await;
    let readme = rig.send("/api/board/shop/items", json!({ "title": "Write the README" })).await;
    let readme = readme["id"].as_str().unwrap().to_string();
    let card = rig.send("/api/board/shop/items", json!({ "title": "Hang the sign" })).await;
    let card = card["id"].as_str().unwrap().to_string();
    assert_eq!(lines(&rig, &card, 1).await, ["Ada added it to backlog"]);

    // Given to an agent: from nobody to the agent, by name; and the event
    // says what it was and is, of that field alone.
    let (event, line) = changed(&rig, &card, json!({ "assignee": "agent:builder" }), 2).await;
    assert_eq!(line, "Ada changed its assignee from nobody to builder");
    assert_eq!(
        (&event["was"], &event["now"]),
        (&json!({ "assignee": null }), &json!({ "assignee": "agent:builder" }))
    );

    let cases: &[(Value, &str)] = &[
        (json!({ "priority": "high" }), "Ada changed its priority from nothing (normal) to high"),
        (json!({ "due": "2026-11-30" }), "Ada changed its due date from nothing to 30 Nov 2026"),
        (json!({ "labels": ["ui", "board"] }), "Ada added the labels ui and board"),
        (json!({ "labels": ["ui"] }), "Ada took away the label board"),
        (json!({ "after": [readme] }), "Ada now waits on Write the README"),
        (json!({ "after": [] }), "Ada no longer waits on Write the README"),
        (json!({ "assignee": null }), "Ada changed its assignee from builder to nobody"),
        // Several at once, in one line naming each.
        (
            json!({ "title": "Hang the new sign", "priority": "low" }),
            "Ada changed its title from Hang the sign to Hang the new sign and changed its priority from high to low",
        ),
    ];
    for (count, (change, expected)) in cases.iter().enumerate() {
        let (event, line) = changed(&rig, &card, change.clone(), count + 3).await;
        assert_eq!(line, *expected, "{change}");
        // What it was is carried small: a few short values.
        assert!(event["was"].is_object() && event["was"].to_string().len() < 120, "{event}");
    }

    // A long text says only that it changed, and its event carries nothing
    // of it.
    let body = "The sign goes over the door.\n\nIt is hung with two screws, level, at eye height.";
    let (event, line) = changed(&rig, &card, json!({ "body": body }), cases.len() + 3).await;
    assert_eq!(line, "Ada changed its body");
    assert_eq!((event.get("was"), event.get("now")), (None, None), "{event}");
}

/// A table whose own words for a change say what a field was and is now,
/// and one that says a change in the words the tables that ship said one
/// in before.
const TALLY: &str = r#"
blueprint: tally
permissions: [projects, records]
steps:
  stock:
    do: collection.ensure
    with:
      name: stock
      fields: { title: { type: text, required: true }, count: { type: number }, notes: { type: text } }
      history: { record.updated: "{actor} counted {changed}[: {was} then {now}][, the count {was.count} before]" }
  shelves:
    do: collection.ensure
    with:
      name: shelves
      fields: { title: { type: text, required: true }, count: { type: number } }
      history: { record.updated: "{actor} changed its {changed}" }
"#;

#[tokio::test]
async fn a_tables_own_words_for_a_change_still_say_it_and_may_say_what_each_field_was_and_is_now() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let applied = rig.send("/api/apply", json!({ "source": TALLY, "project": "shop", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let mut ids = Vec::new();
    for table in ["stock", "shelves"] {
        let fields = json!({ "fields": { "title": "Mugs", "count": 3 } });
        let added = rig.send(&format!("/api/collections/shop/{table}/records"), fields).await;
        ids.push(added["id"].as_str().unwrap().to_string());
    }
    let mut told = rig.follow_after(rig.mark(), "record.updated");
    for (id, fields) in [
        (&ids[0], json!({ "count": 5 })),
        (&ids[0], json!({ "notes": "Counted twice.\nThe second time with the boxes open." })),
        (&ids[1], json!({ "count": 4 })),
    ] {
        let (status, answer) = rig
            .call(
                Method::PATCH,
                &format!("/api/records/{id}"),
                Some(&rig.token),
                Some(json!({ "fields": fields })),
            )
            .await;
        assert!(status.is_success(), "{answer}");
    }
    let mut events: Vec<Value> = Vec::new();
    while events.len() < 3 {
        events.push(told.next().await.unwrap().data.clone());
    }
    // Its own words, with what the count was and is now, and of a long
    // text, only what changed.
    assert_eq!(
        lines(&rig, &ids[0], 2).await,
        ["Ada counted count: 3 then 5, the count 3 before", "Ada counted notes"]
    );
    // The words the tables that ship said a change in before say it as now.
    assert_eq!(lines(&rig, &ids[1], 1).await, ["Ada changed its count from 3 to 4"]);
    // The event carries what the short field was, and nothing of the long one.
    assert_eq!((&events[0]["was"], &events[0]["now"]), (&json!({ "count": 3 }), &json!({ "count": 5 })));
    assert_eq!(events[1].get("was"), None, "{}", events[1]);
}

/// Takes a board's history back to the words an earlier version declared:
/// none of its own for a card's due date, what it waits on or fixes, but
/// for its due date, which somebody has words of their own for.
async fn worded_as_before(rig: &mut Rig) {
    let file = rig.kept_in("shop");
    rig.stop().await;
    let db = rusqlite::Connection::open(&file).unwrap();
    let read = "SELECT history FROM collections WHERE project = 'shop' AND name = 'board'";
    let history: String = db.query_row(read, [], |row| row.get(0)).unwrap();
    let mut history: Vec<Value> = serde_json::from_str(&history).unwrap();
    history.retain(|rule| !rule["topic"].as_str().unwrap().starts_with("board.item.updated."));
    history.push(json!({ "topic": "board.item.updated.due", "says": "pushed its due date to {now}" }));
    let write = "UPDATE collections SET history = ?1 WHERE project = 'shop' AND name = 'board'";
    db.execute(write, [serde_json::to_string(&history).unwrap()]).unwrap();
    drop(db);
    rig.start().await;
}

#[tokio::test]
async fn a_board_declared_before_its_words_for_a_fields_change_is_given_them_at_the_next_start_once_keeping_what_somebody_wrote()
 {
    let (mut rig, _) = crate::fleets::rig().await;
    crate::fleets::shop(&rig, json!({})).await;
    let floor = crate::fleets::add(&rig, "Lay the floor", &[]).await;
    let shelves = crate::fleets::add(&rig, "Put the shelves up", &[]).await;
    let mark = rig.mark();
    worded_as_before(&mut rig).await;

    // Given the words it lacks, by the event each is of, in one write that
    // says so; the words somebody wrote for its due date stand.
    let grown =
        rig.event("collection.grown", move |event| event.seq > mark && event.data["name"] == "board").await;
    let given = [
        "board.item.updated.after.added",
        "board.item.updated.after.taken",
        "board.item.updated.blocking.added",
        "board.item.updated.blocking.taken",
        "board.item.updated.fixes.added",
        "board.item.updated.fixes.taken",
        "board.item.updated.try",
    ];
    assert_eq!(
        (&grown.data["worded"], &grown.data["fields"]),
        (&json!(given), &json!([])),
        "{:?}",
        grown.data
    );
    let count = lines(&rig, &shelves, 1).await.len();
    let (_, line) = changed(&rig, &shelves, json!({ "after": [floor] }), count + 1).await;
    assert_eq!(line, "Ada now waits on Lay the floor");
    let (_, line) = changed(&rig, &shelves, json!({ "due": "2026-12-01" }), count + 2).await;
    assert_eq!(line, "Ada pushed its due date to 1 Dec 2026");

    // Said once where the project reports, and a start after finds nothing to give.
    let noted =
        |said: &str| said.lines().filter(|line| line.contains("board.item.updated.after.added")).count();
    let said = crate::soon("the note in the project's channel", async {
        let mut messages = rig.follow("channel.message");
        loop {
            let said = crate::lanes::said(&rig).await;
            if noted(&said) == 1 {
                return said;
            }
            messages.next().await.unwrap();
        }
    })
    .await;
    let note = said.lines().find(|line| line.contains("board.item.updated.after.added")).unwrap();
    assert!(note.contains("the words its blueprint now says") && note.contains("somebody wrote"), "{note}");
    rig.restart().await;
    assert_eq!(rig.count_of("collection.grown").await, 1);
    assert_eq!(noted(&crate::lanes::said(&rig).await), 1);
}
