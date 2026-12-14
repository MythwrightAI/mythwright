//! A channel or a page shown under a project by a link in its outline
//! (`link:channel:<id>`, `link:page:<id>`), over HTTP: placed and taken
//! out as the outline's things are, what it links to staying where it
//! belongs; read as whoever asks may read what it links to, so that a
//! private channel's link and its name are never handed to somebody who
//! is not in it, and naming one is refused as one that is not there.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

const OUTLINE: &str = "/api/projects/shop/outline";

/// Somebody invited who does not manage the factory, and is in no private channel: their token.
async fn grace(rig: &Rig) -> String {
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let code = rig.send("/api/invites", json!({})).await["code"].as_str().unwrap().to_string();
    let grace =
        json!({ "email": "grace@example.com", "name": "Grace", "password": "correct horse", "invite": code });
    let (status, grace) = rig.call(Method::POST, "/api/auth/register", None, Some(grace)).await;
    assert_eq!(status, StatusCode::OK, "{grace}");
    grace["token"].as_str().unwrap().to_string()
}

/// What the outline's items say, as `token` reads them.
async fn items(rig: &Rig, token: &str) -> Value {
    let (status, read) = rig.call(Method::GET, OUTLINE, Some(token), None).await;
    assert_eq!(status, StatusCode::OK, "{read}");
    read["outline"]["items"].clone()
}

async fn change(rig: &Rig, token: &str, body: Value) -> (StatusCode, Value) {
    rig.call(Method::POST, OUTLINE, Some(token), Some(body)).await
}

/// Shop, with #design and a private Pricing linked in a folder, and a page of the factory's linked at its top.
async fn linked(rig: &Rig) -> (String, String, String) {
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let design =
        rig.send("/api/channels", json!({ "name": "design" })).await["id"].as_str().unwrap().to_string();
    let pricing = rig.send("/api/channels", json!({ "name": "Pricing", "kept": true })).await;
    let pricing = pricing["id"].as_str().unwrap().to_string();
    let page = rig.send("/api/pages", json!({ "title": "Style guide", "body": "" })).await;
    let page = page["id"].as_str().unwrap().to_string();
    rig.send(OUTLINE, json!({ "op": "make", "name": "Elsewhere" })).await;
    let into = json!({ "op": "put", "nodes": [format!("link:channel:{design}"), format!("link:channel:{pricing}")], "into": "f1" });
    rig.send(OUTLINE, into).await;
    rig.send(OUTLINE, json!({ "op": "put", "node": format!("link:page:{page}"), "before": "f1" })).await;
    (design, pricing, page)
}

