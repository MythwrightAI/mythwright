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

/// Whether a page lets itself be shown in a frame of another site's page, by what it answered with: the values of its
/// `X-Frame-Options` and of each of its `Content-Security-Policy`s. Where a policy says `frame-ancestors`, that is
/// what holds (as browsers hold it), and only `*` lets any site frame it; otherwise `X-Frame-Options` saying `DENY`,
/// `SAMEORIGIN` or `ALLOW-FROM` refuses. A page that says neither may be framed.
pub fn framed(options: &[&str], policies: &[&str]) -> bool {
    let ancestors: Vec<Vec<String>> = policies
        .iter()
        .flat_map(|policy| policy.split(';'))
        .filter_map(|directive| {
            let mut words = directive.split_whitespace();
            words
                .next()
                .filter(|name| name.eq_ignore_ascii_case("frame-ancestors"))
                .map(|_| words.map(str::to_ascii_lowercase).collect())
        })
        .collect();
    if !ancestors.is_empty() {
        return ancestors.iter().all(|sources| sources.iter().any(|source| source == "*"));
    }
    !options.iter().flat_map(|option| option.split(',')).any(|option| {
        let option = option.trim().to_ascii_lowercase();
        option == "deny" || option == "sameorigin" || option.starts_with("allow-from")
    })
}

/// What the page that frames a site beside a page is held to (card 1019): nothing of its own but its style, no script,
/// and a frame of any page over `http` or `https` in it, so that the site may send its frame on as it does in a tab
/// (from `http` to `https`, to its other name); framed only by the factory's own pages.
pub const FRAMING_POLICY: &str = "default-src 'none'; style-src 'unsafe-inline'; frame-src http: https:; \
                                  base-uri 'none'; form-action 'none'; frame-ancestors 'self'";

/// What a page framed beside a page may do in its frame: run its scripts as its own site, open what it opens in a tab
/// of its own, and send its forms; never send the page that framed it anywhere.
pub const FRAMED_MAY: &str =
    "allow-scripts allow-same-origin allow-popups allow-popups-to-escape-sandbox allow-forms";

/// The page that frames `url`, an address over `http` or `https`, beside a page: the frame filling it, told nothing of
/// where it was framed from.
pub fn framing(url: &str) -> String {
    let said: String = url
        .chars()
        .map(|one| match one {
            '&' => "&amp;".to_string(),
            '"' => "&quot;".to_string(),
            '\'' => "&#39;".to_string(),
            '<' => "&lt;".to_string(),
            '>' => "&gt;".to_string(),
            other => other.to_string(),
        })
        .collect();
    format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><meta name=\"referrer\" content=\"no-referrer\">\
         <style>html,body{{margin:0;height:100%;background:#fff}}iframe{{display:block;border:0;width:100%;height:100%}}</style>\
         </head><body><iframe src=\"{said}\" sandbox=\"{FRAMED_MAY}\" referrerpolicy=\"no-referrer\"></iframe></body></html>"
    )
}
