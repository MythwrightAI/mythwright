//! `conductor` and `processes` from a terminal: each conductor, one
//! applied again, and the processes by their labels, given and taken.

use serde_json::Value;

use crate::Rig;
use crate::fleets::event;

#[tokio::test]
async fn the_conductors_are_listed_one_is_applied_again_and_processes_are_found_and_labelled_by_their_labels()
{
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    let made = event(&rig, "instance.started", |event| {
        event.data["key"] == "conductor" && event.data["project"] == "shop"
    })
    .await;
    let conductor = made.source.instance.clone().unwrap();

    let listed = rig.run(&["conductor"]).await.ok();
    assert!(listed.contains("the factory (@)") && listed.contains("conductor:shop"), "{listed}");
    let again = rig.run(&["conductor", "apply", "shop"]).await.ok();
    assert_eq!(again.trim(), format!("the conductor of shop is {conductor}, applied again"));

    // By their labels: the conductor's its blueprint's, and one a person gives.
    let found = rig.run(&["processes", "--project", "shop", "--label", "conductor"]).await.ok();
    assert!(found.contains(&conductor) && found.contains("conductor"), "{found}");
    let said = rig.run(&["process", "label", &conductor, "+watched"]).await.ok();
    assert_eq!(said.trim(), format!("{conductor}: conductor watched"));
    let said = rig.run(&["process", "label", &conductor, "-watched", "--json"]).await.ok();
    let said: Value = serde_json::from_str(&said).unwrap();
    assert_eq!(said["labels"], serde_json::json!(["conductor"]));
}
