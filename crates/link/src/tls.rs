//! The HTTP clients this program builds, each with the cryptography TLS is made of (card 963, the owner's choice of
//! rustls on `ring`). The client is built with no provider of its own (`rustls-no-provider`), and building one before
//! a provider is installed for the process stops it, on whatever path first builds one. So every client is built
//! here, which installs it first; the `tls` gate refuses a client built anywhere else (`xtask/src/tls.rs`).

use std::sync::Once;

static READY: Once = Once::new();

/// Installs `ring` as the process's provider, once; a provider installed already is left as it is.
fn ready() {
    READY.call_once(|| {
        let _ = rustls::crypto::ring::default_provider().install_default();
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
