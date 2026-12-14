//! `issuer`: an issuer named by its key, listed with this factory's id for
//! it, a statement it signs brought to the door, one account cut off, and
//! the issuer taken away; held by the real binary.

use serde_json::Value;

use crate::Rig;

#[tokio::test]
async fn an_issuer_is_named_by_its_key_signs_somebody_in_and_is_cut_off_and_taken_away() {
    let rig = Rig::signed_in().await;
    rig.run(&["tier", "premium"]).await.ok();
    // What an issuer does, asking no daemon: a key made, its private half in a file of its own.
    let file = rig.dir.join("acme.key");
    let made = rig.run(&["issuer", "keypair", "--out", file.to_str().unwrap()]).await;
    assert_eq!(made.code, 0, "{}", made.err);
    let key = made.out.trim().to_string();
    assert_eq!(key.len(), 43, "{key}");
    assert!(made.err.contains("keep it as a password"), "{}", made.err);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(std::fs::metadata(&file).unwrap().permissions().mode() & 0o777, 0o600);
    }
    let none = rig.run(&["issuer", "list"]).await.ok();
    assert!(none.contains("no issuer is named"), "{none}");

    let named = rig.run(&["issuer", "add", "acme", "--key", &key, "--vouch", "@example.com"]).await.ok();
    assert!(named.contains("acme is named, and vouches for @example.com"), "{named}");
    let listed = rig.run(&["issuer", "list"]).await.ok();
    let audience = listed.lines().next().unwrap().rsplit(' ').next().unwrap().to_string();
    assert!(
        listed.contains("acme") && listed.contains("1 key(s)") && listed.contains("sessions last 1d"),
        "{listed}"
    );

    let statement = rig
        .run(&[
            "issuer",
            "sign",
            "--from",
            file.to_str().unwrap(),
            "--for",
            &audience,
            "--subject",
            "user_01",
            "--name",
            "Grace",
            "--email",
            "grace@example.com",
        ])
        .await
        .ok();
    assert!(statement.starts_with("st1."), "{statement}");
    let body = serde_json::json!({ "statement": statement.trim() }).to_string();
    let signed: Value =
        serde_json::from_str(&rig.run(&["api", "POST", "/api/signin/issued", "--body", &body]).await.ok())
            .unwrap();
    assert_eq!(signed["account"]["name"], "Grace", "{signed}");

    let cut = rig.run(&["issuer", "cut", "acme", "grace@example.com"]).await.ok();
    assert!(cut.contains("cut off from signing in by the word of acme: 1 session(s) ended"), "{cut}");
    let back = rig.run(&["issuer", "cut", "acme", "grace@example.com", "--not"]).await.ok();
    assert!(back.contains("signs in by the word of acme again"), "{back}");
    let gone = rig.run(&["issuer", "remove", "acme"]).await.ok();
    assert!(gone.contains("acme is gone, and signs nobody in: 0 session(s) ended"), "{gone}");
    let refused = rig.run(&["issuer", "remove", "acme"]).await;
    assert!(refused.code != 0 && refused.err.contains("there is no issuer called `acme`"), "{}", refused.err);
}
