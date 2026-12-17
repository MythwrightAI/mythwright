//! Words written in a colour of the palette, or on one, as the client keeps
//! them in Markdown (the classic client's `src/inks.ts`): `<span data-color="blue">…</span>`
//! and `<mark data-bg="amber">…</mark>`, only that form and only those
//! names. What reads a text for its words (the search's index) drops the
//! marks and keeps the words, so that `span`, `data`, `color` and a
//! colour's name are not words of every coloured page, and a passage found
//! reads as the page does. Anything else written with angle brackets is
//! left as it was. The cases are the client's (`crates/kernel/tests/cases/inkcases.json`).

use std::borrow::Cow;

/// The palette, by name, as the client offers it.
pub const PALETTE: &[&str] = &["grey", "amber", "green", "blue", "red", "purple", "rose", "olive"];

/// An opening of either kind at the start of `text`, with its closing: the opening's length.
fn opening(text: &str) -> Option<(usize, &'static str)> {
    for (before, close) in [("<span data-color=\"", "</span>"), ("<mark data-bg=\"", "</mark>")] {
        let Some(rest) = text.strip_prefix(before) else { continue };
        for name in PALETTE {
            if rest.strip_prefix(name).is_some_and(|after| after.starts_with("\">")) {
                return Some((before.len() + name.len() + 2, close));
            }
        }
    }
    None
}

/// `text` with every colour of the palette dropped and its words kept;
/// borrowed where it has none.
pub fn unmarked(text: &str) -> Cow<'_, str> {
    if !text.contains("<span data-color=\"") && !text.contains("<mark data-bg=\"") {
        return Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(text.len());
    // Closings still to drop, each where it stands in `text`, in the order they come.
    let mut closings: Vec<(usize, &'static str)> = Vec::new();
    let mut at = 0;
    while at < text.len() {
        if let Some(index) = closings.iter().position(|(place, _)| *place == at) {
            let (_, close) = closings.remove(index);
            at += close.len();
            continue;
        }
        let rest = &text[at..];
        if let Some((length, close)) = opening(rest) {
            // Its words: at least one character, on one line, up to the first closing of its kind.
            let inside = &rest[length..];
            let end = inside.find(close).filter(|&end| end > 0 && !inside[..end].contains('\n'));
            if let Some(end) = end {
                closings.push((at + length + end, close));
                at += length;
                continue;
            }
        }
        let next = rest.chars().next().map_or(1, char::len_utf8);
        out.push_str(&rest[..next]);
        at += next;
    }
    Cow::Owned(out)
}
