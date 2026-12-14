//! A page's questions answered where they are written (card 1237): a `decide` block's answer kept beside the page,
//! never in its words, in one write with `topic.decided` and a line in the inbox of the page's maker and of whoever
//! the block asks; an answer changed keeps the ones before; an agent never answers for a person, though it replies
//! under a question with a comment and no choice (card 1290); and answering takes
//! what saying something on the page takes.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::kept::person;

const BODY: &str = "# To decide\n\n1. Ship it on Friday?\n\n```decide\nYes | No\nasks: @walls\n```\n\n2. Should a change \
                    restart what runs?\n\n```decide\nname: restart\nMake the change | Restarting is fine\n```\n\n3. \
                    May an agent say?\n\n```decide\nYes | No\nwho: anyone\n```\n";

/// A rig with a project, the page of questions its owner made, and an agent from outside, `walls`, with its key.
async fn rig(label: &str) -> (Rig, String, String) {
    let rig = Rig::owned(Rig::with(label, |_, _| {}).await).await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let invited = rig
        .send("/api/agent/invite", json!({ "name": "walls", "project": "shop", "template": "helper" }))
        .await;
    let joined = json!({ "invitation": invited["invitation"] });
    let (status, joined) = rig.call(Method::POST, "/api/agent/join", None, Some(joined)).await;
    assert_eq!(status, StatusCode::OK, "{joined}");
    let page = rig.send("/api/pages", json!({ "title": "Plans", "body": BODY })).await;
    let id = page["id"].as_str().unwrap().to_string();
    (rig, id, joined["token"].as_str().unwrap().to_string())
}

async fn decide(rig: &Rig, token: &str, page: &str, asked: Value) -> (StatusCode, Value) {
    rig.call(Method::POST, &format!("/api/pages/{page}/decide"), Some(token), Some(asked)).await
}

async fn decided(rig: &Rig, page: &str) -> Vec<Value> {
    rig.read(&format!("/api/pages/{page}/decided")).await["blocks"].as_array().unwrap().clone()
}

async fn inbox(rig: &Rig, token: &str) -> Vec<Value> {
    let (status, found) = rig.call(Method::GET, "/api/inbox?all=true", Some(token), None).await;
    assert_eq!(status, StatusCode::OK, "{found}");
    found["lines"].as_array().unwrap().clone()
}

#[tokio::test]
async fn a_pages_blocks_are_read_in_order_each_with_its_id_question_and_choices() {
    let (rig, page, _) = rig("api-decided-read").await;
    let blocks = decided(&rig, &page).await;
    let ids: Vec<&str> = blocks.iter().map(|one| one["block"].as_str().unwrap()).collect();
    assert_eq!(ids, ["ship-it-on-friday", "restart", "may-an-agent-say"]);
    assert_eq!(blocks[1]["question"], "Should a change restart what runs?");
    assert_eq!(blocks[1]["choices"], json!(["Make the change", "Restarting is fine"]));
    assert_eq!((&blocks[0]["asks"], &blocks[0]["who"]), (&json!(["@walls"]), &json!("people")));
    assert!(blocks.iter().all(|one| one["answer"].is_null() && one["history"] == json!([])));
}

#[tokio::test]
async fn a_choice_is_kept_beside_the_page_with_its_event_and_the_page_is_not_written() {
    let (rig, page, _) = rig("api-decided-kept").await;
    let revisions =
        rig.read(&format!("/api/pages/{page}/revisions")).await["revisions"].as_array().unwrap().len();
    let mark = rig.mark();
    let answered =
        rig.send(&format!("/api/pages/{page}/decide"), json!({ "block": "restart", "choice": "2" })).await;
    assert_eq!(answered["block"]["answer"]["choice"], "Restarting is fine", "{answered}");
    assert_eq!(answered["block"]["answer"]["who"], "Ada", "{answered}");
    let said = rig.event("topic.decided", |event| event.seq > mark).await;
    assert_eq!(said.data["record"], page.as_str());
    assert_eq!(
        (&said.data["block"], &said.data["choice"]),
        (&json!("restart"), &json!("Restarting is fine"))
    );
    assert_eq!((&said.data["nth"], &said.data["title"]), (&json!(1), &json!("Plans")));
    // An answer is no edit: the page says what it said, and has no revision more.
    let read = rig.read(&format!("/api/pages/{page}")).await;
    assert_eq!(read["page"]["data"]["body"], BODY);
    let after =
        rig.read(&format!("/api/pages/{page}/revisions")).await["revisions"].as_array().unwrap().len();
    assert_eq!(after, revisions);
    assert_eq!(decided(&rig, &page).await[1]["answer"]["choice"], "Restarting is fine");
}

