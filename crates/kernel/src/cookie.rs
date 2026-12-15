//! A browser's cookie: the one the daemon keeps a page's session in, as it
//! is written, and as a browser sends it back among the rest of its own.

/// The value of the cookie `name` among those a browser sent (its `Cookie`
/// header, `a=1; b=2`): the first of that name, or nothing.
pub fn sent<'a>(header: Option<&'a str>, name: &str) -> Option<&'a str> {
    header.into_iter().flat_map(|sent| sent.split(';')).find_map(|pair| {
        let (called, value) = pair.trim().split_once('=')?;
        (called == name).then_some(value)
    })
}

/// The `Set-Cookie` that keeps `value` as the cookie `name` for `days`: sent
/// with every path of this address, never read by a script and never sent
/// with a request another site makes; and where its page is served over
/// HTTPS (`secure`), never sent over anything else.
pub fn kept(name: &str, value: &str, days: u64, secure: bool) -> String {
    let only = if secure { "; Secure" } else { "" };
    format!("{name}={value}; Path=/; HttpOnly; SameSite=Strict; Max-Age={}{only}", days * 24 * 3600)
}
