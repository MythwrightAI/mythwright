//! One test binary for the crate; add modules here.
//!
//! What `link` promises anyone who speaks it, and the services who take it
//! by a pinned commit: the bytes of its formats (`pinned`), that the two
//! sides of a handshake and of a session find each other whichever side is
//! this crate (`shaken`), that nothing changed on the way is taken
//! (`refused`), and that the two versions of the handshake never take one
//! another's messages (`versions`). The gateway's suite drives the same code
//! as a device and its hub; this one drives it alone, and against a second
//! writing of each format made here by hand with `snow`, from what the
//! module docs say.

mod hand;
mod kept;
mod pinned;
mod refused;
mod shaken;
mod signed;
mod versions;

use std::path::{Path, PathBuf};

use link::own::{Keys, Own, SECRET_FILE};

/// A folder of a test's own, under the build's target directory, and gone
/// when the test has done with it.
pub struct Scratch(PathBuf);

impl std::ops::Deref for Scratch {
    type Target = Path;

    fn deref(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub fn scratch(name: &str) -> Scratch {
    let mut random = [0u8; 6];
    getrandom::fill(&mut random).unwrap();
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("link-{name}-{}", hex(&random)));
    std::fs::create_dir_all(&dir).unwrap();
    Scratch(dir)
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Bytes written as hex, with any white space between them.
pub fn unhex(text: &str) -> Vec<u8> {
    let digits: Vec<u8> = text.bytes().filter(|byte| !byte.is_ascii_whitespace()).collect();
    assert_eq!(digits.len() % 2, 0, "an odd number of hex digits");
    digits
        .chunks(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).expect("hex"))
        .collect()
}

/// Thirty-two bytes counting up from `first`: a seed or a key nobody would
/// use, and the same every run.
pub fn counting(first: u8) -> [u8; 32] {
    std::array::from_fn(|index| first.wrapping_add(index as u8))
}

/// The device's seed and the hub's, in every pinned transcript.
pub const DEVICE_SEED: u8 = 0x01;
pub const HUB_SEED: u8 = 0x21;

/// An installation whose secret is the seed counting up from `first`,
/// written as the daemon writes one: hex and a line's end, its owner's alone.
pub fn installation(name: &str, first: u8) -> (Scratch, Own) {
    let dir = scratch(name);
    let written = format!("{}\n", hex(&counting(first)));
    link::own::write_private(&dir.join(SECRET_FILE), written.as_bytes()).unwrap();
    let own = Own::open(&dir).unwrap();
    (dir, own)
}

/// The link keys of the installation whose seed counts up from `first`.
pub fn known_keys(first: u8) -> Keys {
    installation("keys", first).1.link().unwrap()
}

/// The link keys of an installation made now, with a secret of its own.
pub fn fresh_keys(name: &str) -> Keys {
    Own::open(&scratch(name)).unwrap().link().unwrap()
}
mod releases;
