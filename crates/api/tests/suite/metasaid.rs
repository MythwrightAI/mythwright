//! What `/api/meta` says beside what the program is, so that a page starting asks it first and little else before it
//! draws (card 1320): who is asking, as `/api/me` says it; where the journals were, for its events to be followed from
//! (`followed.rs` holds that nothing is missed from there); and the newest release, for its notes to be read only where
//! they are shown. Nothing of the three to whoever is not signed in.

use reqwest::StatusCode;
use serde_json::Value;

use crate::Rig;

#[tokio::test]
async fn meta_says_who_asks_as_me_does_where_the_journals_are_and_the_newest_release_and_none_of_it_to_nobody()
 {
    let rig = Rig::new().await;
    let meta = rig.read("/api/meta").await;
    assert_eq!(meta["signed_in"], true, "{meta}");
    assert_eq!(meta["me"], rig.read("/api/me").await, "as /api/me says it");
    assert!(meta["at"].as_str().is_some_and(|at| !at.is_empty()), "{meta}");
    let releases = rig.read("/api/releases").await;
    assert_eq!(
        meta["latest_release"], releases["releases"][0],
        "the newest, as /api/releases lists it first"
    );
    assert!(meta["latest_release"]["title"].is_string(), "{meta}");

    let (status, anybody) = rig.call(reqwest::Method::GET, "/api/meta", None, None).await;
    assert_eq!(status, StatusCode::OK, "{anybody}");
    assert_eq!(anybody["signed_in"], false, "{anybody}");
    for said in ["me", "at", "latest_release"] {
        assert_eq!(anybody[said], Value::Null, "{said} to nobody: {anybody}");
    }
}
