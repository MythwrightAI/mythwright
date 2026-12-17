//! A statement an issuer signs: who somebody is, for which factory, until
//! when. What it is as text, and the checks of it that need nothing kept.
//!
//! ```text
//! st1.<key>.<payload>.<signature>
//! ```
//!
//! Four parts joined by full stops, the last three in base64url without
//! padding: the version, the issuer's Ed25519 public key (32 bytes), a JSON
//! object (what it says), and the signature (64 bytes) of the ASCII bytes
//! before the last full stop. The signature is over the bytes as they were
//! sent, never over JSON read and written again, so that nothing has to be
//! written the same way twice. There is no field that names an algorithm:
//! the version says it, and a statement of another version is refused.
//!
//! What it says ([`Said`]) is `aud`, the factory it is for; `sub`, whom the
//! issuer means, as it always calls them; `name`; `email`, where it gives
//! one; `iat` and `exp`, seconds since the epoch; and `nonce`, which makes
//! each statement one of its kind. Nothing else: a field the factory does
//! not read is refused, so that no issuer believes a word of it was taken.
//!
//! What is checked against what is kept (which issuer holds the key, whether
//! the nonce was used) is [`crate::issuers`]. `docs/api.md` writes the format
//! out for whoever writes an issuer, with a statement worked through.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use kernel::{Error, Result};
use link::signed::{PUBLIC, SIGNATURE, Signer};
use serde::{Deserialize, Serialize};

/// What a statement of this version begins with.
pub const VERSION: &str = "st1";

/// The longest statement read: several times what a real one comes to.
pub const LONGEST: usize = 4096;

/// How long a statement may say it lives, from when it was made: ten
/// minutes. Nothing reaches one in its life (`docs/working/security.md`).
pub const LIVES_AT_MOST_S: i64 = 600;

/// How far ahead of this factory's clock a statement may say it was made:
/// two clocks are never quite one.
pub const AHEAD_S: i64 = 60;

/// The longest subject, name, email or factory's id a statement may say.
const LONGEST_WORD: usize = 200;

/// What a statement says.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Said {
    /// The factory it is for: its id for issuers (`issuer list` says it).
    pub aud: String,
    /// Whom the issuer means, as it calls them always: never an address.
    pub sub: String,
    /// What they are called.
    pub name: String,
    /// Their address, where the issuer gives one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// When it was made, in seconds since the epoch.
    pub iat: i64,
    /// When it stops being good, likewise.
    pub exp: i64,
    /// What makes this statement one of its kind: good for one sign-in.
    pub nonce: String,
}

/// A statement read as text, its signature not yet looked at.
#[derive(Clone, Debug)]
pub struct Read {
    /// The key it says signed it.
    pub key: [u8; PUBLIC],
    /// What was signed: everything before the last full stop.
    signed: String,
    payload: Vec<u8>,
    signature: Vec<u8>,
}

/// A key as a statement and an issuer are written with it: base64url.
pub fn key_text(public: &[u8]) -> String {
    URL_SAFE_NO_PAD.encode(public)
}

/// The key `text` writes, refused as one sentence where it is none.
pub fn key_of(text: &str) -> Result<[u8; PUBLIC]> {
    let refused = || {
        Error::invalid(format!(
            "`{}` is not an issuer's key: one is the {PUBLIC} bytes of an Ed25519 public key in base64url, \
             43 letters with no `=`",
            shortened(text)
        ))
    };
    let bytes = URL_SAFE_NO_PAD.decode(text.trim()).map_err(|_| refused())?;
    let key: [u8; PUBLIC] = bytes.try_into().map_err(|_| refused())?;
    if link::signed::is_small(&key) {
        return Err(Error::invalid(format!(
            "`{}` is nobody's key: it is a point of small order, under which anybody can make a signature that \
             checks. Ask the issuer for the public half of the key it signs with",
            shortened(text)
        )));
    }
    if !link::signed::is_key(&key) {
        return Err(refused());
    }
    Ok(key)
}

/// At most forty letters of what somebody sent, for a sentence about it.
fn shortened(text: &str) -> String {
    let text = text.trim();
    match text.char_indices().nth(40) {
        Some((at, _)) => format!("{}…", &text[..at]),
        None => text.to_string(),
    }
}

/// Reads `text` as a statement: its parts, and the key it names. Neither
/// the signature nor what it says is looked at yet.
pub fn read(text: &str) -> Result<Read> {
    let text = text.trim();
    if text.len() > LONGEST {
        return Err(Error::invalid(format!(
            "that statement is {} bytes, and one is read up to {LONGEST}: an issuer's statement says a few short \
             things",
            text.len()
        )));
    }
    let parts: Vec<&str> = text.split('.').collect();
    let shape = || {
        Error::invalid(format!(
            "that is not a statement from an issuer: one is `{VERSION}.`, then the issuer's key, what it says and \
             its signature, each in base64url, joined by full stops"
        ))
    };
    if parts.len() != 4 {
        return Err(shape());
    }
    if parts[0] != VERSION {
        return Err(Error::invalid(format!(
            "this factory reads statements of version 1, which begin `{VERSION}.`, and this one begins `{}.`: the \
             issuer is to make them as `docs/api.md` says",
            shortened(parts[0])
        )));
    }
    let key = key_of(parts[1])?;
    let payload = URL_SAFE_NO_PAD.decode(parts[2]).map_err(|_| shape())?;
    let signature = URL_SAFE_NO_PAD.decode(parts[3]).map_err(|_| shape())?;
    if signature.len() != SIGNATURE {
        return Err(Error::invalid(format!(
            "a statement's signature is {SIGNATURE} bytes, and this one's is {}",
            signature.len()
        )));
    }
    let signed = format!("{}.{}.{}", parts[0], parts[1], parts[2]);
    Ok(Read { key, signed, payload, signature })
}

