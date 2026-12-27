//! Where a request came from: from this machine, or from somewhere else,
//! and under which place its wrong guesses are counted (card 1509).
//!
//! What is put in front of the daemon (a private network's serve, a
//! tunnel, a proxy) runs on this machine and asks from 127.0.0.1, for
//! somebody who may be anywhere. So where the connection came from says
//! nothing by itself. A request is from this machine ([`Came::here`]) where
//! all three are so: its connection is from this machine, no header says
//! that something passed it on (`folders::reached::FORWARDING`), and it was asked at this
//! machine's own address or `localhost`, which a proxy that says nothing of
//! itself and passes the address it was opened at does not.
//!
//! One thing is not seen: a proxy that says nothing at all and names the
//! daemon by its own local address is like a program here, as a tunnel a
//! person opened from their terminal is. Both count as here, including a
//! silent proxy that rewrites Host. Without signing in, a local program
//! can ask to join, challenge the engine and use a key at the place door.
//! Being here also allows setup before ownership, the data folder's
//! location and a separate count of wrong passwords.
//!
//! This is the one place that asks it. A route takes [`Came`] and reads no
//! address for itself, which a test of the daemon's holds
//! (`proxied.rs`).

use std::convert::Infallible;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use axum::extract::{ConnectInfo, FromRequestParts};
use axum::http::HeaderMap;
use axum::http::header::{HOST, ORIGIN};
use axum::http::request::Parts;
use folders::reached::forwarded;

/// Where a request came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Came {
    /// Whether it is from this machine, and brought by nothing.
    pub here: bool,
    /// The place it is counted under, where what comes from one place is counted: the address it came from or, brought
    /// by something on this machine, the address that says it is for. Where that says none, all it brings is one place,
    /// which is nobody's address and never this machine's.
    pub place: IpAddr,
}

/// Every request brought from no address that was said.
const BROUGHT: IpAddr = IpAddr::V4(Ipv4Addr::UNSPECIFIED);

impl Came {
    /// Of a connection from `peer` that sent `headers`.
    pub fn of(peer: IpAddr, headers: &HeaderMap) -> Came {
        let peer = peer.to_canonical();
        if !peer.is_loopback() {
            return Came { here: false, place: peer };
        }
        let host = headers.get(HOST).and_then(|host| host.to_str().ok()).unwrap_or_default();
        if !forwarded(headers.keys().map(|name| name.as_str())) && own(host) {
            return Came { here: true, place: peer };
        }
        Came { here: false, place: said(headers).unwrap_or(BROUGHT) }
    }
}

/// Whether `host` is this machine's own: `localhost`, or an address only this machine asks at.
fn own(host: &str) -> bool {
    let machine = crate::guard::machine(host);
    machine == "localhost"
        || machine.ends_with(".localhost")
        || machine.parse::<IpAddr>().is_ok_and(|address| address.to_canonical().is_loopback())
}

/// The address a proxy on this machine says it asks for: the last of its list, which is the one it wrote itself, where
/// whoever sent the request may have written the others. One that is this machine's is nobody's word for being here.
fn said(headers: &HeaderMap) -> Option<IpAddr> {
    let last =
        headers.get_all("x-forwarded-for").iter().next_back()?.to_str().ok()?.rsplit(',').next()?.trim();
    let address = last.parse::<IpAddr>().ok().or_else(|| Some(last.parse::<SocketAddr>().ok()?.ip()))?;
    Some(address.to_canonical()).filter(|address| !address.is_loopback())
}

/// Whether the page that asks is served over HTTPS, by whatever stands in front of the daemon, which itself speaks
/// plain HTTP: as that says, or as the browser says of where its page is from. It is asked only to keep a session's
/// cookie from being sent over anything else, so a word of it that is not true costs whoever said it their own session.
pub fn over_https(headers: &HeaderMap) -> bool {
    let says =
        |name: &str| headers.get(name).and_then(|said| said.to_str().ok()).map(str::to_ascii_lowercase);
    says("x-forwarded-proto")
        .is_some_and(|said| said.rsplit(',').next().is_some_and(|last| last.trim() == "https"))
        || says("forwarded")
            .is_some_and(|said| said.split([';', ',']).any(|part| part.trim() == "proto=https"))
        || says(ORIGIN.as_str()).is_some_and(|from| from.starts_with("https://"))
}

impl<S: Send + Sync> FromRequestParts<S> for Came {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Came, Infallible> {
        // A request the daemon asks of itself has no connection, and is nobody's at this machine.
        let peer = parts.extensions.get::<ConnectInfo<SocketAddr>>().map(|ConnectInfo(from)| from.ip());
        Ok(peer.map_or(Came { here: false, place: BROUGHT }, |peer| Came::of(peer, &parts.headers)))
    }
}
