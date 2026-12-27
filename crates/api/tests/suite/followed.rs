//! Where somebody has read to among the events: text the daemon hands
//! out and takes back as it was (`journal::cursor`). Nobody outside reads it
//! or adds to it, so that what it is made of can change: one journal's
//! number today, a place in each project's journal when there are those.

use reqwest::StatusCode;
use serde_json::{Value, json};

use crate::{Rig, soon};

/// The ids and titles of the cards the stream says were added, once it
/// has said `count` of them.
async fn added(response: &mut reqwest::Response, count: usize) -> Vec<(String, String)> {
    let mut text = String::new();
    loop {
        let frames: Vec<(String, String)> = text
            .split("\n\n")
            .filter(|frame| frame.contains("data:"))
            .filter_map(|frame| {
                let line =
                    |prefix: &str| frame.lines().find_map(|line| line.strip_prefix(prefix)).map(str::trim);
                let event: Value = serde_json::from_str(line("data:")?).ok()?;
                Some((line("id:")?.to_string(), event["data"]["title"].as_str()?.to_string()))
            })
            .collect();
        if frames.len() >= count && text.ends_with("\n\n") {
            return frames;
        }
        let chunk =
            soon("more of the event stream", response.chunk()).await.unwrap().expect("the stream ended");
        text.push_str(&String::from_utf8_lossy(&chunk));
    }
}

/// The titles of the cards `path` says were added, oldest first.
async fn titles(rig: &Rig, path: &str) -> Vec<String> {
    let found = rig.read(path).await;
    let mut titles: Vec<String> = found["events"]
        .as_array()
        .unwrap()
        .iter()
        .map(|event| event["data"]["title"].as_str().unwrap().to_string())
        .collect();
    titles.reverse();
    titles
}

#[tokio::test]
async fn where_the_events_have_got_to_is_text_handed_out_and_taken_back_as_it_was() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.board("shop").await;
    rig.send("/api/board/shop/items", json!({ "title": "Before" })).await;

    // What was read comes with the place to go on from. It is text, and
    // no number: there is nothing in it to add to. The number of the last
    // event there was is beside it, as it always was.
    let read = rig.read("/api/events/recent?topics=board.item.created").await;
    assert_eq!(read["events"].as_array().map(Vec::len), Some(1), "{read}");
    let cursor = read["cursor"].as_str().unwrap_or_else(|| panic!("a place, as text: {read}")).to_string();
    assert!(cursor.parse::<f64>().is_err(), "{cursor}");
    let last = read["last_seq"].as_u64().unwrap();
    // The fleet's reading hands out one of the same kind.
    let fleet = rig.read("/api/fleet").await;
    assert!(
        fleet["cursor"].as_str().is_some_and(|place| place.parse::<f64>().is_err()),
        "{}",
        fleet["cursor"]
    );

    rig.send("/api/board/shop/items", json!({ "title": "First" })).await;
    rig.send("/api/board/shop/items", json!({ "title": "Second" })).await;

    // Handed back as it was, it reads what was said after it and nothing
    // from before: asked of what is kept, and followed.
    let after = |place: &str| format!("/api/events/recent?topics=board.item.created&after={place}");
    assert_eq!(titles(&rig, &after(&cursor)).await, ["First", "Second"]);
    let follow = |since: String| {
        let address = format!("{}/api/events?topics=board.item.created&since={since}", rig.url);
        crate::client().get(address).bearer_auth(&rig.token).send()
    };
    let mut stream = follow(cursor.clone()).await.unwrap();
    assert_eq!(stream.status(), StatusCode::OK);
    let heard = added(&mut stream, 2).await;
    assert_eq!([heard[0].1.as_str(), heard[1].1.as_str()], ["First", "Second"]);
    drop(stream);
    // Each frame of the stream says the place after it the same way, and
    // that too is handed back as it was, in the address as in the header
    // a browser sends by itself.
    assert!(heard.iter().all(|(id, _)| id.parse::<f64>().is_err()), "{heard:?}");
    let mut stream = follow(heard[0].0.clone()).await.unwrap();
    assert_eq!(added(&mut stream, 1).await[0].1, "Second");
    drop(stream);
    assert_eq!(titles(&rig, &after(&heard[0].0)).await, ["Second"]);

    // An event's number is still taken, and means what it did: what was
    // said after the event of that number. It is what was handed out
    // before there was a place, and what a page left open still sends.
    assert_eq!(titles(&rig, &after(&last.to_string())).await, ["First", "Second"]);
    let mut stream = follow(last.to_string()).await.unwrap();
    assert_eq!(added(&mut stream, 2).await.len(), 2);
    drop(stream);

    // Anything else is no place, and whoever wrote it is told so and what
    // to hand back.
    for path in ["/api/events/recent?after=yesterday", "/api/events?since=at-first"] {
        let (status, refused) = rig.get(path).await;
        let message = refused["error"]["message"].as_str().unwrap_or_default();
        assert_eq!(status, StatusCode::BAD_REQUEST, "{path}: {refused}");
        assert!(
            message.contains("is not a place among the events") && message.contains("hand back a `cursor`"),
            "{path}: {refused}"
        );
    }
    // What a browser sends by itself and does not read is passed over, as
    // it was: the stream is opened from now.
    let odd = crate::client()
        .get(format!("{}/api/events", rig.url))
        .bearer_auth(&rig.token)
        .header("last-event-id", "yesterday")
        .send()
        .await
        .unwrap();
    assert_eq!(odd.status(), StatusCode::OK);
}

