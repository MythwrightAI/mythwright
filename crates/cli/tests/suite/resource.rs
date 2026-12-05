//! `resource <address>`: what an address names, printed as the daemon resolves it (card 865, G1), and as it answered
//! with `--json`; an address that is none refused in the daemon's sentence, and one with nothing there said so.

use crate::Rig;

#[tokio::test]
async fn resource_prints_what_an_address_names_and_the_page_that_opens_it() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    let said = rig.run(&["resource", "project:shop"]).await.ok();
    assert_eq!(said.trim(), "project project:shop\ncalled Shop\nin shop\nopens at /shop", "{said}");
    let whole: serde_json::Value =
        serde_json::from_str(&rig.run(&["resource", "project:shop", "--json"]).await.ok()).unwrap();
    assert_eq!(
        whole,
        serde_json::json!({ "type": "project", "address": "project:shop", "group": "shop", "name": "Shop", "open": "/shop" })
    );
    let none = rig.run(&["resource", "project:nowhere"]).await;
    assert!(none.code != 0 && none.err.contains("there is nothing at `project:nowhere`"), "{}", none.err);
    let wrong = rig.run(&["resource", "nowhere"]).await;
    assert!(wrong.code != 0 && wrong.err.contains("`nowhere` is no address"), "{}", wrong.err);
}
