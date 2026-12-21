//! A second writing of each format, by hand, from what `link`'s module docs
//! say and nothing of its code: the derivation of a key from the seed, the
//! two handshakes made with `snow` directly (with an ephemeral key that can
//! be fixed, so that a transcript comes out the same every run), and a
//! frame's records. The pinned bytes are made by this writing; `link` is
//! held to them by being run against it.

use aws_lc_rs::kem::{AlgorithmId, Ciphertext, DecapsulationKey, EncapsulationKey, ML_KEM_768};
use sha2::{Digest, Sha256};
use snow::params::DHChoice;
use snow::resolvers::{CryptoResolver, DefaultResolver};
use snow::{HandshakeState, StatelessTransportState};

/// The two handshakes, by the names Noise gives them.
pub const IK: &str = "Noise_IK_25519_ChaChaPoly_BLAKE2s";
pub const IK_PSK2: &str = "Noise_IKpsk2_25519_ChaChaPoly_BLAKE2s";

/// What the key for links is made for (`own`'s `LINK`).
pub const LINK_PURPOSE: &str = "the key a device and its hub prove to each other (Noise, X25519)";
/// What the key for sealing at rest is made for (`kept`'s `AT_REST`).
pub const AT_REST_PURPOSE: &str =
    "what this installation keeps secret, sealed where it is kept (XChaCha20-Poly1305)";
/// What the key that proves the data folder is made for (`own`'s `OPENS`).
pub const OPENS_PURPOSE: &str =
    "the command line proves it can read this factory's data folder, for a link that signs its owner in";

/// The most of a frame one record carries: a Noise message, less its tag
/// and the eight bytes that say which frame a record is of.
pub const PART: usize = 65535 - 16 - 8;

/// The thirty-two bytes an installation whose secret is `seed` has for
/// `purpose`: the SHA-256 of a version's words, the purpose's length and
/// the purpose, and the seed.
pub fn derived(seed: &[u8; 32], purpose: &str) -> [u8; 32] {
    let mut hash = Sha256::new();
    hash.update(b"a key of an installation, version 1\0");
    hash.update((purpose.len() as u64).to_be_bytes());
    hash.update(purpose.as_bytes());
    hash.update(seed);
    hash.finalize().into()
}

/// The X25519 public half of `private`.
pub fn public_of(private: &[u8; 32]) -> [u8; 32] {
    let mut pair = DefaultResolver.resolve_dh(&DHChoice::Curve25519).unwrap();
    pair.set(private);
    pair.pubkey().try_into().unwrap()
}

/// One side of a handshake, made with snow alone.
pub struct Hand {
    pub state: HandshakeState,
}

impl Hand {
    /// The device's side: it holds `hub`'s public key before it says a word.
    pub fn device(
        pattern: &str,
        purpose: &[u8],
        private: &[u8; 32],
        hub: &[u8; 32],
        ephemeral: Option<&[u8; 32]>,
    ) -> Hand {
        let mut builder = snow::Builder::new(pattern.parse().unwrap())
            .local_private_key(private)
            .unwrap()
            .remote_public_key(hub)
            .unwrap()
            .prologue(purpose)
            .unwrap();
        if let Some(ephemeral) = ephemeral {
            builder = builder.fixed_ephemeral_key_for_testing_only(ephemeral);
        }
        Hand { state: builder.build_initiator().unwrap() }
    }

    /// The hub's side: it learns the device's key from the first message.
    pub fn hub(pattern: &str, purpose: &[u8], private: &[u8; 32], ephemeral: Option<&[u8; 32]>) -> Hand {
        let mut builder = snow::Builder::new(pattern.parse().unwrap())
            .local_private_key(private)
            .unwrap()
            .prologue(purpose)
            .unwrap();
        if let Some(ephemeral) = ephemeral {
            builder = builder.fixed_ephemeral_key_for_testing_only(ephemeral);
        }
        Hand { state: builder.build_responder().unwrap() }
    }

    pub fn write(&mut self, payload: &[u8]) -> Vec<u8> {
        let mut message = vec![0u8; 65535];
        let length = self.state.write_message(payload, &mut message).unwrap();
        message.truncate(length);
        message
    }

