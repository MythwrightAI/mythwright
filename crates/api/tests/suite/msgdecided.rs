//! A question asked in a channel's message, answered where it is said (card 1372): a `decide` block of a message's
//! words, read as a page's is, made pressable by whoever it asks; its answer kept beside the message, never in its
//! words, in one write with `channel.decided` and a line in the inbox of whoever asked; an answer changed keeps the
//! ones before; `many` takes several choices; an agent never answers for a person; and answering takes what writing
//! in the channel takes.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::kept::{key, person, say};

const ASKED: &str = "Which store should the editor keep its files in?\n\n```decide\nname: store\nFiles on disk | \
                     A database\n```\n\nWhich panels should it open with?\n\n```decide\nOutline | Inspector | \
                     Timeline\nmany: yes\n```\n\nMay an agent say?\n\n```decide\nYes | No\nwho: anyone\n```\n";

/// A rig whose owner (Ada) made the channel `orchard`, an agent from outside, `walls`, with its key, and the message
/// it asked its questions in.
async fn rig(label: &str) -> (Rig, String, String) {
    let rig = Rig::owned(Rig::with(label, |_, _| {}).await).await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let invited = rig
        .send("/api/agent/invite", json!({ "name": "walls", "project": "shop", "template": "helper" }))
        .await;
    let joined = json!({ "invitation": invited["invitation"] });
    let (status, joined) = rig.call(Method::POST, "/api/agent/join", None, Some(joined)).await;
    assert_eq!(status, StatusCode::OK, "{joined}");
    let walls = joined["token"].as_str().unwrap().to_string();
    rig.send("/api/channels", json!({ "name": "orchard" })).await;
    rig.send("/api/channels/orchard/members", json!({ "actor": "agent:walls" })).await;
    let message = say(&rig, &walls, "orchard", json!({ "body": ASKED })).await;
    (rig, message, walls)
}

async fn answer(rig: &Rig, token: &str, message: &str, asked: Value) -> (StatusCode, Value) {
    rig.call(Method::POST, &format!("/api/messages/{message}/decide"), Some(token), Some(asked)).await
}

async fn questions(rig: &Rig, message: &str) -> Vec<Value> {
    rig.read(&format!("/api/messages/{message}/decided")).await["blocks"].as_array().unwrap().clone()
}

async fn inbox(rig: &Rig, token: &str) -> Vec<Value> {
    let (status, found) = rig.call(Method::GET, "/api/inbox?all=true", Some(token), None).await;
    assert_eq!(status, StatusCode::OK, "{found}");
    found["lines"].as_array().unwrap().clone()
}

fn told(lines: Vec<Value>) -> Option<Value> {
    lines.into_iter().find(|line| line["kind"] == "decided")
}

#[tokio::test]
async fn a_messages_questions_are_read_with_it_in_order_each_with_its_id_question_and_choices() {
    let (rig, message, _) = rig("api-msgdecided-read").await;
    let blocks = questions(&rig, &message).await;
    let ids: Vec<&str> = blocks.iter().map(|one| one["block"].as_str().unwrap()).collect();
    assert_eq!(ids, ["store", "which-panels-should-it-open-with", "may-an-agent-say"]);
    assert_eq!(blocks[0]["question"], "Which store should the editor keep its files in?");
    assert_eq!(blocks[1]["choices"], json!(["Outline", "Inspector", "Timeline"]));
    assert_eq!((&blocks[1]["many"], &blocks[0]["many"]), (&json!(true), &json!(false)));
    assert_eq!((&blocks[0]["who"], &blocks[2]["who"]), (&json!("people"), &json!("anyone")));
    assert!(blocks.iter().all(|one| one["answer"].is_null() && one["history"] == json!([])));
    // The channel's messages carry them too, as the client draws them; a message that asks nothing carries none.
    let plain = say(&rig, &rig.token, "orchard", json!({ "body": "Nothing to decide here." })).await;
    let read = rig.read("/api/channels/orchard/messages").await;
    let all = read["messages"].as_array().unwrap();
    let carried = |id: &str| all.iter().find(|one| one["id"] == id).unwrap()["decided"].clone();
    assert_eq!(carried(&message).as_array().map(Vec::len), Some(3));
    assert!(carried(&plain).is_null(), "{read}");
}

