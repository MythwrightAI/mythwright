//! Every bot there is (`/api/bots`): the factory's own, and each bot of a
//! channel whoever asks reads, with what runs it for whoever reads what
//! is applied; and the factory's bot on the cards it moved or gave to
//! somebody (a card's Members).

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::kept::{key, person};
use crate::snapshots::stop_process;

/// What `token` is handed of every bot.
async fn bots(rig: &Rig, token: &str) -> Value {
    let (status, answer) = rig.call(Method::GET, "/api/bots", Some(token), None).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    answer
}

/// The names of the bots handed, as the channel each is in is called.
fn named(answer: &Value) -> Vec<(String, String)> {
    let one = |bot: &Value| {
        (bot["name"].as_str().unwrap().to_string(), bot["called"].as_str().unwrap().to_string())
    };
    answer["bots"].as_array().unwrap().iter().map(one).collect()
}

fn applied(channel: &str, name: &str) -> Value {
    let params = json!({ "channel": channel, "name": name, "run": "" });
    json!({ "blueprint": "std/bot", "key": format!("bot-{name}"), "params": params, "wait": true })
}

#[tokio::test]
async fn every_bot_of_a_channel_somebody_reads_is_listed_with_what_runs_it_and_the_factorys_own_apart() {
    let rig = Rig::new().await;
    rig.send("/api/channels", json!({ "name": "general" })).await;
    let kept = rig.send("/api/channels", json!({ "name": "Few", "kept": true })).await;
    let kept = kept["id"].as_str().unwrap().to_string();
    let parrot = rig.send("/api/apply", applied("general", "Parrot")).await;
    let parrot = parrot["instance"].as_str().unwrap().to_string();
    // Said as the factory's own in one channel, and a bot of a name brought
    // into the kept one by a blueprint that does not run it.
    let says = r#"blueprint: says
permissions: [channels]
params: { kept: { type: string } }
steps:
  say: { do: channel.post, with: { channel: general, body: Hello. } }
  hush: { do: channel.join, with: { channel: "${params.kept}", name: hush } }
"#;
    let said =
        rig.send("/api/apply", json!({ "source": says, "params": { "kept": kept }, "wait": true })).await;
    assert_eq!(said["finished"]["status"], "ok", "{said}");

    // The factory's own is said apart, in the one channel it spoke in; the
    // others each with the channel it is in, what it answers to and what runs it.
    let all = bots(&rig, &rig.token).await;
    assert_eq!(all["speaker"]["name"], "conductor", "{all:#}");
    assert_eq!(all["speaker"]["actor"], "bot:conductor");
    assert_eq!(all["speaker"]["channels"], 1);
    let mut names = named(&all);
    names.sort();
    assert_eq!(
        names,
        [("Parrot".to_string(), "general".to_string()), ("hush".to_string(), "Few".to_string())]
    );
    let hush = all["bots"].as_array().unwrap().iter().find(|bot| bot["name"] == "hush").unwrap();
    assert_eq!((&hush["running"], &hush["instance"]), (&json!(false), &Value::Null), "{hush:#}");
    let one = all["bots"].as_array().unwrap().iter().find(|bot| bot["name"] == "Parrot").unwrap();
    assert_eq!(
        (&one["actor"], &one["answers"], &one["member"]),
        (&json!("bot:parrot"), &json!("@parrot"), &json!(true))
    );
    assert_eq!((&one["running"], &one["status"]), (&json!(true), &json!("active")), "{one:#}");
    assert_eq!(one["blueprint"], "std/bot@4");
    assert_eq!(one["instance"]["id"], parrot.as_str());
    assert_eq!(one["instance"]["params"]["channel"], "general");

    // Somebody not in the kept channel is handed nothing of its bot; a key
    // that reads channels and not what is applied is handed no instance.
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let grace = person(&rig, "Grace").await;
    assert_eq!(named(&bots(&rig, &grace.token).await), [("Parrot".to_string(), "general".to_string())]);
    let reads = key(&rig, &grace.token, &["channels:read"]).await;
    let theirs = bots(&rig, &reads).await;
    let one = &theirs["bots"][0];
    assert_eq!(
        (&one["name"], &one["running"], &one["instance"]),
        (&json!("Parrot"), &Value::Null, &Value::Null)
    );
    let none = key(&rig, &grace.token, &["board:read"]).await;
    assert_eq!(rig.call(Method::GET, "/api/bots", Some(&none), None).await.0, StatusCode::FORBIDDEN);

    // Stopped, it leaves its channel and is no bot of it any more.
    stop_process(&rig, &parrot).await;
    crate::soon("the stopped bot to leave", async {
        while named(&bots(&rig, &rig.token).await).iter().any(|(name, _)| name == "Parrot") {
            rig.event("channel.left", |_| true).await;
        }
    })
    .await;
}

