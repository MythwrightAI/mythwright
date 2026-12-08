//! Words said to the factory's bot near one of its commands and not it:
//! answered with the command it would take, and, where the words put right
//! are that command, those words; ordinary words to an agent are none.

use talk::commanded::{Command, Unread, words};

/// What the bot makes of `said`: `Ok` with how it was read, or why not.
fn read(said: &str, project: Option<&str>) -> Result<String, (&'static str, String)> {
    match Command::read(&words(said), project) {
        Ok(command) => Ok(format!("{command:?}")),
        Err(Unread::Near(why)) => Err(("near", why)),
        Err(Unread::Wrong(why)) => Err(("wrong", why)),
        Err(Unread::Unknown(why)) => Err(("unknown", why)),
        Err(Unread::Elsewhere(why)) => Err(("elsewhere", why)),
    }
}

#[test]
fn approve_and_decline_are_read_as_the_command_line_writes_them() {
    let approved = read("approve ask_1", None).unwrap();
    assert!(approved.contains("key: \"approve\"") && approved.contains("ask_1"), "{approved}");
    let declined = read("decline ask_1 --why not this week", None).unwrap();
    assert!(declined.contains("key: \"decline\"") && declined.contains("not this week"), "{declined}");
}

#[test]
fn words_near_a_command_are_answered_with_the_command_it_would_take() {
    for (said, means) in [
        // What the owner wrote: the command, and words of their own after it.
        ("approve ask_1 gives it the web", "Did you mean `approve ask_1`?"),
        // Its capitals, and a stop after it.
        ("Approve ask_1.", "did you mean `approve ask_1`? That is `approve <ask>`"),
        ("Board Move shop-1 ready", "did you mean `board move shop-1 ready`?"),
        // A letter or two wrong in its first word.
        ("aprove ask_1", "did you mean `approve ask_1`?"),
        ("declien ask_1 --why later", "did you mean `decline ask_1 --why later`?"),
        // Said whole after a few words of asking.
        ("could you approve ask_1?", "did you mean `approve ask_1`?"),
        ("what is the status?", "did you mean `status`?"),
        // Its first word wrong, and the rest not what it takes: named, with what is wrong.
        ("aproved", "the nearest I take is `approve <ask>`"),
    ] {
        let (how, why) = read(said, None).unwrap_err();
        assert_eq!(how, "near", "`{said}`: {why}");
        assert!(why.contains(means), "`{said}`: {why}");
    }
    // Words of a title kept as they were said, quoted where they have a space.
    let (_, why) = read("Board add shop \"Add a Till\"", None).unwrap_err();
    assert!(why.contains("`board add shop \"Add a Till\"`"), "{why}");
}

#[test]
fn ordinary_words_are_no_command_and_are_answered_with_all_the_bot_takes() {
    for said in ["how is the board looking today?", "what broke last night?", "most of it", "please stop"] {
        let (how, why) = read(said, None).unwrap_err();
        assert_eq!((how, why.as_str()), ("unknown", "I did not take that as a command."), "`{said}`");
    }
    // In a project's channel, the command for another project is said to be another's, and nothing shorter is offered.
    let (how, why) = read("record list depot sprints", Some("shop")).unwrap_err();
    assert_eq!(how, "elsewhere", "{why}");
    assert!(why.starts_with("This is the channel of `shop`, and `depot` is another project."), "{why}");
}

#[test]
fn a_command_whose_words_cannot_be_read_is_answered_with_the_one_thing_wrong_with_them() {
    for (said, wrong) in [
        // Begun as a command, with nothing shorter that is one.
        (
            "board move",
            "`board move` needs <card>: it is written `board move <card> <column> [--note TEXT] [--give N]`.",
        ),
        // What lifeos-assistant's block was read as, its closing marks taken for words.
        (
            "emit daily-note.asked project=lifeos ```",
            "Three backticks mark a block of code, and are no word of a command: say it again without them.",
        ),
        (
            "board move ../x done",
            "`../x` is not a card: one is letters, digits, `-`, `_`, `.` and `:`, with nothing else in it.",
        ),
        ("board add shop Till --field size", "`--field size` should be `--field name=value`."),
    ] {
        let (how, why) = read(said, None).unwrap_err();
        assert_eq!((how, why.as_str()), ("wrong", wrong), "`{said}`");
    }
    // Fewer of the words that are another command are not offered: in a project's channel `board` alone is its board.
    let (how, why) = read("board move", Some("shop")).unwrap_err();
    assert_eq!(how, "wrong", "{why}");
    assert!(!why.contains("Did you mean"), "{why}");
}
