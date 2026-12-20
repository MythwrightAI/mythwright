//! The personal session for management and the narrower door for a shell.
use crate::{Rig, STANDIN};
use people::CredentialKind;
use serde_json::{Value, json};

#[tokio::test]
async fn only_an_elevated_page_holding_shell_can_open_a_terminal() {
    let rig = Rig::new().await;
    let app = &rig.node().app;
    app.terminal_program(STANDIN.into());
    let identity = &app.studio.identity;
    let owner = identity.sign_in("ada@example.com", "correct horse").await.unwrap();
    let by = owner.account.principal();
    app.studio.projects.create("shop", None, &by).await.unwrap();
    let owner = identity.for_page(owner, None).await.unwrap();
    let url = format!("{}/api/terminals", rig.url);
    let http = crate::client();
    let open = || http.post(&url).json(&json!({"project":"shop","rows":24,"columns":80}));
    let cookie = |token: &str| format!("{}={token}", app.place.cookie);
    let page = owner.page.as_ref().unwrap();
    for request in [
        open(),
        open().header("x-page-key", page),
        open().header("cookie", cookie(&owner.token)),
        open().header("cookie", cookie(&owner.token)).header("x-page-key", "wrong"),
        open().bearer_auth(&owner.token).header("x-page-key", page),
    ] {
        assert_eq!(request.send().await.unwrap().status(), 401);
    }
    for kind in [CredentialKind::Agent, CredentialKind::Device, CredentialKind::Key] {
        let token = identity.issue(kind, &by.id, "Other", Some(vec!["shell".into()])).await.unwrap();
        assert_eq!(open().bearer_auth(token).send().await.unwrap().status(), 401);
    }
    assert_eq!(open().bearer_auth(&rig.token).send().await.unwrap().status(), 403);
    let signed = || open().header("cookie", cookie(&owner.token)).header("x-page-key", page);
    let response = signed().send().await.unwrap();
    assert_eq!(response.status(), 403);
    assert_eq!(response.json::<Value>().await.unwrap()["error"]["kind"], "elevate");
    let invite = identity.invite(&by, None).await.unwrap();
    let member =
        identity.register("nell@example.com", "Nell", "correct horse", Some(&invite), true).await.unwrap();
    let member = identity.for_page(member, None).await.unwrap();
    identity.elevate_with_password(&member.token, "correct horse", None).await.unwrap();
    let nell =
        || open().header("cookie", cookie(&member.token)).header("x-page-key", member.page.as_ref().unwrap());
    assert_eq!(nell().send().await.unwrap().status(), 403);
    identity.give(&member.account.id, "shell", &by).await.unwrap();
    assert_eq!(nell().send().await.unwrap().status(), 503);
    identity.elevate_owner(&owner.token, None).await.unwrap();
    identity
        .set_terminal_settings(people::terminal::Settings { most: 1, ..Default::default() }, &by)
        .await
        .unwrap();
    let _held = identity.terminal_session(&owner.token, page).await.unwrap();
    assert_eq!(signed().send().await.unwrap().status(), 409);
}
