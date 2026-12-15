//! Long lists of choices (cards 1479 and 1480): a question's choices put under headings (`group:`), answered by its
//! group and words; as many choices as the factory's `decide.most` says, a hundred where nobody says, raised by
//! whoever holds `admin` and said as `decide.tuned`; and the conductor's soft rule, which answers an agent that asks
//! with more choices under no heading than `decide.group_after` says, under its message, and lets the block stand.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::kept::say;

/// A rig whose owner made the channel `orchard`, and an agent from outside, `walls`, a member of it, with its key.
async fn rig(label: &str) -> (Rig, String) {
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
    (rig, walls)
}

/// A question of `count` choices, one a line, in `groups` groups (none under any heading where `groups` is 0).
fn asked(count: usize, groups: usize) -> String {
    let mut lines = Vec::new();
    for nth in 0..count {
        if groups > 0 && nth % (count / groups) == 0 && nth / (count / groups) < groups {
            lines.push(format!("group: Group {}", nth / (count / groups) + 1));
        }
        lines.push(format!("Choice {}", nth + 1));
    }
    format!("Which one?\n\n```decide\nname: which\n{}\n```\n", lines.join("\n"))
}

async fn questions(rig: &Rig, message: &str) -> Vec<Value> {
    rig.read(&format!("/api/messages/{message}/decided")).await["blocks"].as_array().unwrap().clone()
}

async fn answer(rig: &Rig, message: &str, choice: &str) -> (StatusCode, Value) {
    let asked = json!({ "block": "which", "choice": choice });
    rig.call(Method::POST, &format!("/api/messages/{message}/decide"), Some(&rig.token), Some(asked)).await
}

#[tokio::test]
async fn a_question_of_forty_choices_in_five_groups_is_read_grouped_and_answered_by_its_group_and_words() {
    let (rig, walls) = rig("api-msglong-groups").await;
    let message = say(&rig, &walls, "orchard", json!({ "body": asked(40, 5) })).await;
    let block = questions(&rig, &message).await[0].clone();
    assert!(block["wrong"].is_null(), "{block}");
    assert_eq!(block["choices"].as_array().unwrap().len(), 40);
    let groups = block["groups"].as_array().unwrap();
    assert_eq!(groups.len(), 5);
    assert_eq!((&groups[2]["name"], groups[2]["choices"].as_array().unwrap().len()), (&json!("Group 3"), 8));
    // By its group's and its words, whatever their capitals.
    let (status, answered) = answer(&rig, &message, "group 3/choice 18").await;
    assert_eq!(status, StatusCode::OK, "{answered}");
    assert_eq!(answered["block"]["answer"]["choice"], "Choice 18");
    // A choice not in the group named is none.
    let (status, refused) = answer(&rig, &message, "Group 1/Choice 18").await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
}

#[tokio::test]
async fn a_question_of_more_choices_than_the_factory_says_is_refused_naming_the_setting_until_it_is_raised() {
    let (rig, walls) = rig("api-msglong-most").await;
    let settings = rig.read("/api/decide/settings").await;
    let value = |read: &Value, name: &str| {
        read["settings"].as_array().unwrap().iter().find(|one| one["name"] == name).unwrap()["value"].clone()
    };
    assert_eq!(
        (
            value(&settings, "decide.most"),
            value(&settings, "decide.find_after"),
            value(&settings, "decide.group_after")
        ),
        (json!(100), json!(12), json!(10))
    );
    let message = say(&rig, &walls, "orchard", json!({ "body": asked(101, 0) })).await;
    let block = questions(&rig, &message).await[0].clone();
    assert!(block["wrong"].as_str().unwrap().contains("`decide.most`"), "{block}");
    let (status, refused) = answer(&rig, &message, "Choice 101").await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(refused.to_string().contains("decide.most"), "{refused}");

    // Changed by whoever holds `admin` alone: the agent is refused.
    let (status, _) =
        rig.call(Method::PUT, "/api/decide/settings", Some(&walls), Some(json!({ "most": 150 }))).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, wrong) =
        rig.call(Method::PUT, "/api/decide/settings", Some(&rig.token), Some(json!({ "most": 1 }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{wrong}");
    let mark = rig.mark();
    let (status, raised) = rig
        .call(Method::PUT, "/api/decide/settings", Some(&rig.token), Some(json!({ "decide.most": 150 })))
        .await;
    assert_eq!(status, StatusCode::OK, "{raised}");
    assert_eq!(value(&raised, "decide.most"), json!(150));
    let tuned = rig.event("decide.tuned", move |event| event.seq > mark).await;
    assert_eq!(tuned.data["most"], 150);
    let (status, answered) = answer(&rig, &message, "Choice 101").await;
    assert_eq!(status, StatusCode::OK, "{answered}");
    // Back to its default, and read so by anybody signed in.
    let (status, _) =
        rig.call(Method::PUT, "/api/decide/settings", Some(&rig.token), Some(json!({ "most": null }))).await;
    assert_eq!(status, StatusCode::OK);
    let (status, read) = rig.call(Method::GET, "/api/decide/settings", Some(&walls), None).await;
    assert_eq!((status, value(&read, "decide.most")), (StatusCode::OK, json!(100)));
}

#[tokio::test]
async fn the_conductor_suggests_headings_under_an_agents_message_of_many_choices_under_none_and_the_block_stands()
 {
    let (rig, walls) = rig("api-msglong-conductor").await;
    let mark = rig.mark();
    let message = say(&rig, &walls, "orchard", json!({ "body": asked(14, 0) })).await;
    let under = message.clone();
    let note = rig
        .event("channel.message", move |event| event.seq > mark && event.data["thread"] == under.as_str())
        .await;
    let body = note.data["body"].as_str().unwrap();
    assert!(body.starts_with("@walls ") && body.contains("14 choices") && body.contains("group:"), "{body}");
    assert_ne!(note.data["author_kind"], "agent");
    assert!(note.data["mentions"].to_string().contains("walls"), "{}", note.data);
    // The block stands as it was posted, and is answered as it is.
    let (status, answered) = answer(&rig, &message, "Choice 14").await;
    assert_eq!(status, StatusCode::OK, "{answered}");
}
