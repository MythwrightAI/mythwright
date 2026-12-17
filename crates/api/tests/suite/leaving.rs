//! A caller that leaves before its answer: what it sent whole is done all
//! the same (`served::finished`).
//!
//! A caller whose connection closes once it has sent its request cannot
//! tell whether it was done, and the factory said nothing either way: the
//! work was dropped where it stood, with no event, run or row. A request
//! that came whole is done whole, so that a caller that sends again, by
//! the same key, finds it there rather than doing it a second time.
//!
//! The requests here are written out by hand on a connection of their own,
//! so that the test says when the connection closes.

use std::sync::Arc;

use api::Node;
use serde_json::json;
use tokio::io::AsyncWriteExt;
use tokio::net::TcpStream;

use crate::{Rig, in_time, soon};

/// An instance that keeps what it does and waits to be told to go on: what
/// a daemon started again has to take up.
const WAITS: &str = "blueprint: waits\nsteps:\n  held:\n    do: wait\n    with: { event: shop.go }\n";

/// Sends `body` to `path` as the rig's owner, whole, and closes the
/// connection at once, before anything of the answer is read.
async fn sent_and_left(at: &str, token: &str, path: &str, body: &serde_json::Value) {
    let host = at.trim_start_matches("http://");
    let body = body.to_string();
    let request = format!(
        "POST {path} HTTP/1.1\r\nhost: {host}\r\nauthorization: Bearer {token}\r\n\
         content-type: application/json\r\ncontent-length: {}\r\n\r\n{body}",
        body.len()
    );
    let mut stream = TcpStream::connect(host).await.expect("the node takes a connection");
    stream.write_all(request.as_bytes()).await.expect("the request is sent whole");
    stream.shutdown().await.expect("the connection is closed");
    drop(stream);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_a_caller_sent_whole_is_done_though_it_left_before_the_answer() {
    let rig = Rig::new().await;
    sent_and_left(&rig.url, &rig.token, "/api/emit/shop.left", &json!({ "said": "once" })).await;
    let said = rig.event("shop.left", |event| event.data["said"] == "once").await;
    assert_eq!(said.topic, "shop.left");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_write_held_while_the_daemon_takes_up_is_done_though_its_caller_left() {
    let mut rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let applied = rig.send("/api/apply", json!({ "source": WAITS, "project": "shop" })).await;
    let instance = applied["instance"].as_str().unwrap().to_string();
    rig.event("step.waiting", |event| event.source.instance.as_deref() == Some(instance.as_str())).await;
    rig.stop().await;

    // Started again, held as it is about to take up what it was doing; a
    // write sent meanwhile is held at the door, and its caller leaves.
    let held = Arc::new(api::resuming::Held::default());
    let mut config = rig.config.clone();
    config.held = Some(held.clone());
    let starting = tokio::spawn(Node::start(config));
    let at = format!("http://{}", soon("the start to reach its taking up", held.reached()).await);
    sent_and_left(&at, &rig.token, "/api/emit/shop.go", &json!({ "said": "while it took up" })).await;
    soon("the write to be held", held.holds_one()).await;
    held.go();
    let node = in_time("the node to take up what it was doing", starting).await.unwrap().unwrap();
    rig.url = node.url();
    rig.node = Some(node);

    // Done once it was up, as it would have been had its caller waited:
    // said, and heard by the instance taken up, which goes on.
    let said = rig.event("shop.go", |event| event.data["said"] == "while it took up").await;
    let started = rig.event("system.started", |_| true).await;
    assert!(started.seq < said.seq, "the write was done after the daemon said it was up");
    rig.event("instance.finished", |event| event.source.instance.as_deref() == Some(instance.as_str())).await;
}
