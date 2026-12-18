//! A removed project given back by saying so to the factory's bot in a channel of its workspace
//! (`trash restore <id>`, card 1636): the one form of the command line's `trash` a channel may say. Its request
//! is made where `mw`'s is (`catalogue::trash`), and asked of the daemon's own routes as whoever said it, held to
//! the least of what they hold, what the form may reach (`projects:read`, `projects:write`) and the bot's ceiling.
//! The daemon holds it to a project of the channel's workspace in the same restore; what is said back is for
//! every reader of the channel, and a workspace may switch the form off.

use reqwest::{Method, StatusCode};
use serde_json::json;

use crate::Rig;

/// The usual workspace's id.
async fn usual(rig: &Rig) -> String {
    rig.read("/api/workspaces").await["usual"].as_str().unwrap().to_string()
}

/// A project called `name`, with no fleet, in `workspace` where one is said, and a channel of its own where
/// `talk` says, removed into the Trash whole: what it is called there.
async fn removed(rig: &Rig, name: &str, workspace: Option<&str>, talk: bool) -> String {
    let made = rig.send("/api/projects", json!({ "name": name, "set_up": false })).await;
    let id = made["id"].as_str().unwrap_or_else(|| panic!("{made}")).to_string();
    if let Some(workspace) = workspace {
        let body = Some(json!({ "workspace": workspace }));
        let path = format!("/api/projects/{id}/workspace");
        let (status, moved) = rig.call(Method::PUT, &path, Some(&rig.token), body).await;
        assert_eq!(status, StatusCode::OK, "{moved}");
    }
    if talk {
        rig.send("/api/channels", json!({ "name": format!("{id}-talk"), "project": id })).await;
    }
    let gone = rig.send(&format!("/api/projects/{id}/remove"), json!({})).await;
    gone["trash"].as_str().unwrap_or_else(|| panic!("into the Trash: {gone}")).to_string()
}

/// A key of the owner's that holds `scopes` and nothing else: its token.
async fn key(rig: &Rig, scopes: &[&str]) -> String {
    let made = rig.send("/api/credentials", json!({ "name": "narrow", "scopes": scopes })).await;
    made["token"].as_str().unwrap().to_string()
}

/// Says `words` in `channel` with `token`: the message's id.
async fn say(rig: &Rig, token: &str, channel: &str, words: &str) -> String {
    let body = Some(json!({ "body": words }));
    let path = format!("/api/channels/{channel}/messages");
    let (status, message) = rig.call(Method::POST, &path, Some(token), body).await;
    assert_eq!(status, StatusCode::OK, "{message}");
    message["id"].as_str().unwrap().to_string()
}

/// What the bot answered to the message `id`.
async fn answer_to(rig: &Rig, id: &str) -> String {
    let id = id.to_string();
    let answer = rig
        .event("channel.message", move |event| {
            event.data["reply_to"] == id.as_str()
                && event.data["author"]
                    .as_str()
                    .is_some_and(|author| author.starts_with("bot:") || author.starts_with("conductor:"))
        })
        .await;
    answer.data["body"].as_str().unwrap().to_string()
}

/// Says `words` in `channel` with `token`, and what the bot answered.
async fn asked(rig: &Rig, token: &str, channel: &str, words: &str) -> String {
    let id = say(rig, token, channel, words).await;
    answer_to(rig, &id).await
}

/// Whether the project `id` is there, as the owner reads it.
async fn there(rig: &Rig, id: &str) -> bool {
    rig.call(Method::GET, &format!("/api/projects/{id}"), Some(&rig.token), None).await.0 == StatusCode::OK
}

/// Whether `entry` is in the Trash, as the owner reads it.
async fn trashed(rig: &Rig, entry: &str) -> bool {
    let all = rig.read("/api/trash").await;
    all["trash"].as_array().unwrap().iter().any(|one| one["id"] == entry)
}

