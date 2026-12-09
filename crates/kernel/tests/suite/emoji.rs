//! What is taken as a reaction (`kernel::emoji`, card 1168): one emoji,
//! written as the characters themselves, kept in one form whichever way it
//! was typed; and every other text refused in one sentence.

use kernel::emoji::{LONGEST, reaction};

#[test]
fn one_emoji_is_a_reaction_kept_in_one_form_however_it_was_typed() {
    let cases: &[(&str, &str)] = &[
        ("👍", "👍"),
        (" 👍 ", "👍"),
        // An emoji drawn as one by itself is kept without the mark that asks for it.
        ("👍\u{fe0f}", "👍"),
        ("⏳", "⏳"),
        ("🎉", "🎉"),
        // One drawn as a letter unless marked is kept marked, so both ways of typing it are the same reaction.
        ("❤", "❤\u{fe0f}"),
        ("❤\u{fe0f}", "❤\u{fe0f}"),
        ("✅", "✅"),
        ("☕", "☕"),
        ("✔", "✔\u{fe0f}"),
        // Of several characters: a skin tone, people joined, a flag, a key.
        ("👍🏽", "👍🏽"),
        ("👩\u{200d}💻", "👩\u{200d}💻"),
        ("🇬🇧", "🇬🇧"),
        ("1\u{fe0f}\u{20e3}", "1\u{fe0f}\u{20e3}"),
        ("🏳\u{fe0f}\u{200d}🌈", "🏳\u{fe0f}\u{200d}🌈"),
    ];
    for (typed, kept) in cases {
        assert_eq!(reaction(typed).as_deref(), Ok(*kept), "{typed:?}");
    }
}

#[test]
fn anything_but_one_emoji_is_refused_in_a_sentence_that_says_what_is() {
    for typed in [
        "",
        "  ",
        "+1",
        ":thumbs_up:",
        "a",
        "1",
        "ok 👍",
        "👍 👍",
        "<b>",
        "\u{200d}",
        "\u{fe0f}",
        "👍👍👍👍👍👍👍👍👍👍👍",
    ] {
        let refused = reaction(typed).expect_err(typed);
        assert!(refused.contains("one emoji"), "{typed:?}: {refused}");
    }
    let long = "👨\u{200d}".repeat(LONGEST);
    assert!(reaction(&long).is_err(), "nothing longer than a reaction holds");
}
