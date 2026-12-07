//! What a column and each option of a choice say of themselves beside
//! their word (`typed::described`, card 999), as plain values: what a
//! declaration says, what somebody chooses and how it stands over the
//! declaration, follows an option renamed, is kept when the table is
//! declared again and is written back as the table looks.

use serde_json::{Value, json};
use typed::Field;
use typed::described::{choose, declared, description, label_of, of_option, read, renamed};

fn lane() -> Field {
    let of = ["a", "b", "c", "d"].map(String::from).to_vec();
    let mut lane = Field::plain("lane".into(), "choice".into(), of.clone());
    let said = json!({ "description": " Which processors ", "descriptions": { "C": "processors 16-23" }, "labels": { "c": "Lane C", "d": "" } });
    lane.described = declared("lane", "choice", &of, said.as_object().unwrap()).unwrap();
    lane
}

#[test]
fn a_declaration_says_what_a_column_and_its_options_are_trimmed_by_their_words_and_nothing_empty() {
    let lane = lane();
    assert_eq!(description(&lane), Some("Which processors"));
    assert_eq!((of_option(&lane, "c"), label_of(&lane, "c")), (Some("processors 16-23"), Some("Lane C")));
    assert_eq!((of_option(&lane, "a"), label_of(&lane, "d")), (None, None));
    assert!(!lane.described.labels.contains_key("d"), "an empty one is kept as none");
    // A field kept before any of it reads with none, and writes none.
    let old: Field =
        serde_json::from_value(json!({ "name": "lane", "kind": "choice", "of": ["a"], "required": false }))
            .unwrap();
    assert_eq!(old.described, Default::default());
    let kept = serde_json::to_value(&old).unwrap();
    for key in ["description", "descriptions", "labels", "descriptions_chosen"] {
        assert!(kept.get(key).is_none(), "{kept}");
    }
    // What is not words, no option, or no choice, is refused naming the field.
    let of = ["a".to_string()];
    for (said, words) in [
        (json!({ "description": 3 }), "the field `lane` says `description`, which is a sentence"),
        (
            json!({ "labels": { "e": "x" } }),
            "the field `lane` says `labels`, of `e`, which is not one of what it offers: a",
        ),
        (json!({ "descriptions": ["x"] }), "which says words of each option"),
        (json!({ "description": "x".repeat(501) }), "is 501 letters, and is 500 at most"),
        (json!({ "labels": { "a": "x".repeat(81) } }), "is 81 letters, and is 80 at most"),
    ] {
        let wrong = declared("lane", "choice", &of, said.as_object().unwrap()).unwrap_err().message;
        assert!(wrong.contains(words), "{words}: {wrong}");
    }
    let wrong = declared("notes", "text", &[], json!({ "labels": { "a": "x" } }).as_object().unwrap());
    assert!(
        wrong.unwrap_err().message.contains("which is said of each option of a choice, and it is a `text`")
    );
}

#[test]
fn what_is_chosen_stands_over_the_declaration_empty_says_none_and_follows_an_option_renamed() {
    let mut lane = lane();
    let chosen = read(
        &lane,
        &json!({ "description": "", "descriptions": { "c": "cores 16-23", "a": "cores 0-7" }, "labels": { "c": null } }),
    )
    .unwrap();
    assert_eq!(chosen.description, Some(Some(String::new())));
    choose(&mut lane, &chosen);
    let lane = &lane;
    assert_eq!(description(lane), None, "chosen empty, it says none over the declared one");
    assert_eq!(of_option(lane, "c"), Some("cores 16-23"));
    assert_eq!(label_of(lane, "c"), Some("Lane C"), "let go, it is as declared");

    // Declared again, what was chosen is given back.
    let mut again = self::lane();
    typed::chosen::given_back(&mut again, Some(lane));
    assert_eq!((description(&again), of_option(&again, "a")), (None, Some("cores 0-7")));

    // Renamed, what is said of an option goes with it.
    let mut renamed_lane = lane.clone();
    renamed(&mut renamed_lane, "c", "gpu");
    assert_eq!(
        (of_option(&renamed_lane, "gpu"), label_of(&renamed_lane, "gpu")),
        (Some("cores 16-23"), Some("Lane C"))
    );
    assert_eq!(of_option(&renamed_lane, "c"), None);

    // Written back as the table looks: what is chosen over what is declared, nothing empty.
    let written = typed::written::field(lane);
    assert_eq!(written.get("description"), None, "{written:?}");
    let each = |key: &str| written.get(key).cloned().unwrap_or(Value::Null);
    assert_eq!(each("descriptions"), json!({ "a": "cores 0-7", "c": "cores 16-23" }));
    assert_eq!(each("labels"), json!({ "c": "Lane C" }));

    // What is no option, or said of no choice, is refused; nothing said is refused too.
    for (said, words) in [
        (json!({ "labels": { "z": "x" } }), "`z` is not something `lane` offers: a, b, c, d"),
        (json!({ "colours": {} }), "say `description`, `descriptions` or `labels`"),
        (json!({ "description": 1 }), "is words, empty for none, or null for as declared"),
    ] {
        assert!(read(lane, &said).unwrap_err().message.contains(words), "{words}");
    }
    let notes = Field::plain("notes".into(), "text".into(), Vec::new());
    assert!(read(&notes, &json!({ "description": "Anything" })).is_ok());
    let refused = read(&notes, &json!({ "labels": {} })).unwrap_err().message;
    assert!(refused.contains("only the options of a choice say `labels`"), "{refused}");
}
