//! What the stream of events hands on only to whoever names it (card 972): this device's sample, said every half
//! minute whether or not anything happens and read by no page, is not handed to a page that names no topics, which
//! it woke for nothing at rest; named, it is handed on as before.

use serde_json::{Value, json};

use crate::{Rig, soon};

/// The topics a stream handed on, in order, until it hands on `last`.
pub(crate) async fn topics_until(response: &mut reqwest::Response, last: &str) -> Vec<String> {
    let mut text = String::new();
    loop {
        let topics: Vec<String> = text
            .split("\n\n")
            .filter_map(|frame| frame.lines().find_map(|line| line.strip_prefix("data:")).map(str::trim))
            .filter_map(|data| serde_json::from_str::<Value>(data).ok())
            .filter_map(|event| event["topic"].as_str().map(str::to_string))
            .collect();
        if topics.iter().any(|topic| topic == last) {
            return topics;
        }
        let chunk =
            soon("more of the event stream", response.chunk()).await.unwrap().expect("the stream ended");
        text.push_str(&String::from_utf8_lossy(&chunk));
    }
}

#[tokio::test]
async fn the_devices_sample_is_handed_only_to_a_stream_that_names_it() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.board("shop").await;
    let open = |topics: &str| {
        let address = format!("{}/api/events{topics}", rig.url);
        crate::client().get(address).bearer_auth(&rig.token).send()
    };
    let mut page = open("").await.unwrap();
    let mut named = open("?topics=device.sample,board.item.created").await.unwrap();
    // Each stream is open before anything is said: a card added and handed on to both says so.
    rig.send("/api/board/shop/items", json!({ "title": "Opened" })).await;
    topics_until(&mut page, "board.item.created").await;
    topics_until(&mut named, "board.item.created").await;
    rig.node().app.journal.emit_ephemeral(
        "device.sample",
        kernel::Source::actor("system"),
        json!({ "host": "here", "os": "linux", "arch": "x86_64", "cpus": 4, "total_mem_mb": 8000, "free_mem_mb": 4000 }),
    );
    // After it, a card: what each stream hands on is in order, so by then the sample was handed on or not at all.
    rig.send("/api/board/shop/items", json!({ "title": "After" })).await;
    let to_page = topics_until(&mut page, "board.item.created").await;
    let to_named = topics_until(&mut named, "board.item.created").await;
    assert!(!to_page.iter().any(|topic| topic == "device.sample"), "{to_page:?}");
    assert!(to_named.iter().any(|topic| topic == "device.sample"), "{to_named:?}");
}
