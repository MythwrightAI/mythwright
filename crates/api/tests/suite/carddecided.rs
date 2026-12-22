//! Card questions keep their own history without editing or moving the card.

use reqwest::{Method, StatusCode};
use serde_json::json;

use crate::Rig;

const DETAILS: &str = "Which cover?\n\n```decide\nname: cover\nA ![front](a.png) | B ![back](b.png)\n```\n\nWhich size?\n\n```decide\nSmall | Large\nwho: anyone\n```";
const ANSWER: &str = "/api/board/items/shop-1/decide";
const QUESTIONS: &str = "/api/board/items/shop-1/decided";

async fn board(label: &str) -> Rig {
    let rig = Rig::owned(Rig::with(label, |_, _| {}).await).await;
    rig.send("/api/projects", json!({"name":"Shop","set_up":false})).await;
    rig.board("shop").await;
    rig
}

#[tokio::test]
async fn two_questions_are_answered_and_the_author_is_told_and_the_answers_survive_a_restart() {
    let mut rig = board("api-carddecided").await;
    let invited =
        rig.send("/api/agent/invite", json!({"name":"walls","project":"shop","template":"helper"})).await;
    let (status, joined) = rig
        .call(Method::POST, "/api/agent/join", None, Some(json!({"invitation":invited["invitation"]})))
        .await;
    assert_eq!(status, StatusCode::OK, "{joined}");
    let agent = joined["token"].as_str().unwrap();
    let card = json!({"title":"Print","body":DETAILS});
    let (status, made) = rig.call(Method::POST, "/api/board/shop/items", Some(agent), Some(card)).await;
    assert!(status.is_success(), "{made}");
    let before = rig.read("/api/board/items/shop-1").await;
    let read = rig.read(QUESTIONS).await;
    assert_eq!(read["blocks"][0]["question"], "Which cover?");
    assert_eq!(read["blocks"][0]["choices"][1], "B ![back](b.png)");
    let choose = json!({"block":"cover","choice":"2"});
    let (status, refused) = rig.call(Method::POST, ANSWER, Some(agent), Some(choose.clone())).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(refused.to_string().contains("an agent never answers for a person"));
    let comment = json!({"block":"cover","comment":"Try B"});
    let (status, replied) = rig.call(Method::POST, ANSWER, Some(agent), Some(comment)).await;
    assert_eq!(status, StatusCode::OK, "{replied}");
    assert!(replied["block"]["answer"].is_null());
    let mark = rig.mark();
    let answer = rig.send(ANSWER, choose).await;
    assert_eq!(answer["block"]["answer"]["choice"], "B ![back](b.png)");
    let event = rig.event("board.item.decided", |event| event.seq > mark).await;
    assert_eq!(event.data["id"], "shop-1");
    assert_eq!(event.data["nth"], 2);
    let (_, inbox) = rig.call(Method::GET, "/api/inbox?all=true", Some(agent), None).await;
    let line = inbox["lines"].as_array().unwrap().iter().find(|line| line["kind"] == "decided").unwrap();
    assert_eq!(line["about"], "shop-1#cover");
    assert_eq!(line["place"], "shop-1");
    assert!(line["says"].as_str().unwrap().contains("Ada chose B"));
    let size = json!({"block":"which-size","choice":"large"});
    let (status, answered) = rig.call(Method::POST, ANSWER, Some(agent), Some(size)).await;
    assert_eq!(status, StatusCode::OK, "{answered}");
    assert_eq!(rig.read("/api/board/items/shop-1").await, before);
    rig.restart().await;
    let read = rig.read(QUESTIONS).await;
    assert_eq!(read["blocks"][0], answer["block"]);
    assert_eq!(read["blocks"][0]["history"][0]["comment"], "Try B");
    assert_eq!(read["blocks"][1]["answer"]["choice"], "Large");
    assert_eq!(read["blocks"][1]["answer"]["by"], "agent:walls");
}

#[tokio::test]
async fn a_card_without_a_question_refuses_an_answer_and_stays_as_it_was() {
    let rig = board("api-carddecided-plain").await;
    rig.send("/api/board/shop/items", json!({"title":"Plain"})).await;
    let before = rig.read("/api/board/items/shop-1").await;
    let (status, refused) = rig.post(ANSWER, json!({"block":"cover","choice":"1"})).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert_eq!(rig.read(QUESTIONS).await["blocks"], json!([]));
    assert_eq!(rig.read("/api/board/items/shop-1").await, before);
}

#[tokio::test]
async fn changing_a_choice_keeps_the_history_and_a_reader_cannot_answer() {
    let rig = board("api-carddecided-history").await;
    rig.send("/api/board/shop/items", json!({"title":"Print","body":DETAILS})).await;
    let reader = crate::kept::key(&rig, &rig.token, &["board:read"]).await;
    let first = json!({"block":"cover","choice":1});
    let (status, refused) = rig.call(Method::POST, ANSWER, Some(&reader), Some(first.clone())).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    rig.send(ANSWER, first).await;
    rig.send(ANSWER, json!({"block":"cover","choice":2})).await;
    rig.send(ANSWER, json!({"block":"cover","comment":"Final"})).await;
    let (status, read) = rig.call(Method::GET, QUESTIONS, Some(&reader), None).await;
    assert_eq!(status, StatusCode::OK, "{read}");
    let block = &read["blocks"][0];
    assert_eq!(block["answer"]["choice"], "B ![back](b.png)");
    assert_eq!(block["history"][0]["choice"], "A ![front](a.png)");
    assert_eq!(block["history"][2]["comment"], "Final");
    assert_eq!(block["history"].as_array().unwrap().len(), 3);
}