#[tokio::test]
async fn a_removed_project_of_the_channels_workspace_is_given_back_by_saying_so_and_the_answer_names_nothing_of_it()
 {
    let rig = Rig::new().await;
    rig.send("/api/channels", json!({ "name": "general" })).await;
    let yard = removed(&rig, "Yard", None, false).await;
    assert!(!there(&rig, "yard").await);

    let answer = asked(&rig, &rig.token, "general", &format!("@conductor trash restore {yard}")).await;
    assert_eq!(answer, format!("`{yard}` is given back: a project of this workspace."));
    assert!(there(&rig, "yard").await, "it is back");
    assert!(!trashed(&rig, &yard).await);
    // Given back by whoever said it, as `mw trash restore` gives it back.
    let back = rig.event("trash.restored", |event| event.data["id"] == yard.as_str()).await;
    let by = back.source.actor.clone().unwrap_or_default();
    assert!(by.starts_with("user:"), "{:?}", back.source);

    // Two readers of the channel: one who opens the project and one who may not read projects. What the second
    // reads in the channel is the same answer, which says nothing of the project but what was said to the bot.
    let reader = key(&rig, &["channels"]).await;
    let (status, _) = rig.call(Method::GET, "/api/projects/yard", Some(&reader), None).await;
    assert_ne!(status, StatusCode::OK, "the reader may not read the project");
    let (status, said) =
        rig.call(Method::GET, "/api/channels/general/messages?limit=50", Some(&reader), None).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let bodies: Vec<&str> =
        said["messages"].as_array().unwrap().iter().filter_map(|one| one["body"].as_str()).collect();
    assert!(bodies.contains(&answer.as_str()), "{bodies:?}");
    assert!(!answer.to_lowercase().contains("yard"), "{answer}");
}

/// Whether the channel `name` is archived, as the owner reads it.
async fn archived(rig: &Rig, name: &str) -> bool {
    !rig.read(&format!("/api/channels/{name}")).await["archived"].is_null()
}

#[tokio::test]
async fn a_project_that_took_channels_or_blueprints_with_it_is_refused_in_a_channel_with_nothing_changed_and_mw_gives_it_back_whole()
 {
    let rig = Rig::new().await;
    rig.send("/api/channels", json!({ "name": "general" })).await;

    // T4, the owner asks for a project that had a channel of its own: refused before anything is written, the
    // entry still in the Trash and its channel still archived, and told what does it.
    let barn = removed(&rig, "Barn", None, true).await;
    let answer = asked(&rig, &rig.token, "general", &format!("@conductor trash restore {barn}")).await;
    assert_eq!(
        answer,
        format!(
            "`{barn}` took channels of its own or blueprints with it, which are not given back from a channel. It \
             is still in the Trash: `{} trash restore {barn}` gives it back whole.",
            brand::CLI
        )
    );
    assert!(!answer.to_lowercase().contains("barn-talk") && !there(&rig, "barn").await);
    assert!(trashed(&rig, &barn).await && archived(&rig, "barn-talk").await);
    assert_eq!(rig.count_of("trash.restored").await, 0);
    // Said again, it is the same: nothing was used up.
    let again = asked(&rig, &rig.token, "general", &format!("@conductor trash restore {barn}")).await;
    assert_eq!(again, answer);

    // T5, then given back by the route as `mw trash restore` asks it: whole, its channel back.
    let (status, whole) = rig
        .call(Method::POST, &format!("/api/trash/{barn}/restore"), Some(&rig.token), Some(json!({})))
        .await;
    assert_eq!(status, StatusCode::OK, "{whole}");
    assert!(whole["left"].is_null(), "{whole}");
    assert!(there(&rig, "barn").await && !archived(&rig, "barn-talk").await);

    // T6, the control: a project removed once and given back so has its channel back the same.
    let dock = removed(&rig, "Dock", None, true).await;
    let (status, whole) = rig
        .call(Method::POST, &format!("/api/trash/{dock}/restore"), Some(&rig.token), Some(json!({})))
        .await;
    assert_eq!((status, &whole["left"]), (StatusCode::OK, &serde_json::Value::Null), "{whole}");
    assert!(!archived(&rig, "dock-talk").await);

    // A project with blueprints applied for it and no channel is refused the same.
    rig.send("/api/projects", json!({ "name": "Mill", "set_up": false })).await;
    rig.board("mill").await;
    let gone = rig.send("/api/projects/mill/remove", json!({})).await;
    // What ran for it is kept to be applied again as it is given back.
    assert!(gone["removed"]["stopped"].as_array().is_some_and(|all| !all.is_empty()), "{gone}");
    let mill = gone["trash"].as_str().unwrap().to_string();
    let answer = asked(&rig, &rig.token, "general", &format!("@conductor trash restore {mill}")).await;
    assert!(
        answer.starts_with(&format!("`{mill}` took channels of its own or blueprints with it")),
        "{answer}"
    );
    assert!(trashed(&rig, &mill).await && !there(&rig, "mill").await);
}