impl Read {
    /// Whether its signature is what the key it names makes of it.
    pub fn signed_by_its_key(&self) -> bool {
        link::signed::checks(&self.key, self.signed.as_bytes(), &self.signature)
    }

    /// What it says, each field held to what it may be. Read only once its
    /// signature checks: nothing of what an unknown hand wrote is parsed.
    pub fn said(&self) -> Result<Said> {
        let said: Said = serde_json::from_slice(&self.payload).map_err(|why| {
            Error::invalid(format!(
                "what the statement says is not what one says (`aud`, `sub`, `name`, `email`, `iat`, `exp`, \
                 `nonce`, and nothing else): {why}"
            ))
        })?;
        for (field, value) in [("aud", &said.aud), ("sub", &said.sub), ("name", &said.name)] {
            if value.trim().is_empty() || value.len() > LONGEST_WORD || value.chars().any(char::is_control) {
                return Err(Error::invalid(format!(
                    "a statement's `{field}` is some words, at most {LONGEST_WORD} letters, and this one's is not"
                )));
            }
        }
        if said.email.as_ref().is_some_and(|email| email.len() > LONGEST_WORD) {
            return Err(Error::invalid(format!("a statement's `email` is at most {LONGEST_WORD} letters")));
        }
        let nonce_fits = (16..=128).contains(&said.nonce.len())
            && said.nonce.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_');
        if !nonce_fits {
            return Err(Error::invalid(
                "a statement's `nonce` is 16 to 128 letters, digits, `-` and `_`, made anew for each: this one's \
                 is not",
            ));
        }
        Ok(said)
    }
}

/// Whether `said` is good at `now_ms` by its times alone: made at most a
/// minute ahead of this clock, not yet expired, and living no longer than
/// ten minutes.
pub fn timely(said: &Said, now_ms: i64) -> Result<()> {
    let now = now_ms.div_euclid(1000);
    let lives = said.exp - said.iat;
    if lives <= 0 || lives > LIVES_AT_MOST_S {
        return Err(Error::invalid(format!(
            "a statement lives up to ten minutes from when it was made, and this one says it lives {lives} \
             seconds: the issuer is to make them short-lived, since nothing takes one back in its life"
        )));
    }
    if said.iat > now + AHEAD_S {
        return Err(Error::unauthenticated(format!(
            "that statement says it was made {} seconds from now: this factory's clock or the issuer's is wrong",
            said.iat - now
        )));
    }
    if said.exp <= now {
        return Err(Error::unauthenticated(format!(
            "that statement expired {} seconds ago: ask the issuer for another, each lives only minutes",
            now - said.exp
        )));
    }
    Ok(())
}

/// What an issuer may vouch for, as a word of it: `any`, every address at
/// a domain (`@example.com`), or one address. Written as kept.
pub fn vouch_word(word: &str) -> Result<String> {
    let word = word.trim().to_lowercase();
    let host =
        |host: &str| !host.is_empty() && host.contains('.') && !host.ends_with('.') && !host.starts_with('.');
    let fits = word == "any"
        || word.strip_prefix('@').is_some_and(|domain| host(domain) && !domain.contains('@'))
        || word.split_once('@').is_some_and(|(name, domain)| !name.is_empty() && host(domain));
    if !fits || word.chars().any(char::is_whitespace) || word.len() > LONGEST_WORD {
        return Err(Error::invalid(format!(
            "`{}` is not what an issuer may vouch for: say `any`, a domain as `@example.com`, or one address",
            shortened(&word)
        )));
    }
    Ok(word)
}

/// Whether what `vouches` says lets an issuer vouch for somebody with the
/// address `email` (none where the statement gives none, which only `any`
/// lets in).
pub fn vouched(vouches: &[String], email: Option<&str>) -> bool {
    let email = email.map(|email| email.trim().to_lowercase());
    vouches.iter().any(|word| match (word.as_str(), &email) {
        ("any", _) => true,
        (domain, Some(email)) if domain.starts_with('@') => email.ends_with(domain),
        (one, Some(email)) => one == email,
        (_, None) => false,
    })
}

/// A statement of `said`, signed by `signer`: what an issuer writes, here
/// for whoever writes one and for the tests.
pub fn write(signer: &Signer, said: &Said) -> String {
    let payload = serde_json::to_vec(said).unwrap_or_default();
    let signed = format!("{VERSION}.{}.{}", key_text(&signer.public()), URL_SAFE_NO_PAD.encode(payload));
    let signature = signer.sign(signed.as_bytes());
    format!("{signed}.{}", URL_SAFE_NO_PAD.encode(signature))
}

/// A statement written from its parts as they are given, signed by
/// `signer`: for showing what a statement whose payload is not one this
/// program would write comes to.
pub fn write_payload(signer: &Signer, payload: &[u8]) -> String {
    let signed = format!("{VERSION}.{}.{}", key_text(&signer.public()), URL_SAFE_NO_PAD.encode(payload));
    let signature = signer.sign(signed.as_bytes());
    format!("{signed}.{}", URL_SAFE_NO_PAD.encode(signature))
}
