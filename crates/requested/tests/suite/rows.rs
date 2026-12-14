//! What each event comes to as rows of the Agent requests, of the row its key found.

use kernel::{Event, Source};
use requested::rows::{Change, given_in, key_of, of};
use serde_json::{Map, Value, json};

fn said(topic: &str, ts: i64, data: Value) -> Event {
    Event { seq: 1, ts, topic: topic.into(), source: Source::default(), data }
}

fn cells(change: &Change) -> &Map<String, Value> {
    match change {
        Change::Add(cells) | Change::Update(cells) => cells,
    }
}

/// The row as it stands after `changes`, from `was`.
fn after(was: Option<Map<String, Value>>, changes: &[Change]) -> Map<String, Value> {
    let mut row = was.unwrap_or_default();
    for change in changes {
        for (key, value) in cells(change) {
            row.insert(key.clone(), value.clone());
        }
    }
    row
}

#[test]
fn a_name_that_asked_an_agent_makes_its_row_waiting_and_its_turn_takes_it_to_working_and_answered() {
    let named = said(
        "agent.named",
        1_000,
        json!({ "slot": "scout", "by": "user:ada", "from": "channel", "place": "channel:c-1", "at": "m-1",
                "words": "@scout which linker?", "asked": true, "turn": "turn-1", "workspace": "home",
                "agent_project": "shop" }),
    );
    assert_eq!(key_of(&named).as_deref(), Some("turn-1"));
    let made = of(&named, None);
    let row = after(None, &made);
    assert!(matches!(made[0], Change::Add(_)));
    assert_eq!(row["status"], "waiting");
    assert_eq!(row["agent"], "agent:scout");
    assert_eq!(row["asked_by"], "user:ada");
    assert_eq!(row["where"], "/resource/channel:c-1");
    assert_eq!((&row["workspace"], &row["agent_project"]), (&json!("home"), &json!("shop")));
    assert_eq!(row.get("project"), None, "a workspace's channel is of no project");
    // Its turn queued after it, in the same write, changes nothing.
    let queued =
        said("agent.turn.queued", 1_000, json!({ "slot": "scout", "turn": "turn-1", "kind": "message" }));
    assert_eq!(of(&queued, Some(&row)), Vec::new());
    let started =
        said("agent.turn.started", 3_500, json!({ "slot": "scout", "turn": "turn-1", "kind": "message" }));
    let row = after(Some(row.clone()), &of(&started, Some(&row)));
    assert_eq!((&row["status"], &row["waited"]), (&json!("working"), &json!(2.5)));
    let finished = said(
        "agent.turn.finished",
        13_500,
        json!({ "slot": "scout", "turn": "turn-1", "ok": true, "duration_ms": 10_000 }),
    );
    let row = after(Some(row.clone()), &of(&finished, Some(&row)));
    assert_eq!((&row["status"], &row["worked"]), (&json!("answered"), &json!(10.0)));
    assert_eq!(row["answer"], "/resource/channel:c-1", "answered under what asked it");
    // Nothing after it ends changes it.
    assert_eq!(of(&started, Some(&row)), Vec::new());
}

#[test]
fn a_name_that_asked_nobody_is_a_row_of_its_own_with_why_said_once() {
    let named = said(
        "agent.named",
        1_000,
        json!({ "slot": "scout", "by": "user:ada", "from": "page", "place": "page:@-topics-3", "at": "@-topics-3#9",
                "words": "@scout look", "asked": false, "why": "it is stopped" }),
    );
    assert_eq!(key_of(&named).as_deref(), Some("named:scout:@-topics-3#9"));
    let row = after(None, &of(&named, None));
    assert_eq!((&row["status"], &row["why"]), (&json!("not-asked"), &json!("it is stopped")));
    assert_eq!(row["said_at"], "@-topics-3#9", "what a removal of the words finds it by");
    assert_eq!(of(&named, Some(&row)), Vec::new(), "heard again, as after a restart, it is not said twice");
}

#[test]
fn a_turn_a_blueprint_gave_is_a_row_from_its_queueing_where_it_was_given() {
    let queued = said(
        "agent.turn.queued",
        1_000,
        json!({ "slot": "builder", "turn": "turn-2", "kind": "task", "thread": "lane:shop-4", "project": "shop" }),
    );
    let row = after(None, &of(&queued, None));
    assert_eq!((&row["from"], &row["status"]), (&json!("blueprint"), &json!("waiting")));
    assert_eq!(row["where"], "/resource/record:shop/board/shop-4");
    assert_eq!((&row["project"], &row["agent_project"]), (&json!("shop"), &json!("shop")));
    let seat = said(
        "agent.turn.queued",
        1_000,
        json!({ "slot": "critic", "turn": "turn-3", "kind": "task", "thread": "instance:in-9:2", "asking": "verdict:2" }),
    );
    assert_eq!(after(None, &of(&seat, None))["from"], "council");
    assert_eq!(given_in("instance:in-9", ""), Some("process:in-9".to_string()));
    assert_eq!(given_in("review:shop-12:1", ""), Some("record:shop/board/shop-12".to_string()));
    assert_eq!(given_in("nothing", ""), None);
}

