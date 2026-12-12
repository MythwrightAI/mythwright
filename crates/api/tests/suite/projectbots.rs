//! Each project's bot: in a project's channels the factory's bot is that
//! project's conductor (`conductor:<project>`, "Shop conductor"), and in a
//! channel of no project it is the factory's own. What it says, where it is
//! a member, what it is called by and what it answers follow from the
//! channel; what was said before keeps the name it was said under.

use serde_json::{Value, json};

use crate::Rig;
use crate::conductors::conducted;

/// Says `body` in `channel` from a blueprint's step that names no bot, applied for `project` (none: nobody's).
pub(crate) async fn said_by_a_step(rig: &Rig, channel: &str, project: Option<&str>, body: &str) {
    let source = format!(
        "blueprint: says\npermissions: [channels]\nsteps:\n  say: {{ do: channel.post, with: {{ channel: {channel}, body: \"{body}\" }} }}\n"
    );
    let mut asked = json!({ "source": source, "wait": true, "key": format!("says-{channel}") });
    if let Some(project) = project {
        asked["project"] = json!(project);
    }
    let applied = rig.send("/api/apply", asked).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
}

async fn messages(rig: &Rig, channel: &str) -> Vec<Value> {
    rig.read(&format!("/api/channels/{channel}/messages?limit=200")).await["messages"]
        .as_array()
        .unwrap()
        .clone()
}

/// The channel's members, by actor, with what each is called.
async fn members(rig: &Rig, channel: &str) -> Vec<(String, String)> {
    let all = rig.read("/api/channels").await;
    let found =
        all["channels"].as_array().unwrap().iter().find(|one| one["id"] == channel || one["name"] == channel);
    let found = found.unwrap_or_else(|| panic!("no channel {channel}: {all}"));
    let listed = found["members"].as_array().unwrap();
    listed
        .iter()
        .map(|one| (one["actor"].as_str().unwrap().into(), one["name"].as_str().unwrap().into()))
        .collect()
}

fn has(members: &[(String, String)], actor: &str) -> bool {
    members.iter().any(|(one, _)| one == actor)
}

/// A factory with the project Shop, its conductor up, and a channel of it, `counter`, and one of nobody's, `general`.
async fn shop() -> Rig {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    conducted(&rig, "shop").await;
    rig.send("/api/channels", json!({ "name": "counter", "project": "shop" })).await;
    rig.send("/api/channels", json!({ "name": "general" })).await;
    rig
}

#[tokio::test]
async fn in_a_projects_channel_the_factorys_bot_speaks_as_that_projects_conductor_and_elsewhere_as_itself() {
    let rig = shop().await;
    said_by_a_step(&rig, "counter", Some("shop"), "The till is open.").await;
    said_by_a_step(&rig, "general", None, "Good morning.").await;
    let counter = messages(&rig, "counter").await;
    let last = counter.last().unwrap();
    assert_eq!(
        (last["author"].as_str(), last["author_name"].as_str()),
        (Some("conductor:shop"), Some("Shop conductor"))
    );
    let general = messages(&rig, "general").await;
    let last = general.last().unwrap();
    assert_eq!(
        (last["author"].as_str(), last["author_name"].as_str()),
        (Some("bot:conductor"), Some("conductor"))
    );
    // Each is a member where it spoke, and the other is not.
    let (counter, general) = (members(&rig, "counter").await, members(&rig, "general").await);
    assert!(has(&counter, "conductor:shop") && !has(&counter, "bot:conductor"), "{counter:?}");
    assert!(has(&general, "bot:conductor") && !has(&general, "conductor:shop"), "{general:?}");

    // Called something else, every conductor follows the bot's name; what was said keeps the name it was said under.
    let (status, called) = rig.post("/api/system/speaker", json!({ "name": "foreman" })).await;
    assert!(status.is_success(), "{called}");
    let counter = members(&rig, "counter").await;
    assert!(counter.contains(&("conductor:shop".to_string(), "Shop foreman".to_string())), "{counter:?}");
    assert_eq!(messages(&rig, "counter").await.last().unwrap()["author_name"], "Shop conductor");

    // Listed among the bots before the others, as what its channel's project's conductor runs.
    let bots = rig.read("/api/bots").await;
    let first = &bots["bots"][0];
    assert_eq!(
        (first["kind"].as_str(), first["answers"].as_str()),
        (Some("conductor"), Some("@shop-foreman")),
        "{bots}"
    );
    assert!(first["blueprint"].as_str().is_some_and(|name| name.starts_with("std/conductor@")), "{bots}");
}

#[tokio::test]
async fn a_projects_conductor_answers_to_its_own_name_and_to_the_bots_in_its_channels_and_a_bot_may_take_neither()
 {
    let rig = shop().await;
    for asked in ["@shop-conductor help", "@conductor help"] {
        let said = rig.send("/api/channels/counter/messages", json!({ "body": asked })).await;
        let id = said["id"].as_str().unwrap().to_string();
        let answer = rig
            .event("channel.message", |event| {
                event.data["reply_to"] == id.as_str() || event.data["thread"] == id.as_str()
            })
            .await;
        assert_eq!(answer.source.actor.as_deref(), Some("conductor:shop"), "{asked}: {:?}", answer.data);
    }
    // A bot of a blueprint's may not be called as a conductor, nor as the factory's bot.
    for name in ["shop-conductor", "conductor", "yard-conductor"] {
        let joins = format!(
            "blueprint: joins\npermissions: [channels]\nsteps:\n  j: {{ do: channel.join, with: {{ channel: counter, name: {name} }} }}\n"
        );
        let applied =
            rig.send("/api/apply", json!({ "source": joins, "project": "shop", "wait": true })).await;
        assert_eq!(applied["finished"]["status"], "failed", "{name}: {applied}");
        assert!(applied.to_string().contains("cannot be called"), "{applied}");
    }
}

#[tokio::test]
async fn the_bots_place_in_a_projects_channels_kept_ones_too_is_handed_to_its_conductor_and_no_more() {
    let mut rig = shop().await;
    let kept = rig.send("/api/channels", json!({ "name": "Few", "project": "shop", "kept": true })).await;
    let kept = kept["id"].as_str().unwrap().to_string();
    let quiet = rig.send("/api/channels", json!({ "name": "Quiet", "project": "shop", "kept": true })).await;
    let quiet = quiet["id"].as_str().unwrap().to_string();
    // As a program from before left it: the factory's bot a member of the project's channels.
    let channels = &rig.node().app.studio.channels;
    let own = talk::Channels::daemon("a test lays out what a program from before left");
    for channel in ["counter", kept.as_str()] {
        channels.join(&own, channel, "bot:conductor", "conductor").await.unwrap();
        channels.leave(&own, channel, "conductor:shop").await.unwrap();
    }
    rig.restart().await;
    conducted(&rig, "shop").await;
    for channel in ["counter", kept.as_str()] {
        let now = members(&rig, channel).await;
        assert!(has(&now, "conductor:shop") && !has(&now, "bot:conductor"), "{channel}: {now:?}");
    }
    // Where the bot was not, the conductor is not brought in by itself.
    assert!(!has(&members(&rig, &quiet).await, "conductor:shop"));
    // And the same done again does nothing.
    let handed = rig.node().app.studio.channels.hand_over("shop").await.unwrap();
    assert_eq!(handed, 0);
}
