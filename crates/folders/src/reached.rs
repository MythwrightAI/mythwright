//! Where a page in one factory of this device can open another
//! ([`way_to`]): an address that works from where the page is, or the
//! reason there is none to give. Another factory listening on this device
//! only cannot be opened from a phone, and a page that came through a
//! proxy came through one that leads here and nowhere else; where no
//! address can honestly be given, none is, and nothing is guessed. A
//! function of how the page was reached and the two addresses alone; it
//! came out of the daemon's routes (`api`'s `routes/profiles.rs`) when
//! that crate was at its ceiling.

use std::net::{IpAddr, SocketAddr};

/// How a page was reached, as its request says.
pub struct Reached<'a> {
    /// The request's `Host`: the name and port the page was asked for by.
    pub host: Option<&'a str>,
    /// Something between the page and the daemon said it passed the request on.
    pub forwarded: bool,
}

/// Headers a proxy adds to what it passes on: those written down for it, and those the common ones add of their own.
pub const FORWARDING: &[&str] = &[
    "forwarded",
    "via",
    "x-forwarded-for",
    "x-forwarded-host",
    "x-forwarded-port",
    "x-forwarded-proto",
    "x-forwarded-server",
    "x-real-ip",
    "x-client-ip",
    "true-client-ip",
    "cf-connecting-ip",
];

/// Whether one of the headers `named` of a request says that something passed it on.
pub fn forwarded<'a>(mut named: impl Iterator<Item = &'a str>) -> bool {
    named.any(|name| FORWARDING.iter().any(|one| name.eq_ignore_ascii_case(one)))
}

/// A `Host` as its name and its port, the port being 80 when it has none:
/// the daemon is asked over plain HTTP.
fn split(host: &str) -> (&str, u16) {
    // An IPv6 address is in brackets, and has colons of its own.
    let colon = match host.rfind(']') {
        Some(bracket) => host[bracket..].find(':').map(|at| bracket + at),
        None => host.rfind(':'),
    };
    match colon.and_then(|at| host[at + 1..].parse().ok().map(|port| (&host[..at], port))) {
        Some(parts) => parts,
        None => (host, 80),
    }
}

/// The address a name stands for when the name is one: `localhost` and
/// addresses written out. Any other name is somewhere this cannot know.
fn literal(name: &str) -> Option<IpAddr> {
    if name.eq_ignore_ascii_case("localhost") {
        return Some(IpAddr::from([127, 0, 0, 1]));
    }
    name.trim_start_matches('[').trim_end_matches(']').parse().ok()
}

/// Where a page that was reached as `reached`, in the factory listening on
/// `own`, can open the factory called `name` that listens on `other`: an
/// address, or the reason there is none to give.
pub fn way_to(
    own: SocketAddr,
    reached: &Reached<'_>,
    name: &str,
    other: SocketAddr,
) -> Result<String, String> {
    let Some(host) = reached.host else {
        return Err(format!(
            "The request did not say where this page was reached, so there is no saying where `{name}` \
             would be from there. On the device itself it answers at {other}."
        ));
    };
    let (page, port) = split(host);
    // A page that came straight to this daemon came to the port it listens
    // on, and nothing in between said otherwise.
    if reached.forwarded || port != own.port() {
        return Err(format!(
            "This page came through {host}, which leads to this factory and to no other. `{name}` answers \
             at {other} on the device itself; to open it from here, give it an address of its own in the \
             same way."
        ));
    }
    let page_is = literal(page);
    let on_device = page_is.is_some_and(|address| address.is_loopback());
    let ip = other.ip();
    if ip.is_loopback() {
        if on_device {
            return Ok(format!("http://{other}"));
        }
        return Err(format!(
            "`{name}` listens on the device itself only ({other}), and this page was reached from elsewhere \
             ({host}). Open it on the device, or start it listening on an address that can be reached."
        ));
    }
    if ip.is_unspecified() {
        // It listens on every address of the device, of its own kind: the
        // one this page came to is one of them.
        if page_is.is_none_or(|address| address.is_ipv4() == ip.is_ipv4()) {
            return Ok(format!("http://{page}:{}", other.port()));
        }
        return Err(format!(
            "`{name}` listens on {other}, which is not the kind of address this page was reached at ({host})."
        ));
    }
    // One address of the device: the page is there too, or on the device,
    // which reaches all of its own.
    if on_device || page_is == Some(ip) {
        return Ok(format!("http://{other}"));
    }
    Err(format!(
        "`{name}` listens on {other}, and this page was reached at {host}: whether one can be reached from \
         where the other was is not something this factory knows."
    ))
}
