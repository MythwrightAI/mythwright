//! Signing in from an issuer (decision 0038): a statement an issuer the
//! owner named signed for this factory signs somebody in once, every other
//! is refused in a sentence that says what is wrong, and taking the
//! issuer's word back ends what it let in.

use std::time::Duration;

use kernel::Clock;
use link::signed::Signer;
use people::stated::{self, Said};
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

/// The issuer's key, and a key of nobody's.
fn acme() -> Signer {
    Signer::from_seed(&[11u8; 32]).unwrap()
}

/// A node with a manual clock, its owner on the premium plan, and `acme`
/// named, vouching for `vouches`.
async fn named(vouches: &[&str]) -> (Rig, kernel::ManualClock) {
    let clock = kernel::ManualClock::new();
    let theirs = clock.clone();
    let rig =
        Rig::with("api-issuers", move |config, _| config.clock = Some(std::sync::Arc::new(theirs))).await;
    let rig = Rig::owned(rig).await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let body = json!({ "keys": [stated::key_text(&acme().public())], "vouches": vouches });
    let (status, made) = rig.call(Method::PUT, "/api/issuers/acme", Some(&rig.token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    assert_eq!(made["made"], true, "{made}");
    (rig, clock)
}

/// This factory's id for issuers, as its owner reads it.
async fn audience(rig: &Rig) -> String {
    let listed = rig.read("/api/issuers").await;
    let audience = listed["audience"].as_str().unwrap().to_string();
    assert_eq!(audience, rig.node().app.gateway.id());
    audience
}

/// What a statement for Grace says, made now.
fn grace(clock: &kernel::ManualClock, audience: &str, nonce: &str) -> Said {
    let now = clock.now_ms() / 1000;
    Said {
        aud: audience.into(),
        sub: "user_07".into(),
        name: "Grace".into(),
        email: Some("grace@example.com".into()),
        iat: now,
        exp: now + 300,
        nonce: format!("{nonce:0>16}"),
    }
}

/// The statement brought to the door with no session: how it was answered.
async fn bring(rig: &Rig, statement: &str) -> (StatusCode, Value) {
    rig.call(Method::POST, "/api/signin/issued", None, Some(json!({ "statement": statement }))).await
}

async fn accounts(rig: &Rig) -> usize {
    rig.read("/api/accounts").await["accounts"].as_array().unwrap().len()
}

#[tokio::test]
async fn a_good_statement_signs_its_subject_in_once_to_an_account_found_by_issuer_and_subject() {
    let (rig, clock) = named(&["@example.com"]).await;
    let audience = audience(&rig).await;
    let (status, signed) = bring(&rig, &stated::write(&acme(), &grace(&clock, &audience, "first"))).await;
    assert_eq!(status, StatusCode::OK, "{signed}");
    let token = signed["token"].as_str().unwrap().to_string();
    let (status, me) = rig.call(Method::GET, "/api/me", Some(&token), None).await;
    assert_eq!(status, StatusCode::OK, "{me}");
    assert_eq!((&me["account"]["name"], &me["account"]["role"]), (&json!("Grace"), &json!("member")), "{me}");
    let said = rig.event("identity.issued", |_| true).await;
    assert_eq!(
        (&said.data["issuer"], &said.data["subject"], &said.data["made"]),
        (&json!("acme"), &json!("user_07"), &json!(true))
    );
    // Signed in again by another statement, the same account; by the same one again, nobody.
    let account = me["account"]["id"].clone();
    let again = stated::write(&acme(), &grace(&clock, &audience, "second"));
    let (status, signed) = bring(&rig, &again).await;
    assert_eq!((status, &signed["account"]["id"]), (StatusCode::OK, &account), "{signed}");
    let (status, refused) = bring(&rig, &again).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{refused}");
    assert!(refused["error"]["message"].as_str().unwrap().contains("was used already"), "{refused}");
    // A page is given a cookie, as signing in with a password gives one.
    let page =
        json!({ "statement": stated::write(&acme(), &grace(&clock, &audience, "third")), "page": true });
    let (status, signed) = rig.call(Method::POST, "/api/signin/issued", None, Some(page)).await;
    assert_eq!(status, StatusCode::OK, "{signed}");
    assert!(signed["page"].is_string() && signed.get("token").is_none(), "{signed}");
    // The session lasts what the issuer's sessions last: a day.
    clock.advance(Duration::from_secs(24 * 3600 + 1));
    let (status, _) = rig.call(Method::GET, "/api/me", Some(&token), None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn every_statement_that_does_not_hold_is_refused_in_a_sentence_and_makes_nobody() {
    let (rig, clock) = named(&["@example.com"]).await;
    let audience = audience(&rig).await;
    let before = accounts(&rig).await;
    let stranger = Signer::from_seed(&[12u8; 32]).unwrap();
    let good = stated::write(&acme(), &grace(&clock, &audience, "good"));
    // Signed by a key nobody named, naming acme's.
    let theirs = stated::write(&stranger, &grace(&clock, &audience, "wrongkey"));
    let wrong_key = format!(
        "{}.{}",
        stated::write(&acme(), &grace(&clock, &audience, "wrongkey")).rsplit_once('.').unwrap().0,
        theirs.rsplit_once('.').unwrap().1
    );
    let mut other_factory = grace(&clock, &audience, "elsewhere");
    other_factory.aud = "0000-0000-0000-0000-0000".into();
    let mut elsewhere = grace(&clock, &audience, "domain");
    elsewhere.email = Some("grace@other.org".into());
    let mut no_address = grace(&clock, &audience, "noaddress");
    no_address.email = None;
    let mut long = grace(&clock, &audience, "long");
    long.exp = long.iat + 3600;
    let expiring = stated::write(&acme(), &grace(&clock, &audience, "expiring"));
    for (statement, status, says) in [
        (wrong_key, StatusCode::UNAUTHORIZED, "signature is not its key's"),
        (theirs, StatusCode::UNAUTHORIZED, "no issuer here holds the key"),
        (
            stated::write(&acme(), &other_factory),
            StatusCode::UNAUTHORIZED,
            "is for the factory `0000-0000-0000-0000-0000`",
        ),
        (
            stated::write(&acme(), &elsewhere),
            StatusCode::FORBIDDEN,
            "may vouch for @example.com, and that statement is for grace@other.org",
        ),
        (stated::write(&acme(), &no_address), StatusCode::FORBIDDEN, "somebody with no address"),
        (stated::write(&acme(), &long), StatusCode::BAD_REQUEST, "lives up to ten minutes"),
        ("st1.nothing".to_string(), StatusCode::BAD_REQUEST, "is not a statement from an issuer"),
    ] {
        let (answered, refused) = bring(&rig, &statement).await;
        let message = refused["error"]["message"].as_str().unwrap_or_default();
        assert_eq!(answered, status, "{says}: {refused}");
        assert!(message.contains(says), "{says}: {message}");
    }
    // Expired: ten minutes on, the statement made then is refused.
    clock.advance(Duration::from_secs(600));
    let (status, refused) = bring(&rig, &expiring).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{refused}");
    assert!(refused["error"]["message"].as_str().unwrap().contains("expired 300 seconds ago"), "{refused}");
    assert_eq!(accounts(&rig).await, before, "nobody was made");
    // An address an account here has, vouched for by an issuer, is that account's and nobody else's.
    let mut ada = grace(&clock, &audience, "ada");
    ada.email = Some("ada@example.com".into());
    let (status, refused) = bring(&rig, &stated::write(&acme(), &ada)).await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    // The good one, kept till now, has expired too; one made now is taken.
    assert_eq!(bring(&rig, &good).await.0, StatusCode::UNAUTHORIZED);
    let (status, _) = bring(&rig, &stated::write(&acme(), &grace(&clock, &audience, "now"))).await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn removing_the_issuer_ends_the_sessions_it_opened_and_withdraws_the_keys_its_accounts_made() {
    let (rig, clock) = named(&["any"]).await;
    let audience = audience(&rig).await;
    let (_, signed) = bring(&rig, &stated::write(&acme(), &grace(&clock, &audience, "first"))).await;
    let session = signed["token"].as_str().unwrap().to_string();
    // A key Grace made with that session.
    let (status, key) = rig
        .call(
            Method::POST,
            "/api/credentials",
            Some(&session),
            Some(json!({ "name": "script", "scopes": ["board:read"] })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{key}");
    let key = key["token"].as_str().unwrap().to_string();
    // A member cannot see or take issuers away.
    let (status, _) = rig.call(Method::GET, "/api/issuers", Some(&session), None).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = rig.call(Method::DELETE, "/api/issuers/acme", Some(&session), None).await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, gone) = rig.call(Method::DELETE, "/api/issuers/acme", Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{gone}");
    assert_eq!(
        (gone["sessions"].as_u64(), gone["withdrawn"].as_array().map(Vec::len)),
        (Some(1), Some(1)),
        "{gone}"
    );
    for token in [&session, &key] {
        let (status, _) = rig.call(Method::GET, "/api/me", Some(token), None).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "nothing it let in answers");
    }
    let said = rig.event("identity.issuer.removed", |_| true).await;
    assert_eq!((&said.data["sessions"], &said.data["withdrawn"]), (&json!(1), &json!(1)));
    // And it signs nobody in, while the account stays.
    let (status, refused) = bring(&rig, &stated::write(&acme(), &grace(&clock, &audience, "after"))).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{refused}");
    assert!(
        refused["error"]["message"].as_str().unwrap().contains("no issuer here holds the key"),
        "{refused}"
    );
    assert_eq!(accounts(&rig).await, 2);
}

#[tokio::test]
async fn one_account_is_cut_off_from_its_issuer_and_let_back_and_a_key_taken_away_signs_everybody_out() {
    let (rig, clock) = named(&["any"]).await;
    let audience = audience(&rig).await;
    let (_, signed) = bring(&rig, &stated::write(&acme(), &grace(&clock, &audience, "first"))).await;
    let (session, account) = (signed["token"].as_str().unwrap().to_string(), signed["account"]["id"].clone());
    let path = format!("/api/issuers/acme/cut/{}", account.as_str().unwrap());
    let (status, cut) = rig.call(Method::PUT, &path, Some(&rig.token), None).await;
    assert_eq!((status, &cut["sessions"]), (StatusCode::OK, &json!(1)), "{cut}");
    assert_eq!(rig.call(Method::GET, "/api/me", Some(&session), None).await.0, StatusCode::UNAUTHORIZED);
    let (status, refused) = bring(&rig, &stated::write(&acme(), &grace(&clock, &audience, "cut"))).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(refused["error"]["message"].as_str().unwrap().contains("cut `user_07` off"), "{refused}");
    // Let back, by its address.
    let (status, back) =
        rig.call(Method::DELETE, "/api/issuers/acme/cut/grace@example.com", Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{back}");
    let (status, signed) = bring(&rig, &stated::write(&acme(), &grace(&clock, &audience, "back"))).await;
    assert_eq!(status, StatusCode::OK, "{signed}");
    let session = signed["token"].as_str().unwrap().to_string();
    // The issuer changes keys: the next added beside it ends nothing; the old taken away ends every session.
    let next = Signer::from_seed(&[13u8; 32]).unwrap();
    let keys = |all: &[&Signer]| all.iter().map(|one| stated::key_text(&one.public())).collect::<Vec<_>>();
    let both = json!({ "keys": keys(&[&acme(), &next]), "vouches": ["any"] });
    let (status, said) = rig.call(Method::PUT, "/api/issuers/acme", Some(&rig.token), Some(both)).await;
    assert_eq!(
        (status, &said["sessions"], &said["made"]),
        (StatusCode::OK, &json!(0), &json!(false)),
        "{said}"
    );
    assert_eq!(rig.call(Method::GET, "/api/me", Some(&session), None).await.0, StatusCode::OK);
    let only_next = json!({ "keys": keys(&[&next]), "vouches": ["any"] });
    let (status, said) = rig.call(Method::PUT, "/api/issuers/acme", Some(&rig.token), Some(only_next)).await;
    assert_eq!((status, &said["sessions"]), (StatusCode::OK, &json!(1)), "{said}");
    assert_eq!(rig.call(Method::GET, "/api/me", Some(&session), None).await.0, StatusCode::UNAUTHORIZED);
    let (status, signed) = bring(&rig, &stated::write(&next, &grace(&clock, &audience, "nextkey"))).await;
    assert_eq!((status, &signed["account"]["id"]), (StatusCode::OK, &account), "{signed}");
}
