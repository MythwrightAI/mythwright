use crate::Rig;
use people::terminal::{Proof, Settings};

#[tokio::test]
async fn proof_and_capacity_belong_to_the_opening_page_session() {
    let rig = Rig::new().await;
    let identity = &rig.identity;
    let ada = identity.register("ada@example.com", "Ada", "correct horse", None, true).await.unwrap();
    let ada = identity.for_page(ada, None).await.unwrap();
    let page = ada.page.as_deref().unwrap();
    let token = &ada.token;
    let settings = Settings { proof: Proof::Session, most: 1, idle_minutes: 12, grace_seconds: 0 };
    assert_eq!(identity.terminal_settings().await.unwrap(), Settings::default());
    let resting = identity.authenticate(token).await.unwrap();
    assert!(identity.set_terminal_settings(settings, &resting).await.is_err());
    identity.elevate_owner(token, None).await.unwrap();
    let elevated = identity.authenticate(token).await.unwrap();
    identity.set_terminal_settings(settings, &elevated).await.unwrap();
    assert_eq!(identity.terminal_settings().await.unwrap(), settings);
    let (first, saved) = identity.terminal_session(token, page).await.unwrap();
    assert!(identity.terminal_session(token, page).await.is_err());
    drop(first);
    assert!(identity.authenticate(&saved).await.is_err());
    identity.end_elevation(token).await.unwrap();
    let (_second, inside) = identity.terminal_session(token, page).await.unwrap();
    let who = identity.authenticate(&inside).await.unwrap();
    assert_eq!(who.id, ada.account.id);
    assert!(!who.can("elevated:grant"));
    identity.sign_out(token).await.unwrap();
    assert!(identity.authenticate(&inside).await.is_err());
    assert!(identity.terminal_session(token, page).await.is_err());
}

#[tokio::test]
async fn every_open_needs_current_proof_and_an_existing_terminal_needs_shell() {
    let rig = Rig::new().await;
    let identity = &rig.identity;
    let ada = identity.register("ada@example.com", "Ada", "correct horse", None, true).await.unwrap();
    let owner = ada.account.principal();
    let invite = identity.invite(&owner, None).await.unwrap();
    let nell =
        identity.register("nell@example.com", "Nell", "correct horse", Some(&invite), true).await.unwrap();
    let nell = identity.for_page(nell, None).await.unwrap();
    let page = nell.page.as_deref().unwrap();
    let token = &nell.token;
    identity.elevate_with_password(token, "correct horse", None).await.unwrap();
    assert!(identity.terminal_session(token, page).await.is_err());
    identity.give(&nell.account.id, "shell", &owner).await.unwrap();
    let (_session, inside) = identity.terminal_session(token, page).await.unwrap();
    identity.end_elevation(token).await.unwrap();
    let refused = identity.terminal_session(token, page).await.err().unwrap();
    assert_eq!(refused.kind, kernel::ErrorKind::Elevate);
    assert_eq!(identity.authenticate(&inside).await.unwrap().id, nell.account.id);
    identity.take(&nell.account.id, "shell", &owner).await.unwrap();
    assert!(identity.authenticate(&inside).await.is_err());
}
