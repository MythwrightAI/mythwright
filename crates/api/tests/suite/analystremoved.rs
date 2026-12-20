//! A channel deleted before or after its project stays in the Trash until restored separately.

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

/// The channel called `name`, as the list of channels has it; none where it is in no list.
async fn channel(rig: &Rig, name: &str) -> Option<Value> {
    let listed = rig.read("/api/channels").await;
    listed["channels"].as_array().cloned().unwrap_or_default().into_iter().find(|one| one["name"] == name)
}

/// What the list says of `name` in a few words: whose it is and whether it is archived.
async fn stands(rig: &Rig, name: &str) -> String {
    match channel(rig, name).await {
        None => "in no list".into(),
        Some(one) => format!(
            "project={} workspace={} archived={}",
            one["project"],
            one["workspace"],
            !one["archived"].is_null()
        ),
    }
}

async fn trash(rig: &Rig) -> Vec<Value> {
    rig.read("/api/trash").await["trash"].as_array().cloned().unwrap_or_default()
}

/// The entry of the Trash that is the channel `id` (the Trash calls it `#<name>`).
async fn trashed_channel(rig: &Rig, id: &str) -> Option<String> {
    let all = trash(rig).await;
    let found = all.iter().find(|one| one["kind"] == "channel" && one["thing"] == id);
    found.and_then(|one| one["id"].as_str().map(str::to_string))
}

/// `shop`, with its own channel `shop` and a second, `shop-talk`, somebody said something in.
async fn shop(rig: &Rig, set_up: bool) -> String {
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": set_up })).await;
    if channel(rig, "shop").await.is_none() {
        rig.send("/api/channels", json!({ "name": "shop", "project": "shop" })).await;
    }
    let talk = rig.send("/api/channels", json!({ "name": "shop-talk", "project": "shop" })).await;
    let talk = talk["id"].as_str().unwrap().to_string();
    rig.send(&format!("/api/channels/{talk}/messages"), json!({ "body": "the till is short" })).await;
    talk
}

