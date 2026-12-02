//! The bell (`talk::notices`, `talk::noticing`): news said from events,
//! one short line each, to whoever a kind of notice is for, never to whoever
//! did it nor to anybody who may not read what it is of; what waits on
//! somebody stays in their inbox. Which kinds ring for whom is a setting:
//! a person's own, a project's, and the kinds themselves, changed while the
//! factory runs.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::kept::{Person, key, person, say};

/// `token`'s bell: its lines, and how many wait unread.
async fn bell(rig: &Rig, token: &str) -> (Vec<Value>, u64) {
    let (status, found) = rig.call(Method::GET, "/api/notices", Some(token), None).await;
    assert_eq!(status, StatusCode::OK, "{found}");
    (found["lines"].as_array().unwrap().clone(), found["unread"].as_u64().unwrap())
}

/// Asks `path` of `method` as `token`, which is to go well: the answer.
async fn does(rig: &Rig, token: &str, method: Method, path: &str, body: Value) -> Value {
    let (status, answer) = rig.call(method, path, Some(token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{path}: {answer}");
    answer
}

/// A card `token` adds to `project`'s board: its id.
async fn card(rig: &Rig, token: &str, project: &str, title: &str) -> String {
    let path = format!("/api/board/{project}/items");
    let added = does(rig, token, Method::POST, &path, json!({ "title": title })).await;
    added["id"].as_str().unwrap_or_else(|| panic!("a card: {added}")).to_string()
}

/// Waits for `owner` to be told a notice after `after` (of the kind `why`, as the test reads).
async fn rung(rig: &Rig, owner: &str, _why: &str, after: u64) -> Value {
    let owner = owner.to_string();
    let told = rig
        .event("inbox.told", move |event| {
            event.seq > after && event.data["owner"] == owner.as_str() && event.data["kind"] == "notice"
        })
        .await;
    told.data.clone()
}

/// A project, with a channel of it that `member` is in, who works there: the project and the channel.
async fn project_with(rig: &Rig, name: &str, member: &Person) -> (String, String) {
    let id = rig.send("/api/projects", json!({ "name": name })).await["id"].as_str().unwrap().to_string();
    rig.board(&id).await;
    let asked = json!({ "name": format!("{id}-talk"), "project": id });
    let made = does(rig, &member.token, Method::POST, "/api/channels", asked).await;
    let channel = made["id"].as_str().unwrap().to_string();
    say(rig, &member.token, &channel, json!({ "body": "here" })).await;
    (id, channel)
}

async fn project(rig: &Rig, name: &str, member: &Person) -> String {
    project_with(rig, name, member).await.0
}

/// Says whether notices of `kind` ring for `token`, as `body` says.
async fn choose(rig: &Rig, token: &str, kind: &str, body: Value) -> (StatusCode, Value) {
    rig.call(Method::PUT, &format!("/api/notices/chosen/{kind}"), Some(token), Some(body)).await
}

#[tokio::test]
async fn a_card_added_by_somebody_else_rings_the_bell_of_a_member_of_its_project_once_and_nobody_elses() {
    let mut rig = Rig::new().await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let (mira, nell, odo) =
        (person(&rig, "Mira").await, person(&rig, "Nell").await, person(&rig, "Odo").await);
    let shop = project(&rig, "Shop", &mira).await;

    let mark = rig.mark();
    let id = card(&rig, &odo.token, &shop, "Add a cart").await;
    let told = rung(&rig, &mira.actor, "card.added", mark).await;
    assert_eq!(
        (&told["bell"], &told["notices"], &told["unread"]),
        (&json!(true), &json!(1), &json!(0)),
        "{told}"
    );

    // One short line, of the card, from Odo, which opens it.
    let (lines, unread) = bell(&rig, &mira.token).await;
    assert_eq!((lines.len(), unread), (1, 1), "{lines:?}");
    let line = &lines[0];
    assert_eq!(
        (&line["kind"], &line["why"], &line["bell"]),
        (&json!("notice"), &json!("card.added"), &json!(true))
    );
    assert_eq!(line["says"], json!("Odo added “Add a cart” to the Shop board"));
    assert_eq!(
        (&line["about"], &line["place"], &line["project"]),
        (&json!(format!("card:{id}")), &json!(id), &json!(shop))
    );
    assert_eq!(line["from"], json!(odo.actor));
    // It is news, and none of it is in her inbox.
    let inbox = rig.call(Method::GET, "/api/inbox", Some(&mira.token), None).await.1;
    assert_eq!((inbox["lines"].clone(), inbox["unread"].clone()), (json!([]), json!(0)), "{inbox}");

    // Nobody else's bell rings: Nell is in none of its channels, Odo added it, and the owner is in none either.
    for (who, token) in [("Nell", &nell.token), ("Odo", &odo.token), ("the owner", &rig.token)] {
        assert_eq!(bell(&rig, token).await, (Vec::new(), 0), "{who}");
    }
    // Told once: nothing of it after a stop and a start.
    rig.stop().await;
    rig.start().await;
    let mark = rig.mark();
    card(&rig, &odo.token, &shop, "Take payment").await;
    rung(&rig, &mira.actor, "card.added", mark).await;
    let (lines, unread) = bell(&rig, &mira.token).await;
    let said: Vec<&str> = lines.iter().map(|line| line["says"].as_str().unwrap()).collect();
    assert_eq!(
        (said, unread),
        (vec!["Odo added “Take payment” to the Shop board", "Odo added “Add a cart” to the Shop board"], 2)
    );
}

/// A table of `shop`'s kept to whoever holds `private:journal`.
const MOODS: &str = r#"
blueprint: moods
permissions: [admin, projects, records]
steps:
  moods:
    do: collection.ensure
    with: { project: shop, name: moods, reads: private:journal, fields: { title: { type: text, required: true } } }
"#;

#[tokio::test]
async fn a_notice_of_a_row_of_a_private_table_rings_nobody_who_cannot_read_it() {
    let rig = Rig::new().await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let (mira, nell) = (person(&rig, "Mira").await, person(&rig, "Nell").await);
    let (shop, talk) = project_with(&rig, "Shop", &mira).await;
    say(&rig, &nell.token, &talk, json!({ "body": "me too" })).await;
    let mira_id = mira.actor.trim_start_matches("user:");
    does(&rig, &rig.token, Method::PUT, &format!("/api/accounts/{mira_id}/given/private:journal"), json!({}))
        .await;
    let applied = rig.send("/api/apply", json!({ "source": MOODS, "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    // A kind of notice made by a setting alone: a row added to the moods, in the words its event carries.
    let kind = json!({
        "label": "A mood is kept", "topic": "record.created", "fits": "collection=moods",
        "whom": ["members"], "says": "{who} kept a mood in {project}", "opens": "record:id",
    });
    let made = does(&rig, &rig.token, Method::PUT, "/api/notices/kinds/mood.kept", kind).await;
    assert!(made["kind"]["by"].as_str().unwrap().starts_with("user:"), "{made}");

    let mark = rig.mark();
    let row = rig
        .send(&format!("/api/collections/{shop}/moods/records"), json!({ "fields": { "title": "calm" } }))
        .await;
    rung(&rig, &mira.actor, "mood.kept", mark).await;
    let (lines, _) = bell(&rig, &mira.token).await;
    assert_eq!(
        (lines.len(), &lines[0]["says"], &lines[0]["about"]),
        (1, &json!("Ada kept a mood in Shop"), &json!(format!("record:{}", row["id"].as_str().unwrap()))),
        "{lines:?}"
    );
    // Nell, in the same channel, reads no such row and is told nothing of it.
    assert_eq!(bell(&rig, &nell.token).await, (Vec::new(), 0));
    // Mira no longer reads it: the notice is passed over, listed and counted nowhere.
    does(
        &rig,
        &rig.token,
        Method::DELETE,
        &format!("/api/accounts/{mira_id}/given/private:journal"),
        json!({}),
    )
    .await;
    assert_eq!(bell(&rig, &mira.token).await, (Vec::new(), 0));
}

#[tokio::test]
async fn a_kind_turned_off_rings_no_bell_until_it_is_on_again_for_a_person_a_project_and_everybody() {
    let rig = Rig::new().await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let (mira, odo) = (person(&rig, "Mira").await, person(&rig, "Odo").await);
    let shop = project(&rig, "Shop", &mira).await;

    // Mira turns it off for herself: Odo's card rings nothing, and a card moved to Review still does.
    let off = choose(&rig, &mira.token, "card.added", json!({ "told": false })).await;
    assert_eq!(off, (StatusCode::OK, json!({ "kind": "card.added", "told": false })));
    let kinds = does(&rig, &mira.token, Method::GET, "/api/notices/kinds", json!(null)).await;
    let added =
        kinds["kinds"].as_array().unwrap().iter().find(|kind| kind["kind"] == "card.added").unwrap().clone();
    assert_eq!((&added["told_now"], &added["mine"]), (&json!(false), &json!(false)), "{added}");
    let id = card(&rig, &odo.token, &shop, "Add a cart").await;
    let mark = rig.mark();
    does(&rig, &odo.token, Method::PATCH, &format!("/api/board/items/{id}"), json!({ "status": "review" }))
        .await;
    let told = rung(&rig, &mira.actor, "card.review", mark).await;
    assert_eq!(told["notices"], json!(1), "only the move: {told}");
    let (lines, _) = bell(&rig, &mira.token).await;
    assert_eq!(
        (lines.len(), &lines[0]["why"], &lines[0]["says"]),
        (1, &json!("card.review"), &json!("Odo moved “Add a cart” to Review"))
    );

    // On again, for her: the next card rings.
    choose(&rig, &mira.token, "card.added", json!({ "told": true })).await;
    let mark = rig.mark();
    card(&rig, &odo.token, &shop, "Take payment").await;
    rung(&rig, &mira.actor, "card.added", mark).await;
    assert_eq!(bell(&rig, &mira.token).await.0.len(), 2);

    // The project turns it off for everybody of it, which takes managing it; her own word still stands, and
    // taken back, the project's does.
    let reader = key(&rig, &mira.token, &["inbox", "board:read"]).await;
    let (status, refused) =
        choose(&rig, &reader, "card.added", json!({ "told": false, "project": shop, "whole": true })).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    does(
        &rig,
        &rig.token,
        Method::PUT,
        "/api/notices/chosen/card.added",
        json!({ "told": false, "project": shop, "whole": true }),
    )
    .await;
    let kinds =
        does(&rig, &mira.token, Method::GET, &format!("/api/notices/kinds?project={shop}"), json!(null))
            .await;
    let added =
        kinds["kinds"].as_array().unwrap().iter().find(|kind| kind["kind"] == "card.added").unwrap().clone();
    assert_eq!(
        (&added["told_now"], &added["mine"], &added["project"]),
        (&json!(true), &json!(true), &json!(false))
    );
    choose(&rig, &mira.token, "card.added", json!({ "told": null })).await;
    card(&rig, &odo.token, &shop, "Ship it").await;
    // The owner, now in the project, turns the kind itself off: nobody is told it where nobody chose otherwise.
    let mark = rig.mark();
    does(&rig, &odo.token, Method::PATCH, &format!("/api/board/items/{id}"), json!({ "status": "done" }))
        .await;
    rung(&rig, &mira.actor, "card.done", mark).await;
    assert_eq!(bell(&rig, &mira.token).await.0.len(), 3, "Ship it rang nothing; Done did");
    does(&rig, &rig.token, Method::PUT, "/api/notices/kinds/card.done", json!({ "told": false })).await;
    let refused = rig
        .call(Method::PUT, "/api/notices/kinds/card.done", Some(&mira.token), Some(json!({ "told": true })))
        .await;
    assert_eq!(refused.0, StatusCode::FORBIDDEN, "{}", refused.1);
    let mark = rig.mark();
    does(&rig, &odo.token, Method::PATCH, &format!("/api/board/items/{id}"), json!({ "status": "done" }))
        .await;
    does(&rig, &odo.token, Method::PATCH, &format!("/api/board/items/{id}"), json!({ "status": "review" }))
        .await;
    // Done rang nothing this time; Review rang again, raising its one line, after it.
    rung(&rig, &mira.actor, "card.review", mark).await;
    let (lines, _) = bell(&rig, &mira.token).await;
    let whys: Vec<(&str, u64)> =
        lines.iter().map(|line| (line["why"].as_str().unwrap(), line["count"].as_u64().unwrap())).collect();
    assert_eq!(whys, [("card.review", 2), ("card.done", 1), ("card.added", 1)]);
}

#[tokio::test]
async fn a_kind_is_checked_against_what_its_event_carries_and_one_that_ships_is_never_taken_away() {
    let rig = Rig::new().await;
    let refused = |body: Value| {
        let rig = &rig;
        async move {
            let (status, said) =
                rig.call(Method::PUT, "/api/notices/kinds/mine", Some(&rig.token), Some(body)).await;
            assert_eq!(status, StatusCode::BAD_REQUEST, "{said}");
            said["error"]["message"].as_str().unwrap_or_default().to_string()
        }
    };
    assert!(refused(json!({ "topic": "nothing.said" })).await.contains("no event this factory describes"));
    let words = refused(json!({ "topic": "board.item.created", "says": "{colour} card" })).await;
    assert!(
        words.contains("`{colour}` is nothing `board.item.created` carries") && words.contains("title"),
        "{words}"
    );
    assert!(
        refused(json!({ "topic": "board.item.moved", "fits": "where=done" })).await.contains("`where=done`")
    );
    assert!(refused(json!({ "topic": "board.item.moved", "whom": ["everyone"] })).await.contains("members"));
    assert!(
        refused(json!({ "topic": "board.item.moved", "opens": "card:nothing" }))
            .await
            .contains("opens nothing")
    );
    let (status, said) =
        rig.call(Method::DELETE, "/api/notices/kinds/card.added", Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::CONFLICT, "{said}");
    // A kind's words with nothing said are its event's description.
    let made = does(
        &rig,
        &rig.token,
        Method::PUT,
        "/api/notices/kinds/columns.set",
        json!({ "topic": "board.columns" }),
    )
    .await;
    assert_eq!((&made["kind"]["says"], &made["kind"]["whom"]), (&json!(""), &json!(["members"])));
    does(&rig, &rig.token, Method::DELETE, "/api/notices/kinds/columns.set", json!(null)).await;
}

#[tokio::test]
async fn the_bell_is_read_a_window_at_a_time_one_by_one_and_all_at_once_and_a_line_named_is_on_it() {
    let rig = Rig::new().await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let (mira, odo) = (person(&rig, "Mira").await, person(&rig, "Odo").await);
    let shop = project(&rig, "Shop", &mira).await;
    for title in ["one", "two", "three"] {
        let mark = rig.mark();
        card(&rig, &odo.token, &shop, title).await;
        rung(&rig, &mira.actor, "card.added", mark).await;
    }
    // Named in a channel, she finds it on her bell too, and not in her inbox.
    let general = does(&rig, &odo.token, Method::POST, "/api/channels", json!({ "name": "general" })).await;
    let mark = rig.mark();
    say(&rig, &odo.token, general["id"].as_str().unwrap(), json!({ "body": "@mira look" })).await;
    rig.event("inbox.told", |event| event.seq > mark && event.data["kind"] == "named").await;
    let inbox = rig.call(Method::GET, "/api/inbox", Some(&mira.token), None).await.1;
    assert_eq!(inbox["lines"], json!([]), "{inbox}");

    let window = does(&rig, &mira.token, Method::GET, "/api/notices?limit=2", json!(null)).await;
    let first: Vec<Value> = window["lines"].as_array().unwrap().clone();
    assert_eq!((first.len(), &window["more"], &window["unread"]), (2, &json!(true), &json!(4)));
    assert_eq!(
        (&first[0]["kind"], &first[0]["said"]["body"], &first[1]["says"]),
        (&json!("named"), &json!("@mira look"), &json!("Odo added “three” to the Shop board"))
    );
    let last = first[1]["id"].as_str().unwrap();
    let next =
        does(&rig, &mira.token, Method::GET, &format!("/api/notices?limit=2&before={last}"), json!(null))
            .await;
    let said: Vec<&str> =
        next["lines"].as_array().unwrap().iter().map(|line| line["says"].as_str().unwrap()).collect();
    assert_eq!(
        (said, &next["more"]),
        (vec!["Odo added “two” to the Shop board", "Odo added “one” to the Shop board"], &json!(false))
    );

    // One read, unread again, then all at once.
    let one = first[1]["id"].as_str().unwrap();
    let read = does(&rig, &mira.token, Method::POST, &format!("/api/inbox/{one}/read"), json!({})).await;
    assert_eq!(
        (&read["notices"], &read["unread"], read["line"]["read"].is_null()),
        (&json!(3), &json!(0), false)
    );
    let again = does(&rig, &mira.token, Method::POST, &format!("/api/inbox/{one}/unread"), json!({})).await;
    assert_eq!(again["notices"], json!(4));
    // Reading the inbox all at once reads nothing of the bell.
    assert_eq!(does(&rig, &mira.token, Method::POST, "/api/inbox/read", json!({})).await["read"], json!(0));
    let all = does(&rig, &mira.token, Method::POST, "/api/notices/read", json!({})).await;
    assert_eq!((&all["read"], &all["unread"]), (&json!(4), &json!(0)));
    assert!(bell(&rig, &mira.token).await.0.iter().all(|line| !line["read"].is_null()));
}
