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

/// The points of small order, by what is written of each: its `y`, with the
/// top bit, which says the sign of `x`, left out. There are eight such
/// points, two for most of these; the last two are zero and one written a
/// second way, past the field's size, which some readers take.
///
/// None is the public half of anything. Times the number a message comes to,
/// such a point is one of the eight whatever the message is, so a signature
/// that checks under it can be made up by anybody in a few tries.
const SMALL: [[u8; PUBLIC]; 7] = [
    ends(0x00, 0x00, 0x00),
    ends(0x01, 0x00, 0x00),
    [
        0x26, 0xe8, 0x95, 0x8f, 0xc2, 0xb2, 0x27, 0xb0, 0x45, 0xc3, 0xf4, 0x89, 0xf2, 0xef, 0x98, 0xf0, 0xd5,
        0xdf, 0xac, 0x05, 0xd3, 0xc6, 0x33, 0x39, 0xb1, 0x38, 0x02, 0x88, 0x6d, 0x53, 0xfc, 0x05,
    ],
    [
        0xc7, 0x17, 0x6a, 0x70, 0x3d, 0x4d, 0xd8, 0x4f, 0xba, 0x3c, 0x0b, 0x76, 0x0d, 0x10, 0x67, 0x0f, 0x2a,
        0x20, 0x53, 0xfa, 0x2c, 0x39, 0xcc, 0xc6, 0x4e, 0xc7, 0xfd, 0x77, 0x92, 0xac, 0x03, 0x7a,
    ],
    ends(0xec, 0xff, 0x7f),
    ends(0xed, 0xff, 0x7f),
    ends(0xee, 0xff, 0x7f),
];

/// Thirty-two bytes that begin with `first`, end with `last`, and are `rest` between.
const fn ends(first: u8, rest: u8, last: u8) -> [u8; PUBLIC] {
    let mut bytes = [rest; PUBLIC];
    bytes[0] = first;
    bytes[PUBLIC - 1] = last;
    bytes
}

/// Whether `public` is a point of small order, under which anybody can make
/// a signature that checks: whoever names one as a key has named nobody.
pub fn is_small(public: &[u8]) -> bool {
    let Ok(mut point) = <[u8; PUBLIC]>::try_from(public) else { return false };
    point[PUBLIC - 1] &= 0x7f;
    SMALL.contains(&point)
}

/// Whether `signature` is what the private half of `public` makes of
/// `message`. Looked at whole, whatever is wrong with it: a key or a
/// signature of the wrong length is no signature of it, and nothing is a
/// signature of a point of small order ([`is_small`]).
pub fn checks(public: &[u8], message: &[u8], signature: &[u8]) -> bool {
    public.len() == PUBLIC
        && !is_small(public)
        && signature.len() == SIGNATURE
        && UnparsedPublicKey::new(&ED25519, public).verify(message, signature).is_ok()
}

/// Whether `public` is a key a signature can be checked against at all: the
/// right length, a point of the curve, as aws-lc reads one, and not one of
/// small order ([`is_small`]).
pub fn is_key(public: &[u8]) -> bool {
    public.len() == PUBLIC && !is_small(public) && ParsedPublicKey::new(&ED25519, public).is_ok()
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

mod lists;
pub use lists::{Keys, Pair, Refusal, Release, Signed, version};
