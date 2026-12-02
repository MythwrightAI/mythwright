//! A project's new channel goes where each person keeps the project's
//! other channels in their own arrangement of the side panel: at the end
//! of the one group they are all in, for whoever may read it, judged by
//! the channels each may read; and nowhere where they are not together.

use kernel::{Principal, PrincipalKind};
use serde_json::{Value, json};
use studio::door::Asked;

use crate::{Rig, ada};

fn bea() -> Principal {
    Principal { id: "bea".into(), name: "Bea".into(), ..ada() }
}

fn cy() -> Principal {
    Principal { kind: PrincipalKind::User, id: "cy".into(), name: "Cy".into(), ..ada() }
}

/// The channels of each of `who`'s groups, by name, and how many times it was written.
async fn groups(rig: &Rig, who: &Principal) -> (Value, i64) {
    let kept = rig.studio.arranged.of(who).await.unwrap();
    let groups = kept.arrangement.map_or(json!(null), |arrangement| {
        json!(
            arrangement
                .groups
                .iter()
                .map(|group| (group.name.clone(), group.channels.clone()))
                .collect::<Vec<_>>()
        )
    });
    (groups, kept.nth)
}

#[tokio::test]
async fn a_projects_new_channel_goes_where_each_person_keeps_its_other_channels_from_any_door() {
    let rig = Rig::new().await;
    rig.studio.projects.create("Shop", None, &ada()).await.unwrap();
    rig.studio.projects.create("Blog", None, &ada()).await.unwrap();
    let channels = &rig.studio.channels;
    let shop = channels.create("shop", Some("shop"), "", &ada()).await.unwrap().id;
    let updates = channels.create("shop-updates", Some("shop"), "", &ada()).await.unwrap().id;
    let chat = channels.create("chat", None, "", &ada()).await.unwrap().id;
    // Ada keeps both of the shop's in her group Work, with a channel of no project; Bea keeps one of them in a group
    // and the other pinned, which is not together; Cy keeps nothing.
    let hers = json!({ "groups": [{ "id": "g1", "name": "Work", "channels": [chat, shop, updates] }] });
    rig.studio.arranged.keep(&ada(), &hers, false).await.unwrap();
    let bea_keeps =
        json!({ "groups": [{ "id": "g1", "name": "Shop", "channels": [shop] }], "pinned": [updates] });
    rig.studio.arranged.keep(&bea(), &bea_keeps, false).await.unwrap();
    let said = rig.events("arranged.kept").await.len();

    // Made by somebody else, the shop's next channel is at the end of Ada's group, said to her as its maker made it.
    let review = channels.create("shop-review", Some("shop"), "", &bea()).await.unwrap().id;
    assert_eq!(groups(&rig, &ada()).await, (json!([["Work", [chat, shop, updates, review]]]), 2));
    let told = rig.events("arranged.kept").await;
    assert_eq!(told.len(), said + 1);
    let last = told.last().unwrap();
    assert_eq!((&last.data["owner"], &last.data["nth"]), (&json!("user:ada"), &json!(2)));
    assert_eq!(last.source.actor.as_deref(), Some("user:bea"));
    // Bea's and Cy's are as they were: hers not together, his nothing.
    assert_eq!(groups(&rig, &bea()).await, (json!([["Shop", [shop]]]), 1));
    assert_eq!(groups(&rig, &cy()).await, (json!(null), 0));

    // A channel of no project, and one of a project with no other, go nowhere.
    channels.create("lobby", None, "", &ada()).await.unwrap();
    channels.create("blog", Some("blog"), "", &ada()).await.unwrap();
    assert_eq!(groups(&rig, &ada()).await.1, 2);

    // A channel kept to Bea alone goes nowhere of Ada's, who may not read it, and does not keep the shop's next one,
    // made as a blueprint asks for one, out of her group: each is judged by what its owner may read.
    let huddle = Asked { name: "huddle", project: Some("shop"), kept: true, ..Default::default() };
    channels.ensure_as(huddle, &bea()).await.unwrap();
    assert_eq!(groups(&rig, &ada()).await.1, 2);
    let launch = channels.ensure("shop-launch", Some("shop"), "", &ada()).await.unwrap().id;
    assert_eq!(groups(&rig, &ada()).await, (json!([["Work", [chat, shop, updates, review, launch]]]), 3));

    // A private channel of the shop is put there for each member and for nobody else: Ada, let in as it is made, has
    // it in Work; Dee, who keeps the same channels in a group the same way and is not in it, has what she had, whole,
    // and is told nothing.
    let dee = Principal { id: "dee".into(), name: "Dee".into(), ..ada() };
    let hers =
        json!({ "groups": [{ "id": "g1", "name": "Mine", "channels": [shop, updates, review, launch] }] });
    let before = rig.studio.arranged.keep(&dee, &hers, false).await.unwrap();
    let said = rig.events("arranged.kept").await.len();
    let within = [studio::Member::new("user:ada".to_string(), "Ada".to_string())];
    let pact =
        Asked { name: "pact", project: Some("shop"), kept: true, members: &within, ..Default::default() };
    let pact = channels.create_as(pact, &bea()).await.unwrap().id;
    assert_eq!(
        groups(&rig, &ada()).await,
        (json!([["Work", [chat, shop, updates, review, launch, pact]]]), 4)
    );
    assert_eq!(rig.studio.arranged.of(&dee).await.unwrap(), before);
    let told = rig.events("arranged.kept").await.split_off(said);
    assert_eq!(told.len(), 1, "{told:?}");
    let (hers, others) = (rig.journal.may_tell(&ada(), &told[0]), rig.journal.may_tell(&dee, &told[0]));
    assert!(hers && !others, "said to her alone, whatever anybody holds");

    // The shop's next open channel goes by what each sees: for Dee as if the private one were not.
    let sale = channels.create("shop-sale", Some("shop"), "", &bea()).await.unwrap().id;
    assert_eq!(groups(&rig, &dee).await, (json!([["Mine", [shop, updates, review, launch, sale]]]), 2));
}
