//! A stylesheet's addresses, as the daemon hands a factory's own sheet to
//! the client: each `url()` that names a file by a path from where the
//! sheet is made an address of the daemon's, so that a picture or a font
//! kept beside it is drawn wherever the sheet is put in a page, and every
//! other left as it was written (one elsewhere is refused by the page's
//! own policy; a `data:` one reaches nothing).
//!
//! It came out of `kernel` when that was at its ceiling: its users are
//! the factory's own stylesheet (`styled`) and its own loading screen
//! (`booted`), which asks of each `url()` itself (`each_url`).

/// `sheet`, read as a sheet kept in `folder` (a path from the top of a
/// project), with each `url()` that names a file relative to it given the
/// address `to` makes of that file's path from the top, quoted; its
/// `#fragment` kept, its `?query` dropped. A path that leads above the top,
/// an address with a scheme (`https:`, `data:`), one from the top of the
/// host (`/x`), another host (`//x`) or a place in the page (`#x`), and
/// anything inside a comment or a string not a `url()`'s, is as it was.
pub fn reached(sheet: &str, folder: &str, to: impl Fn(&str) -> String) -> String {
    each_url(sheet, |said| match said.and_then(|said| addressed(said, folder, &to)) {
        Some(address) => Reached::At(address),
        None => Reached::Kept,
    })
}

/// What becomes of one `url()` of a sheet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reached {
    /// As it was written.
    Kept,
    /// Given this address, quoted.
    At(String),
    /// Taken out whole, `none` in its place: a declaration it leaves
    /// meaning nothing is passed over by the browser.
    Gone,
}

/// `sheet` with each `url()` in it made what `decide` says of the address
/// it says (nothing where it says none, or one that is not closed); what is
/// inside a comment or a string not a `url()`'s is not one.
pub fn each_url(sheet: &str, mut decide: impl FnMut(Option<&str>) -> Reached) -> String {
    let mut out = String::with_capacity(sheet.len());
    let mut at = 0;
    while at < sheet.len() {
        let rest = &sheet[at..];
        if let Some(comment) = rest.strip_prefix("/*") {
            let end = comment.find("*/").map_or(rest.len(), |end| end + 4);
            out.push_str(&rest[..end]);
            at += end;
            continue;
        }
        let first = rest.chars().next().unwrap_or_default();
        if first == '"' || first == '\'' {
            let end = quoted_end(rest, first);
            out.push_str(&rest[..end]);
            at += end;
            continue;
        }
        let begins = rest.get(..4).is_some_and(|word| word.eq_ignore_ascii_case("url("))
            && !sheet[..at]
                .chars()
                .next_back()
                .is_some_and(|before| before.is_alphanumeric() || before == '-' || before == '_');
        if begins {
            let (said, used) = url_at(&rest[4..]);
            match decide(said) {
                Reached::Kept => out.push_str(&rest[..4 + used.end]),
                Reached::At(address) => {
                    out.push_str(&rest[..4 + used.start]);
                    out.push('"');
                    out.push_str(&address.replace(['"', '\\', '\n', '\r'], ""));
                    out.push('"');
                }
                Reached::Gone => {
                    out.push_str("none");
                    // To its `)`, where it has one, so that nothing of it is left.
                    let after = &rest[4 + used.end..];
                    let closed = after.trim_start().starts_with(')');
                    let skip = if closed { after.len() - after.trim_start().len() + 1 } else { after.len() };
                    at += skip;
                }
            }
            at += 4 + used.end;
            continue;
        }
        out.push(first);
        at += first.len_utf8();
    }
    out
}

/// The file of a project an address names from `folder`, as a path from
/// the top, where it names one: a path from where it is, its `#fragment`
/// and `?query` dropped. Nothing for one that leads above the top, has a
/// scheme (`https:`, `data:`), begins at the top of the host (`/x`) or
/// another host (`//x`), or is a place in the page (`#x`).
pub fn file_named(said: &str, folder: &str) -> Option<String> {
    let elsewhere = said.starts_with('/') || said.starts_with('#') || said.contains('\\') || scheme(said);
    if said.is_empty() || elsewhere {
        return None;
    }
    let path = said.split('#').next().unwrap_or_default();
    let path = path.split('?').next().unwrap_or_default();
    kernel::addressed::joined(folder, &kernel::addressed::unwritten(path)).filter(|file| !file.is_empty())
}

/// Where a string that begins `text` with `quote` ends, the quote included;
/// the end of `text` where it is not closed.
fn quoted_end(text: &str, quote: char) -> usize {
    let mut escaped = false;
    for (at, letter) in text.char_indices().skip(1) {
        match letter {
            _ if escaped => escaped = false,
            '\\' => escaped = true,
            _ if letter == quote => return at + 1,
            _ => {}
        }
    }
    text.len()
}

/// What a `url(` is followed by in `text`: the address it says, where it
/// says one, and the part of `text` from the address (its quotes included)
/// to the end of it (white space before the `)` included, not the `)`).
fn url_at(text: &str) -> (Option<&str>, std::ops::Range<usize>) {
    let start = text.len() - text.trim_start().len();
    let after = &text[start..];
    match after.chars().next() {
        Some(quote @ ('"' | '\'')) => {
            let end = quoted_end(after, quote);
            let said =
                after.get(1..end.saturating_sub(1)).filter(|_| end >= 2 && after[..end].ends_with(quote));
            (said, start..start + end)
        }
        _ => {
            let end = after.find(')').unwrap_or(after.len());
            let said = after[..end].trim_end();
            (Some(said).filter(|said| !said.is_empty()), start..start + said.len())
        }
    }
}

/// The address of the file `said` names from `folder`, where it names one.
fn addressed(said: &str, folder: &str, to: &impl Fn(&str) -> String) -> Option<String> {
    let file = file_named(said, folder)?;
    let mut address = to(&file);
    if let Some((_, fragment)) = said.split_once('#') {
        address.push('#');
        address.push_str(fragment);
    }
    Some(address)
}

/// Whether an address begins with a scheme (`https:`, `data:`).
pub fn scheme(said: &str) -> bool {
    let Some((name, _)) = said.split_once(':') else { return false };
    let mut letters = name.chars();
    letters.next().is_some_and(|first| first.is_ascii_alphabetic())
        && letters.all(|letter| letter.is_ascii_alphanumeric() || matches!(letter, '+' | '-' | '.'))
}
