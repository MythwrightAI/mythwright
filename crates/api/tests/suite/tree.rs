//! A workspace's tree (card 865, G3; `resources::tree`): its groups, own pages and channels implied in the order the
//! panel draws them, folders of its own and links to any resource, changed one operation at a time in one write that
//! says `workspace.arranged`; read as the reader may see it, what they may not follow left out and kept and refused as
//! nothing there; forgotten with its workspace, swept at a start, carried by a copy, its links to what is gone for good
//! told to whoever arranges it.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

/// A plain table and a person's days kept to `private:journal`, in `shop`.
const TABLES: &str = r#"
blueprint: treed
permissions: [projects, records]
steps:
  notes:
    do: collection.ensure
    with: { name: notes, fields: { title: { type: text, required: true } } }
  days:
    do: collection.ensure
    with: { name: days, reads: private:journal, fields: { title: { type: text, required: true } } }
"#;

/// The factory's usual workspace, by its id.
async fn usual(rig: &Rig) -> String {
    let all = rig.read("/api/workspaces").await;
    let usual = all["workspaces"].as_array().unwrap().iter().find(|one| one["usual"] == true).unwrap();
    usual["id"].as_str().unwrap().to_string()
}

/// Projects `mill` and `shop`, `shop` with its tables and a note.
async fn groups(rig: &Rig) {
    rig.send("/api/projects", json!({ "name": "Shop", "bare": true, "set_up": false })).await;
    rig.send("/api/projects", json!({ "name": "Mill", "bare": true, "set_up": false })).await;
    let applied = rig.send("/api/apply", json!({ "source": TABLES, "project": "shop", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    rig.send("/api/collections/shop/notes/records", json!({ "fields": { "title": "Call the kiln man" } }))
        .await;
}

async fn tree(rig: &Rig, token: &str, workspace: &str) -> (StatusCode, Value) {
    rig.call(Method::GET, &format!("/api/workspaces/{workspace}/tree"), Some(token), None).await
}

async fn arrange(rig: &Rig, token: &str, workspace: &str, op: Value) -> (StatusCode, Value) {
    rig.call(Method::POST, &format!("/api/workspaces/{workspace}/tree"), Some(token), Some(op)).await
}

/// The keys and folders drawn, depth first, as `folder:name` and keys.
fn said(items: &Value) -> Vec<String> {
    let mut out = Vec::new();
    for item in items.as_array().unwrap() {
        match item.get("folder") {
            Some(id) => {
                out.push(format!("{}:{}", id.as_str().unwrap(), item["name"].as_str().unwrap()));
                out.extend(said(&item["items"]).into_iter().map(|one| format!("  {one}")));
            }
            None => out.push(item["thing"].as_str().unwrap().to_string()),
        }
    }
    out
}

/// The implied nodes a page draws at the top of a tree it was handed, which an operation is made against (`seen`).
fn top(tree: &Value) -> Vec<String> {
    tree["items"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|item| item["thing"].as_str())
        .filter(|key| !key.starts_with("link:"))
        .map(str::to_string)
        .collect()
}

/// Somebody invited who does not manage the factory, and holds no `private:journal`: their session's token.
async fn member(rig: &Rig) -> String {
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let code = rig.send("/api/invites", json!({})).await["code"].as_str().unwrap().to_string();
    let grace =
        json!({ "email": "grace@example.com", "name": "Grace", "password": "correct horse", "invite": code });
    let (status, grace) = rig.call(Method::POST, "/api/auth/register", None, Some(grace)).await;
    assert_eq!(status, StatusCode::OK, "{grace}");
    grace["token"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn an_empty_tree_is_drawn_as_the_panel_was_and_each_operation_is_one_write_that_says_so() {
    let rig = Rig::new().await;
    groups(&rig).await;
    let at = usual(&rig).await;
    let (status, empty) = tree(&rig, &rig.token, &at).await;
    assert_eq!(status, StatusCode::OK, "{empty}");
    assert_eq!(empty["nth"], 0);
    let drawn = said(&empty["items"]);
    assert_eq!(
        drawn[..2],
        ["project:shop", "project:mill"],
        "the groups first, as they were made: {drawn:?}"
    );
    let seen: Vec<String> = drawn.clone();

    // A folder, and the event of it carrying no tree.
    let mut follow = rig.follow("workspace.arranged");
    let (status, made) =
        arrange(&rig, &rig.token, &at, json!({ "op": "folder", "name": "Making", "seen": seen })).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    assert_eq!(made["done"], json!({ "folder": "w1" }));
    let event = follow.next().await.unwrap();
    assert_eq!(event.data, json!({ "workspace": at, "nth": 1, "by": event.data["by"] }), "{:?}", event.data);
    assert!(!event.data.to_string().contains("items"));

    // A group moved in, a link put beside it, the folder renamed, the link taken out.
    let (_, moved) =
        arrange(&rig, &rig.token, &at, json!({ "op": "move", "nodes": ["project:shop"], "into": "w1" }))
            .await;
    assert_eq!(said(&moved["items"])[..3], ["project:mill", "w1:Making", "  project:shop"], "{moved}");
    let (_, linked) = arrange(
        &rig,
        &rig.token,
        &at,
        json!({ "op": "link", "address": "record:shop/notes/shop-notes-1", "into": "w1" }),
    )
    .await;
    assert!(
        said(&linked["items"]).contains(&"  link:record:shop/notes/shop-notes-1".to_string()),
        "{linked}"
    );
    let (_, named) =
        arrange(&rig, &rig.token, &at, json!({ "op": "name", "folder": "w1", "name": "Made" })).await;
    assert!(said(&named["items"]).contains(&"w1:Made".to_string()), "{named}");
    let (_, unlinked) = arrange(
        &rig,
        &rig.token,
        &at,
        json!({ "op": "unlink", "link": "link:record:shop/notes/shop-notes-1" }),
    )
    .await;
    assert!(!unlinked.to_string().contains("link:"), "{unlinked}");
    assert_eq!(unlinked["nth"], 5);

    // What changes nothing writes nothing and says nothing.
    let before = rig.count_of("workspace.arranged").await;
    let (_, still) =
        arrange(&rig, &rig.token, &at, json!({ "op": "name", "folder": "w1", "name": "Made" })).await;
    assert_eq!((still["nth"].as_i64(), rig.count_of("workspace.arranged").await), (Some(5), before));

    // Each wrong one refused in a sentence, nothing written.
    for (op, words) in [
        (json!({ "op": "move", "nodes": ["w9"] }), "`w9` is not in this tree."),
        (json!({ "op": "folder", "name": " " }), "A folder is called something"),
        (json!({ "op": "link", "address": "shop" }), "`shop` is no address"),
        (json!({ "op": "unlink", "link": "project:mill" }), "is no link"),
        (json!({ "op": "spin" }), "A tree is changed by one of"),
    ] {
        let (status, refused) = arrange(&rig, &rig.token, &at, op.clone()).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{op}: {refused}");
        assert!(refused["error"]["message"].as_str().unwrap().contains(words), "{op}: {refused}");
    }
    assert_eq!(tree(&rig, &rig.token, &at).await.1["nth"], 5);
}

#[tokio::test]
async fn a_link_a_reader_may_not_follow_is_left_out_and_kept_and_naming_it_is_refused_as_nothing_there() {
    let rig = Rig::new().await;
    groups(&rig).await;
    let at = usual(&rig).await;
    let grace = member(&rig).await;
    let kept = rig.send("/api/channels", json!({ "name": "Pay review", "kept": true })).await;
    let kept = kept["id"].as_str().unwrap().to_string();
    for address in ["table:shop/days", &format!("channel:{kept}"), "table:shop/notes"] {
        let (status, linked) =
            arrange(&rig, &rig.token, &at, json!({ "op": "link", "address": address })).await;
        assert_eq!(status, StatusCode::OK, "{address}: {linked}");
    }
    let theirs = tree(&rig, &grace, &at).await.1;
    let drawn = said(&theirs["items"]);
    assert!(drawn.contains(&"link:table:shop/notes".to_string()), "{drawn:?}");
    assert!(
        !theirs.to_string().contains("table:shop/days") && !theirs.to_string().contains(&kept),
        "{theirs}"
    );
    // Named, it is nothing there; the owner still has both.
    let (status, refused) =
        arrange(&rig, &grace, &at, json!({ "op": "unlink", "link": "link:table:shop/days" })).await;
    assert_eq!(
        (status, refused["error"]["message"].as_str()),
        (StatusCode::NOT_FOUND, Some("there is nothing at `table:shop/days`"))
    );
    let ours = said(&tree(&rig, &rig.token, &at).await.1["items"]);
    assert!(
        ours.contains(&"link:table:shop/days".to_string()) && ours.contains(&format!("link:channel:{kept}")),
        "{ours:?}"
    );

    // A group in the Trash is drawn for nobody and kept, and is back as it comes back.
    let seen = top(&tree(&rig, &rig.token, &at).await.1);
    arrange(&rig, &rig.token, &at, json!({ "op": "folder", "name": "Making", "seen": seen })).await;
    let (status, moved) =
        arrange(&rig, &rig.token, &at, json!({ "op": "move", "nodes": ["project:mill"], "into": "w1" }))
            .await;
    assert_eq!(status, StatusCode::OK, "{moved}");
    let (status, gone) = rig.call(Method::DELETE, "/api/projects/mill", Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{gone}");
    let away = tree(&rig, &rig.token, &at).await.1;
    assert!(!said(&away["items"]).iter().any(|one| one.contains("project:mill")), "{away}");
    let entry = rig.read("/api/trash").await["trash"]
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["thing"] == "mill")
        .map(|one| one["id"].as_str().unwrap().to_string())
        .expect("mill in the Trash");
    rig.send(&format!("/api/trash/{entry}/restore"), json!({})).await;
    let back = said(&tree(&rig, &rig.token, &at).await.1["items"]);
    assert!(back.contains(&"  project:mill".to_string()), "back in its folder: {back:?}");
}

#[tokio::test]
async fn an_archived_channel_or_link_to_one_is_drawn_in_no_tree_and_is_back_where_it_stood_once_given_back() {
    let rig = Rig::new().await;
    groups(&rig).await;
    let at = usual(&rig).await;
    member(&rig).await;
    let general = rig.send("/api/channels", json!({ "name": "general" })).await;
    let general = format!("channel:{}", general["id"].as_str().unwrap());
    // A channel of a group, linked into the tree by somebody.
    let trial = rig.send("/api/channels", json!({ "name": "overnight-trial", "project": "shop" })).await;
    let linked = format!("link:channel:{}", trial["id"].as_str().unwrap());
    let (status, made) =
        arrange(&rig, &rig.token, &at, json!({ "op": "link", "address": &linked[5..] })).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let drawn = said(&tree(&rig, &rig.token, &at).await.1["items"]);
    assert!(drawn.contains(&general) && drawn.contains(&linked), "each drawn while open: {drawn:?}");

    // The channel moved into a folder of the tree's own, then both archived: neither is drawn, in the folder or at the top.
    let seen = top(&tree(&rig, &rig.token, &at).await.1);
    arrange(&rig, &rig.token, &at, json!({ "op": "folder", "name": "Talk", "seen": seen })).await;
    let (status, moved) =
        arrange(&rig, &rig.token, &at, json!({ "op": "move", "nodes": [general], "into": "w1" })).await;
    assert_eq!(status, StatusCode::OK, "{moved}");
    for key in [&general, &linked] {
        let id = key.trim_start_matches("link:").trim_start_matches("channel:");
        let (status, archived) = rig
            .call(Method::POST, &format!("/api/channels/{id}/archive"), Some(&rig.token), Some(json!({})))
            .await;
        assert_eq!(status, StatusCode::OK, "{archived}");
    }
    let away = tree(&rig, &rig.token, &at).await.1;
    let drawn = said(&away["items"]);
    assert!(
        !drawn.iter().any(|one| one.contains("channel:")),
        "no archived channel, by itself or linked: {drawn:?}"
    );
    assert!(drawn.contains(&"w1:Talk".to_string()), "the folder stays: {drawn:?}");
    // An operation made against what was drawn leaves what is archived where it was kept.
    let seen = top(&away);
    let (status, _) =
        arrange(&rig, &rig.token, &at, json!({ "op": "name", "folder": "w1", "name": "Said", "seen": seen }))
            .await;
    assert_eq!(status, StatusCode::OK);

    // Given back, each is where it stood: the channel in its folder, the link at the top.
    for key in [&general, &linked] {
        let id = key.trim_start_matches("link:").trim_start_matches("channel:");
        let (status, back) = rig
            .call(Method::POST, &format!("/api/channels/{id}/unarchive"), Some(&rig.token), Some(json!({})))
            .await;
        assert_eq!(status, StatusCode::OK, "{back}");
    }
    let back = said(&tree(&rig, &rig.token, &at).await.1["items"]);
    assert!(back.contains(&format!("  {general}")) && back.contains(&linked), "{back:?}");
}

#[tokio::test]
async fn a_conversation_is_drawn_in_no_tree_by_itself_or_linked_since_the_inbox_lists_it() {
    let rig = Rig::new().await;
    groups(&rig).await;
    let at = usual(&rig).await;
    member(&rig).await;
    let to = json!({ "to": ["@grace"], "subject": "Kiln schedule", "text": "when is the next firing?" });
    let (status, written) =
        rig.call(Method::POST, "/api/inbox/conversations", Some(&rig.token), Some(to)).await;
    assert_eq!(status, StatusCode::OK, "{written}");
    let id = written["channel"]["id"].as_str().unwrap();
    // Linked into the tree by somebody too: it is no more drawn for that.
    let (status, made) =
        arrange(&rig, &rig.token, &at, json!({ "op": "link", "address": format!("channel:{id}") })).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let drawn = said(&tree(&rig, &rig.token, &at).await.1["items"]);
    assert!(
        !drawn.iter().any(|one| one.contains(id)),
        "no conversation in the tree, by itself or linked: {drawn:?}"
    );
    // It is still the inbox's, by its subject.
    let (status, inbox) = rig.call(Method::GET, "/api/channels", Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{inbox}");
    let listed = inbox["channels"].as_array().unwrap().iter().find(|one| one["id"] == id).cloned();
    assert_eq!(listed.as_ref().and_then(|one| one["title"].as_str()), Some("Kiln schedule"), "{inbox}");
}

#[tokio::test]
async fn a_tree_goes_with_its_workspace_in_the_write_that_takes_it_away_and_a_start_forgets_one_left_behind()
{
    let mut rig = Rig::new().await;
    rig.send("/api/workspaces", json!({ "name": "Yard" })).await;
    arrange(&rig, &rig.token, "yard", json!({ "op": "folder", "name": "Tools" })).await;
    let mut follow = rig.follow("workspace.removed");
    let (status, gone) = rig.call(Method::DELETE, "/api/workspaces/yard", Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{gone}");
    follow.next().await.unwrap();
    let tree_of = |rig: &Rig, id: &str| {
        let journal = rig.node().app.journal.clone();
        let id = id.to_string();
        async move { journal.kv_get(studio::workspaces::TREE, &id).await.unwrap() }
    };
    assert!(tree_of(&rig, "yard").await.is_none());
    rig.restart().await;
    assert!(tree_of(&rig, "yard").await.is_none());
    // Made again under the same id, it begins with none.
    rig.send("/api/workspaces", json!({ "name": "Yard" })).await;
    assert_eq!(tree(&rig, &rig.token, "yard").await.1["nth"], 0);

    // One a program left behind, of no workspace there, is forgotten as the factory starts.
    let journal = rig.node().app.journal.clone();
    journal
        .kv_set(studio::workspaces::TREE, "ghost", &json!({ "nth": 1, "next": 2, "items": [] }))
        .await
        .unwrap();
    rig.restart().await;
    assert!(tree_of(&rig, "ghost").await.is_none());
}

#[tokio::test]
async fn a_group_moved_is_drawn_in_its_new_workspace_and_a_link_to_what_is_gone_for_good_is_told() {
    let rig = Rig::new().await;
    groups(&rig).await;
    let at = usual(&rig).await;
    rig.send("/api/workspaces", json!({ "name": "Yard" })).await;
    arrange(&rig, &rig.token, &at, json!({ "op": "link", "address": "record:shop/notes/shop-notes-1" }))
        .await;
    rig.call(
        Method::PUT,
        "/api/projects/mill/workspace",
        Some(&rig.token),
        Some(json!({ "workspace": "yard" })),
    )
    .await;
    let yard = said(&tree(&rig, &rig.token, "yard").await.1["items"]);
    let here = said(&tree(&rig, &rig.token, &at).await.1["items"]);
    assert!(
        yard.contains(&"project:mill".to_string()) && !here.contains(&"project:mill".to_string()),
        "{yard:?} {here:?}"
    );
    assert!(here.contains(&"link:record:shop/notes/shop-notes-1".to_string()), "a link here stays: {here:?}");

    // The note deleted, and taken out of the Trash for good: its link is told to whoever arranges the tree.
    let (status, _) = rig.call(Method::DELETE, "/api/records/shop-notes-1", Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK);
    let in_trash = tree(&rig, &rig.token, &at).await.1;
    assert_eq!(in_trash["gone"], json!([]), "in the Trash it is kept, not gone: {in_trash}");
    let entry = rig.read("/api/trash").await["trash"]
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["thing"] == "shop-notes-1")
        .map(|one| one["id"].as_str().unwrap().to_string())
        .expect("the note in the Trash");
    let (status, _) = rig.call(Method::DELETE, &format!("/api/trash/{entry}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(tree(&rig, &rig.token, &at).await.1["gone"], json!(["link:record:shop/notes/shop-notes-1"]));
}

#[tokio::test]
async fn how_a_workspace_is_arranged_goes_into_a_copy_of_the_factory() {
    let shared = crate::snapshots::Shared::new();
    let prod = shared.factory("prod").await;
    groups(&prod).await;
    let at = usual(&prod).await;
    arrange(&prod, &prod.token, &at, json!({ "op": "folder", "name": "Making" })).await;
    arrange(&prod, &prod.token, &at, json!({ "op": "move", "nodes": ["project:shop"], "into": "w1" })).await;
    let to = shared.snapshot("first");
    crate::snapshots::taken(&prod, &to).await;
    let copy = shared.copy("staging", &to).await;
    let path = format!("/api/workspaces/{at}/tree");
    assert_eq!(copy.read(&path).await["items"], prod.read(&path).await["items"]);
}