#[tokio::test]
async fn a_changed_answer_keeps_the_ones_before_in_its_history_and_a_comment_alone_keeps_the_choice() {
    let (rig, page, _) = rig("api-decided-history").await;
    let path = format!("/api/pages/{page}/decide");
    rig.send(&path, json!({ "block": "ship-it-on-friday", "choice": "yes" })).await;
    rig.send(
        &path,
        json!({ "block": "ship-it-on-friday", "choice": "No", "comment": "Not before the freeze." }),
    )
    .await;
    let last = rig.send(&path, json!({ "block": "ship-it-on-friday", "comment": "Monday instead." })).await;
    let block = &last["block"];
    assert_eq!(block["answer"]["choice"], "No", "{block}");
    let history: Vec<(Value, Value, Value)> = block["history"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| (one["nth"].clone(), one["choice"].clone(), one["comment"].clone()))
        .collect();
    assert_eq!(
        history,
        [
            (json!(1), json!("Yes"), Value::Null),
            (json!(2), json!("No"), json!("Not before the freeze.")),
            (json!(3), Value::Null, json!("Monday instead.")),
        ]
    );
}

#[tokio::test]
async fn the_pages_maker_and_whoever_the_block_asks_are_told_and_not_whoever_answered() {
    let (rig, page, walls) = rig("api-decided-told").await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let nell = person(&rig, "Nell").await;
    let (status, answered) =
        decide(&rig, &nell.token, &page, json!({ "block": "ship-it-on-friday", "choice": "Yes" })).await;
    assert_eq!(status, StatusCode::OK, "{answered}");
    let line = |lines: Vec<Value>| lines.into_iter().find(|line| line["kind"] == "decided");
    let mine = line(inbox(&rig, &rig.token).await).expect("the page's maker is told");
    assert_eq!(mine["says"], "Nell chose Yes on “Ship it on Friday?” in Plans", "{mine}");
    assert_eq!((&mine["place"], &mine["from"]), (&json!(page), &json!(nell.actor)), "{mine}");
    assert_eq!(mine["about"], format!("{page}#ship-it-on-friday"));
    let theirs = line(inbox(&rig, &walls).await).expect("the agent the block asks is told");
    assert_eq!(theirs["says"], mine["says"]);
    assert!(line(inbox(&rig, &nell.token).await).is_none(), "whoever answered is not told");
    // A changed answer raises the same line, once more, with what it says now.
    decide(&rig, &nell.token, &page, json!({ "block": "ship-it-on-friday", "choice": "No" })).await;
    let raised = line(inbox(&rig, &rig.token).await).unwrap();
    assert_eq!((&raised["id"], &raised["count"]), (&mine["id"], &json!(2)), "{raised}");
    assert_eq!(raised["says"], "Nell chose No on “Ship it on Friday?” in Plans");
    // A block that asks nobody tells its page's maker alone.
    decide(&rig, &nell.token, &page, json!({ "block": "restart", "choice": "1" })).await;
    assert_eq!(inbox(&rig, &walls).await.iter().filter(|one| one["kind"] == "decided").count(), 1);
}

#[tokio::test]
async fn an_agent_never_answers_a_block_for_people_and_answers_one_for_anyone() {
    let (rig, page, walls) = rig("api-decided-agent").await;
    let (status, refused) = decide(&rig, &walls, &page, json!({ "block": "restart", "choice": "1" })).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(refused.to_string().contains("an agent never answers for a person"), "{refused}");
    assert!(decided(&rig, &page).await[1]["history"] == json!([]), "nothing was kept");
    let (status, answered) =
        decide(&rig, &walls, &page, json!({ "block": "may-an-agent-say", "choice": "Yes" })).await;
    assert_eq!(status, StatusCode::OK, "{answered}");
    assert_eq!(answered["block"]["answer"]["by"], "agent:walls", "{answered}");
}