#[tokio::test]
async fn a_link_shows_a_channel_or_page_under_a_project_and_one_its_reader_may_not_read_is_neither_handed_nor_named()
 {
    let rig = Rig::new().await;
    let (design, pricing, page) = linked(&rig).await;
    let (design_key, pricing_key, page_key) =
        (format!("link:channel:{design}"), format!("link:channel:{pricing}"), format!("link:page:{page}"));
    assert_eq!(
        items(&rig, &rig.token).await,
        json!([
            { "thing": page_key },
            { "folder": "f1", "name": "Elsewhere", "items": [{ "thing": design_key }, { "thing": pricing_key }] },
        ])
    );
    // Nothing of what it links to changes: the channel is no project's, and the page is in its wiki.
    let channel = rig.read(&format!("/api/channels/{design}")).await;
    assert_eq!(channel["project"], Value::Null, "{channel}");

    // A member, who is not in Pricing, is handed the rest and nothing of it: not its link, nor its id, nor its name.
    let grace = grace(&rig).await;
    let read = items(&rig, &grace).await;
    assert_eq!(
        read,
        json!([{ "thing": page_key }, { "folder": "f1", "name": "Elsewhere", "items": [{ "thing": design_key }] }])
    );
    let whole = rig.call(Method::GET, OUTLINE, Some(&grace), None).await.1.to_string();
    assert!(!whole.contains(&pricing) && !whole.contains("Pricing"), "{whole}");

    // Naming it is refused in the words said of a channel that is not there, whatever is asked of it.
    let words = |answer: &Value, id: &str| answer["error"]["message"].as_str().unwrap().replace(id, "<id>");
    let (status, none) =
        change(&rig, &grace, json!({ "op": "put", "node": "link:channel:ch-nothing" })).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{none}");
    for asked in [
        json!({ "op": "put", "node": pricing_key }),
        json!({ "op": "put", "node": design_key, "before": pricing_key }),
        json!({ "op": "unlink", "thing": pricing_key }),
    ] {
        let (status, refused) = change(&rig, &grace, asked.clone()).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{asked}: {refused}");
        assert_eq!(words(&refused, &pricing), words(&none, "ch-nothing"), "{asked}");
        assert!(!refused.to_string().contains("Pricing"), "{refused}");
    }
    // What she does change leaves it where it was, kept for whoever may read it.
    let (status, moved) = change(&rig, &grace, json!({ "op": "put", "node": design_key })).await;
    assert_eq!(status, StatusCode::OK, "{moved}");
    assert!(!moved.to_string().contains(&pricing), "{moved}");
    assert_eq!(items(&rig, &rig.token).await[1]["items"], json!([{ "thing": pricing_key }]));

    // A link is called what it links to is called: it is not named here.
    let (status, refused) =
        change(&rig, &rig.token, json!({ "op": "name", "thing": design_key, "name": "Talk" })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(
        refused["error"]["message"].as_str().unwrap().contains("rename the channel or page itself"),
        "{refused}"
    );
}

#[tokio::test]
async fn a_link_taken_out_leaves_what_it_links_to_and_one_archived_or_in_the_trash_is_left_out_until_it_is_back()
 {
    let rig = Rig::new().await;
    let (design, _, page) = linked(&rig).await;
    let (design_key, page_key) = (format!("link:channel:{design}"), format!("link:page:{page}"));
    let keys = |items: &Value| items.to_string();

    // A page put in the Trash is left out, kept, and back where it was as it is given back.
    let gone = rig.call(Method::DELETE, &format!("/api/records/{page}"), Some(&rig.token), None).await.1;
    assert!(!keys(&items(&rig, &rig.token).await).contains(&page_key), "{gone}");
    let trash = gone["trash"].as_str().unwrap().to_string();
    rig.send(&format!("/api/trash/{trash}/restore"), json!({})).await;
    assert_eq!(items(&rig, &rig.token).await[0], json!({ "thing": page_key }));

    // An archived channel the same.
    rig.send(&format!("/api/channels/{design}/archive"), json!({})).await;
    assert!(!keys(&items(&rig, &rig.token).await).contains(&design_key));
    rig.send(&format!("/api/channels/{design}/unarchive"), json!({})).await;
    assert_eq!(items(&rig, &rig.token).await[1]["items"][0], json!({ "thing": design_key }));

    // Taken out, the channel is as it was; taken out again, it is said not to be there.
    let unlinked = rig.send(OUTLINE, json!({ "op": "unlink", "thing": design_key })).await;
    assert_eq!(unlinked["changed"], true, "{unlinked}");
    assert!(!keys(&items(&rig, &rig.token).await).contains(&design_key));
    assert_eq!(rig.read(&format!("/api/channels/{design}")).await["name"], "design");
    let (status, refused) = rig.post(OUTLINE, json!({ "op": "unlink", "thing": design_key })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(refused["error"]["message"].as_str().unwrap().contains("There is no link"), "{refused}");
    // Nothing else of a project is taken out so.
    let (status, refused) = rig.post(OUTLINE, json!({ "op": "unlink", "thing": "board" })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
}

#[tokio::test]
async fn a_link_to_what_was_deleted_for_good_is_told_to_whoever_may_arrange_the_project_and_unlinked_by_them()
{
    let rig = Rig::new().await;
    let (design, pricing, page) = linked(&rig).await;
    let (design_key, pricing_key, page_key) =
        (format!("link:channel:{design}"), format!("link:channel:{pricing}"), format!("link:page:{page}"));
    let grace = grace(&rig).await;
    let gone = |read: &Value| read["gone"].clone();

    // Archived, in the Trash or kept from her, a link is no link to what is gone: it is told to nobody.
    rig.send(&format!("/api/channels/{design}/archive"), json!({})).await;
    let trashed = rig.call(Method::DELETE, &format!("/api/records/{page}"), Some(&rig.token), None).await.1;
    for token in [&rig.token, &grace] {
        assert_eq!(gone(&rig.call(Method::GET, OUTLINE, Some(token), None).await.1), json!([]));
    }
    // And unlinking one kept from her is refused as one that is not there.
    let (status, refused) = change(&rig, &grace, json!({ "op": "unlink", "thing": pricing_key })).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{refused}");

    // Deleted for good: the page out of the Trash, the private channel into it and out.
    let trash = trashed["trash"].as_str().unwrap();
    let (status, forgot) =
        rig.call(Method::DELETE, &format!("/api/trash/{trash}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{forgot}");
    let deleted =
        rig.call(Method::DELETE, &format!("/api/channels/{pricing}"), Some(&rig.token), None).await.1;
    let trash = deleted["trash"].as_str().unwrap();
    let (status, forgot) =
        rig.call(Method::DELETE, &format!("/api/trash/{trash}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{forgot}");

    // Both are told, by their keys alone and in the outline's order, to whoever may arrange the project,
    // and are in no folder of what is handed; the archived channel is still kept and told of to nobody.
    let read = rig.read(OUTLINE).await;
    assert_eq!(gone(&read), json!([page_key, pricing_key]), "{read}");
    assert!(
        !read["outline"].to_string().contains(&pricing) && !read.to_string().contains("Pricing"),
        "{read}"
    );
    let kept = rig.node().app.journal.kv_get(kernel::outline::NAMESPACE, "shop").await.unwrap().unwrap();
    assert!(kept.to_string().contains(&design_key), "the archived channel's link is kept: {kept}");
    let reader = rig.send("/api/credentials", json!({ "name": "reader", "scopes": ["projects:read"] })).await;
    let reader = reader["token"].as_str().unwrap();
    assert_eq!(
        gone(&rig.call(Method::GET, OUTLINE, Some(reader), None).await.1),
        json!([]),
        "not to who may not arrange it"
    );

    // Whoever may arrange it unlinks one, which nobody may read; and the other may be unlinked by the owner.
    let unlinked = change(&rig, &grace, json!({ "op": "unlink", "thing": pricing_key })).await;
    assert_eq!(unlinked.0, StatusCode::OK, "{}", unlinked.1);
    assert_eq!(unlinked.1["changed"], true);
    let unlinked = rig.send(OUTLINE, json!({ "op": "unlink", "thing": page_key })).await;
    assert_eq!(unlinked["changed"], true, "{unlinked}");
    let read = rig.read(OUTLINE).await;
    assert_eq!(gone(&read), json!([]), "{read}");
    let kept = rig.node().app.journal.kv_get(kernel::outline::NAMESPACE, "shop").await.unwrap().unwrap();
    assert!(!kept.to_string().contains(&pricing) && !kept.to_string().contains(&page), "{kept}");
    // Only what the outline has: anything else is refused as before, in the words of a channel not there.
    let (status, refused) = change(&rig, &grace, json!({ "op": "unlink", "thing": pricing_key })).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{refused}");
    // Back, the archived channel is where it was.
    rig.send(&format!("/api/channels/{design}/unarchive"), json!({})).await;
    assert_eq!(rig.read(OUTLINE).await["outline"]["items"][0]["items"], json!([{ "thing": design_key }]));
}