#[test]
fn a_turn_that_failed_is_failed_with_why_one_called_off_is_called_off_and_one_never_picked_up_only_waited() {
    let queued =
        said("agent.turn.queued", 0, json!({ "slot": "scout", "turn": "turn-4", "kind": "message" }));
    let row = after(None, &of(&queued, None));
    let failed = said(
        "agent.turn.finished",
        4_000,
        json!({ "slot": "scout", "turn": "turn-4", "ok": false, "error": "its program ended" }),
    );
    let ended = after(Some(row.clone()), &of(&failed, Some(&row)));
    assert_eq!((&ended["status"], &ended["why"]), (&json!("failed"), &json!("its program ended")));
    assert_eq!((&ended["waited"], ended.get("worked")), (&json!(4.0), None));
    let off = said(
        "agent.turn.finished",
        4_000,
        json!({ "slot": "scout", "turn": "turn-4", "ok": false, "called_off": true }),
    );
    assert_eq!(after(Some(row.clone()), &of(&off, Some(&row)))["status"], "called-off");
}

#[test]
fn a_turn_handed_to_another_agent_ends_its_row_as_handed_and_begins_one_of_the_agent_it_went_to() {
    let queued =
        said("agent.turn.queued", 0, json!({ "slot": "scout", "turn": "turn-5", "kind": "message" }));
    let row = after(None, &of(&queued, None));
    let handed =
        said("agent.turn.handed", 2_000, json!({ "slot": "ranger", "from": "scout", "turn": "turn-5" }));
    let changes = of(&handed, Some(&row));
    assert_eq!(changes.len(), 2);
    let ending = after(Some(row.clone()), &changes[..1]);
    assert_eq!((&ending["status"], &ending["turn"]), (&json!("handed"), &json!("turn-5~scout")));
    let Change::Add(begun) = &changes[1] else { panic!("a row begun: {changes:?}") };
    assert_eq!(
        (&begun["agent"], &begun["status"], &begun["turn"]),
        (&json!("agent:ranger"), &json!("waiting"), &json!("turn-5"))
    );
}

#[test]
fn a_name_said_on_an_articles_words_is_a_row_from_an_article_that_says_its_address() {
    let named = said(
        "agent.named",
        1_000,
        json!({ "slot": "scout", "by": "user:ada", "from": "article", "place": "page:t-1", "at": "t-1#4",
                "article": "https://example.com/post", "asked": true, "turn": "turn-9", "project": "shop" }),
    );
    let row = after(None, &of(&named, None));
    assert_eq!(row["from"], "article");
    assert!(requested::rows::FROM.contains(&"article"), "a choice of the table's `from`");
    assert_eq!(row["article"], "https://example.com/post");
    assert_eq!(row["where"], "/resource/page:t-1", "opened on the page that links it");
    // One said on the page's own words says no article.
    let mut on_page = named.clone();
    on_page.data["from"] = json!("page");
    on_page.data.as_object_mut().unwrap().remove("article");
    assert_eq!(after(None, &of(&on_page, None)).get("article"), None);
}

#[test]
fn a_turn_that_started_helpers_says_how_many_and_what_each_was_given_to_do_and_one_that_started_none_says_nothing()
 {
    let mut was = Map::new();
    for (key, value) in [("status", json!("working")), ("picked_ms", json!(2_000)), ("turn", json!("turn-1"))]
    {
        was.insert(key.into(), value);
    }
    let helped = json!({ "turn": "turn-1", "ok": true, "helpers": [
        { "words": "Read the cart", "tokens": 210 }, { "words": "Check the prices" },
    ] });
    let row = after(Some(was.clone()), &of(&said("agent.turn.finished", 3_000, helped), Some(&was)));
    assert_eq!((&row["helpers"], &row["helped"]), (&json!(2), &json!("Read the cart; Check the prices")));
    let none = json!({ "turn": "turn-1", "ok": true });
    let row = after(Some(was.clone()), &of(&said("agent.turn.finished", 3_000, none), Some(&was)));
    assert!(row.get("helpers").is_none() && row.get("helped").is_none(), "{row:?}");
}

#[test]
fn a_turn_a_blueprint_gave_says_the_blueprint_and_what_was_asked_and_no_row_says_nothing() {
    use requested::rows::given_words;
    let queued = |data: Value| said("agent.turn.queued", 1_000, data);
    let cases = [
        // A council's seat: the blueprint, and the first line of what it was told.
        (
            json!({ "slot": "critic", "turn": "t1", "kind": "task", "asking": "verdict:2", "blueprint": "std/council", "about": "Review rocketfactory-31" }),
            "std/council, a seat: Review rocketfactory-31",
        ),
        (
            json!({ "slot": "builder", "turn": "t2", "kind": "task", "thread": "lane:shop-4", "blueprint": "std/work", "about": "Work shop-4: the till" }),
            "std/work: Work shop-4: the till",
        ),
        // What a daemon from before said, with no blueprint: as it was.
        (json!({ "slot": "builder", "turn": "t3", "kind": "task" }), "A turn a blueprint gave (task)"),
        (json!({ "slot": "critic", "turn": "t4", "asking": "verdict:1" }), "A seat of a council"),
        (json!({ "slot": "builder", "turn": "t5", "blueprint": "std/work" }), "std/work"),
    ];
    for (data, words) in cases {
        let event = queued(data);
        assert_eq!(given_words(&event), words);
        assert_eq!(after(None, &of(&event, None))["words"], words);
    }
    // A name said with nothing beside it is its name.
    let named = said(
        "agent.named",
        1_000,
        json!({ "slot": "scout", "turn": "t6", "asked": true, "words": "  ", "from": "channel", "by": "user:ada", "place": "channel:c1", "at": "m1" }),
    );
    assert_eq!(after(None, &of(&named, None))["words"], "@scout");
}