#[tokio::test]
async fn a_choice_is_kept_beside_the_message_with_its_event_and_whoever_asked_is_told_and_not_whoever_answered()
 {
    let (mut rig, message, walls) = rig("api-msgdecided-kept").await;
    let mark = rig.mark();
    let answered = rig
        .send(&format!("/api/messages/{message}/decide"), json!({ "block": "store", "choice": "2" }))
        .await;
    let block = &answered["block"];
    assert_eq!(
        (&block["answer"]["choice"], &block["answer"]["who"]),
        (&json!("A database"), &json!("Ada")),
        "{block}"
    );
    let said = rig.event("channel.decided", |event| event.seq > mark).await;
    assert_eq!((&said.data["id"], &said.data["block"]), (&json!(message), &json!("store")));
    assert_eq!(
        (&said.data["choice"], &said.data["nth"], &said.data["name"]),
        (&json!("A database"), &json!(1), &json!("orchard"))
    );
    // An answer is no edit: the message says what it said.
    let read = rig.read("/api/channels/orchard/messages").await;
    let kept = read["messages"].as_array().unwrap().iter().find(|one| one["id"] == message).unwrap().clone();
    assert_eq!(kept["body"], ASKED.trim_end());
    assert_eq!(kept["decided"][0]["answer"]["choice"], "A database");
    // The agent that asked is told in its inbox, opening the channel; whoever answered is not.
    let line = told(inbox(&rig, &walls).await).expect("whoever asked is told");
    assert_eq!(
        line["says"],
        "Ada chose A database on “Which store should the editor keep its files in?” in #orchard",
        "{line}"
    );
    assert_eq!(
        (&line["why"], &line["about"]),
        (&json!("message"), &json!(format!("{message}#store"))),
        "{line}"
    );
    let channel = rig.read("/api/channels/orchard").await["id"].clone();
    assert_eq!(line["place"], channel, "{line}");
    assert!(line["from"].as_str().is_some_and(|from| from.starts_with("user:")), "{line}");
    assert!(told(inbox(&rig, &rig.token).await).is_none(), "whoever answered is not told");
    // After a restart the answer is where it was.
    rig.restart().await;
    assert_eq!(questions(&rig, &message).await[0]["answer"]["choice"], "A database");
}

#[tokio::test]
async fn a_changed_answer_keeps_the_ones_before_and_words_of_ones_own_are_kept_and_told() {
    let (rig, message, walls) = rig("api-msgdecided-history").await;
    let path = format!("/api/messages/{message}/decide");
    rig.send(&path, json!({ "block": "store", "choice": "files on disk" })).await;
    rig.send(&path, json!({ "block": "store", "choice": "A database", "comment": "SQLite, one file." }))
        .await;
    let last = rig.send(&path, json!({ "block": "store", "comment": "Or both, later." })).await;
    let block = &last["block"];
    assert_eq!(block["answer"]["choice"], "A database", "words alone change no choice: {block}");
    let history: Vec<(Value, Value, Value)> = block["history"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| (one["nth"].clone(), one["choice"].clone(), one["comment"].clone()))
        .collect();
    assert_eq!(
        history,
        [
            (json!(1), json!("Files on disk"), Value::Null),
            (json!(2), json!("A database"), json!("SQLite, one file.")),
            (json!(3), Value::Null, json!("Or both, later.")),
        ]
    );
    // One line a question, raised by each answer, in the words of the last.
    let line = told(inbox(&rig, &walls).await).unwrap();
    assert_eq!(line["count"], 3, "{line}");
    assert_eq!(
        line["says"],
        "Ada commented on “Which store should the editor keep its files in?” in #orchard: Or both, later."
    );
}

