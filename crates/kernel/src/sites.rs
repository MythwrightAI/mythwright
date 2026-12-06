//! The sites a page links to, as the factory fetches their small icons by (card 963): each site a link names, by its
//! host and the port it says, and what a kept icon is. Pure: what reads a page and what fetches are the daemon's.
/// A site a link names, and whether the link said it over TLS (`https://`), which is how it is asked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Linked {
    pub site: String,
    pub secure: bool,
}

/// Each site the `http://` and `https://` links of `text` name, once, in the order they are first named: its host in
/// lowercase, and `:port` where the link says one, said secure where the first link to it was.
pub fn linked(text: &str) -> Vec<Linked> {
    let mut sites: Vec<Linked> = Vec::new();
    let lower = text.to_ascii_lowercase();
    let mut rest = lower.as_str();
    while let Some(at) = rest.find("http") {
        let tail = &rest[at + "http".len()..];
        let (secure, after) = match (tail.strip_prefix("s://"), tail.strip_prefix("://")) {
            (Some(after), _) => (true, after),
            (None, Some(after)) => (false, after),
            (None, None) => {
                rest = tail;
                continue;
            }
        };
        // A word that only ends in it (`xhttp://`) names no link.
        let begins = at == 0 || !rest.as_bytes()[at - 1].is_ascii_alphanumeric();
        let end = after
            .find(|c: char| {
                matches!(c, '/' | '?' | '#' | ')' | ']' | '>' | '"' | '\'' | '<') || c.is_whitespace()
            })
            .unwrap_or(after.len());
        let site = &after[..end];
        if begins && is_site(site) && !sites.iter().any(|one| one.site == site) {
            sites.push(Linked { site: site.to_string(), secure });
        }
        rest = after;
    }
    sites
}

/// Whether `site` is a host, with a port where it says one: letters, figures, dots and dashes, and no sign-in.
pub fn is_site(site: &str) -> bool {
    let (host, port) = match site.find(':') {
        Some(at) => (&site[..at], &site[at + 1..]),
        None => (site, ""),
    };
    let host_fits = !host.is_empty()
        && host.len() <= 253
        && !host.starts_with(['.', '-'])
        && !host.ends_with(['.', '-'])
        && !host.contains("..")
        && host.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '.' || c == '-');
    let port_fits = !site.contains(':')
        || (!port.is_empty() && port.len() <= 5 && port.chars().all(|c| c.is_ascii_digit()));
    host_fits && port_fits
}

/// The file a site's icon is kept as, in the factory's folder of icons; nothing for what is not a site.
pub fn file_of(site: &str) -> Option<String> {
    is_site(site).then(|| format!("{}.icon", site.replace(':', "_")))
}

/// What an icon's bytes are, by how they begin: a picture a page may draw, or `application/octet-stream` for anything
/// else, which is not kept. A drawing (SVG) is anything else: it may carry script, and is handed out from the
/// daemon's own address.
pub fn kind_of(bytes: &[u8]) -> &'static str {
    match bytes {
        [0x89, b'P', b'N', b'G', ..] => "image/png",
        [0x00, 0x00, 0x01, 0x00, ..] => "image/x-icon",
        [b'G', b'I', b'F', b'8', ..] => "image/gif",
        [0xFF, 0xD8, 0xFF, ..] => "image/jpeg",
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => "image/webp",
        _ => "application/octet-stream",
    }
}
