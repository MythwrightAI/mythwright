//! An invitation for a device to join this hub, as it is asked for and
//! answered: how long it works, where the hub is to be reached from the
//! device (as said, or as well as this daemon can tell from how it was
//! asked and where it listens), and the note an invitation that only this
//! machine could follow is given. Functions of what was asked and the
//! hub's addresses alone; they came out of the daemon's routes (`api`'s
//! `routes/devices.rs`) when that crate was at its ceiling.

use std::net::SocketAddr;
use std::time::Duration;

use kernel::{Error, Result};
use serde_json::{Value, json};

use crate::Invited;

/// Where this hub can be reached, as far as it can tell: the address
/// whoever is asking used (`host`), the address it listens on (`addr`),
/// and each name it has been told is its own (`names`), at the port it
/// listens on. An address that is every address (`0.0.0.0`, `[::]`) is
/// where it listens and nowhere it is reached: it is left out, and where
/// nothing else is known, this machine's own address is said (`own`), as
/// the daemon says where it is.
pub fn reached_at(host: Option<&str>, addr: SocketAddr, names: Vec<String>, own: String) -> Vec<String> {
    let mut places: Vec<String> = host.map(str::to_string).into_iter().collect();
    places.push(addr.to_string());
    places.extend(names.into_iter().map(|name| format!("{name}:{}", addr.port())));
    let mut at: Vec<String> = Vec::new();
    for place in places.into_iter().filter(|place| !everywhere(place)) {
        let place = format!("http://{place}");
        if !at.contains(&place) {
            at.push(place);
        }
    }
    if at.is_empty() {
        at.push(own);
    }
    at
}

/// Whether a place is every address of the machine rather than one of them.
fn everywhere(place: &str) -> bool {
    place.parse::<SocketAddr>().is_ok_and(|addr| addr.ip().is_unspecified())
}

/// Whether a place is reached only from this machine.
fn only_here(place: &str) -> bool {
    let host = place.trim_start_matches("http://");
    match host.parse::<SocketAddr>() {
        Ok(addr) => addr.ip().is_loopback(),
        Err(_) => host.rsplit_once(':').map_or(host, |(name, _)| name).eq_ignore_ascii_case("localhost"),
    }
}

/// How long an invitation works, as `expires` says it (2h, 3d); the
/// hub's usual where nothing is said.
pub fn lasts(body: &Value) -> Result<Option<Duration>> {
    match body.get("expires").and_then(Value::as_str).filter(|said| !said.trim().is_empty()) {
        Some(said) => Ok(Some(Duration::from_millis(kernel::duration::parse(said).map_err(|why| {
            Error::invalid(format!("`{said}` is not how long an invitation works: {why}. Say it as 2h or 3d"))
        })?))),
        None => Ok(None),
    }
}

/// Where the invitation says the hub is reached: what `at` says, one place
/// or several, and otherwise as well as this daemon can tell (`guessed`);
/// and whether it was guessed and leads only to this machine.
pub fn places(body: &Value, guessed: impl FnOnce() -> Vec<String>) -> (Vec<String>, bool) {
    // Said, where it is said; otherwise as well as this daemon can tell.
    let said: Vec<String> = match body.get("at") {
        Some(Value::String(place)) => vec![place.clone()],
        Some(Value::Array(places)) => {
            places.iter().filter_map(|place| place.as_str().map(str::to_string)).collect()
        }
        _ => Vec::new(),
    };
    let guessing = said.is_empty();
    let at = if guessing { guessed() } else { said };
    let local = guessing && at.iter().all(|place| only_here(place));
    (at, local)
}

/// An invitation as it is handed back, once: with the command to run on
/// the device, and, where it leads only to this machine (`local`), what to
/// do about that for a hub listening on `addr`.
pub fn answer(invited: &Invited, at: &[String], local: bool, addr: SocketAddr) -> Value {
    json!({
        "name": invited.name,
        "invitation": invited.invitation,
        "expires": invited.expires,
        "at": at,
        "join": format!("{} device join {}", brand::CLI, invited.invitation),
        "note": local.then(|| match addr.ip().is_unspecified() {
            false => format!(
                "this daemon only listens on {addr}, so the invitation says to reach it there: another device can once this one is started with `--listen` on an address it can see, or the invitation is made with `--at http://host:port`",
            ),
            true => format!(
                "this daemon listens on every address of this machine and was asked at {}, which another device cannot reach: make the invitation with `--at http://host:port`, saying an address of this machine another device can see",
                at.join(", ")
            ),
        }),
    })
}
