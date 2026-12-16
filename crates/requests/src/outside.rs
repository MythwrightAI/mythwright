//! A request to an address outside the factory: a service of the
//! project's, another program on this machine, or another machine. It is
//! sent by the daemon, so that a browser's rules for another origin do not
//! stand in its way and an agent or a blueprint can send one as a person
//! can; and only by somebody, or something, holding [`SCOPE`].
//!
//! Nothing else here ever sends a request off the factory: a saved
//! request whose path is the factory's own API is handed to its routes
//! ([`crate::sent`]), and one whose path is an address comes here, where
//! the scope is asked before a byte is sent. So a request only ever
//! leaves the machine because whoever sent it holds the scope.
//!
//! An `https://` address is sent to over TLS, by the client every request
//! of the program is made with (`link::tls`): its certificate is checked
//! against what this machine trusts, and where that does not hold nothing
//! is sent. There is no switch that trusts one all the same: a service of
//! one's own is trusted by the machine, where its certificate is added.
//!
//! It goes straight to its address, whatever proxy the machine is set up
//! with, and a redirect is answered as it came and not followed: what is
//! sent is sent where the request says, and nowhere else.

use std::time::{Duration, Instant};

use futures_util::StreamExt;
use kernel::{Error, Principal, Result};

use crate::sent::Came;

/// What sending a request to an address outside the factory takes.
pub const SCOPE: &str = "http:send";

/// How long an address is given to answer, and to finish answering.
const WAITED: Duration = Duration::from_secs(60);
/// How long it is given to be reached at all.
const REACHED: Duration = Duration::from_secs(10);

/// What an address begins with: plain HTTP, or HTTP over TLS.
pub const SCHEMES: [&str; 2] = ["http://", "https://"];

/// Whether a path, as it is kept or once filled, is an address rather than
/// a path of the factory's own API: what does not begin with `/`.
pub fn is_address(said: &str) -> bool {
    !said.starts_with('/')
}

/// Refuses `said` where it is no address a request can be sent to:
/// `http://` or `https://`, a host, and the rest.
pub fn address(said: &str) -> Result<reqwest::Url> {
    let wrong = |why: &str| {
        Error::invalid(format!(
            "`{said}` {why}: a request to an address outside the factory is sent to one written whole, as \
             `https://example.com/health` or `http://127.0.0.1:8080/health`"
        ))
    };
    if !SCHEMES.iter().any(|scheme| said.starts_with(scheme)) {
        return Err(wrong("is neither a path of the API, which begins `/api/`, nor an address"));
    }
    if said.chars().any(|letter| letter.is_whitespace() || letter.is_control()) {
        return Err(wrong("is not an address as it is sent"));
    }
    let url = reqwest::Url::parse(said).map_err(|err| wrong(&format!("is not an address ({err})")))?;
    if url.host_str().is_none_or(str::is_empty) {
        return Err(wrong("names no host"));
    }
    if url.fragment().is_some() {
        return Err(wrong("says a fragment, which is never sent"));
    }
    Ok(url)
}

/// Refuses `by` sending to `address` unless they hold [`SCOPE`], saying
/// which scope it takes and who gives it.
pub fn may_send(address: &str, by: &Principal) -> Result<()> {
    if by.can(SCOPE) {
        return Ok(());
    }
    Err(Error::denied(format!(
        "sending to `{address}`, an address outside the factory, takes `{SCOPE}`, which {} does not hold: \
         somebody holding it and `admin` gives it (the factory's owner holds both), to a person with `{cli} \
         give <email> {SCOPE}` and to an agent among its scopes (`{cli} agent add <name> --scope {SCOPE}`)",
        by.name,
        cli = brand::CLI
    )))
}

/// Sends a request to `url` and reads what came back, to `most` bytes.
pub(crate) async fn send(
    method: &str,
    url: reqwest::Url,
    headers: &[(String, String)],
    body: Option<String>,
    most: usize,
) -> Result<Came> {
    let client = link::tls::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(REACHED)
        .timeout(WAITED)
        .build()
        .map_err(|err| Error::internal(format!("could not make what sends a request: {err}")))?;
    let method =
        reqwest::Method::from_bytes(method.as_bytes()).map_err(|err| Error::invalid(err.to_string()))?;
    let shown = url.to_string();
    let mut request = client.request(method, url);
    let typed = headers.iter().any(|(name, _)| name.eq_ignore_ascii_case("content-type"));
    for (name, value) in headers {
        request = request.header(name.as_str(), value.as_str());
    }
    if let Some(body) = body {
        if !typed {
            request = request.header("content-type", "application/json");
        }
        request = request.body(body);
    }
    let began = Instant::now();
    let answered = request
        .send()
        .await
        .map_err(|err| Error::unavailable(format!("`{shown}` was not answered: {}", said(&err))))?;
    let status = answered.status().as_u16();
    let headers: Vec<(String, String)> = answered
        .headers()
        .iter()
        .map(|(name, value)| (name.to_string(), String::from_utf8_lossy(value.as_bytes()).into_owned()))
        .collect();
    let kind = answered
        .headers()
        .get("content-type")
        .and_then(|kind| kind.to_str().ok())
        .unwrap_or_default()
        .to_string();
    let mut stream = answered.bytes_stream();
    let (mut bytes, mut over) = (Vec::new(), false);
    while let Some(piece) = stream.next().await {
        let piece = piece.map_err(|err| {
            Error::unavailable(format!("what `{shown}` answered did not come whole: {}", said(&err)))
        })?;
        bytes.extend_from_slice(&piece);
        if bytes.len() > most {
            bytes.truncate(most);
            over = true;
            break;
        }
    }
    let ms = began.elapsed().as_millis() as u64;
    let size = bytes.len();
    let text = String::from_utf8_lossy(&bytes).into_owned();
    Ok(Came { status, ms, size, kind, headers, text, cut: over })
}

/// What went wrong in sending, in a few words: whether it was not
/// reached, answered with a certificate nobody here trusts, or not
/// answered in time.
fn said(err: &reqwest::Error) -> String {
    if err.is_timeout() {
        "it took longer than it is given".into()
    } else if let Some(why) = link::tls::refused(err) {
        format!("it {why}. Nothing was sent")
    } else if err.is_connect() {
        "nothing answered there".into()
    } else {
        err.to_string()
    }
}