    pub fn read(&mut self, message: &[u8]) -> Result<Vec<u8>, snow::Error> {
        let mut payload = vec![0u8; 65535];
        let length = self.state.read_message(message, &mut payload)?;
        payload.truncate(length);
        Ok(payload)
    }

    /// Sets the key `psk2` reads: the SHA-256 of what both say first and
    /// `, psk`, the KEM's shared secret and its ciphertext, in slot 2.
    pub fn psk(&mut self, purpose: &[u8], shared: &[u8], ct: &[u8]) {
        let mut hash = Sha256::new();
        hash.update(purpose);
        hash.update(b", psk");
        hash.update(shared);
        hash.update(ct);
        let psk: [u8; 32] = hash.finalize().into();
        self.state.set_psk(2, &psk).unwrap();
    }

    pub fn done(self) -> StatelessTransportState {
        self.state.into_stateless_transport_mode().unwrap()
    }
}

/// The ML-KEM-768 key pair a device by hand offers in version 2.
pub struct Kem {
    pub private: DecapsulationKey<AlgorithmId>,
    pub public: Vec<u8>,
}

impl Kem {
    pub fn fresh() -> Kem {
        let private = DecapsulationKey::generate(&ML_KEM_768).unwrap();
        let public = private.encapsulation_key().unwrap().key_bytes().unwrap().as_ref().to_vec();
        Kem { private, public }
    }

    pub fn of(private: &[u8], public: &[u8]) -> Kem {
        Kem { private: DecapsulationKey::new(&ML_KEM_768, private).unwrap(), public: public.to_vec() }
    }

    pub fn shared(&self, ct: &[u8]) -> Vec<u8> {
        self.private.decapsulate(Ciphertext::from(ct)).unwrap().as_ref().to_vec()
    }
}

/// What a hub by hand sends back for `ek`: the ciphertext and the shared secret.
pub fn encapsulated(ek: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let (ct, shared) = EncapsulationKey::new(&ML_KEM_768, ek).unwrap().encapsulate().unwrap();
    (ct.as_ref().to_vec(), shared.as_ref().to_vec())
}

/// A frame as the docs lay it out: what is said is preceded by how many
/// records it has (two bytes) and its kind (one), cut into parts, and each
/// part sealed under its number with the frame's first number before it,
/// behind that number (eight bytes) and the sealed length (two).
pub fn seal(transport: &StatelessTransportState, first: u64, kind: u8, content: &[u8]) -> Vec<u8> {
    let count = (3 + content.len()).div_ceil(PART).max(1);
    let mut plain = (count as u16).to_be_bytes().to_vec();
    plain.push(kind);
    plain.extend_from_slice(content);
    let mut sealed = Vec::new();
    let mut message = vec![0u8; 65535];
    for (index, part) in plain.chunks(PART).enumerate() {
        let number = first + index as u64;
        let record = [&first.to_be_bytes()[..], part].concat();
        let length = transport.write_message(number, &record, &mut message).unwrap();
        sealed.extend_from_slice(&number.to_be_bytes());
        sealed.extend_from_slice(&(length as u16).to_be_bytes());
        sealed.extend_from_slice(&message[..length]);
    }
    sealed
}

/// A frame read back as the docs lay it out: its first number, its kind and
/// what it says, each record's layout looked at on the way.
pub fn open(transport: &StatelessTransportState, sealed: &[u8]) -> (u64, u8, Vec<u8>) {
    let mut rest = sealed;
    let mut plain = Vec::new();
    let mut first = None;
    let mut records = 0usize;
    let mut message = vec![0u8; 65535];
    while !rest.is_empty() {
        let number = u64::from_be_bytes(rest[..8].try_into().unwrap());
        let length = u16::from_be_bytes(rest[8..10].try_into().unwrap()) as usize;
        let read = transport.read_message(number, &rest[10..10 + length], &mut message).unwrap();
        let begun = *first.get_or_insert(number);
        assert_eq!(number, begun + records as u64, "the records' numbers follow one another");
        assert_eq!(
            u64::from_be_bytes(message[..8].try_into().unwrap()),
            begun,
            "each record names its frame"
        );
        plain.extend_from_slice(&message[8..read]);
        records += 1;
        rest = &rest[10 + length..];
    }
    assert_eq!(u16::from_be_bytes([plain[0], plain[1]]) as usize, records, "the first record says how many");
    (first.unwrap(), plain[2], plain[3..].to_vec())
}