#[tokio::test]
async fn what_did_not_come_back_with_a_project_is_kept_with_it_and_said_to_whoever_may_read_it_and_not_tried_again()
 {
    let rig = Rig::new().await;
    // Given back by a key that may write projects and not channels: its channel cannot be unarchived.
    let barn = removed(&rig, "Barn", None, true).await;
    let narrow = key(&rig, &["projects:read", "projects:write"]).await;
    let (status, back) =
        rig.call(Method::POST, &format!("/api/trash/{barn}/restore"), Some(&narrow), Some(json!({}))).await;
    assert_eq!(status, StatusCode::OK, "{back}");
    let left = back["left"].as_array().cloned().unwrap_or_default();
    assert_eq!(left.len(), 1, "{back}");
    assert!(left[0].as_str().unwrap().contains("still archived"), "{back}");
    let said = rig.event("trash.left", |event| event.data["trash"] == barn.as_str()).await;
    assert_eq!((&said.data["project"], &said.data["left"]), (&json!("barn"), &json!(left)), "{}", said.data);
    let kept = rig.node().app.journal.of(Some("barn")).kv_get("trash-left", &barn).await.unwrap();
    assert_eq!(kept.as_ref().map(|kept| &kept["left"]), Some(&json!(left)), "{kept:?}");
    // Nothing tries it again: the channel stays archived until somebody unarchives it.
    assert_eq!(rig.count_of("trash.left").await, 1);
    assert!(archived(&rig, "barn-talk").await);
}

#[tokio::test]
async fn what_is_asked_is_the_least_of_what_the_poster_holds_what_the_form_reaches_and_the_bots_ceiling() {
    let rig = Rig::new().await;
    rig.send("/api/channels", json!({ "name": "general" })).await;
    let yard = removed(&rig, "Yard", None, false).await;
    let words = format!("@conductor trash restore {yard}");

    // A narrow key under an account that holds everything: refused by the route, by the scope it lacks.
    let narrow = key(&rig, &["channels", "projects:read"]).await;
    let answer = asked(&rig, &narrow, "general", &words).await;
    assert_eq!(answer, format!("You may not give `{yard}` back here (needs `projects:write`)."));
    assert!(!there(&rig, "yard").await && trashed(&rig, &yard).await);

    // A key that cannot read projects is told it is not there, as of anything it cannot see.
    let blind = key(&rig, &["channels"]).await;
    let answer = asked(&rig, &blind, "general", &words).await;
    assert!(answer.contains(&format!("nothing in the Trash of this workspace called `{yard}`")), "{answer}");
    assert!(!there(&rig, "yard").await);

    // The bot narrowed below what the owner holds: it is the bot's ceiling that stands in the way, and is said.
    let holds = json!({ "holds": ["channels:read", "channels:write", "projects:read"] });
    rig.call(Method::PUT, "/api/system/speaker/holds", Some(&rig.token), Some(holds)).await;
    let answer = asked(&rig, &rig.token, "general", &words).await;
    assert!(answer.starts_with("I may not do that: "), "{answer}");
    assert!(answer.contains("`projects:write`, which you hold"), "{answer}");
    assert!(!there(&rig, "yard").await && trashed(&rig, &yard).await);

    // Given its usual again, the owner's word gives it back.
    rig.call(Method::PUT, "/api/system/speaker/holds", Some(&rig.token), Some(json!({ "holds": null })))
        .await;
    let answer = asked(&rig, &rig.token, "general", &words).await;
    assert_eq!(answer, format!("`{yard}` is given back: a project of this workspace."));
}

