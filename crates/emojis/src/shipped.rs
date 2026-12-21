//! The names of the built-in emoji, which none of the factory's own may
//! take: each one's shortcode, the first of the words it is found by with
//! its spaces written `_`, read from the list the client offers
//! (`crates/emojis/shipped/emoji.ts`), which is where they are written and nowhere else.

use std::sync::LazyLock;

/// The client's list, as it is written there.
const WRITTEN: &str = include_str!("../shipped/emoji.ts");

static NAMES: LazyLock<Vec<String>> = LazyLock::new(|| read(WRITTEN));

/// The shortcodes of the built-in emoji (`thumbs_up`), in the order they are offered.
pub fn names() -> impl Iterator<Item = &'static str> {
    NAMES.iter().map(String::as_str)
}

/// The shortcodes in a list written as `crates/emojis/shipped/emoji.ts` writes its own:
/// in the text `WRITTEN` is, between its backticks, a line each: the emoji,
/// a space, and its words with a comma between them.
pub fn read(written: &str) -> Vec<String> {
    let after = written.split_once("const WRITTEN = `").map_or("", |(_, after)| after);
    let inside = after.split_once('`').map_or("", |(inside, _)| inside);
    inside
        .lines()
        .filter_map(|line| line.trim().split_once(' '))
        .filter_map(|(_, words)| words.split(',').next())
        .map(|first| first.split_whitespace().collect::<Vec<_>>().join("_"))
        .filter(|name| !name.is_empty())
        .collect()
}
