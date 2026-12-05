//! The HTTP clients this program builds, each with the cryptography TLS is made of (card 963): rustls on `aws-lc-rs`,
//! the owner's choice of 2026-12-05 for its post-quantum key exchange, which it prefers (`X25519MLKEM768` first,
//! the `prefer-post-quantum` feature), over `ring`, which has none. The provider is installed for the process before
//! any client is built, so that every client of it, and any library that builds one, agrees on it; every client is
//! built here, and the `tls` gate refuses a client built anywhere else, and a `ring` back in the lockfile
//! (`xtask/src/tls.rs`).

use std::sync::Once;

static READY: Once = Once::new();

/// The provider every client is built with: `aws-lc-rs`, its key exchanges post-quantum first.
pub fn provider() -> rustls::crypto::CryptoProvider {
    rustls::crypto::aws_lc_rs::default_provider()
}

/// Installs [`provider`] as the process's, once; a provider installed already is left as it is.
fn ready() {
    READY.call_once(|| {
        let _ = provider().install_default();
    });
}

/// A client as `reqwest` makes one by default.
pub fn client() -> reqwest::Client {
    ready();
    reqwest::Client::new()
}

/// A client to be built as its caller says.
pub fn builder() -> reqwest::ClientBuilder {
    ready();
    reqwest::Client::builder()
}
