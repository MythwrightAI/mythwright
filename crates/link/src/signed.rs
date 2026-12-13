//! A signature somebody outside makes with a key of their own, and its check
//! against the public half the factory's owner was given (Ed25519).
//!
//! An issuer the owner names (`people::issuers`) proves what it says of
//! somebody by signing it; the factory holds only the public half of its
//! key, and never anything that could sign. The curve and the check are
//! aws-lc-rs's, which TLS and the hybrid handshake build already: nothing
//! here is a signature of its own.
//!
//! [`Signer`] is the other half, for whoever writes an issuer of their own
//! and for the tests: it signs with a seed it is handed, and keeps it only
//! for as long as it is held.

use aws_lc_rs::signature::{ED25519, Ed25519KeyPair, KeyPair, ParsedPublicKey, UnparsedPublicKey};

use crate::{Error, Result};

/// How long a public key is.
pub const PUBLIC: usize = 32;

/// How long a signature is.
pub const SIGNATURE: usize = 64;

/// How long the seed a key pair is made from is.
pub const SEED: usize = 32;

/// Whether `signature` is what the private half of `public` makes of
/// `message`. Looked at whole, whatever is wrong with it: a key or a
/// signature of the wrong length is no signature of it.
pub fn checks(public: &[u8], message: &[u8], signature: &[u8]) -> bool {
    public.len() == PUBLIC
        && signature.len() == SIGNATURE
        && UnparsedPublicKey::new(&ED25519, public).verify(message, signature).is_ok()
}

/// Whether `public` is a key a signature can be checked against at all: the
/// right length, and a point of the curve, as aws-lc reads one.
pub fn is_key(public: &[u8]) -> bool {
    public.len() == PUBLIC && ParsedPublicKey::new(&ED25519, public).is_ok()
}

/// A key that signs: made from a seed, and holding it no longer than it is
/// held.
pub struct Signer {
    pair: Ed25519KeyPair,
}

impl std::fmt::Debug for Signer {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("Signer(a private key)")
    }
}

impl Signer {
    /// The key made from `seed`, thirty-two bytes.
    pub fn from_seed(seed: &[u8]) -> Result<Signer> {
        if seed.len() != SEED {
            return Err(Error::new(format!("a key is made from {SEED} bytes, and this is {}", seed.len())));
        }
        let pair = Ed25519KeyPair::from_seed_unchecked(seed)
            .map_err(|why| Error::new(format!("no key could be made of that seed: {why}")))?;
        Ok(Signer { pair })
    }

    /// The public half, which is what is handed to whoever checks.
    pub fn public(&self) -> [u8; PUBLIC] {
        let mut public = [0u8; PUBLIC];
        public.copy_from_slice(self.pair.public_key().as_ref());
        public
    }

    /// What the key makes of `message`.
    pub fn sign(&self, message: &[u8]) -> [u8; SIGNATURE] {
        let mut signature = [0u8; SIGNATURE];
        signature.copy_from_slice(self.pair.sign(message).as_ref());
        signature
    }
}
