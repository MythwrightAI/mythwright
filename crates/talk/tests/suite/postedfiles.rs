//! What is said of a project's file attached to a message, or kept to hand in a channel, to everybody who hears the
//! channel: an event is said once, so it names neither the project nor the path, and whoever wants to know reads the
//! message again as themselves.

use serde_json::json;
use talk::docs::Doc;
use talk::{Message, Place};

use crate::{Rig, ada, own};

/// A message in `channel` with `id` attached to it.
async fn posted(rig: &Rig, channel: &str, id: &str) -> Message {
    let with = [id.to_string()];
    let place = Place { attachments: &with, ..Place::default() };
    rig.channels.post_at(channel, &ada(), "the plan", place).await.unwrap()
}

#[tokio::test]
async fn an_event_says_that_a_file_of_a_project_is_attached_and_neither_which_project_nor_where() {
    let rig = Rig::new().await;
    let general = rig.channels.create("general", None, "", &ada()).await.unwrap();
    let files = &rig.channels.attachments;
    let file = files.add_file(&own(), &general.id, "user:ada", "shop", "beds/plan.md").await.unwrap();
    let said = posted(&rig, &general.id, &file.id).await;
    assert_eq!(said.attachments[0].file.as_ref().unwrap().path, "beds/plan.md", "the message itself knows");
    let event = rig.events("channel.message").await.pop().unwrap();
    assert_eq!(
        event.data["attachments"],
        json!([{ "id": file.id, "name": "plan.md", "media": "text/markdown", "size": 0, "of_project": true }])
    );

    // Taken off again, it is said by its name.
    let into = ("trash_1".to_string(), None);
    rig.channels.unattach(&said.id, &file.id, &ada(), into, |_, _| Ok(())).await.unwrap();
    // And so of a copy that is made a file of a project.
    let copy = files.add(&own(), &general.id, &ada(), "notes.md", None, b"nine".to_vec()).await.unwrap();
    posted(&rig, &general.id, &copy.id).await;
    rig.channels.placed_file(&own(), &copy.id, "shop", "beds/notes.md", &ada()).await.unwrap();
    for (topic, name) in
        [("channel.attachment.removed", "plan.md"), ("channel.attachment.placed", "notes.md")]
    {
        let event = rig.events(topic).await.pop().unwrap();
        assert_eq!(event.data["file_name"], json!(name));
        let whole = serde_json::to_string(&event.data).unwrap();
        assert!(!whole.contains("shop") && !whole.contains("beds"), "{topic}: {whole}");
    }
}

#[tokio::test]
async fn a_file_that_is_a_projects_already_is_said_to_be_so_by_its_place_only_to_whoever_opens_the_project() {
    let rig = Rig::new().await;
    let general = rig.channels.create("general", None, "", &ada()).await.unwrap();
    let files = &rig.channels.attachments;
    let file = files.add_file(&own(), &general.id, "user:ada", "shop", "beds/plan.md").await.unwrap();
    posted(&rig, &general.id, &file.id).await;
    let grace = kernel::Principal { opens: kernel::Opens::project("yard"), ..ada() };
    let again =
        async |by| rig.channels.placed_file(&own(), &file.id, "yard", "plan.md", by).await.unwrap_err();
    let (hers, others) = (again(&ada()).await, again(&grace).await);
    assert_eq!((hers.kind, others.kind), (kernel::ErrorKind::Conflict, kernel::ErrorKind::Conflict));
    assert!(hers.message.contains("`beds/plan.md` of `shop`"), "{hers}");
    assert!(!others.message.contains("shop") && !others.message.contains("beds"), "{others}");
}

#[tokio::test]
async fn an_event_says_that_a_channels_documents_changed_and_not_which() {
    let rig = Rig::new().await;
    let general = rig.channels.create("general", None, "", &ada()).await.unwrap();
    for doc in ["shop/beds/plan.md", "shop-docs:beds", "table:shop/beds"] {
        let doc = Doc::parse(doc).unwrap();
        assert!(rig.channels.add_doc(&own(), &general.id, &doc, &ada()).await.unwrap());
        assert!(rig.channels.remove_doc(&own(), &general.id, &doc.key(), &ada()).await.unwrap());
    }
    let events = rig.events("channel.docs").await;
    let did: Vec<_> = events.iter().map(|event| event.data["did"].as_str().unwrap()).collect();
    assert_eq!(did.iter().filter(|did| **did == "added").count(), 3, "{did:?}");
    assert_eq!(did.len(), 6);
    for event in events {
        let whole = serde_json::to_string(&event.data).unwrap();
        assert!(!whole.contains("shop") && !whole.contains("beds"), "{whole}");
    }
}

#[tokio::test]
async fn a_document_is_taken_away_by_what_it_is_listed_as_and_no_other_is() {
    let rig = Rig::new().await;
    let general = rig.channels.create("general", None, "", &ada()).await.unwrap();
    for doc in ["shop/beds/plan.md", "shop/beds/notes.md"] {
        rig.channels.add_doc(&own(), &general.id, &Doc::parse(doc).unwrap(), &ada()).await.unwrap();
    }
    let kept = rig.channels.docs(&own(), &general.id).await.unwrap();
    let listed = &kept[0].listed;
    assert!(!listed.contains("shop") && *listed != kept[1].listed, "{kept:?}");
    // It is the channel's: in another it names nothing.
    let other = rig.channels.create("other", None, "", &ada()).await.unwrap();
    assert!(!rig.channels.remove_doc(&own(), &other.id, listed, &ada()).await.unwrap());
    assert!(rig.channels.remove_doc(&own(), &general.id, listed, &ada()).await.unwrap());
    assert!(!rig.channels.remove_doc(&own(), &general.id, listed, &ada()).await.unwrap());
    let left = rig.channels.docs(&own(), &general.id).await.unwrap();
    assert_eq!(left, kept[1..]);
}

#[test]
fn an_event_kept_from_before_is_handed_out_without_the_project_and_the_path() {
    let file =
        json!({ "id": "att_1", "name": "plan.md", "file": { "project": "shop", "path": "beds/plan.md" } });
    let copy = json!({ "id": "att_2", "name": "notes.md" });
    let cases = [
        (
            "channel.message",
            json!({ "body": "the plan", "project": "yard", "attachments": [file, copy] }),
            json!({ "body": "the plan", "project": "yard",
                "attachments": [{ "id": "att_1", "name": "plan.md", "of_project": true }, copy] }),
        ),
        (
            "channel.attachment.placed",
            json!({ "file_name": "plan.md", "project": "shop", "path": "beds/plan.md" }),
            json!({ "file_name": "plan.md" }),
        ),
        (
            "channel.attachment.removed",
            json!({ "file_name": "plan.md", "project": "shop", "path": "beds/plan.md" }),
            json!({ "file_name": "plan.md" }),
        ),
        // The project beside it is the channel's own, which whoever hears it opens.
        (
            "channel.docs",
            json!({ "doc": "shop/beds/plan.md", "did": "added", "project": "yard" }),
            json!({ "did": "added", "project": "yard" }),
        ),
    ];
    for (topic, was, now) in cases {
        assert_eq!(talk::attachments::unnamed(topic, &was), Some(now.clone()), "{topic}");
        assert_eq!(
            talk::attachments::unnamed(topic, &now),
            None,
            "{topic}: as it is said now, it is as it is"
        );
    }
    let other = json!({ "project": "shop", "path": "beds/plan.md" });
    assert_eq!(talk::attachments::unnamed("file.changed", &other), None);
}
