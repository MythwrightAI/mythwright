//! Grants as they are kept (decision 0029): one request at a time under each, and a use counted and cut by a stop
//! before its message was written, still counted and closed as `stopped` as the daemon starts again.

use journal::EventQuery;
use kernel::{Principal, PrincipalKind};
use people::Grants;
use people::granted::Asked;

use crate::Rig;

fn ada() -> Principal {
    Principal {
        kind: PrincipalKind::User,
        id: "acct_ada".into(),
        name: "Ada".into(),
        scopes: vec!["*".into()],
        key: None,
        held_back: Vec::new(),
        opens: kernel::Opens::Every,
    }
}

fn asked() -> Asked {
    Asked {
        agent: "helper".into(),
        channel: "ch_shop".into(),
        channel_name: "shop".into(),
        naming: "grace".into(),
        ..Asked::default()
    }
}

#[tokio::test]
async fn one_request_at_a_time_holds_a_grant_and_lets_it_go_as_it_ends() {
    let rig = Rig::new().await;
    let grants = Grants::open(rig.journal.clone()).await.unwrap();
    let grant = grants.give(&ada(), asked()).await.unwrap();
    let held = grants.hold(&grant.id).expect("the first request holds it");
    assert!(grants.hold(&grant.id).is_none(), "a second is refused while the first is under way");
    let other = grants.give(&ada(), asked()).await.unwrap();
    assert!(grants.hold(&other.id).is_some(), "another grant is held apart");
    drop(held);
    assert!(grants.hold(&grant.id).is_some(), "let go of once the first ends");
}

#[tokio::test]
async fn a_use_cut_by_a_stop_before_its_message_stays_counted_and_is_closed_as_stopped_at_the_next_start() {
    let rig = Rig::new().await;
    let grants = Grants::open(rig.journal.clone()).await.unwrap();
    let grant = grants.give(&ada(), asked()).await.unwrap();
    let used = grants.begin_use(&grant.id).await.unwrap();
    // The daemon stops here, before the message is written, and starts again on the same data.
    let again = Grants::open(rig.journal.clone()).await.unwrap();
    let uses = again.uses(&grant.id).await.unwrap();
    assert_eq!(uses.len(), 1);
    assert_eq!((uses[0].id.as_str(), uses[0].status.as_str()), (used.as_str(), "stopped"));
    assert_eq!(
        again.find(&grant.id).await.unwrap().used,
        1,
        "a use that may have been spent is never given back"
    );
    // Said once, in the write that counted it.
    let said =
        rig.journal.read(EventQuery { topics: "grant.used".into(), ..Default::default() }).await.unwrap();
    assert_eq!(said.len(), 1);
    // A use closed already is as it was.
    again.close_use(&used, "made", Some("msg_1"), None).await.unwrap();
    assert_eq!(again.uses(&grant.id).await.unwrap()[0].status, "stopped");
}
