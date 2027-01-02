//! Notices (`talk::notices`, `talk::noticing`): news said from events,
//! one short line each, to whoever a kind of notice is for, never to whoever
//! did it nor to anybody who may not read what it is of, each a line of
//! their inbox beside what waits on them, read, put away and saved as any
//! line and counted with them (card 1307: the bell that kept them apart is
//! gone, and what it kept was carried into the inbox). Which kinds reach
//! whom is a setting: a person's own, a project's, and the kinds
//! themselves, changed while the factory runs.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::kept::{Person, key, person, say};

/// The notices of `token`'s inbox, the latest first, and how many of them wait unread.
async fn notices(rig: &Rig, token: &str) -> (Vec<Value>, u64) {
    let (status, found) = rig.call(Method::GET, "/api/inbox", Some(token), None).await;
    assert_eq!(status, StatusCode::OK, "{found}");
    let lines: Vec<Value> =
        found["lines"].as_array().unwrap().iter().filter(|line| line["kind"] == "notice").cloned().collect();
    let unread = lines.iter().filter(|line| line["read"].is_null()).count() as u64;
    (lines, unread)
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
    let id = rig.send("/api/projects", json!({ "name": name, "set_up": false })).await["id"]
        .as_str()
        .unwrap()
        .to_string();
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

/// Says whether notices of `kind` are told `token`, as `body` says.
async fn choose(rig: &Rig, token: &str, kind: &str, body: Value) -> (StatusCode, Value) {
    rig.call(Method::PUT, &format!("/api/inbox/chosen/{kind}"), Some(token), Some(body)).await
}

#[tokio::test]
async fn a_card_added_by_somebody_else_is_told_in_the_inbox_of_a_member_of_its_project_once_and_nobody_elses()
{
    let mut rig = Rig::new().await;
    let (mira, nell, odo) =
        (person(&rig, "Mira").await, person(&rig, "Nell").await, person(&rig, "Odo").await);
    let shop = project(&rig, "Shop", &mira).await;
    // The work's news rings only for whoever turns it on (card 760): Mira does, Nell does not.
    for who in [&mira, &nell] {
        let on = choose(&rig, &who.token, "card.added", json!({ "told": who.actor == mira.actor })).await;
        assert_eq!(on.0, StatusCode::OK, "{}", on.1);
    }

    let mark = rig.mark();
    let id = card(&rig, &odo.token, &shop, "Add a cart").await;
    let told = rung(&rig, &mira.actor, "card.added", mark).await;
    // Counted in her inbox's one count of what waits unread; nothing says it is anywhere else.
    assert_eq!((&told["unread"], told.get("bell"), told.get("notices")), (&json!(1), None, None), "{told}");

    // One short line, of the card, from Odo, which opens it.
    let (lines, unread) = notices(&rig, &mira.token).await;
    assert_eq!((lines.len(), unread), (1, 1), "{lines:?}");
    let line = &lines[0];
    assert_eq!(
        (&line["kind"], &line["why"], line.get("bell")),
        (&json!("notice"), &json!("card.added"), None)
    );
    assert_eq!(line["says"], json!("Odo added “Add a cart” to the Shop board"));
    assert_eq!(
        (&line["about"], &line["place"], &line["project"]),
        (&json!(format!("card:{id}")), &json!(id), &json!(shop))
    );
    assert_eq!(line["from"], json!(odo.actor));
    // It is a line of her inbox, and all that waits there.
    let inbox = rig.call(Method::GET, "/api/inbox", Some(&mira.token), None).await.1;
    assert_eq!((inbox["lines"].as_array().map(Vec::len), &inbox["unread"]), (Some(1), &json!(1)), "{inbox}");

    // Nobody else is told: Nell is in none of its channels, Odo added it, and the owner is in none either.
    for (who, token) in [("Nell", &nell.token), ("Odo", &odo.token), ("the owner", &rig.token)] {
        assert_eq!(notices(&rig, token).await, (Vec::new(), 0), "{who}");
    }
    // Told once: nothing of it after a stop and a start.
    rig.stop().await;
    rig.start().await;
    let mark = rig.mark();
    card(&rig, &odo.token, &shop, "Take payment").await;
    rung(&rig, &mira.actor, "card.added", mark).await;
    let (lines, unread) = notices(&rig, &mira.token).await;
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
async fn a_notice_of_a_row_of_a_private_table_is_told_nobody_who_cannot_read_it() {
    let rig = Rig::new().await;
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
    let made = does(&rig, &rig.token, Method::PUT, "/api/inbox/kinds/mood.kept", kind).await;
    assert!(made["kind"]["by"].as_str().unwrap().starts_with("user:"), "{made}");

    let mark = rig.mark();
    let row = rig
        .send(&format!("/api/collections/{shop}/moods/records"), json!({ "fields": { "title": "calm" } }))
        .await;
    rung(&rig, &mira.actor, "mood.kept", mark).await;
    let (lines, _) = notices(&rig, &mira.token).await;
    assert_eq!(
        (lines.len(), &lines[0]["says"], &lines[0]["about"]),
        (1, &json!("Ada kept a mood in Shop"), &json!(format!("record:{}", row["id"].as_str().unwrap()))),
        "{lines:?}"
    );
    // Nell, in the same channel, reads no such row and is told nothing of it.
    assert_eq!(notices(&rig, &nell.token).await, (Vec::new(), 0));
    let path = format!("/api/inbox/{}", lines[0]["id"].as_str().unwrap());
    does(&rig, &mira.token, Method::POST, &format!("{path}/reply"), json!({"body":"Keep this private."}))
        .await;
    // Mira no longer reads it: the notice is passed over, listed and counted nowhere.
    does(
        &rig,
        &rig.token,
        Method::DELETE,
        &format!("/api/accounts/{mira_id}/given/private:journal"),
        json!({}),
    )
    .await;
    assert_eq!(notices(&rig, &mira.token).await, (Vec::new(), 0));
    assert_eq!(rig.call(Method::GET, &path, Some(&mira.token), None).await.0, StatusCode::NOT_FOUND);
    let send =
        rig.call(Method::POST, &format!("{path}/reply"), Some(&mira.token), Some(json!({"body":"no"}))).await;
    assert_eq!(send.0, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn the_works_news_is_told_only_once_turned_on_for_a_person_a_project_and_everybody() {
    let rig = Rig::new().await;
    let (mira, odo) = (person(&rig, "Mira").await, person(&rig, "Odo").await);
    let shop = project(&rig, "Shop", &mira).await;

    // The work's news is off as it ships. Mira turns Review on for herself: Odo's card rings nothing, and a
    // card moved to Review does.
    let on = choose(&rig, &mira.token, "card.review", json!({ "told": true })).await;
    assert_eq!(on, (StatusCode::OK, json!({ "kind": "card.review", "told": true })));
    let kinds = does(&rig, &mira.token, Method::GET, "/api/inbox/kinds", json!(null)).await;
    let added =
        kinds["kinds"].as_array().unwrap().iter().find(|kind| kind["kind"] == "card.added").unwrap().clone();
    assert_eq!(
        (&added["told_now"], &added["mine"], &added["told"]),
        (&json!(false), &json!(null), &json!(false))
    );
    let id = card(&rig, &odo.token, &shop, "Add a cart").await;
    let mark = rig.mark();
    does(&rig, &odo.token, Method::PATCH, &format!("/api/board/items/{id}"), json!({ "status": "review" }))
        .await;
    let told = rung(&rig, &mira.actor, "card.review", mark).await;
    assert_eq!(told["unread"], json!(1), "only the move: {told}");
    let (lines, _) = notices(&rig, &mira.token).await;
    assert_eq!(
        (lines.len(), &lines[0]["why"], &lines[0]["says"]),
        (1, &json!("card.review"), &json!("Odo moved “Add a cart” to Review"))
    );

    // On for her, a card added rings; off again, it does not.
    let on = choose(&rig, &mira.token, "card.added", json!({ "told": true })).await;
    assert_eq!(on, (StatusCode::OK, json!({ "kind": "card.added", "told": true })));
    let mark = rig.mark();
    card(&rig, &odo.token, &shop, "Take payment").await;
    rung(&rig, &mira.actor, "card.added", mark).await;
    assert_eq!(notices(&rig, &mira.token).await.0.len(), 2);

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
        "/api/inbox/chosen/card.added",
        json!({ "told": false, "project": shop, "whole": true }),
    )
    .await;
    let kinds =
        does(&rig, &mira.token, Method::GET, &format!("/api/inbox/kinds?project={shop}"), json!(null)).await;
    let added =
        kinds["kinds"].as_array().unwrap().iter().find(|kind| kind["kind"] == "card.added").unwrap().clone();
    assert_eq!(
        (&added["told_now"], &added["mine"], &added["project"]),
        (&json!(true), &json!(true), &json!(false))
    );
    choose(&rig, &mira.token, "card.added", json!({ "told": null })).await;
    card(&rig, &odo.token, &shop, "Ship it").await;
    // The owner turns the kind Done itself on: whoever did not choose otherwise is told it, and turned off
    // again, nobody is.
    does(&rig, &rig.token, Method::PUT, "/api/inbox/kinds/card.done", json!({ "told": true })).await;
    let refused = rig
        .call(Method::PUT, "/api/inbox/kinds/card.done", Some(&mira.token), Some(json!({ "told": false })))
        .await;
    assert_eq!(refused.0, StatusCode::FORBIDDEN, "{}", refused.1);
    let mark = rig.mark();
    does(&rig, &odo.token, Method::PATCH, &format!("/api/board/items/{id}"), json!({ "status": "done" }))
        .await;
    rung(&rig, &mira.actor, "card.done", mark).await;
    assert_eq!(notices(&rig, &mira.token).await.0.len(), 2, "Done raised the same card");
    does(&rig, &rig.token, Method::PUT, "/api/inbox/kinds/card.done", json!({ "told": false })).await;
    let mark = rig.mark();
    does(&rig, &odo.token, Method::PATCH, &format!("/api/board/items/{id}"), json!({ "status": "done" }))
        .await;
    does(&rig, &odo.token, Method::PATCH, &format!("/api/board/items/{id}"), json!({ "status": "review" }))
        .await;
    // Done rang nothing this time; Review rang again, raising its one line, after it.
    rung(&rig, &mira.actor, "card.review", mark).await;
    let (lines, _) = notices(&rig, &mira.token).await;
    let whys: Vec<(&str, u64)> =
        lines.iter().map(|line| (line["why"].as_str().unwrap(), line["count"].as_u64().unwrap())).collect();
    assert_eq!(whys, [("card.review", 3), ("card.added", 1)]);
}

#[tokio::test]
async fn a_kind_is_checked_against_what_its_event_carries_and_one_that_ships_is_never_taken_away() {
    let rig = Rig::new().await;
    let refused = |body: Value| {
        let rig = &rig;
        async move {
            let (status, said) =
                rig.call(Method::PUT, "/api/inbox/kinds/mine", Some(&rig.token), Some(body)).await;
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
        rig.call(Method::DELETE, "/api/inbox/kinds/card.added", Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::CONFLICT, "{said}");
    // A kind's words with nothing said are its event's description.
    let made = does(
        &rig,
        &rig.token,
        Method::PUT,
        "/api/inbox/kinds/columns.set",
        json!({ "topic": "board.columns" }),
    )
    .await;
    assert_eq!((&made["kind"]["says"], &made["kind"]["whom"]), (&json!(""), &json!(["members"])));
    does(&rig, &rig.token, Method::DELETE, "/api/inbox/kinds/columns.set", json!(null)).await;
    // The factory's own news, as it ships, says and opens only what its event carries, to everybody.
    for name in ["factory.upgraded", "parts.waiting", "parts.refused", "package.broken"] {
        let path = format!("/api/inbox/kinds/{name}");
        let kept = does(&rig, &rig.token, Method::PUT, &path, json!({ "told": true })).await;
        assert_eq!(kept["kind"]["whom"], json!(["everybody"]), "{name}: {kept}");
    }
}

#[tokio::test]
async fn a_notice_is_a_line_of_the_inbox_read_put_away_and_saved_as_any_and_counted_with_them() {
    let rig = Rig::new().await;
    let (mira, odo) = (person(&rig, "Mira").await, person(&rig, "Odo").await);
    let shop = project(&rig, "Shop", &mira).await;
    choose(&rig, &mira.token, "card.added", json!({ "told": true })).await;
    for title in ["one", "two", "three"] {
        let mark = rig.mark();
        card(&rig, &odo.token, &shop, title).await;
        rung(&rig, &mira.actor, "card.added", mark).await;
    }
    // Named in a channel, she finds it in the same inbox, above them, counted with them.
    let general = does(&rig, &odo.token, Method::POST, "/api/channels", json!({ "name": "general" })).await;
    let mark = rig.mark();
    say(&rig, &odo.token, general["id"].as_str().unwrap(), json!({ "body": "@mira look" })).await;
    let named = rig.event("inbox.told", |event| event.seq > mark && event.data["kind"] == "named").await;
    assert_eq!(named.data["unread"], json!(4), "{}", named.data);
    let inbox = does(&rig, &mira.token, Method::GET, "/api/inbox", json!(null)).await;
    let lines: Vec<Value> = inbox["lines"].as_array().unwrap().clone();
    let said: Vec<&str> = lines
        .iter()
        .map(|line| line["says"].as_str().or(line["said"]["body"].as_str()).unwrap_or_default())
        .collect();
    assert_eq!(
        (said, &inbox["unread"]),
        (
            vec![
                "@mira look",
                "Odo added “three” to the Shop board",
                "Odo added “two” to the Shop board",
                "Odo added “one” to the Shop board"
            ],
            &json!(4)
        )
    );
    // There is no bell to read apart.
    for (method, path) in [(Method::GET, "/api/notices"), (Method::POST, "/api/notices/read")] {
        let (status, _) = rig.call(method, path, Some(&mira.token), Some(json!({}))).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{path}");
    }

    // One read, unread again, saved, and put away, each answered with the inbox's one count.
    let one = lines[1]["id"].as_str().unwrap();
    let read = does(&rig, &mira.token, Method::POST, &format!("/api/inbox/{one}/read"), json!({})).await;
    assert_eq!(
        (&read["unread"], read.get("notices"), read["line"]["read"].is_null()),
        (&json!(3), None, false)
    );
    let again = does(&rig, &mira.token, Method::POST, &format!("/api/inbox/{one}/unread"), json!({})).await;
    assert_eq!(again["unread"], json!(4));
    does(&rig, &mira.token, Method::PUT, &format!("/api/saved/{one}"), json!(null)).await;
    let saved = does(&rig, &mira.token, Method::GET, "/api/saved", json!(null)).await;
    assert_eq!(saved["saved"][0]["line"]["says"], json!("Odo added “three” to the Shop board"), "{saved}");
    let away = does(&rig, &mira.token, Method::POST, &format!("/api/inbox/{one}/away"), json!({})).await;
    assert_eq!(away["unread"], json!(3));
    let (left, unread) = notices(&rig, &mira.token).await;
    assert_eq!((left.len(), unread), (2, 2));
    // Reading the inbox all at once reads every notice with what names her, the one put away too.
    let all = does(&rig, &mira.token, Method::POST, "/api/inbox/read", json!({})).await;
    assert_eq!((&all["read"], &all["unread"], all.get("notices")), (&json!(4), &json!(0), None));
    assert!(notices(&rig, &mira.token).await.0.iter().all(|line| !line["read"].is_null()));
}

#[tokio::test]
async fn a_kind_turned_off_puts_nothing_in_the_inbox_and_turned_on_again_it_does() {
    let rig = Rig::new().await;
    let (mira, nell, odo) =
        (person(&rig, "Mira").await, person(&rig, "Nell").await, person(&rig, "Odo").await);
    let (shop, talk) = project_with(&rig, "Shop", &mira).await;
    say(&rig, &nell.token, &talk, json!({ "body": "me too" })).await;
    // Nell has it on throughout: whoever is told of one card is told in one write, so once she is, Mira was or never is.
    choose(&rig, &nell.token, "card.added", json!({ "told": true })).await;
    let added = |title: &'static str| {
        let (rig, odo, nell, shop) = (&rig, &odo, &nell, &shop);
        async move {
            let mark = rig.mark();
            card(rig, &odo.token, shop, title).await;
            rung(rig, &nell.actor, "card.added", mark).await;
        }
    };
    // Off as it ships: a card added puts nothing in her inbox.
    added("unseen").await;
    assert_eq!(notices(&rig, &mira.token).await, (Vec::new(), 0));
    // Turned on, the next is a line of her inbox, waiting unread.
    choose(&rig, &mira.token, "card.added", json!({ "told": true })).await;
    added("seen").await;
    let (lines, unread) = notices(&rig, &mira.token).await;
    let said: Vec<&str> = lines.iter().map(|line| line["says"].as_str().unwrap()).collect();
    assert_eq!((said, unread), (vec!["Odo added “seen” to the Shop board"], 1));
    // Turned off, the next is told nowhere, and what was told stays; on again, it is told again.
    choose(&rig, &mira.token, "card.added", json!({ "told": false })).await;
    added("unseen again").await;
    assert_eq!(notices(&rig, &mira.token).await.0.len(), 1);
    choose(&rig, &mira.token, "card.added", json!({ "told": true })).await;
    added("seen again").await;
    let said: Vec<String> = notices(&rig, &mira.token)
        .await
        .0
        .iter()
        .map(|line| line["says"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(said, ["Odo added “seen again” to the Shop board", "Odo added “seen” to the Shop board"]);
}

#[tokio::test]
async fn what_the_bell_kept_is_carried_into_the_inbox_unread_and_put_away_as_it_was_and_nothing_is_lost() {
    let mut rig = Rig::new().await;
    let (mira, odo) = (person(&rig, "Mira").await, person(&rig, "Odo").await);
    let shop = project(&rig, "Shop", &mira).await;
    choose(&rig, &mira.token, "card.added", json!({ "told": true })).await;
    for title in ["one", "two", "three"] {
        let mark = rig.mark();
        card(&rig, &odo.token, &shop, title).await;
        rung(&rig, &mira.actor, "card.added", mark).await;
    }
    let general = does(&rig, &odo.token, Method::POST, "/api/channels", json!({ "name": "general" })).await;
    let mark = rig.mark();
    say(&rig, &odo.token, general["id"].as_str().unwrap(), json!({ "body": "@mira look" })).await;
    rig.event("inbox.told", |event| event.seq > mark && event.data["kind"] == "named").await;
    // One read and one put away, as she left them.
    let (lines, _) = notices(&rig, &mira.token).await;
    let (read, away) =
        (lines[1]["id"].as_str().unwrap().to_string(), lines[2]["id"].as_str().unwrap().to_string());
    does(&rig, &mira.token, Method::POST, &format!("/api/inbox/{read}/read"), json!({})).await;
    does(&rig, &mira.token, Method::POST, &format!("/api/inbox/{away}/away"), json!({})).await;
    let was = does(&rig, &mira.token, Method::GET, "/api/inbox?all=true", json!(null)).await;
    rig.stop().await;
    // As a program from before left them: the notices and the line that names her on her bell (card 741), read by
    // its own index, and the step that carries them into the inbox not taken.
    let file = rig.dir.join("data/journal.db");
    let database = rusqlite::Connection::open(&file).unwrap();
    let shelved = database
        .execute(
            "UPDATE inbox SET bell = 1 WHERE owner = ?1 AND kind IN ('notice', 'named')",
            [mira.actor.as_str()],
        )
        .unwrap();
    assert_eq!(shelved, 4);
    database
        .execute_batch(
            "CREATE INDEX inbox_bell ON inbox (owner, bell, raised) WHERE away IS NULL;
             DROP TABLE inbox_tabs;
             DROP TABLE notice_messages;
             DROP TRIGGER forget_thread;
             DROP INDEX notice_subject;
             ALTER TABLE inbox DROP COLUMN fresh;
             UPDATE schema_versions SET version = 7 WHERE namespace = 'inbox';",
        )
        .unwrap();
    drop(database);
    rig.start().await;

    // Every line is in her inbox as it was, unread, read or put away, and counted as one.
    let now = does(&rig, &mira.token, Method::GET, "/api/inbox?all=true", json!(null)).await;
    assert_eq!(now, was);
    let kept = |line: &Value| (line["id"].clone(), line["read"].is_null(), line["away"].is_null());
    let lines: Vec<_> = now["lines"].as_array().unwrap().iter().map(kept).collect();
    assert_eq!(lines.len(), 4);
    assert_eq!(now["unread"], json!(2));
    assert!(lines.contains(&(json!(read), false, true)) && lines.contains(&(json!(away), true, false)));
    let database = rusqlite::Connection::open(&file).unwrap();
    let (shelved, index): (i64, i64) = database
        .query_row(
            "SELECT (SELECT count(*) FROM inbox WHERE bell <> 0),
                    (SELECT count(*) FROM sqlite_master WHERE name = 'inbox_bell')",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!((shelved, index), (0, 0));
}

#[tokio::test]
async fn a_factory_whose_kinds_shipped_on_is_carried_to_the_new_ones_and_what_a_person_said_stays() {
    let mut rig = Rig::new().await;
    let mira = person(&rig, "Mira").await;
    project(&rig, "Shop", &mira).await;
    // As a program from before card 760 left them: every kind that ships on, written by nobody.
    let wrote = rig
        .node()
        .app
        .journal
        .db()
        .call(|connection| connection.execute("UPDATE notice_kinds SET told = 1", []));
    assert!(wrote.await.unwrap() > 5);
    // The owner keeps Review on as the kind's own, and makes a kind of their own; Mira turns Done on for herself.
    does(&rig, &rig.token, Method::PUT, "/api/inbox/kinds/card.review", json!({ "told": true })).await;
    let blocked = json!({ "label": "A card is blocked", "topic": "board.item.moved", "fits": "to=blocked" });
    does(&rig, &rig.token, Method::PUT, "/api/inbox/kinds/card.blocked", blocked).await;
    choose(&rig, &mira.token, "card.done", json!({ "told": true })).await;

    rig.restart().await;
    let kinds = does(&rig, &mira.token, Method::GET, "/api/inbox/kinds", json!(null)).await;
    let of = |name: &str| {
        let kind = kinds["kinds"].as_array().unwrap().iter().find(|kind| kind["kind"] == name).unwrap();
        (
            kind["told"].as_bool().unwrap(),
            kind["told_now"].as_bool().unwrap(),
            !kind["by"].as_str().unwrap().is_empty(),
        )
    };
    // The work's news is off as it ships now; the factory's own news and a message that names her ring.
    for name in ["card.added", "deploy.ready", "train.landed", "followed", "following"] {
        assert_eq!(of(name), (false, false, false), "{name}");
    }
    for name in
        ["factory.upgraded", "parts.waiting", "parts.refused", "package.broken", "deploy.failed", "named"]
    {
        assert_eq!(of(name), (true, true, false), "{name}");
    }
    // What a person said stays as they said it.
    assert_eq!(of("card.review"), (true, true, true));
    assert_eq!(of("card.blocked"), (true, true, true));
    assert_eq!(of("card.done"), (false, true, false));
}

/// Waits for `owner`'s inbox to be told a notice of `kind` after `after`: its line.
async fn rung_of(rig: &Rig, token: &str, owner: &str, kind: &str, after: u64) -> Value {
    let (owner, wanted) = (owner.to_string(), kind.to_string());
    rig.event("inbox.told", move |event| {
        event.seq > after && event.data["owner"] == owner.as_str() && event.data["kind"] == "notice"
    })
    .await;
    let (lines, _) = notices(rig, token).await;
    lines.into_iter().find(|line| line["why"] == wanted.as_str()).unwrap_or_else(|| panic!("no {kind}"))
}

#[tokio::test]
async fn a_new_version_running_is_told_in_everybodys_inbox_once_and_opens_what_is_new() {
    let mut rig = Rig::new().await;
    let mira = person(&rig, "Mira").await;
    let owner = rig.call(Method::GET, "/api/me", Some(&rig.token), None).await.1["actor"]
        .as_str()
        .unwrap()
        .to_string();
    // As if this factory last ran another version.
    rig.node().app.journal.kv_set("program", "ran", &json!("0.0.1")).await.unwrap();

    let mark = rig.mark();
    rig.restart().await;
    let upgraded = rig.event("system.upgraded", |event| event.seq > mark).await;
    let started = rig.event("system.started", |event| event.seq > mark).await;
    let version = started.data["version"].as_str().unwrap().to_string();
    assert_eq!(upgraded.data, json!({ "version": version, "was": "0.0.1" }));
    for (token, actor) in [(&mira.token, mira.actor.as_str()), (&rig.token, owner.as_str())] {
        let line = rung_of(&rig, token, actor, "factory.upgraded", mark).await;
        assert_eq!(
            (&line["says"], &line["about"]),
            (
                &json!(format!("This factory runs {version} now, after 0.0.1: see what is new")),
                &json!(format!("releases:{version}"))
            ),
            "{actor}"
        );
    }
    // What it ran is kept with what was said, so it is said once.
    let kept = rig.node().app.journal.kv_get("program", "ran").await.unwrap();
    assert_eq!(kept, Some(json!(version)));

    // A factory that kept nothing goes by what it said as it last started.
    let journal = rig.node().app.journal.clone();
    let forgot =
        journal.db().call(|connection| connection.execute("DELETE FROM kv WHERE namespace = 'program'", []));
    assert_eq!(forgot.await.unwrap(), 1);
    let before =
        json!({ "address": "127.0.0.1:1", "version": "0.0.2", "resumed": 0, "runs_from": "checkout" });
    journal.emit("system.started", kernel::Source::actor("system"), before).await.unwrap();
    let mark = rig.mark();
    rig.restart().await;
    let upgraded = rig.event("system.upgraded", |event| event.seq > mark).await;
    assert_eq!(upgraded.data["was"], json!("0.0.2"));
    let line = rung_of(&rig, &mira.token, &mira.actor, "factory.upgraded", mark).await;
    assert_eq!(line["count"], json!(2), "the same line raised: {line}");
}

#[tokio::test]
async fn inbox_tabs_are_personal_and_read_independently() {
    let mut rig = Rig::new().await;
    let mira = person(&rig, "Mira").await;
    let odo = person(&rig, "Odo").await;
    let (shop, channel) = project_with(&rig, "Shop", &mira).await;
    let token = &mira.token;
    assert_eq!(choose(&rig, token, "card.added", json!({"told":true})).await.0, StatusCode::OK);
    let mark = rig.mark();
    let card = card(&rig, &odo.token, &shop, "Cart").await;
    rung(&rig, &mira.actor, "card.added", mark).await;
    say(&rig, &odo.token, &channel, json!({"body":"@Mira hello"})).await;
    let node = &rig;
    let get = |path: String| async move { node.call(Method::GET, &path, Some(token), None).await.1 };
    let found = get("/api/inbox".into()).await;
    assert_eq!(found["unread_by_tab"], json!({"messages":1,"notifications":1}), "{found}");
    let news = get("/api/inbox?tab=notifications".into()).await;
    assert_eq!(news["lines"].as_array().unwrap().len(), 1);
    let line = &news["lines"][0];
    assert_eq!(line["tab"], "notifications");
    let path = format!("/api/inbox/{}", line["id"].as_str().unwrap());
    let opened = get(path.clone()).await;
    assert_eq!(opened["about"], format!("card:{card}"));
    assert_eq!(opened["says"], line["says"]);
    assert_eq!(opened["actions"]["off"], "card.added");
    assert_eq!(opened["actions"]["open"], opened["about"]);
    assert_eq!(opened["count"], 1);
    assert!(opened["created"].is_i64() && opened["raised"].is_i64());
    let bad = rig.call(Method::POST, "/api/inbox/read", Some(token), Some(json!({"tab":"other"}))).await;
    assert!(bad.0.is_client_error());
    assert_eq!(get("/api/inbox".into()).await["unread"], 2);
    assert_eq!(rig.call(Method::GET, &path, Some(&odo.token), None).await.0, StatusCode::NOT_FOUND);
    let read = does(&rig, token, Method::POST, "/api/inbox/read", json!({"tab":"messages"})).await;
    assert_eq!(read["read"], 1);
    assert_eq!(read["unread"], 1);
    let tabs = "/api/inbox/tabs/notice";
    does(&rig, token, Method::PUT, tabs, json!({"tab":"messages"})).await;
    assert_eq!(get(path).await["tab"], "messages");
    assert_eq!(get("/api/inbox".into()).await["unread_by_tab"], json!({"messages":1,"notifications":0}));
    assert_eq!(
        rig.call(Method::GET, "/api/inbox/tabs", Some(&odo.token), None).await.1["tabs"]["notice"],
        "notifications"
    );
    let read_only = key(&rig, token, &["inbox:read"]).await;
    assert_eq!(
        rig.call(Method::PUT, tabs, Some(&read_only), Some(json!({"tab":"notifications"}))).await.0,
        StatusCode::FORBIDDEN
    );
    rig.stop().await;
    rig.start().await;
    let after = rig.call(Method::GET, "/api/inbox/tabs", Some(token), None).await.1;
    assert_eq!(after["tabs"]["notice"], "messages");
    rig.stop().await;
}

#[tokio::test]
async fn a_notice_thread_is_private_and_keeps_replies_between_different_kinds_of_news() {
    let rig = Rig::new().await;
    let (mira, odo) = (person(&rig, "Mira").await, person(&rig, "Odo").await);
    let shop = project(&rig, "Shop", &mira).await;
    for kind in ["card.added", "card.review"] {
        assert_eq!(choose(&rig, &mira.token, kind, json!({"told":true})).await.0, StatusCode::OK);
    }
    let mark = rig.mark();
    let id = card(&rig, &odo.token, &shop, "Add a cart").await;
    let told = rung(&rig, &mira.actor, "card.added", mark).await;
    let path = format!("/api/inbox/{}", told["line"].as_str().unwrap());
    let show = || rig.call(Method::GET, &path, Some(&mira.token), None);
    let first = show().await.1;
    assert_eq!(first["thread"][0]["says"], json!("Odo added “Add a cart” to the Shop board"), "{first}");
    let reply = format!("{path}/reply");
    for token in [&odo.token, &rig.token] {
        assert_eq!(rig.call(Method::GET, &path, Some(token), None).await.0, StatusCode::NOT_FOUND);
        assert_eq!(
            rig.call(Method::POST, &reply, Some(token), Some(json!({"body":"no"}))).await.0,
            StatusCode::NOT_FOUND
        );
    }
    does(&rig, &mira.token, Method::POST, &reply, json!({"body":"Ready?"})).await;
    does(&rig, &mira.token, Method::POST, &format!("{path}/away"), json!({})).await;
    assert!(notices(&rig, &mira.token).await.0.is_empty());
    let mark = rig.mark();
    does(&rig, &odo.token, Method::PATCH, &format!("/api/board/items/{id}"), json!({"status":"review"}))
        .await;
    assert_eq!(rung(&rig, &mira.actor, "card.review", mark).await["line"], told["line"]);
    let shown = show().await.1;
    assert_eq!(shown["thread"][1]["from"], mira.actor);
    assert_eq!(shown["thread"][1]["says"], "Ready?");
    assert_eq!(shown["thread"][2]["why"], "card.review");
    assert_eq!(shown["new"], 1);
    for (action, new) in [("read", 0), ("unread", 1)] {
        does(&rig, &mira.token, Method::POST, &format!("{path}/{action}"), json!({})).await;
        assert_eq!(show().await.1["new"], new);
    }
}

#[tokio::test]
async fn a_memory_notice_names_the_turn_and_agent_and_only_the_addressed_reply_reaches_an_agent() {
    let mut rig = Rig::new().await;
    let invited = rig.send("/api/agent/invite", json!({"name":"scout","template":"helper"})).await;
    let joined = rig
        .call(Method::POST, "/api/agent/join", None, Some(json!({"invitation":invited["invitation"]})))
        .await
        .1;
    let scout = joined["token"].as_str().unwrap();
    let mark = rig.mark();
    let data =
        json!({"part":"turn","name":"builder","turn":"turn-123","said":"The program ran out of memory."});
    rig.node().app.journal.emit("memory.ended", kernel::Source::actor("system"), data).await.unwrap();
    let told = rig.event("inbox.told", |event| event.seq > mark && event.data["kind"] == "notice").await;
    let path = format!("/api/inbox/{}", told.data["line"].as_str().unwrap());
    let notice = rig.read(&path).await;
    assert_eq!(notice["about"], "turn:turn-123", "{notice}");
    assert_eq!(notice["agent"], "builder");
    assert_eq!(notice["actions"]["off"], "memory.ended");
    rig.send(&format!("{path}/reply"), json!({"body":"Private notes"})).await;
    rig.send(&format!("{path}/reply"), json!({"body":"@scout check this"})).await;
    let other = rig.call(Method::GET, &path, Some(scout), None).await;
    assert_eq!(other.0, StatusCode::NOT_FOUND);
    let found = rig.call(Method::GET, "/api/inbox", Some(scout), None).await.1;
    assert_eq!(found["lines"][0]["said"]["body"], "@scout check this", "{found}");
    assert!(!found.to_string().contains("Private notes"));
    let own = found["lines"][0]["id"].as_str().unwrap();
    does(&rig, scout, Method::POST, &format!("/api/inbox/{own}/reply"), json!({"body":"Checked."})).await;
    let thread = rig.read(&path).await;
    assert_eq!(thread["thread"][3]["from"], "agent:scout", "{thread}");
    assert_eq!(thread["thread"][3]["says"], "Checked.");
    assert_eq!(thread["new"], 2);
    rig.restart().await;
    assert_eq!(rig.read(&path).await["thread"], thread["thread"]);
}

#[tokio::test]
async fn upgrading_joins_saved_and_unread_notices_of_one_subject_and_keeps_their_words() {
    let mut rig = Rig::new().await;
    let actor = rig.read("/api/me").await["actor"].as_str().unwrap().to_owned();
    rig.stop().await;
    let db = rusqlite::Connection::open(rig.dir.join("data/journal.db")).unwrap();
    db.execute_batch(
        "DROP TABLE notice_messages;
         DROP TRIGGER forget_thread;
         DROP INDEX notice_subject;
         ALTER TABLE inbox DROP COLUMN fresh;
         UPDATE schema_versions SET version=9 WHERE namespace='inbox';",
    )
    .unwrap();
    for (id, kind, at) in [("first", "failed", 1), ("last", "ready", 2)] {
        db.execute(
            "INSERT INTO inbox(id,owner,kind,about,place,came_from,why,says,said_by,count,created,raised,read)
             VALUES(?1,?2,'notice','run:one','run:one','system',?3,?3,?1,1,?4,?4,nullif(?4,1))",
            rusqlite::params![id,actor,kind,at],
        ).unwrap();
    }
    db.execute("INSERT INTO saved_lines VALUES(?1,'first',1)", [&actor]).unwrap();
    drop(db);
    rig.start().await;
    let line = rig.read("/api/inbox/last").await;
    assert_eq!(line["count"], 2, "{line}");
    assert_eq!(line["new"], 1);
    assert!(line["read"].is_null());
    assert_eq!(line["thread"][0]["says"], "failed");
    assert_eq!(line["thread"][1]["says"], "ready");
    assert_eq!(rig.read("/api/inbox").await["unread"], 1);
    let db = rusqlite::Connection::open(rig.dir.join("data/journal.db")).unwrap();
    let saved: String =
        db.query_row("SELECT line FROM saved_lines WHERE owner=?1", [actor], |r| r.get(0)).unwrap();
    assert_eq!(saved, "last");
}
