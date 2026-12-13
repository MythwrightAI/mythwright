//! What waits for an external agent (`GET /api/agent/waiting`; card 1154, E2 of `docs/design/external-agents.md`):
//! the lines of its own box not read nor put away, grouped by place (a channel, a card), oldest first, each with what
//! was said in its thread since, or for a card given where the card is now and whether that is settled; answered
//! only to an external agent asking with its own credential, of its own box; a line of a channel it left passed over;
//! and one line asked for alone answered only where it waits.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::held::said;
use crate::kept::{key, person, say};

/// What an external agent here holds: its box, the channels and the board.
const HOLDS: &[&str] = &["inbox", "channels", "board"];

/// A `shop` project with a board.
async fn shop(rig: &Rig) {
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.board("shop").await;
}

/// `name`, invited by the owner with `shop` holding `scopes`, and joined: its token.
async fn joined(rig: &Rig, name: &str, scopes: &[&str]) -> String {
    let asked = json!({ "name": name, "project": "shop", "scopes": scopes });
    let (status, invited) = rig.call(Method::POST, "/api/agent/invite", Some(&rig.token), Some(asked)).await;
    assert_eq!(status, StatusCode::OK, "{invited}");
    let handed = json!({ "invitation": invited["invitation"] });
    let (status, joined) = rig.call(Method::POST, "/api/agent/join", None, Some(handed)).await;
    assert_eq!(status, StatusCode::OK, "{joined}");
    joined["token"].as_str().unwrap().to_string()
}

/// A channel the owner makes: its id.
async fn channel(rig: &Rig, asked: Value) -> String {
    rig.send("/api/channels", asked).await["id"].as_str().unwrap().to_string()
}

/// Says `body` in `channel` as the owner, and waits for `owner`'s box to be told of it: the message's id.
async fn named(rig: &Rig, channel: &str, body: &str, owner: &str) -> String {
    let mark = rig.mark();
    let message = say(rig, &rig.token, channel, json!({ "body": body })).await;
    told(rig, mark, owner, &message).await;
    message
}

/// Waits for `owner`'s box to be told of `about` after `mark`.
async fn told(rig: &Rig, mark: u64, owner: &str, about: &str) {
    rig.event("inbox.told", |event| {
        event.seq > mark && event.data["owner"] == owner && event.data["about"] == about
    })
    .await;
}

/// A card of `shop`'s board, added by the owner and given to `to`: its id.
async fn given(rig: &Rig, title: &str, to: &str) -> String {
    let id = rig.send("/api/board/shop/items", json!({ "title": title })).await["id"]
        .as_str()
        .unwrap()
        .to_string();
    let mark = rig.mark();
    change(rig, &id, json!({ "assignee": format!("agent:{to}") })).await;
    told(rig, mark, &format!("agent:{to}"), &id).await;
    id
}

/// Changes a card as the owner.
async fn change(rig: &Rig, id: &str, asked: Value) {
    let path = format!("/api/board/items/{id}");
    let (status, changed) = rig.call(Method::PATCH, &path, Some(&rig.token), Some(asked)).await;
    assert_eq!(status, StatusCode::OK, "{changed}");
}

/// What waits for whoever holds `token`.
async fn waiting(rig: &Rig, token: &str) -> Value {
    let (status, found) = rig.call(Method::GET, "/api/agent/waiting", Some(token), None).await;
    assert_eq!(status, StatusCode::OK, "{found}");
    found
}

/// One line asked for alone by whoever holds `token`.
async fn alone(rig: &Rig, token: &str, line: &str) -> Value {
    let path = format!("/api/agent/waiting?line={line}");
    let (status, found) = rig.call(Method::GET, &path, Some(token), None).await;
    assert_eq!(status, StatusCode::OK, "{found}");
    found
}

/// Each place that waits, by what it is called, with what each of its lines is about.
fn places(found: &Value) -> Vec<(String, Vec<String>)> {
    let places = found["places"].as_array().unwrap();
    let about = |place: &Value| {
        let lines = place["lines"].as_array().unwrap();
        lines.iter().map(|line| line["about"].as_str().unwrap().to_string()).collect()
    };
    places.iter().map(|place| (place["called"].as_str().unwrap().to_string(), about(place))).collect()
}

/// Every line that waits, whatever its place.
fn lines(found: &Value) -> Vec<Value> {
    let places = found["places"].as_array().unwrap();
    places.iter().flat_map(|place| place["lines"].as_array().unwrap().clone()).collect()
}

/// The line about `about` among what waits.
fn line_about(found: &Value, about: &str) -> Value {
    let found = lines(found).into_iter().find(|line| line["about"] == about);
    found.unwrap_or_else(|| panic!("no line about {about}"))
}