async fn delete_channel(rig: &Rig, id: &str) -> String {
    let (status, gone) =
        rig.call(Method::DELETE, &format!("/api/channels/{id}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{gone}");
    gone["trash"].as_str().unwrap_or_else(|| panic!("into the Trash: {gone}")).to_string()
}

/// Takes the project away, whole (`remove`, card 1463) or only forgotten (card 1483's own words): its entry in the Trash.
async fn gone(rig: &Rig, whole: bool) -> String {
    let answer = match whole {
        true => rig.send("/api/projects/shop/remove", json!({})).await,
        false => {
            let (status, answer) =
                rig.call(Method::DELETE, "/api/projects/shop", Some(&rig.token), None).await;
            assert_eq!(status, StatusCode::OK, "{answer}");
            answer
        }
    };
    println!("  project gone ({}): {answer}", if whole { "removed whole" } else { "forgotten" });
    answer["trash"].as_str().unwrap_or_else(|| panic!("into the Trash: {answer}")).to_string()
}

async fn play(label: &str, whole: bool, before: bool) {
    println!("--- {label}");
    let rig = Rig::new().await;
    let talk = shop(&rig, whole).await;
    println!(
        "  at first: shop: {} | shop-talk: {}",
        stands(&rig, "shop").await,
        stands(&rig, "shop-talk").await
    );
    let (project, entry) = match before {
        true => {
            let entry = delete_channel(&rig, &talk).await;
            (gone(&rig, whole).await, entry)
        }
        false => {
            let project = gone(&rig, whole).await;
            println!(
                "  project gone: shop: {} | shop-talk: {}",
                stands(&rig, "shop").await,
                stands(&rig, "shop-talk").await
            );
            (project, delete_channel(&rig, &talk).await)
        }
    };
    assert_eq!(
        stands(&rig, "shop-talk").await,
        "in no list",
        "the channel deleted by itself is in the Trash"
    );
    assert_eq!(trashed_channel(&rig, &talk).await.as_deref(), Some(entry.as_str()));

    let back = rig.send(&format!("/api/trash/{project}/restore"), json!({})).await;
    println!("  project given back, answered: {back}");
    let (own, other) = (stands(&rig, "shop").await, stands(&rig, "shop-talk").await);
    println!("  project back: shop: {own} | shop-talk: {other}");
    // Card 1483: the project's channel is its own again, under its line.
    let shop_now = channel(&rig, "shop").await.unwrap_or_else(|| panic!("`shop` is in no list"));
    assert_eq!(shop_now["project"], "shop", "its channel is the project's again: {shop_now}");
    assert!(shop_now["archived"].is_null(), "and not archived: {shop_now}");
    // Card 1483: "A channel removed separately before the restore stays in the Trash."
    assert_eq!(other, "in no list", "the channel removed by itself did not stay in the Trash");
    assert_eq!(
        trashed_channel(&rig, &talk).await.as_deref(),
        Some(entry.as_str()),
        "its entry is in the Trash still"
    );
    // What the giving back said of it, where it said anything: a sentence a person can act on.
    println!("  left: {}", back["left"]);

    // And given back by itself afterwards: whose is it, and has it what was said in it?
    let (status, again) = rig.post(&format!("/api/trash/{entry}/restore"), json!({})).await;
    println!("  the channel given back by itself: {status} {again}");
    println!("  then: shop-talk: {}", stands(&rig, "shop-talk").await);
    assert_eq!(status, StatusCode::OK, "{again}");
    let restored = channel(&rig, "shop-talk").await.unwrap();
    assert_eq!(restored["project"], "shop", "{restored}");
    assert!(restored["archived"].is_null(), "{restored}");
    if whole && !before {
        assert_eq!(
            back["left"],
            json!(["its channel #shop-talk is in the Trash, and comes back from there."])
        );
    }
    let said = rig.read(&format!("/api/channels/{talk}/messages")).await;
    let bodies: Vec<&str> =
        said["messages"].as_array().into_iter().flatten().filter_map(|one| one["body"].as_str()).collect();
    println!("  what was said in it: {bodies:?}");
    assert!(bodies.contains(&"the till is short"), "{said}");
}

#[tokio::test]
async fn a_channel_deleted_by_itself_after_its_project_was_removed_whole_stays_in_the_trash_as_the_project_comes_back()
 {
    play("removed whole, then the channel deleted", true, false).await;
}

#[tokio::test]
async fn a_channel_deleted_by_itself_before_its_project_was_removed_whole_stays_in_the_trash_as_the_project_comes_back()
 {
    play("the channel deleted, then removed whole", true, true).await;
}

#[tokio::test]
async fn a_channel_deleted_by_itself_after_its_project_was_forgotten_stays_in_the_trash_as_the_project_comes_back()
 {
    play("forgotten, then the channel deleted", false, false).await;
}

#[tokio::test]
async fn a_channel_deleted_by_itself_before_its_project_was_forgotten_stays_in_the_trash_as_the_project_comes_back()
 {
    play("the channel deleted, then forgotten", false, true).await;
}

/// Two more of "takes or leaves something wrong": a channel a person archived before the project was removed whole
/// stays archived as the project comes back (its removal did not archive it, so its giving back does not open it); and
/// one given to another project while the first was in the Trash stays that project's.
#[tokio::test]
async fn a_channel_archived_by_hand_before_stays_archived_and_one_given_to_another_project_meanwhile_stays_there()
 {
    let rig = Rig::new().await;
    let talk = shop(&rig, true).await;
    rig.send(&format!("/api/channels/{talk}/archive"), json!({})).await;
    let project = gone(&rig, true).await;
    let back = rig.send(&format!("/api/trash/{project}/restore"), json!({})).await;
    println!("  given back: {back}");
    println!("  shop: {} | shop-talk: {}", stands(&rig, "shop").await, stands(&rig, "shop-talk").await);
    let talk_now = channel(&rig, "shop-talk").await.expect("shop-talk is listed");
    assert_eq!(talk_now["project"], "shop", "{talk_now}");
    assert!(!talk_now["archived"].is_null(), "archived by hand before, it is archived still: {talk_now}");
    assert!(channel(&rig, "shop").await.unwrap()["archived"].is_null());

    // Removed again; while it is gone its channel `shop` is given to another project.
    rig.send("/api/projects", json!({ "name": "Yard", "set_up": false })).await;
    let project = gone(&rig, true).await;
    let archived = delete_channel(&rig, &talk).await;
    let own = channel(&rig, "shop").await.unwrap()["id"].as_str().unwrap().to_string();
    let (status, given) = rig
        .call(
            Method::PUT,
            &format!("/api/channels/{own}/belongs"),
            Some(&rig.token),
            Some(json!({ "project": "yard" })),
        )
        .await;
    println!("  `shop` given to yard: {status} {given}");
    let back = rig.send(&format!("/api/trash/{project}/restore"), json!({})).await;
    println!("  given back: {back}");
    println!("  shop: {} | shop-talk: {}", stands(&rig, "shop").await, stands(&rig, "shop-talk").await);
    assert_eq!(status, StatusCode::OK, "{given}");
    assert_eq!(channel(&rig, "shop").await.unwrap()["project"], "yard", "given to another, it stays theirs");
    rig.send(&format!("/api/trash/{archived}/restore"), json!({})).await;
    let talk_now = channel(&rig, "shop-talk").await.unwrap();
    assert_eq!(talk_now["project"], "shop", "{talk_now}");
    assert!(!talk_now["archived"].is_null(), "its manual archive survives the Trash: {talk_now}");
}