/// A card moved to ready and given to somebody by a step.
const MOVES: &str = r#"blueprint: moves
permissions: [board]
steps:
  moved: { do: board.move, with: { id: shop-1, to: ready } }
  given: { needs: [moved], do: board.update, with: { id: shop-1, assignee: "agent:builder" } }
"#;

#[tokio::test]
async fn the_factorys_bot_is_on_the_cards_it_moved_or_gave_to_somebody_marked_as_a_bot() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.board("shop").await;
    rig.send("/api/agents", json!({ "name": "builder", "project": "shop" })).await;
    rig.send("/api/board/shop/items", json!({ "title": "Ledger" })).await;
    rig.send("/api/board/shop/items", json!({ "title": "Untouched" })).await;
    let members = |card: &'static str| {
        let rig = &rig;
        async move {
            let (status, answer) = rig
                .call(Method::GET, &format!("/api/board/items/{card}/members"), Some(&rig.token), None)
                .await;
            assert_eq!(status, StatusCode::OK, "{answer}");
            answer
        }
    };
    let applied = rig.send("/api/apply", json!({ "source": MOVES, "project": "shop", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let found = members("shop-1").await;
    // In a project, the factory's bot is its conductor.
    let bot = found["members"].as_array().unwrap().iter().find(|one| one["actor"] == "conductor:shop");
    let bot = bot.unwrap_or_else(|| panic!("the bot on the card: {found:#}"));
    assert_eq!(bot["kind"], json!("conductor"), "{bot:#}");
    assert_eq!(bot["marks"], json!(["moved", "assigned"]), "{bot:#}");
    assert!(bot["applies"].get("notify").is_none(), "a bot is told nothing: {bot:#}");
    let (_, counted) =
        rig.call(Method::GET, "/api/board/items/shop-1/members?count=true", Some(&rig.token), None).await;
    assert_eq!(counted["count"].as_u64(), Some(found["members"].as_array().unwrap().len() as u64));

    // A card it did nothing to has no bot on it.
    let other = members("shop-2").await;
    assert!(other["members"].as_array().unwrap().iter().all(|one| one["kind"] != "conductor"), "{other:#}");

    // Called something else, it is on the card by its new name.
    rig.send("/api/system/speaker", json!({ "name": "foreman" })).await;
    let renamed = members("shop-1").await;
    assert!(
        renamed["members"].as_array().unwrap().iter().any(|one| one["actor"] == "conductor:shop"),
        "{renamed:#}"
    );
}

/// The channels there are, by name, as the owner reads them.
async fn names(rig: &Rig) -> Vec<String> {
    let listed = rig.read("/api/channels").await;
    listed["channels"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["name"].as_str().unwrap().to_string())
        .collect()
}

#[tokio::test]
async fn a_bot_given_a_kept_channels_id_joins_that_channel_and_no_open_channel_is_made_after_the_id() {
    let rig = Rig::new().await;
    let kept = rig.send("/api/channels", json!({ "name": "Few", "kept": true })).await;
    let kept = kept["id"].as_str().unwrap().to_string();
    let lettered = kernel::text::slug(&kept);
    let before = names(&rig).await;

    // Applied by somebody in it, the bot comes into the kept channel itself.
    let hush = rig.send("/api/apply", applied(&kept, "hush")).await;
    assert_eq!(hush["finished"]["status"], "ok", "{hush}");
    let few = rig.read(&format!("/api/channels/{kept}")).await;
    assert!(few["members"].as_array().unwrap().iter().any(|one| one["actor"] == "bot:hush"), "{few:#}");
    assert_eq!(names(&rig).await, before, "no channel is made after the kept one's id");

    // Asked for by the id's letters, it is the kept channel a step finds,
    // and no open channel is made by hand, for it would be read as the
    // kept one's by name.
    let ensure = format!(
        "blueprint: lettered\npermissions: [channels]\nsteps:\n  made: {{ do: channel.ensure, with: {{ name: {lettered} }} }}\n"
    );
    let made = rig.send("/api/apply", json!({ "source": ensure, "wait": true })).await;
    assert_eq!(made["finished"]["steps"][0]["output"]["id"], kept.as_str(), "{made}");
    let (status, refused) =
        rig.call(Method::POST, "/api/channels", Some(&rig.token), Some(json!({ "name": lettered }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(refused.to_string().contains("written as a channel's id is"), "{refused}");
    assert_eq!(names(&rig).await, before);

    // Somebody not in it is told there is no such channel, and nothing is made.
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let grace = person(&rig, "Grace").await;
    let theirs = applied(&kept, "nosy");
    let (_, answer) = rig.call(Method::POST, "/api/apply", Some(&grace.token), Some(theirs)).await;
    let why =
        answer["finished"]["error"].as_str().or(answer["error"].as_str()).unwrap_or_default().to_string();
    assert!(why.contains(&format!("there is no channel `{kept}`")), "{answer:#}");
    assert_eq!(names(&rig).await, before);
}