#[tokio::test]
async fn a_block_not_on_the_page_a_choice_not_its_own_and_a_reader_alone_are_refused_and_nothing_is_kept() {
    let (rig, page, _) = rig("api-decided-refused").await;
    let (status, refused) =
        rig.post(&format!("/api/pages/{page}/decide"), json!({ "block": "nope", "choice": "Yes" })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(refused.to_string().contains("`restart`"), "the blocks there are are named: {refused}");
    let (status, refused) = rig
        .post(&format!("/api/pages/{page}/decide"), json!({ "block": "restart", "choice": "Maybe" }))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(refused.to_string().contains("`Make the change`"), "{refused}");
    let reader = rig.send("/api/credentials", json!({ "name": "reader", "scopes": ["records:read"] })).await;
    let reader = reader["token"].as_str().unwrap().to_string();
    let (status, refused) = decide(&rig, &reader, &page, json!({ "block": "restart", "choice": "1" })).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(refused.to_string().contains("records:write"), "{refused}");
    assert!(decided(&rig, &page).await.iter().all(|one| one["history"] == json!([])));
}

#[tokio::test]
async fn a_question_in_a_tab_is_found_answered_kept_and_told_as_any_other() {
    let (rig, _, walls) = rig("api-decided-tabbed").await;
    let tabbed = format!(
        "{BODY}\n````tabs\n## Notes\nA quiet day.\n## Vote\nShip it on Friday?\n\n```decide\nYes | No\nasks: \
         @walls\n```\n````\n"
    );
    let made = rig.send("/api/pages", json!({ "title": "Thursday", "body": tabbed })).await;
    let page = made["id"].as_str().unwrap().to_string();
    let blocks = decided(&rig, &page).await;
    let ids: Vec<&str> = blocks.iter().map(|one| one["block"].as_str().unwrap()).collect();
    // The page's order, the one in the tab last, made unique against the same question above it.
    assert_eq!(ids, ["ship-it-on-friday", "restart", "may-an-agent-say", "ship-it-on-friday-2"]);
    assert_eq!(blocks[3]["question"], "Ship it on Friday?");
    let mark = rig.mark();
    let answered = rig
        .send(&format!("/api/pages/{page}/decide"), json!({ "block": "ship-it-on-friday-2", "choice": "No" }))
        .await;
    assert_eq!(answered["block"]["answer"]["choice"], "No", "{answered}");
    let said = rig.event("topic.decided", |event| event.seq > mark).await;
    assert_eq!((&said.data["block"], &said.data["choice"]), (&json!("ship-it-on-friday-2"), &json!("No")));
    assert_eq!(decided(&rig, &page).await[3]["answer"]["choice"], "No");
    let told = inbox(&rig, &walls).await.into_iter().find(|line| line["kind"] == "decided");
    let told = told.expect("whoever the block in the tab asks is told");
    assert_eq!(told["about"], format!("{page}#ship-it-on-friday-2"), "{told}");
}

/// Card 1290: an agent a question asks replies under it with a comment and no choice, kept as the agent's and never
/// as a choice, and whoever made the page and whoever commented there before are told; its choice is refused still.
#[tokio::test]
async fn an_agent_a_question_asks_replies_under_it_and_whoever_asked_there_is_told_but_it_never_chooses() {
    let (rig, page, walls) = rig("api-decided-replied").await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let nell = person(&rig, "Nell").await;
    let asked = json!({ "block": "ship-it-on-friday", "comment": "What does walls recommend?" });
    let (status, said) = decide(&rig, &nell.token, &page, asked).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    // Its choice on a block for people is refused in the same sentence, a comment with it or not, and nothing kept.
    for asked in [
        json!({ "block": "ship-it-on-friday", "choice": "Yes" }),
        json!({ "block": "ship-it-on-friday", "choice": "No", "comment": "No, after the freeze." }),
    ] {
        let (status, refused) = decide(&rig, &walls, &page, asked).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
        assert!(refused.to_string().contains("an agent never answers for a person"), "{refused}");
    }
    assert_eq!(
        decided(&rig, &page).await[0]["history"].as_array().unwrap().len(),
        1,
        "nothing more was kept"
    );
    let mark = rig.mark();
    let reply = json!({ "block": "ship-it-on-friday", "comment": "Monday: the freeze ends Sunday." });
    let (status, replied) = decide(&rig, &walls, &page, reply).await;
    assert_eq!(status, StatusCode::OK, "{replied}");
    let block = &replied["block"];
    assert!(block["answer"].is_null(), "a reply is no answer: {block}");
    let last = &block["history"][1];
    assert_eq!(
        (&last["nth"], &last["by"], &last["who"], &last["choice"], &last["comment"]),
        (
            &json!(2),
            &json!("agent:walls"),
            &json!("walls"),
            &Value::Null,
            &json!("Monday: the freeze ends Sunday.")
        ),
        "{block}"
    );
    let said = rig.event("topic.decided", |event| event.seq > mark).await;
    assert_eq!((&said.data["by"], &said.data["choice"]), (&json!("agent:walls"), &Value::Null));
    // Told as a comment on the page's words is: whoever made the page, and whoever asked under the question.
    let words = "walls commented on “Ship it on Friday?” in Plans: Monday: the freeze ends Sunday.";
    let line = |lines: Vec<Value>| lines.into_iter().find(|line| line["kind"] == "decided");
    for (whose, token) in [("the page's maker", &rig.token), ("whoever asked under it", &nell.token)] {
        let told = line(inbox(&rig, token).await).unwrap_or_else(|| panic!("{whose} is told"));
        assert_eq!((&told["says"], &told["from"]), (&json!(words), &json!("agent:walls")), "{whose}: {told}");
    }
    // The agent was told of Nell's question, and is not told of its own reply.
    let theirs = line(inbox(&rig, &walls).await).expect("the agent the block asks is told of the question");
    assert_eq!(theirs["says"], "Nell commented on “Ship it on Friday?” in Plans: What does walls recommend?");
    // The same reply on a block that asks nobody is kept as well: any agent that may say something on the page may.
    let (status, replied) =
        decide(&rig, &walls, &page, json!({ "block": "restart", "comment": "Restarting is safer." })).await;
    assert_eq!(status, StatusCode::OK, "{replied}");
    assert!(replied["block"]["answer"].is_null(), "{replied}");
}

#[tokio::test]
async fn an_agent_that_may_not_read_the_page_cannot_reply_under_its_question() {
    let (rig, page, _) = rig("api-decided-unread").await;
    let invited = rig.send("/api/agent/invite", json!({ "name": "gate", "scopes": ["board:read"] })).await;
    let joined = json!({ "invitation": invited["invitation"] });
    let (status, joined) = rig.call(Method::POST, "/api/agent/join", None, Some(joined)).await;
    assert_eq!(status, StatusCode::OK, "{joined}");
    let gate = joined["token"].as_str().unwrap().to_string();
    let reply = json!({ "block": "ship-it-on-friday", "comment": "I would ship." });
    let (status, refused) = decide(&rig, &gate, &page, reply).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(decided(&rig, &page).await.iter().all(|one| one["history"] == json!([])), "nothing was kept");
}

/// Card 1372: a page's block that says `many: yes` takes several choices as one answer, kept in the block's order; one
/// that does not takes one.
#[tokio::test]
async fn a_pages_block_that_says_many_takes_several_choices_as_one_answer() {
    let (rig, plans, _) = rig("api-decided-many").await;
    let body = "Which panels?\n\n```decide\nOutline | Inspector | Timeline\nmany: yes\n```\n";
    let page = rig.send("/api/pages", json!({ "title": "Panels", "body": body })).await["id"]
        .as_str()
        .unwrap()
        .to_string();
    let path = format!("/api/pages/{page}/decide");
    let answered = rig.send(&path, json!({ "block": "which-panels", "choice": ["timeline", "1"] })).await;
    let said = &answered["block"]["answer"];
    assert_eq!(
        (&said["choice"], &said["chosen"]),
        (&json!("Outline | Timeline"), &json!(["Outline", "Timeline"]))
    );
    assert_eq!(answered["block"]["many"], true);
    let one = json!({ "block": "restart", "choice": [1, 2] });
    let (status, refused) = rig.post(&format!("/api/pages/{plans}/decide"), one).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
}
