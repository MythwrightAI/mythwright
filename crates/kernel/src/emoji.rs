//! What is taken as a reaction on a message or a comment (card 1168): one
//! emoji, written as the characters themselves, so that `mw`, an agent and
//! a blueprint read it as the text it is.
//!
//! **One emoji** is told without a table of every emoji there is (none is
//! kept here, and none is fetched): a short run of the characters emoji are
//! made of (the pictographs, the symbols and arrows that are drawn as
//! emoji, the regional letters of a flag, a skin tone, the joiner that
//! joins people, the mark that asks for an emoji's drawing, a key's frame
//! and a flag's tag letters), with a digit, `#` or `*` only before a key's
//! frame. Letters, spaces and anything else are refused, so a word is
//! never a reaction; a run of several emoji that are not joined is refused
//! too, by what a reaction is long at most, and is left to whoever looks.
//!
//! **One form.** The mark that asks for an emoji's drawing (U+FE0F) is
//! what tells `❤` typed from `❤️`: one character that is drawn as a letter
//! unless marked is kept marked, and one drawn as an emoji by itself is
//! kept without it, so the two ways of typing either are one reaction.

/// The most characters a reaction is made of: the longest family of people
/// joined, with their marks, is eleven.
pub const LONGEST: usize = 12;

/// The mark that asks for an emoji's drawing, the joiner, and a key's frame.
const MARK: char = '\u{fe0f}';
const JOINER: char = '\u{200d}';
const KEY: char = '\u{20e3}';

/// What the reaction `typed` is kept as, or the sentence it is refused in.
pub fn reaction(typed: &str) -> Result<String, String> {
    let said = typed.trim();
    let chars: Vec<char> = said.chars().collect();
    let refused = || {
        Err(format!(
            "a reaction is one emoji, written as itself (👍, not `:thumbs_up:` or `+1`); `{}` is not one",
            said.chars().take(40).collect::<String>()
        ))
    };
    if chars.is_empty() || chars.len() > LONGEST {
        return refused();
    }
    let mut drawn = 0;
    for (at, one) in chars.iter().enumerate() {
        let keyed = matches!(one, '0'..='9' | '#' | '*')
            && chars[at + 1..].iter().find(|next| **next != MARK) == Some(&KEY);
        match *one {
            MARK | JOINER | KEY => {}
            '\u{1f3fb}'..='\u{1f3ff}' | '\u{e0020}'..='\u{e007f}' => {}
            _ if keyed || drawn_as_emoji(*one) => drawn += 1,
            _ => return refused(),
        }
    }
    // Only marks and joiners say nothing; more than a run of joined people holds is several emoji.
    if drawn == 0 || drawn > 8 {
        return refused();
    }
    let bare: Vec<char> = chars.iter().copied().filter(|one| *one != MARK).collect();
    Ok(match bare.as_slice() {
        [one] if u32::from(*one) < 0x1f000 && !drawn_unmarked(*one) => format!("{one}{MARK}"),
        [one] => one.to_string(),
        _ => said.to_string(),
    })
}

/// Whether `one` is among the characters emoji are drawn from: the
/// pictographs, and the symbols, arrows and marks drawn as emoji.
fn drawn_as_emoji(one: char) -> bool {
    matches!(one,
        '\u{a9}' | '\u{ae}' | '\u{203c}' | '\u{2049}' | '\u{2122}' | '\u{2139}'
        | '\u{2194}'..='\u{21aa}'
        | '\u{231a}'..='\u{23ff}'
        | '\u{24c2}' | '\u{25aa}'..='\u{25fe}'
        | '\u{2600}'..='\u{27bf}'
        | '\u{2934}' | '\u{2935}' | '\u{2b05}'..='\u{2b55}'
        | '\u{3030}' | '\u{303d}' | '\u{3297}' | '\u{3299}'
        | '\u{1f000}'..='\u{1faff}')
}

