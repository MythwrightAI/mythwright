//! Issuers and their statements (`people::issuers`, `people::stated`): the
//! format to the byte, with vectors an issuer written elsewhere is checked
//! against, and what taking an issuer's word back reaches.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use kernel::{Clock, ErrorKind};
use link::signed::Signer;
use people::stated::{self, Said};
use people::{Identity, Named};

use crate::Rig;

/// The secret key of RFC 8032's first test of Ed25519, as a seed.
const RFC_SEED: &str = "9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60";

/// Its public key, as the RFC gives it.
const RFC_PUBLIC: &str = "d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a";

/// What the vector's statement says, as its bytes are written.
const VECTOR_PAYLOAD: &str = r#"{"aud":"0f1e-2d3c-4b5a-6978-8796","sub":"user_01","name":"Ada","email":"ada@example.com","iat":1767225600,"exp":1767225900,"nonce":"n0nce-for-the-vector"}"#;

/// That statement, signed with the RFC's key: what an issuer that writes
/// the same bytes must come to, letter for letter (OpenSSL's `pkeyutl -sign -rawin` with the same key comes to the
/// same signature).
const VECTOR: &str = "st1.11qYAYKxCrfVS_7TyWQHOg7hcvPapiMlrwIaaPcHURo.eyJhdWQiOiIwZjFlLTJkM2MtNGI1YS02OTc4LTg3OTYiLCJzdWIiOiJ1c2VyXzAxIiwibmFtZSI6IkFkYSIsImVtYWlsIjoiYWRhQGV4YW1wbGUuY29tIiwiaWF0IjoxNzY3MjI1NjAwLCJleHAiOjE3NjcyMjU5MDAsIm5vbmNlIjoibjBuY2UtZm9yLXRoZS12ZWN0b3IifQ.STT2uyB94kDvdEZWnOlD-OmYQtBU9VNtwwXZs5Y_Q2xBEr_yvsQvtMpa97ira02wWtIvvOlt4xvMaxyDtdXCAw";

fn hex(text: &str) -> Vec<u8> {
    (0..text.len()).step_by(2).map(|at| u8::from_str_radix(&text[at..at + 2], 16).unwrap()).collect()
}

fn rfc_signer() -> Signer {
    Signer::from_seed(&hex(RFC_SEED)).unwrap()
}

#[test]
fn a_statement_signed_with_the_rfcs_key_comes_to_the_vector_letter_for_letter() {
    let signer = rfc_signer();
    // The key is the RFC's: the curve is Ed25519 as everybody writes it.
    assert_eq!(signer.public().to_vec(), hex(RFC_PUBLIC));
    assert_eq!(stated::key_text(&signer.public()), "11qYAYKxCrfVS_7TyWQHOg7hcvPapiMlrwIaaPcHURo");
    let written = stated::write_payload(&signer, VECTOR_PAYLOAD.as_bytes());
    assert_eq!(written, VECTOR, "the statement, whole");
    // Read back: its key, what it says, and a signature that is its key's.
    let read = stated::read(&written).unwrap();
    assert_eq!(read.key.to_vec(), hex(RFC_PUBLIC));
    assert!(read.signed_by_its_key());
    let said = read.said().unwrap();
    assert_eq!(
        said,
        Said {
            aud: "0f1e-2d3c-4b5a-6978-8796".into(),
            sub: "user_01".into(),
            name: "Ada".into(),
            email: Some("ada@example.com".into()),
            iat: 1_767_225_600,
            exp: 1_767_225_900,
            nonce: "n0nce-for-the-vector".into(),
        }
    );
    // What was signed is the bytes before the last full stop, as sent.
    let (signed, signature) = written.rsplit_once('.').unwrap();
    assert!(link::signed::checks(
        &signer.public(),
        signed.as_bytes(),
        &URL_SAFE_NO_PAD.decode(signature).unwrap()
    ));
}

#[test]
fn a_statement_changed_after_it_was_signed_or_signed_by_another_key_is_not_its_keys() {
    let signer = rfc_signer();
    let written = stated::write_payload(&signer, VECTOR_PAYLOAD.as_bytes());
    // One letter of what it says changed.
    let parts: Vec<&str> = written.split('.').collect();
    let changed = VECTOR_PAYLOAD.replace("\"Ada\"", "\"Eve\"");
    let forged = format!("{}.{}.{}.{}", parts[0], parts[1], URL_SAFE_NO_PAD.encode(changed), parts[3]);
    assert!(!stated::read(&forged).unwrap().signed_by_its_key());
    // Signed by another key, naming the RFC's.
    let other = Signer::from_seed(&[7u8; 32]).unwrap();
    let theirs = stated::write_payload(&other, VECTOR_PAYLOAD.as_bytes());
    let signature = theirs.rsplit_once('.').unwrap().1;
    let named = format!("{}.{signature}", written.rsplit_once('.').unwrap().0);
    assert!(!stated::read(&named).unwrap().signed_by_its_key());
}

