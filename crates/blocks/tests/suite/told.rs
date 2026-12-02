//! Words the daemon tells agents itself (`blocks::told`): held to the
//! blanks they are handed and to those they must say, and told as they
//! ship where what a person wrote will not do.

use blocks::told::Prompt;

/// A file whose last line is read back: it must say `${word}`.
const ENDS: Prompt = Prompt {
    name: "std/prompts/ends.md",
    ships: "End with a line `${word}: <${options}>`.\n",
    takes: &["word", "options", "item"],
    needs: &["word"],
};

#[test]
fn words_that_say_what_is_read_back_and_only_blanks_they_are_handed_will_do() {
    assert_eq!(ENDS.unfit(ENDS.ships), None, "as it ships");
    assert_eq!(ENDS.unfit("For ${item}, finish with `${word}: <${options}>`, nothing after."), None);
    assert_eq!(ENDS.unfit("Say ${word}.\n"), None, "a blank it is handed may be left out");
    let cases = [
        ("End with the word and one of ${options}.", "does not say `${word}`"),
        ("End with `${word}` for ${card}.", "`${card}` is handed nothing"),
        ("End with `${word == 'x'}`.", "works something out"),
        ("End with `${word`.", "never closed"),
    ];
    for (text, said) in cases {
        let why = ENDS.unfit(text).unwrap_or_else(|| panic!("{text:?} was taken"));
        assert!(why.contains(said), "{text:?}: {why}");
    }
    let why = ENDS.unfit("End with the options.").unwrap();
    assert!(why.contains("what is read back from its answer"), "a sentence that says why: {why}");
}

#[test]
fn with_nothing_found_where_words_are_found_they_are_told_as_they_ship_filled() {
    let told = ENDS.told(None, None, &[("word", "DECISION"), ("options", "done | ask"), ("item", "shop-1")]);
    assert_eq!(told, "End with a line `DECISION: <done | ask>`.", "the file's last newline is not said");
    assert_eq!(ENDS.own_name(), "prompts/ends.md");
}

#[test]
fn the_words_the_fleets_behaviours_put_a_cards_words_in_say_as_they_ship_what_the_code_said_before() {
    let filled = |text: &str, with: serde_json::Value| {
        blocks::parts::filled(text, with.as_object()).unwrap_or_else(|why| panic!("{text}: {why}"))
    };
    let shipped = |file: &str| match file {
        "fix-title" => include_str!("../../../../behaviours/std/prompts/merge/fix-title.md"),
        "fix-body" => include_str!("../../../../behaviours/std/prompts/merge/fix-body.md"),
        "train-fix-title" => include_str!("../../../../behaviours/std/prompts/merge/train-fix-title.md"),
        "train-fix-body" => include_str!("../../../../behaviours/std/prompts/merge/train-fix-body.md"),
        _ => include_str!("../../../../behaviours/std/prompts/working/regiven.md"),
    };
    let after = serde_json::json!({ "item": "shop-1", "command": "make test", "words": "1 failed\n" });
    assert_eq!(filled(shipped("fix-title"), after.clone()), "Put right what shop-1's merge broke");
    assert_eq!(
        filled(shipped("fix-body"), after),
        "`make test` fails after shop-1 was merged:\n\n1 failed\n"
    );
    let train = serde_json::json!({
        "cards": "shop-1, shop-2", "gates": "make check", "onto": "the project's branch", "words": "2 failed",
    });
    assert_eq!(
        filled(shipped("train-fix-title"), train.clone()),
        "Put right what the train of shop-1, shop-2 breaks"
    );
    assert_eq!(
        filled(shipped("train-fix-body"), train),
        "`make check` fails on shop-1, shop-2 gathered onto the project's branch:\n\n2 failed"
    );
    assert_eq!(
        filled(shipped("regiven"), serde_json::json!({})),
        "It was given to you while another agent was at it: take it up where it was left."
    );
}
