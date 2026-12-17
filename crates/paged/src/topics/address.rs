//! A page's address as people read it: the words of its title made into a
//! part of a link and its number after them, which alone says which page it
//! is (`/page/card-1225-a-film-studio-package-spec-1248`). A page renamed
//! after its link was shared is still found by the number; the words are
//! only to be read. The client writes the same words (the classic client's `src/pageaddress.ts`),
//! case for case (`crates/kernel/tests/cases/pageaddresscases.json`).
//!
//! Letters of any script are kept as they are, small: a title in Croatian
//! or Japanese reads as itself in a browser's bar, and is written with `%`
//! only where it is copied as an address.

/// The most letters of a title an address says, cut where a word ends.
pub const LONGEST: usize = 60;

/// A title as a part of a link: its words, small, joined by `-`, at most
/// about [`LONGEST`] letters, cut where a word ends; nothing for a title of
/// no letters.
pub fn slug(title: &str) -> String {
    let lower = title.to_lowercase();
    let mut slug = String::new();
    let mut length = 0;
    for word in lower.split(|c: char| !c.is_alphanumeric()).filter(|word| !word.is_empty()) {
        let more = word.chars().count() + usize::from(!slug.is_empty());
        if length + more > LONGEST {
            // A first word longer than all of it is cut where it has to be.
            if slug.is_empty() {
                return word.chars().take(LONGEST).collect();
            }
            break;
        }
        if !slug.is_empty() {
            slug.push('-');
        }
        slug.push_str(word);
        length += more;
    }
    slug
}

/// A page's number, from its id (`@-topics-1248`): nothing for anything
/// that is no page's id.
pub fn number_of(id: &str) -> Option<u64> {
    let digits = id.strip_prefix("@-topics-")?;
    if digits.starts_with('0') || digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

/// What an address says a page by, after `/page/`: its title's words and
/// its number, or its number alone where its title has no letters; nothing
/// where the id is no page's.
pub fn words(id: &str, title: &str) -> Option<String> {
    let number = number_of(id)?;
    let slug = slug(title);
    Some(if slug.is_empty() { number.to_string() } else { format!("{slug}-{number}") })
}