#[tokio::test]
async fn many_takes_several_choices_and_a_question_of_one_refuses_more() {
    let (rig, message, _) = rig("api-msgdecided-many").await;
    let panels = "which-panels-should-it-open-with";
    let (status, answered) =
        answer(&rig, &rig.token, &message, json!({ "block": panels, "choice": ["Timeline", "outline"] }))
            .await;
    assert_eq!(status, StatusCode::OK, "{answered}");
    // Kept in the block's order, between ` | `.
    let said = &answered["block"]["answer"];
    assert_eq!(
        (&said["choice"], &said["chosen"]),
        (&json!("Outline | Timeline"), &json!(["Outline", "Timeline"]))
    );
    let (status, answered) =
        answer(&rig, &rig.token, &message, json!({ "block": panels, "choice": "2 | 3" })).await;
    assert_eq!(
        (status, &answered["block"]["answer"]["chosen"]),
        (StatusCode::OK, &json!(["Inspector", "Timeline"]))
    );
    let (status, refused) =
        answer(&rig, &rig.token, &message, json!({ "block": "store", "choice": ["1", "2"] })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(refused.to_string().contains("takes one choice"), "{refused}");
    assert!(questions(&rig, &message).await[0]["history"] == json!([]), "nothing was kept");
}

#[tokio::test]
async fn an_agent_never_answers_a_question_for_people_and_answers_one_for_anyone() {
    let (rig, message, walls) = rig("api-msgdecided-agent").await;
    let (status, refused) = answer(&rig, &walls, &message, json!({ "block": "store", "choice": "1" })).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(refused.to_string().contains("an agent never answers for a person"), "{refused}");
    // It replies under one with words and no choice, which answer nothing.
    let (status, replied) =
        answer(&rig, &walls, &message, json!({ "block": "store", "comment": "A database scales better." }))
            .await;
    assert_eq!((status, &replied["block"]["answer"]), (StatusCode::OK, &Value::Null), "{replied}");
    let (status, answered) =
        answer(&rig, &walls, &message, json!({ "block": "may-an-agent-say", "choice": "Yes" })).await;
    assert_eq!(status, StatusCode::OK, "{answered}");
    assert_eq!(answered["block"]["answer"]["by"], "agent:walls", "{answered}");
}

#[tokio::test]
async fn a_reader_alone_a_stranger_to_a_kept_channel_and_what_is_no_question_are_refused_and_nothing_is_kept()
{
    let (rig, message, _) = rig("api-msgdecided-refused").await;
    let (status, refused) =
        answer(&rig, &rig.token, &message, json!({ "block": "nope", "choice": "1" })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(refused.to_string().contains("the message has no `decide` block `nope`"), "{refused}");
    assert!(refused.to_string().contains("`store`"), "the blocks there are named: {refused}");
    let (status, refused) =
        answer(&rig, &rig.token, &message, json!({ "block": "store", "choice": "Maybe" })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    let reads = key(&rig, &rig.token, &["channels:read"]).await;
    let (status, refused) = answer(&rig, &reads, &message, json!({ "block": "store", "choice": "1" })).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(refused.to_string().contains("channels:write"), "{refused}");
    // A message of a channel kept to its members is nothing to whoever is not one of them.
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let (mira, nell) = (person(&rig, "Mira").await, person(&rig, "Nell").await);
    let made = json!({ "name": "Pay review", "kept": true });
    let (_, made) = rig.call(Method::POST, "/api/channels", Some(&mira.token), Some(made)).await;
    let kept = say(&rig, &mira.token, made["id"].as_str().unwrap(), json!({ "body": ASKED })).await;
    let (status, _) = answer(&rig, &nell.token, &kept, json!({ "block": "store", "choice": "1" })).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(questions(&rig, &message).await.iter().all(|one| one["history"] == json!([])));
}

#[tokio::test]
async fn answers_go_into_the_trash_with_their_channel_and_come_back_with_it() {
    let (rig, message, _) = rig("api-msgdecided-trash").await;
    rig.send(&format!("/api/messages/{message}/decide"), json!({ "block": "store", "choice": "1" })).await;
    let channel = rig.read("/api/channels/orchard").await["id"].as_str().unwrap().to_string();
    let (status, gone) =
        rig.call(Method::DELETE, &format!("/api/channels/{channel}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{gone}");
    let (status, _) =
        rig.call(Method::GET, &format!("/api/messages/{message}/decided"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    rig.send(&format!("/api/trash/{}/restore", gone["trash"].as_str().unwrap()), json!({})).await;
    assert_eq!(questions(&rig, &message).await[0]["answer"]["choice"], "Files on disk");
}

/// Card 1377: an interview's question of twelve features, several of them one answer, asked in a message and
/// answered there; as many choices as the factory's `decide.most` says (card 1479), here sixteen, one more leaving the
/// block unanswerable as written.
#[tokio::test]
async fn a_question_of_up_to_the_factorys_most_choices_is_answered_in_its_message_and_one_of_more_is_not() {
    let (rig, _, _) = rig("api-msgdecided-sixteen").await;
    let (status, set) =
        rig.call(Method::PUT, "/api/decide/settings", Some(&rig.token), Some(json!({ "most": 16 }))).await;
    assert_eq!(status, StatusCode::OK, "{set}");
    let features =
        "Layers\nUndo\nExport\nThemes\nGrid\nSnap\nZoom\nRulers\nGuides\nComments\nHistory\nSearch";
    let letters: Vec<String> = (b'A'..=b'Q').map(|one| char::from(one).to_string()).collect();
    let body = format!(
        "Which features first?\n\n```decide\n{features}\nmany: yes\n```\n\nWhich letter?\n\n```decide\n{}\n```\n\n\
         Too many?\n\n```decide\n{}\n```\n",
        letters[..16].join(" | "),
        letters.join(" | ")
    );
    let message = say(&rig, &rig.token, "orchard", json!({ "body": body })).await;
    let blocks = questions(&rig, &message).await;
    assert_eq!(blocks[0]["choices"].as_array().map(Vec::len), Some(12), "{blocks:?}");
    assert_eq!(blocks[1]["choices"].as_array().map(Vec::len), Some(16), "{blocks:?}");
    let asked = json!({ "block": "which-features-first", "choice": "12 | 1 | Grid" });
    let (status, answered) = answer(&rig, &rig.token, &message, asked).await;
    assert_eq!(status, StatusCode::OK, "{answered}");
    assert_eq!(answered["block"]["answer"]["chosen"], json!(["Layers", "Grid", "Search"]));
    let (status, answered) =
        answer(&rig, &rig.token, &message, json!({ "block": "which-letter", "choice": "16" })).await;
    assert_eq!((status, &answered["block"]["answer"]["chosen"]), (StatusCode::OK, &json!(["P"])));
    let (status, refused) =
        answer(&rig, &rig.token, &message, json!({ "block": "too-many", "choice": "1" })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(refused.to_string().contains("offers 2 to 16 choices"), "{refused}");
}
