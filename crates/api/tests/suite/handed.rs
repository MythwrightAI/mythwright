//! What a test is handed to reach its rig with: an HTTP client built
//! where every client is (`link::tls`), and leave to read and write the
//! channels its own rig holds.

/// Leave to read and write any channel, for what a test here does to
/// the channels its own rig holds.
pub fn own() -> studio::Reader {
    studio::Channels::daemon("a test reads and writes what its own rig holds")
}

/// An HTTP client for a test, built where every client is (`link::tls`).
pub fn client() -> reqwest::Client {
    link::tls::client()
}

/// The same, to be built as the test says.
pub fn client_builder() -> reqwest::ClientBuilder {
    link::tls::builder()
}