#[tokio::test]
async fn a_restore_said_in_a_channel_is_held_to_a_project_of_that_channels_workspace() {
    let rig = Rig::new().await;
    rig.send("/api/channels", json!({ "name": "general" })).await;
    let other = rig.send("/api/workspaces", json!({ "name": "Other" })).await;
    let other = other["id"].as_str().unwrap_or_else(|| panic!("{other}")).to_string();

    // A project of another workspace is not there, here.
    let far = removed(&rig, "Far", Some(&other), false).await;
    let answer = asked(&rig, &rig.token, "general", &format!("@conductor trash restore {far}")).await;
    assert!(answer.contains(&format!("nothing in the Trash of this workspace called `{far}`")), "{answer}");
    assert!(!there(&rig, "far").await && trashed(&rig, &far).await);

    // A project's own channel gives back no sibling of the same workspace.
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.send("/api/channels", json!({ "name": "floor", "project": "shop" })).await;
    let yard = removed(&rig, "Yard", None, false).await;
    let answer = asked(&rig, &rig.token, "floor", &format!("@conductor trash restore {yard}")).await;
    assert!(answer.contains("This is the channel of `shop`"), "{answer}");
    assert!(!there(&rig, "yard").await && trashed(&rig, &yard).await);

    // Nor anything that is not a project: a channel of the workspace, removed, stays where it is.
    rig.send("/api/channels", json!({ "name": "old" })).await;
    let (status, gone) = rig.call(Method::DELETE, "/api/channels/old", Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{gone}");
    let old = gone["trash"].as_str().unwrap().to_string();
    let answer = asked(&rig, &rig.token, "general", &format!("@conductor trash restore {old}")).await;
    assert!(answer.contains(&format!("nothing in the Trash of this workspace called `{old}`")), "{answer}");
    assert!(trashed(&rig, &old).await);

    // The daemon holds it so itself, whoever sends the request: a project's channel, a kind beside a project.
    let floor = rig.read("/api/channels/floor").await["id"].as_str().unwrap().to_string();
    let general = rig.read("/api/channels/general").await["id"].as_str().unwrap().to_string();
    // And a workspace other than the channel's, which is not the one whose switches were read for it.
    let home = usual(&rig).await;
    for (only, why) in [
        (json!({ "kind": "project", "channel": floor }), "is the channel of `shop`"),
        (json!({ "kind": "channel", "channel": general }), "only a project"),
        (json!({ "kind": "project", "channel": general, "workspace": other }), "of another workspace"),
    ] {
        let body = Some(json!({ "only": only }));
        let path = format!("/api/trash/{yard}/restore");
        let (status, refused) = rig.call(Method::POST, &path, Some(&rig.token), body).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
        assert!(refused.to_string().contains(why), "{refused}");
        // Held, a refusal says why as a word of its own, which the channel is told by.
        assert_eq!(refused["error"]["reason"], "place", "{refused}");
    }
    assert!(!there(&rig, "yard").await && trashed(&rig, &yard).await);
    // And held to the channel's workspace, given back in it.
    let body = Some(json!({ "only": { "kind": "project", "channel": general, "workspace": home } }));
    let (status, back) =
        rig.call(Method::POST, &format!("/api/trash/{yard}/restore"), Some(&rig.token), body).await;
    assert_eq!(status, StatusCode::OK, "{back}");
    assert!(there(&rig, "yard").await);
}

#[tokio::test]
async fn a_workspace_switches_the_form_off_for_its_channels_and_no_other_trash_command_is_said() {
    let rig = Rig::new().await;
    rig.send("/api/channels", json!({ "name": "general" })).await;
    let home = usual(&rig).await;
    let yard = removed(&rig, "Yard", None, false).await;
    let words = format!("@conductor trash restore {yard}");

    // Switched off by whoever manages the factory, and by nobody else.
    let off = json!({ "workspace": home, "command": "trash restore", "on": false });
    let narrow = key(&rig, &["channels", "projects"]).await;
    let (status, refused) =
        rig.call(Method::PUT, "/api/system/speaker/commands", Some(&narrow), Some(off.clone())).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    let (status, now) =
        rig.call(Method::PUT, "/api/system/speaker/commands", Some(&rig.token), Some(off)).await;
    assert_eq!(status, StatusCode::OK, "{now}");
    assert_eq!(now["off"], json!(["trash restore"]), "{now}");
    let shown = rig.read("/api/system/speaker").await;
    assert_eq!(shown["off"][&home], json!(["trash restore"]), "{shown}");
    // What is not a form a channel may say is not switched.
    let odd = json!({ "workspace": home, "command": "trash forget", "on": false });
    let (status, refused) =
        rig.call(Method::PUT, "/api/system/speaker/commands", Some(&rig.token), Some(odd)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");

    let answer = asked(&rig, &rig.token, "general", &words).await;
    assert!(answer.contains("`trash restore` is switched off in this workspace's channels"), "{answer}");
    assert!(!there(&rig, "yard").await && trashed(&rig, &yard).await);

    // The rest of the Trash is the command line's: listing it, and deleting for good, are not done here.
    let answer = asked(&rig, &rig.token, "general", "@conductor trash").await;
    assert!(!answer.contains(&yard) && !answer.to_lowercase().contains("yard"), "{answer}");
    asked(&rig, &rig.token, "general", &format!("@conductor trash forget {yard}")).await;
    assert!(trashed(&rig, &yard).await, "nothing is deleted for good from a channel");

    // On again, it is said and done.
    let on = json!({ "workspace": home, "command": "trash restore", "on": true });
    let (status, now) =
        rig.call(Method::PUT, "/api/system/speaker/commands", Some(&rig.token), Some(on)).await;
    assert_eq!((status, &now["off"]), (StatusCode::OK, &json!([])), "{now}");
    let answer = asked(&rig, &rig.token, "general", &words).await;
    assert_eq!(answer, format!("`{yard}` is given back: a project of this workspace."));
}

#[tokio::test]
async fn a_quoted_command_is_not_done_and_a_name_in_the_words_is_never_who_asks() {
    let rig = Rig::new().await;
    rig.send("/api/channels", json!({ "name": "general" })).await;
    let yard = removed(&rig, "Yard", None, false).await;
    let reader = key(&rig, &["channels"]).await;

    // Somebody who may not give it back quotes the owner's word: quoted, it is shown and not said.
    let quote = say(&rig, &reader, "general", &format!("> @conductor trash restore {yard}\nshall we?")).await;
    // Nor does naming somebody else make it theirs.
    let answer =
        asked(&rig, &reader, "general", &format!("@conductor trash restore {yard} --as ada@example.com"))
            .await;
    assert!(answer.contains("`--as` is not something `trash restore` takes"), "{answer}");
    let answer = asked(&rig, &reader, "general", &format!("@conductor trash restore {yard}")).await;
    assert!(answer.contains(&format!("nothing in the Trash of this workspace called `{yard}`")), "{answer}");
    assert!(!there(&rig, "yard").await && trashed(&rig, &yard).await);
    let said = rig.read("/api/channels/general/messages?limit=50").await;
    let to_quote =
        said["messages"].as_array().unwrap().iter().filter(|one| one["reply_to"] == quote.as_str());
    assert_eq!(to_quote.count(), 0, "{said}");
}