#[test]
fn what_is_not_a_statement_is_refused_with_what_one_is() {
    for (text, says) in [
        ("hello", "is not a statement from an issuer"),
        ("st1.a.b", "is not a statement from an issuer"),
        ("st2.a.b.c", "reads statements of version 1"),
        ("st1.short.e30.c2ln", "is not an issuer's key"),
    ] {
        let refused = stated::read(text).expect_err(text);
        assert_eq!(refused.kind, ErrorKind::Invalid, "{text}");
        assert!(refused.message.contains(says), "{text}: {}", refused.message);
    }
    let long = format!("st1.{}", "a".repeat(stated::LONGEST));
    assert!(stated::read(&long).unwrap_err().message.contains("is read up to 4096"));
    // A field the factory does not read is refused, so that nobody thinks it was taken.
    let signer = rfc_signer();
    let plan = VECTOR_PAYLOAD.replace("\"nonce\"", "\"plan\":\"enterprise\",\"nonce\"");
    let refused = stated::read(&stated::write_payload(&signer, plan.as_bytes())).unwrap().said().unwrap_err();
    assert!(refused.message.contains("unknown field `plan`"), "{}", refused.message);
    let short = VECTOR_PAYLOAD.replace("n0nce-for-the-vector", "short");
    let refused =
        stated::read(&stated::write_payload(&signer, short.as_bytes())).unwrap().said().unwrap_err();
    assert!(refused.message.contains("`nonce` is 16 to 128"), "{}", refused.message);
}

#[test]
fn a_statement_is_good_only_within_its_minutes_and_lives_ten_at_most() {
    let said = |iat: i64, exp: i64| Said {
        aud: "f".into(),
        sub: "s".into(),
        name: "n".into(),
        email: None,
        iat,
        exp,
        nonce: "0123456789abcdef".into(),
    };
    let now = 1_767_225_600_000;
    assert!(stated::timely(&said(1_767_225_600, 1_767_225_900), now).is_ok());
    let expired = stated::timely(&said(1_767_225_000, 1_767_225_300), now).unwrap_err();
    assert!(expired.message.contains("expired 300 seconds ago"), "{}", expired.message);
    let long = stated::timely(&said(1_767_225_600, 1_767_225_600 + 601), now).unwrap_err();
    assert!(long.message.contains("lives up to ten minutes"), "{}", long.message);
    let ahead = stated::timely(&said(1_767_225_700, 1_767_225_900), now).unwrap_err();
    assert!(ahead.message.contains("100 seconds from now"), "{}", ahead.message);
    // A minute ahead is two clocks, and is taken.
    assert!(stated::timely(&said(1_767_225_660, 1_767_225_900), now).is_ok());
}

#[test]
fn whom_an_issuer_may_vouch_for_is_anybody_a_domain_or_an_address() {
    let words: Vec<String> = ["any", "@Example.com", "ada@other.org"]
        .iter()
        .map(|word| stated::vouch_word(word).unwrap())
        .collect();
    assert_eq!(words, ["any", "@example.com", "ada@other.org"]);
    let domain = vec!["@example.com".to_string()];
    assert!(stated::vouched(&domain, Some("Grace@Example.com")));
    assert!(!stated::vouched(&domain, Some("grace@example.com.evil.org")));
    assert!(!stated::vouched(&domain, Some("grace@notexample.com")));
    assert!(!stated::vouched(&domain, None), "an address is needed for a domain");
    assert!(stated::vouched(&["any".to_string()], None));
    for wrong in ["", "everyone", "@", "@com", "a b@example.com"] {
        assert!(stated::vouch_word(wrong).is_err(), "{wrong}");
    }
}

/// The owner, holding all they hold.
async fn owner(identity: &Identity) -> kernel::Principal {
    let owner = identity.register("ada@example.com", "Ada", "correct horse", None, true).await.unwrap();
    owner.account.principal()
}

fn named(signer: &Signer, vouches: &[&str]) -> Named {
    Named {
        keys: vec![stated::key_text(&signer.public())],
        vouches: vouches.iter().map(|word| word.to_string()).collect(),
        session: None,
    }
}

fn statement(rig: &Rig, signer: &Signer, sub: &str, email: Option<&str>, nonce: &str) -> String {
    let now = rig.clock.now_ms() / 1000;
    let said = Said {
        aud: "this-factory".into(),
        sub: sub.into(),
        name: "Grace".into(),
        email: email.map(str::to_string),
        iat: now,
        exp: now + 300,
        nonce: format!("{nonce:0>16}"),
    };
    stated::write(signer, &said)
}