/// Says as `token` that the line `id` was read, or put away.
async fn mark(rig: &Rig, token: &str, id: &str, how: &str) {
    let path = format!("/api/inbox/{id}/{how}");
    let (status, marked) = rig.call(Method::POST, &path, Some(token), Some(json!({}))).await;
    assert_eq!(status, StatusCode::OK, "{marked}");
}

#[tokio::test]
async fn what_waits_for_an_external_agent_is_grouped_by_place_oldest_first_with_what_was_said_since() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let walls = joined(&rig, "walls", HOLDS).await;
    // Somebody else to answer in a thread: inviting a person is a paid plan's.
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let mira = person(&rig, "Mira").await;
    let general = channel(&rig, json!({ "name": "general" })).await;
    let yard = channel(&rig, json!({ "name": "yard" })).await;
    let gate = named(&rig, &general, "@walls hang the gate", "agent:walls").await;
    let card = given(&rig, "Oil the latch", "walls").await;
    let latch = named(&rig, &yard, "@walls the latch sticks", "agent:walls").await;
    let paint = named(&rig, &general, "@walls and paint it", "agent:walls").await;
    // Said under the first since: by Ada, then by Mira. Naming nobody in a thread whose message named it, each is
    // its too, as the one talked to there (card 1373).
    let hinges = json!({ "body": "the hinges are in the shed", "thread": gate });
    let hinges = say(&rig, &rig.token, &general, hinges).await;
    let mark_ladder = rig.mark();
    let ladder =
        say(&rig, &mira.token, &general, json!({ "body": "I can bring a ladder", "thread": gate })).await;
    told(&rig, mark_ladder, "agent:walls", &ladder).await;

    let found = waiting(&rig, &walls).await;
    assert_eq!(
        places(&found),
        [
            ("#general".to_string(), vec![gate.clone(), paint.clone(), hinges.clone(), ladder.clone()]),
            (format!("{card} · Oil the latch"), vec![card.clone()]),
            ("#yard".to_string(), vec![latch.clone()]),
        ],
        "{found}"
    );
    assert_eq!(found["more"], false, "{found}");
    // Each line as the box shows it, with what was said in its thread after it, and who said the last of that.
    let first = line_about(&found, &gate);
    assert_eq!((&first["kind"], &first["said"]["body"]), (&json!("named"), &json!("@walls hang the gate")));
    assert_eq!(
        (&first["since"]["said"], &first["since"]["last"]["author"], &first["since"]["last"]["author_name"]),
        (&json!(2), &json!(mira.actor), &json!("Mira")),
        "{first}"
    );
    let later = line_about(&found, &paint);
    assert_eq!((&later["since"]["said"], &later["since"].get("last")), (&json!(0), &None), "{later}");
    // A card given: where it is now, still its own, and not settled.
    let card_line = line_about(&found, &card);
    assert_eq!(
        (
            &card_line["kind"],
            &card_line["card"]["column"],
            &card_line["card"]["given"],
            &card_line["settled"]
        ),
        (&json!("given"), &json!("draft"), &json!(true), &json!(false)),
        "{card_line}"
    );
    assert!(card_line.get("since").is_none(), "{card_line}");

    // A line read, and one put away, wait no longer; a place with none left is not listed, and one whose oldest
    // line was read comes where the oldest left is.
    mark(&rig, &walls, first["id"].as_str().unwrap(), "read").await;
    let latch_line = line_about(&found, &latch);
    mark(&rig, &walls, latch_line["id"].as_str().unwrap(), "away").await;
    let found = waiting(&rig, &walls).await;
    assert_eq!(
        places(&found),
        [
            (format!("{card} · Oil the latch"), vec![card]),
            ("#general".to_string(), vec![paint, hinges, ladder])
        ],
        "{found}"
    );
}

#[tokio::test]
async fn a_card_given_to_it_and_since_given_to_another_or_finished_is_listed_as_settled() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let walls = joined(&rig, "walls", HOLDS).await;
    let elsewhere = given(&rig, "Hang the gate", "walls").await;
    let finished = given(&rig, "Oil the latch", "walls").await;
    let held = given(&rig, "Paint the fence", "walls").await;
    let ada = rig.read("/api/me").await["actor"].as_str().unwrap().to_string();
    change(&rig, &elsewhere, json!({ "assignee": ada })).await;
    let columns = rig.read("/api/board/shop").await;
    let last = columns["columns"].as_array().and_then(|all| all.last()).cloned().unwrap_or(json!("done"));
    change(&rig, &finished, json!({ "status": last })).await;
    change(&rig, &held, json!({ "status": "doing" })).await;

    let found = waiting(&rig, &walls).await;
    let of = |id: &str| {
        let line = line_about(&found, id);
        (line["card"]["column"].clone(), line["card"]["given"].clone(), line["settled"].clone())
    };
    assert_eq!(of(&elsewhere), (json!("draft"), json!(false), json!(true)), "{found}");
    assert_eq!(of(&finished), (last, json!(true), json!(true)), "{found}");
    assert_eq!(of(&held), (json!("doing"), json!(true), json!(false)), "{found}");
    // Each is said as the line asked for alone says it too.
    let id = line_about(&found, &elsewhere)["id"].as_str().unwrap().to_string();
    let one = alone(&rig, &walls, &id).await;
    assert_eq!((&one["line"]["settled"], &one["place"]), (&json!(true), &json!(elsewhere)), "{one}");
}

