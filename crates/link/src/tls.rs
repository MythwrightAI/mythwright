//! The HTTP clients this program builds, each with the cryptography TLS is made of (card 963): rustls on `aws-lc-rs`,
//! the owner's choice of 2026-12-05 for its post-quantum key exchange, which it prefers (`X25519MLKEM768` first,
//! the `prefer-post-quantum` feature), over `ring`, which has none. The provider is installed for the process before
//! any client is built, so that every client of it, and any library that builds one, agrees on it; every client is
//! built here, and the `tls` gate refuses a client built anywhere else, and a `ring` back in the lockfile
//! (`xtask/src/tls.rs`).
//!
//! Every client of the process is handed one TLS configuration, made the first time a client is built, as reqwest
//! would make it for each: the provider above, every version of TLS, the system's roots checked by the platform's
//! verifier, and HTTP/1.1 asked for. Made by reqwest for each client, it read and parsed every root of the system
//! again, a few milliseconds each time; a node builds several clients as it starts, and that was a tenth of the
//! processor time of the API's suite (card 1446). Where the system has no roots to be read, nothing is made here and
//! each client is left to reqwest, which says so as it did.

use std::sync::{Arc, Once, OnceLock};

static READY: Once = Once::new();

/// The configuration every client is handed, where one could be made.
static MADE: OnceLock<Option<rustls::ClientConfig>> = OnceLock::new();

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

/// What reqwest makes for a client that says nothing of TLS, made once: nothing where the system's roots cannot be
/// read, or where a provider installed before is not one TLS can be made with.
fn made() -> Option<rustls::ClientConfig> {
    MADE.get_or_init(|| {
        let provider =
            rustls::crypto::CryptoProvider::get_default().cloned().unwrap_or_else(|| Arc::new(provider()));
        let verifier = rustls_platform_verifier::Verifier::new(provider.clone()).ok()?;
        let mut config = rustls::ClientConfig::builder_with_provider(provider)
            .with_protocol_versions(rustls::ALL_VERSIONS)
            .ok()?
            .dangerous()
            .with_custom_certificate_verifier(Arc::new(verifier))
            .with_no_client_auth();
        // What reqwest asks for with no HTTP/2 built in, as this program builds it.
        config.alpn_protocols = vec![b"http/1.1".to_vec()];
        Some(config)
    })
    .clone()
}

/// A client as `reqwest` makes one by default.
pub fn client() -> reqwest::Client {
    match made() {
        Some(_) => {
            builder().build().expect("a client of the configuration made once is built as reqwest builds one")
        }
        None => reqwest::Client::new(),
    }
}

/// Whether `address` is plain HTTP (`http://`), which no TLS is spoken to.
pub fn plain(address: &str) -> bool {
    address.get(..7).is_some_and(|scheme| scheme.eq_ignore_ascii_case("http://"))
}

/// A client for asking one address: one of plain HTTP reads none of the system's roots, and one over TLS is made as
/// [`client`] makes one. A command of the command line asks one factory at one address, nearly always the one on this
/// machine, and read every root for it each time: a third of what a short command took (card 1466), and a command
/// that panicked on a system with no roots to read. The plain one follows no redirect to TLS, which it could not
/// check. Where the roots could not be read for one over TLS, that is said.
pub fn for_address(address: &str) -> Result<reqwest::Client, String> {
    ready();
    if !plain(address) {
        return builder()
            .build()
            .map_err(|err| format!("no connection over TLS can be made to {address}, as this system's roots could not be read: {err}"));
    }
    let follows = reqwest::redirect::Policy::custom(|attempt| {
        if plain(attempt.url().as_str()) && attempt.previous().len() < 10 {
            attempt.follow()
        } else {
            attempt.stop()
        }
    });
    reqwest::Client::builder()
        .tls_certs_only(Vec::new())
        .redirect(follows)
        .build()
        .map_err(|err| format!("no client could be made to ask {address}: {err}"))
}

/// A client to be built as its caller says.
pub fn builder() -> reqwest::ClientBuilder {
    ready();
    match made() {
        Some(config) => reqwest::Client::builder().tls_backend_preconfigured(config),
        None => reqwest::Client::builder(),
    }
}

/// Why no connection over TLS was made, where `err` is that one was not: what is wrong with the certificate the other
/// side answered with, in words that follow "it", or what else kept the two from agreeing. Nothing where `err` is of
/// anything else.
pub fn refused(err: &(dyn std::error::Error + 'static)) -> Option<String> {
    use rustls::CertificateError as Wrong;
    let mut at = Some(err);
    while let Some(one) = at {
        if let Some(said) = one.downcast_ref::<rustls::Error>() {
            return Some(match said {
                rustls::Error::InvalidCertificate(wrong) => {
                    let why = match wrong {
                        Wrong::UnknownIssuer => "nobody this machine trusts vouches for it".to_string(),
                        Wrong::Expired | Wrong::ExpiredContext { .. } => "it is out of date".to_string(),
                        Wrong::NotValidYet | Wrong::NotValidYetContext { .. } => {
                            "it is not good yet, or this machine's clock is wrong".to_string()
                        }
                        Wrong::NotValidForName | Wrong::NotValidForNameContext { .. } => {
                            "it is another name's".to_string()
                        }
                        Wrong::Revoked => "it was taken back".to_string(),
                        other => other.to_string(),
                    };
                    format!("answered with a certificate this machine does not trust: {why}")
                }
                other => format!("made no connection over TLS: {other}"),
            });
        }
        // What an error of reading or writing was made of is asked of it, for its source is what that came of, and is
        // passed over.
        let within = one.downcast_ref::<std::io::Error>().and_then(std::io::Error::get_ref);
        at = match within {
            Some(within) => Some(within),
            None => one.source(),
        };
    }
    None
}