/// Whether `one`, below the pictographs, is drawn as an emoji with no mark
/// (Unicode's `Emoji_Presentation`): ⏳, ✅, ☕ and their like.
fn drawn_unmarked(one: char) -> bool {
    matches!(one,
        '\u{231a}' | '\u{231b}' | '\u{23e9}'..='\u{23ec}' | '\u{23f0}' | '\u{23f3}'
        | '\u{25fd}' | '\u{25fe}' | '\u{2614}' | '\u{2615}' | '\u{2648}'..='\u{2653}'
        | '\u{267f}' | '\u{2693}' | '\u{26a1}' | '\u{26aa}' | '\u{26ab}' | '\u{26bd}' | '\u{26be}'
        | '\u{26c4}' | '\u{26c5}' | '\u{26ce}' | '\u{26d4}' | '\u{26ea}' | '\u{26f2}' | '\u{26f3}'
        | '\u{26f5}' | '\u{26fa}' | '\u{26fd}' | '\u{2705}' | '\u{270a}' | '\u{270b}' | '\u{2728}'
        | '\u{274c}' | '\u{274e}' | '\u{2753}'..='\u{2755}' | '\u{2757}' | '\u{2795}'..='\u{2797}'
        | '\u{27b0}' | '\u{27bf}' | '\u{2b1b}' | '\u{2b1c}' | '\u{2b50}' | '\u{2b55}')
}

/// The fewest and the most characters the name of one of the factory's own
/// emoji is (`shipit`): two, as a shortcode is offered after two typed,
/// and thirty-two.
pub const NAMED: (usize, usize) = (2, 32);

/// What the name `typed` of one of the factory's own emoji is kept as, its
/// colons taken off where it was written with them (`:shipit:`), or the
/// sentence it is refused in: lower-case letters, digits, `-` and `_`, and
/// never what one of `shipped` (the built-in emoji's shortcodes) is called.
pub fn own_name<'a>(typed: &str, mut shipped: impl Iterator<Item = &'a str>) -> Result<String, String> {
    let said = typed.trim();
    let name = said.strip_prefix(':').and_then(|rest| rest.strip_suffix(':')).unwrap_or(said);
    let (fewest, most) = NAMED;
    if name.chars().count() < fewest || name.chars().count() > most {
        return Err(format!("an emoji's name is {fewest} to {most} characters long; `{name}` is not"));
    }
    if let Some(other) = name.chars().find(|one| !matches!(one, 'a'..='z' | '0'..='9' | '-' | '_')) {
        return Err(format!(
            "an emoji's name is written in lower-case letters, digits, `-` and `_`; `{name}` has `{other}`"
        ));
    }
    if shipped.any(|one| one == name) {
        return Err(format!(
            "`:{name}:` is a built-in emoji's name already; give yours another, as `{name}-2` or `our-{name}`"
        ));
    }
    Ok(name.to_string())
}

/// What a reaction `typed` is kept as where it may also be one of the
/// factory's own emoji, written by its name between colons (`:shipit:`):
/// the name as it was written, whose being one the factory keeps is asked
/// by whoever keeps them, or one emoji as [`reaction`] takes it.
pub fn reacted(typed: &str) -> Result<String, String> {
    match own_of(typed) {
        Some(name) => Ok(format!(":{name}:")),
        None => reaction(typed),
    }
}

/// The name of one of the factory's own emoji a reaction is written as
/// (`shipit` of `:shipit:`), where it is written so; nothing for an emoji
/// written as itself or for anything else.
pub fn own_of(typed: &str) -> Option<&str> {
    let name = typed.trim().strip_prefix(':')?.strip_suffix(':')?;
    let (fewest, most) = NAMED;
    let fits = (fewest..=most).contains(&name.chars().count())
        && name.chars().all(|one| matches!(one, 'a'..='z' | '0'..='9' | '-' | '_'));
    fits.then_some(name)
}