/// The frames of the stream until one that `until` takes, each as its
/// kind (`message` where it says none) and what it carries.
pub(crate) async fn frames(
    response: &mut reqwest::Response,
    until: impl Fn(&str, &Value) -> bool,
) -> Vec<(String, Value)> {
    let mut text = String::new();
    let mut frames = Vec::new();
    loop {
        let chunk =
            soon("more of the event stream", response.chunk()).await.unwrap().expect("the stream ended");
        text.push_str(&String::from_utf8_lossy(&chunk));
        if !text.ends_with("\n\n") {
            continue;
        }
        let start = frames.len();
        frames.extend(text.split("\n\n").filter_map(|frame| {
            let line = |prefix: &str| frame.lines().find_map(|line| line.strip_prefix(prefix)).map(str::trim);
            let data: Value = serde_json::from_str(line("data:")?).ok()?;
            Some((line("event:").unwrap_or("message").to_string(), data))
        }));
        if frames[start..].iter().any(|(kind, data)| until(kind, data)) {
            return frames;
        }
        text.clear();
    }
}

#[tokio::test]
async fn a_stream_gone_on_from_a_place_before_what_was_passed_on_says_first_that_it_is_behind() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.board("shop").await;
    let cursor = rig.read("/api/events/recent?limit=1").await["cursor"].as_str().unwrap().to_string();
    // A run nothing hears: what the runner says of it is passed on as it
    // is said, and kept nowhere.
    let source =
        "blueprint: once\nstate: { done: false }\nsteps:\n  keep:\n    do: set\n    with: { done: true }\n";
    let applied = rig.send("/api/apply", json!({ "source": source, "key": "once", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let follow = |since: Option<&str>| {
        let since = since.map(|since| format!("&since={since}")).unwrap_or_default();
        let address = format!("{}/api/events?topics=board.item.created{since}", rig.url);
        crate::client().get(address).bearer_auth(&rig.token).send()
    };

    // Gone on from before it, the stream says first that it is behind,
    // and which topics may be missing; then it goes on as it always did.
    let mut stream = follow(Some(&cursor)).await.unwrap();
    rig.send("/api/board/shop/items", json!({ "title": "After" })).await;
    let heard = frames(&mut stream, |_, data| data["data"]["title"] == "After").await;
    let (kind, said) = &heard[0];
    assert_eq!(kind, "behind", "{heard:?}");
    let topics = said["topics"].as_array().unwrap();
    assert!(topics.contains(&json!("run.finished")) && topics.contains(&json!("step.started")), "{said}");
    // What was passed on and not kept is not all there is to read again: nothing was taken out (J1).
    assert!(said.get("all").is_none(), "{said}");
    // And it is of what came before the stream began, which a page that came back has read again (card 1140).
    assert_eq!(said["at_start"], true, "{said}");
    assert!(heard[1..].iter().all(|(kind, _)| kind == "message"), "{heard:?}");
    drop(stream);

    // Followed from now, nothing was missed and nothing says so; the
    // stream says first where now is, in a frame with nothing in it, so
    // that a browser that has to try again goes on from there.
    let mut stream = follow(None).await.unwrap();
    let opening = soon("the stream's first frame", stream.chunk()).await.unwrap().expect("the stream ended");
    let opening = String::from_utf8_lossy(&opening).to_string();
    let place = opening.lines().find_map(|line| line.strip_prefix("id:")).map(str::trim).unwrap_or_default();
    assert!(!place.is_empty() && place.parse::<f64>().is_err() && !opening.contains("data:"), "{opening}");
    rig.send("/api/board/shop/items", json!({ "title": "Now" })).await;
    let heard = frames(&mut stream, |_, data| data["data"]["title"] == "Now").await;
    assert!(heard.iter().all(|(kind, _)| kind == "message"), "{heard:?}");
}

/// What the factory's own journal says, each event numbered as text.
async fn said_many(rig: &Rig, topic: &str, many: usize) {
    for n in 0..many {
        let data = json!({ "n": n.to_string() });
        rig.node().app.journal.emit(topic, kernel::Source::default(), data).await.unwrap();
    }
}

#[tokio::test]
async fn a_stream_gone_on_from_a_place_whose_events_were_taken_out_says_behind_with_all() {
    let rig = Rig::new().await;
    let cursor = rig.read("/api/events/recent?limit=1").await["cursor"].as_str().unwrap().to_string();
    said_many(&rig, "thing.said", 3).await;
    // Taken out of the journal after the place handed out (as a channel taken away takes what was said in it).
    assert_eq!(rig.node().app.journal.forget_events("thing.said", "n", "1").await.unwrap(), 1);
    let address = format!("{}/api/events?topics=thing.said&since={cursor}", rig.url);
    let mut stream = crate::client().get(address).bearer_auth(&rig.token).send().await.unwrap();
    let heard = frames(&mut stream, |kind, data| kind == "message" && data["data"]["n"] == "2").await;
    let alls: Vec<&(String, Value)> =
        heard.iter().filter(|(kind, data)| kind == "behind" && data["all"] == true).collect();
    assert_eq!(alls.len(), 1, "told once, with all: {heard:?}");
    assert_eq!(alls[0].1["at_start"], true, "before anything was handed on: {heard:?}");
    let ns: Vec<&Value> =
        heard.iter().filter(|(kind, _)| kind == "message").map(|(_, data)| &data["data"]["n"]).collect();
    assert_eq!(ns, [&json!("0"), &json!("2")], "and then what is kept");
}

#[tokio::test]
async fn events_taken_out_while_a_stream_reads_back_its_backlog_are_said_mid_stream() {
    let rig = Rig::new().await;
    let cursor = rig.read("/api/events/recent?limit=1").await["cursor"].as_str().unwrap().to_string();
    // More than two journal pages (500 each), so a repeated notice would show up too.
    let many = 1_200;
    said_many(&rig, "thing.said", many).await;
    // Poll the route's body ourselves. A socket can buffer the entire backlog before
    // we read even the first frame. Here the next page waits for us to resume reading.
    let request = axum::extract::Request::builder()
        .uri(format!("/api/events?topics=thing.said&since={cursor}"))
        .header("host", rig.node().addr.to_string())
        .header("authorization", format!("Bearer {}", rig.token))
        .body(axum::body::Body::empty())
        .unwrap();
    let response = tower::ServiceExt::oneshot(api::router(rig.node().app.clone()), request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let mut stream =
        reqwest::Response::from(response.map(|body| reqwest::Body::wrap_stream(body.into_data_stream())));
    let first = frames(&mut stream, |kind, data| kind == "message" && data["data"]["n"] == "3").await;
    // What the rig's start passed on and did not keep may be said first, and nothing was taken yet.
    assert!(first.iter().all(|(_, data)| data.get("all").is_none()), "{first:?}");
    assert_eq!(rig.node().app.journal.forget_events("thing.said", "n", "1100").await.unwrap(), 1);
    let last = (many - 1).to_string();
    let heard =
        frames(&mut stream, |kind, data| kind == "message" && data["data"]["n"] == last.as_str()).await;
    let at = heard
        .iter()
        .position(|(kind, data)| kind == "behind" && data["all"] == true)
        .expect("said mid-stream");
    assert!(at > 3, "after what was read before it: {at}");
    assert!(heard[at].1.get("at_start").is_none(), "said as it went on, not of before it began: {heard:?}");
    assert_eq!(heard.iter().filter(|(_, data)| data["all"] == true).count(), 1, "and once");
    assert!(
        !heard.iter().any(|(_, data)| data["data"]["n"] == "1100"),
        "the event taken out is not handed over"
    );
}

#[tokio::test]
async fn the_events_followed_from_where_meta_said_they_were_hand_on_all_that_was_said_after_it_and_nothing_before()
 {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.board("shop").await;
    rig.send("/api/board/shop/items", json!({ "title": "Before" })).await;
    // A page reads meta first, then everything else, then its stream connects (card 1320): what was said between is
    // handed on, so its first connection need not read again what it read.
    let meta = rig.read("/api/meta").await;
    let at = meta["at"].as_str().expect("a place, to whoever is signed in").to_string();
    rig.send("/api/board/shop/items", json!({ "title": "Between" })).await;
    let address = format!("{}/api/events?topics=board.item.created&since={at}", rig.url);
    let mut stream = crate::client().get(address).bearer_auth(&rig.token).send().await.unwrap();
    rig.send("/api/board/shop/items", json!({ "title": "After" })).await;
    let heard = frames(&mut stream, |_, data| data["data"]["title"] == "After").await;
    let titles: Vec<&Value> =
        heard.iter().filter(|(kind, _)| kind == "message").map(|(_, data)| &data["data"]["title"]).collect();
    assert_eq!(titles, [&json!("Between"), &json!("After")], "{heard:?}");
}
