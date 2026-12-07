//! What of a message its writer says, and what they only show: code and
//! quotations, in which a name speaks to nobody.

use kernel::spoken::spoken;

/// The `@` names left in what `body` says, in order.
fn named(body: &str) -> Vec<String> {
    let said = spoken(body);
    assert_eq!(said.len(), body.len(), "every byte keeps its place: {body:?}");
    assert_eq!(said.lines().count(), body.lines().count(), "every line keeps its place: {body:?}");
    said.split('@')
        .skip(1)
        .map(|after| after.split_whitespace().next().unwrap_or_default().to_string())
        .collect()
}

#[test]
fn a_name_in_code_or_a_quotation_is_shown_and_one_outside_them_is_said() {
    let none: &[&str] = &[];
    for (body, said) in [
        // What lifeos-assistant wrote on 2026-12-07: a command for somebody else to post.
        (
            "Post this and I will write the note:\n\n```\n@conductor emit daily-note.asked project=lifeos date=2026-12-07 part=morning\n```",
            none,
        ),
        ("```sh\n@conductor status\n```", none),
        // A block that says its language, and one never closed: code to the end.
        ("Try this:\n```\n@conductor status", none),
        // Four backticks hold three, and are closed by four.
        ("````\n```\n@conductor status\n```\n````\n@conductor help", &["conductor"]),
        // Three backticks anywhere on a line open a block, as the client draws one.
        ("say ```@conductor status``` and then @helper", &["helper"]),
        // A span of code on a line.
        ("Type `@conductor board shop` here", none),
        ("`a` then @conductor status", &["conductor"]),
        // A lone backtick is no span: what follows it is said.
        ("it costs 5` @conductor status", &["conductor"]),
        // Two backticks side by side open no span; the second may.
        ("``@conductor`", none),
        // A span ends with its line: one not closed there is none.
        ("`@conductor status\nthat` @helper", &["conductor", "helper"]),
        // A quotation, with a space after its mark or none.
        ("> @conductor status\nas you said", none),
        (">@conductor status", none),
        ("> what they said\n@conductor board shop", &["conductor"]),
        // Only a line that begins with the mark is a quotation.
        ("a > b @conductor status", &["conductor"]),
        (" > @conductor status", &["conductor"]),
        // Four spaces in, at the start or after an empty line, is code; four spaces in after words is not.
        ("    @conductor status", none),
        ("Run:\n\n    @conductor status\n\n    @conductor help\nthen @helper", &["helper"]),
        ("Run:\n    @conductor status", &["conductor"]),
        ("\t@conductor status", none),
        // In a list, four further in than an item's words; as far in as its words is the item's.
        ("- one\n\n      @conductor status", none),
        ("- one\n\n    @conductor status", &["conductor"]),
        ("1. one\n\n       @conductor status", none),
        ("• one\n\n  @conductor status", &["conductor"]),
        // A list ended by a line at the margin: four in is code again.
        ("- one\n\nwords\n\n    @conductor status", none),
        // Said, whatever is round it.
        ("please @conductor board move shop-1 ready", &["conductor"]),
        ("Héllo `ünïcode` @conductor status", &["conductor"]),
        ("", none),
    ] {
        assert_eq!(named(body), said, "{body:?}");
    }
}

#[test]
fn what_is_said_stands_where_it_stood_and_letters_are_never_cut() {
    let body = "Kód `ščř @x` then @conductor emit é";
    let said = spoken(body);
    let at = said.find("@conductor").unwrap();
    assert_eq!(&body[at..], "@conductor emit é");
    assert!(!said.contains("@x") && said.starts_with("Kód "), "{said:?}");
}