#[tokio::test]
async fn an_account_an_issuer_vouches_for_is_refused_a_password_that_would_outlive_its_word() {
    let rig = Rig::new().await;
    let identity = &rig.identity;
    let owner = owner(identity).await;
    let signer = Signer::from_seed(&[3u8; 32]).unwrap();
    identity.put_issuer("acme", named(&signer, &["any"]), &owner).await.unwrap();
    let text = statement(&rig, &signer, "user_02", None, "first");
    let (signed, issuer) = identity.sign_in_issued(&text, "this-factory").await.unwrap();
    assert_eq!(issuer, "acme");
    // No address was given: the account's is one nobody can be at.
    assert!(signed.account.email.ends_with("@issued.invalid"), "{}", signed.account.email);
    let grace = identity.authenticate(&signed.token).await.unwrap();
    let refused = identity
        .set_password(&grace, Some("grace@example.com"), "a long password")
        .await
        .expect_err("refused");
    assert_eq!(refused.kind, ErrorKind::Denied);
    assert!(refused.message.contains("a password would outlive"), "{}", refused.message);
}

/// The point everybody's made-up signature checks under, as a key is written.
const NOBODYS: &str = "AQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA";

#[tokio::test]
async fn an_issuer_is_not_named_with_nobodys_key_and_one_kept_with_it_is_not_believed_and_says_why() {
    let rig = Rig::new().await;
    let identity = &rig.identity;
    let whole = identity.register("ada@example.com", "Ada", "correct horse", None, true).await.unwrap();
    let whole = whole.account.principal();
    let signer = Signer::from_seed(&[4u8; 32]).unwrap();
    let mut nobodys = named(&signer, &["any"]);
    nobodys.keys = vec![NOBODYS.into()];
    let refused = identity.put_issuer("acme", nobodys, &whole).await.unwrap_err();
    assert_eq!(refused.kind, ErrorKind::Invalid);
    assert!(
        refused.message.contains("is nobody's key") && refused.message.contains("Ask the issuer"),
        "{}",
        refused.message
    );
    // No statement names it either, whatever its signature.
    let statement = format!(
        "st1.{NOBODYS}.{}.{}",
        URL_SAFE_NO_PAD.encode(VECTOR_PAYLOAD),
        URL_SAFE_NO_PAD.encode([0; 64])
    );
    assert!(stated::read(&statement).unwrap_err().message.contains("is nobody's key"));

    // One named before that was looked at.
    identity.put_issuer("acme", named(&signer, &["any"]), &whole).await.unwrap();
    assert_eq!(identity.issuers(&whole).await.unwrap()[0].refused, None);
    let kept = format!("[\"{NOBODYS}\"]");
    rig.journal.db().call(move |db| db.execute("UPDATE issuers SET keys = ?1", [kept])).await.unwrap();
    let why = identity.issuers(&whole).await.unwrap().remove(0).refused.expect("says why");
    assert!(why.contains("signs nobody in") && why.contains("Name it again"), "{why}");
    // Named again with its right key, it is believed.
    identity.put_issuer("acme", named(&signer, &["any"]), &whole).await.unwrap();
    assert_eq!(identity.issuers(&whole).await.unwrap()[0].refused, None);
}

#[tokio::test]
async fn naming_an_issuer_takes_elevation_and_a_key_of_its_own_and_no_plan() {
    let rig = Rig::new().await;
    let identity = &rig.identity;
    let made = identity.register("ada@example.com", "Ada", "correct horse", None, true).await.unwrap();
    let signer = Signer::from_seed(&[4u8; 32]).unwrap();
    // At rest, the owner is asked to confirm who they are.
    let at_rest = identity.authenticate(&made.token).await.unwrap();
    let refused = identity.put_issuer("acme", named(&signer, &["any"]), &at_rest).await.unwrap_err();
    assert_eq!(refused.kind, ErrorKind::Elevate, "{}", refused.message);
    let whole = made.account.principal();
    identity.put_issuer("acme", named(&signer, &["any"]), &whole).await.unwrap();
    // One key speaks for one issuer.
    let refused = identity.put_issuer("other", named(&signer, &["any"]), &whole).await.unwrap_err();
    assert_eq!(refused.kind, ErrorKind::Conflict);
    assert!(refused.message.contains("`acme` holds that key already"), "{}", refused.message);
    // A name, a key and a vouch are each held to what they may be.
    let mut wrong = named(&signer, &["any"]);
    wrong.keys = vec!["not-a-key".into()];
    assert!(
        identity
            .put_issuer("acme", wrong, &whole)
            .await
            .unwrap_err()
            .message
            .contains("is not an issuer's key")
    );
    assert!(identity.put_issuer("Acme!", named(&signer, &["any"]), &whole).await.is_err());
    assert!(
        identity
            .put_issuer("acme", named(&signer, &[]), &whole)
            .await
            .unwrap_err()
            .message
            .contains("--vouch")
    );
}
