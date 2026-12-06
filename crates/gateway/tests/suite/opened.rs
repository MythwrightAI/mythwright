//! What a linked device opens (decision 0012): what whoever linked it opens, worked out again at each request; one
//! linked before that was kept opens what the owner does.

use crate::Rig;

#[tokio::test]
async fn a_device_opens_what_whoever_linked_it_opens_and_one_from_before_what_the_owner_opens() {
    let rig = Rig::linked().await;
    let kept = rig.hub.journal.kv_get("gateway.devices", "builder-1").await.unwrap().unwrap();
    assert_eq!(kept["linked_by"], "user:ada", "who invited it is kept with it: {kept}");
    let gateway = &rig.hub.gateway;
    // Ada has no account here, so her rows give her nothing: what the device opens is hers, not more.
    assert_eq!(gateway.opens_of_device(Some("user:ada")), kernel::Opens::nothing());
    assert!(
        gateway.opens_of_device(None).every(),
        "linked before it was kept, by the only manager there was"
    );
}