#[tokio::test]
async fn only_an_external_agent_is_answered_what_waits_for_it_and_only_its_own() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let walls = joined(&rig, "walls", HOLDS).await;
    let gates = joined(&rig, "gates", HOLDS).await;
    let general = channel(&rig, json!({ "name": "general" })).await;
    let to_walls = named(&rig, &general, "@walls hang it", "agent:walls").await;
    let to_gates = named(&rig, &general, "@gates oil it", "agent:gates").await;
    let card = given(&rig, "Hang the gate", "walls").await;

    // A person is told to follow their own inbox; so is a key, however much it holds; and nobody at all is asked
    // to sign in.
    let (status, refused) = rig.call(Method::GET, "/api/agent/waiting", Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(said(&refused).starts_with("only an external agent is answered what waits for it"), "{refused}");
    assert!(said(&refused).contains("inbox --follow"), "{refused}");
    let keyed = key(&rig, &rig.token, &["inbox", "channels"]).await;
    let (status, refused) = rig.call(Method::GET, "/api/agent/waiting", Some(&keyed), None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    let (status, _) = rig.call(Method::GET, "/api/agent/waiting", None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let one_line = format!("/api/agent/waiting?line={to_walls}");
    let (status, _) = rig.call(Method::GET, &one_line, Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // Each agent is answered its own box and nothing of the other's, whole or a line at a time.
    let of_walls = waiting(&rig, &walls).await;
    let about: Vec<Value> = lines(&of_walls).iter().map(|line| line["about"].clone()).collect();
    assert_eq!(about, [json!(to_walls), json!(card)], "{of_walls}");
    assert!(lines(&of_walls).iter().all(|line| line["owner"] == "agent:walls"), "{of_walls}");
    let of_gates = waiting(&rig, &gates).await;
    assert_eq!(places(&of_gates), [("#general".to_string(), vec![to_gates.clone()])], "{of_gates}");
    let theirs = lines(&of_gates)[0]["id"].as_str().unwrap().to_string();
    assert_eq!(alone(&rig, &walls, &theirs).await, json!({ "line": null }));
    assert_eq!(alone(&rig, &gates, &theirs).await["line"]["about"], json!(to_gates));

    // An external agent that may not read its box is told what it needs.
    let blind = joined(&rig, "blind", &["channels"]).await;
    let (status, refused) = rig.call(Method::GET, "/api/agent/waiting", Some(&blind), None).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(said(&refused).contains("inbox:read"), "{refused}");
}

#[tokio::test]
async fn a_line_of_a_channel_it_left_is_not_among_what_waits() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let walls = joined(&rig, "walls", HOLDS).await;
    let general = channel(&rig, json!({ "name": "general" })).await;
    let kept = channel(&rig, json!({ "name": "Pay review", "kept": true })).await;
    let (status, brought) =
        rig.post(&format!("/api/channels/{kept}/agents"), json!({ "name": "walls" })).await;
    assert_eq!(status, StatusCode::OK, "{brought}");
    let round = named(&rig, &kept, "@walls the round is in", "agent:walls").await;
    let gate = named(&rig, &general, "@walls hang the gate", "agent:walls").await;
    let found = waiting(&rig, &walls).await;
    assert_eq!(
        places(&found),
        [("`Pay review`".to_string(), vec![round]), ("#general".to_string(), vec![gate.clone()])],
        "{found}"
    );
    let kept_line = lines(&found)[0]["id"].as_str().unwrap().to_string();

    // Taken out of it, what was said there is not among what waits, whole or asked for alone, nor counted.
    let (status, left) = rig.post(&format!("/api/channels/{kept}/leave"), json!({ "agent": "walls" })).await;
    assert_eq!(status, StatusCode::OK, "{left}");
    let found = waiting(&rig, &walls).await;
    assert_eq!(places(&found), [("#general".to_string(), vec![gate])], "{found}");
    assert_eq!(found["more"], false, "{found}");
    assert_eq!(alone(&rig, &walls, &kept_line).await, json!({ "line": null }));
    assert!(!found.to_string().contains("round is in"), "{found}");
}

#[tokio::test]
async fn a_line_asked_for_alone_answers_nothing_where_it_is_read_not_heard_or_not_its_own() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let walls = joined(&rig, "walls", HOLDS).await;
    let general = channel(&rig, json!({ "name": "general" })).await;
    let gate = named(&rig, &general, "@walls hang the gate", "agent:walls").await;
    let latch = named(&rig, &general, "@walls oil the latch", "agent:walls").await;
    let card = given(&rig, "Paint the fence", "walls").await;
    let found = waiting(&rig, &walls).await;
    let id = |about: &str| line_about(&found, about)["id"].as_str().unwrap().to_string();
    let (gate_line, latch_line, card_line) = (id(&gate), id(&latch), id(&card));

    // Asked alone, a line that waits is answered as the whole answers it, with where it is.
    let one = alone(&rig, &walls, &gate_line).await;
    assert_eq!(one["line"], line_about(&found, &gate), "{one}");
    assert_eq!((&one["place"], &one["called"]), (&json!(general), &json!("#general")), "{one}");

    // Read, or put away, it is answered nothing.
    mark(&rig, &walls, &gate_line, "read").await;
    assert_eq!(alone(&rig, &walls, &gate_line).await, json!({ "line": null }));
    mark(&rig, &walls, &latch_line, "away").await;
    assert_eq!(alone(&rig, &walls, &latch_line).await, json!({ "line": null }));

    // Passed over as the box passes it over: a card given while it may not read the board is not heard, alone as
    // whole, and is answered again once it may.
    let scopes = |scopes: &[&str]| Some(json!({ "scopes": scopes }));
    let (status, less) =
        rig.call(Method::PATCH, "/api/agents/walls", Some(&rig.token), scopes(&["inbox", "channels"])).await;
    assert_eq!(status, StatusCode::OK, "{less}");
    assert_eq!(alone(&rig, &walls, &card_line).await, json!({ "line": null }));
    assert!(lines(&waiting(&rig, &walls).await).is_empty());
    let (status, more) = rig.call(Method::PATCH, "/api/agents/walls", Some(&rig.token), scopes(HOLDS)).await;
    assert_eq!(status, StatusCode::OK, "{more}");
    assert_eq!(alone(&rig, &walls, &card_line).await["line"]["about"], json!(card));

    // Somebody else's line, and one that is no line at all, are answered nothing, as one that is not there.
    let gates = joined(&rig, "gates", HOLDS).await;
    let oil = named(&rig, &general, "@gates oil it", "agent:gates").await;
    let theirs = line_about(&waiting(&rig, &gates).await, &oil)["id"].as_str().unwrap().to_string();
    assert_eq!(alone(&rig, &walls, &theirs).await, json!({ "line": null }));
    assert_eq!(alone(&rig, &walls, "inb_nonesuch").await, json!({ "line": null }));
}

#[tokio::test]
async fn what_waits_is_only_the_kinds_its_slot_hears_whole_and_alone() {
    let rig = Rig::new().await;
    shop(&rig).await;
    let walls = joined(&rig, "walls", HOLDS).await;
    let general = channel(&rig, json!({ "name": "general" })).await;
    let gate = named(&rig, &general, "@walls hang the gate", "agent:walls").await;
    let card = given(&rig, "Oil the latch", "walls").await;
    let found = waiting(&rig, &walls).await;
    let gate_line = line_about(&found, &gate)["id"].as_str().unwrap().to_string();

    // Told to hear cards given alone, what names it is neither listed nor answered alone, and is no more that one
    // reading left out; the box keeps it.
    let hear = |hears: Value| {
        rig.call(Method::PATCH, "/api/agents/walls", Some(&rig.token), Some(json!({ "hears": hears })))
    };
    let (status, set) = hear(json!(["given"])).await;
    assert_eq!(status, StatusCode::OK, "{set}");
    let found = waiting(&rig, &walls).await;
    assert_eq!(places(&found), [(format!("{card} · Oil the latch"), vec![card.clone()])], "{found}");
    assert_eq!(found["more"], false, "{found}");
    assert_eq!(alone(&rig, &walls, &gate_line).await, json!({ "line": null }));
    let (_, boxed) = rig.call(Method::GET, "/api/inbox", Some(&walls), None).await;
    assert_eq!(boxed["lines"].as_array().unwrap().len(), 2, "{boxed}");

    // Hearing every kind again, it waits again, as it was.
    let (status, set) = hear(json!([])).await;
    assert_eq!(status, StatusCode::OK, "{set}");
    let found = waiting(&rig, &walls).await;
    assert_eq!(
        places(&found),
        [("#general".to_string(), vec![gate.clone()]), (format!("{card} · Oil the latch"), vec![card])],
        "{found}"
    );
    assert_eq!(alone(&rig, &walls, &gate_line).await["line"]["about"], json!(gate));
}
