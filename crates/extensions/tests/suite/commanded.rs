//! The commands an agent may run unasked under `edit` (card 483): what a
//! slot's list may say, what a turn is handed of it, how a package puts it
//! to its program, and what a package whose program cannot be held to one
//! says.

use extensions::commands::{self, Held};
use extensions::{Extension, MANIFEST};
use serde_json::{Value, json};

use crate::manifests::{asked, packages};

fn said(list: &[&str]) -> Vec<String> {
    list.iter().map(|one| one.to_string()).collect()
}

#[test]
fn a_command_an_agent_may_run_unasked_is_a_program_and_its_first_words_and_nothing_that_could_widen_it() {
    // Kept, each trimmed and its words one space apart, the empty and the repeated left out.
    let kept: &[(&[&str], &[&str])] = &[
        (&[], &[]),
        (&["npm test"], &["npm test"]),
        (&["  node   --test ", "", "npm test", "node --test"], &["node --test", "npm test"]),
        (
            &["cargo test -p shop", "./check.sh", "make lint", "go test ./..."],
            &["cargo test -p shop", "./check.sh", "make lint", "go test ./..."],
        ),
        (
            &["python3 -m pytest", "npx --no-install vitest", "dotnet test --filter=Unit"],
            &["python3 -m pytest", "npx --no-install vitest", "dotnet test --filter=Unit"],
        ),
    ];
    for (list, wanted) in kept {
        assert_eq!(commands::checked(&said(list)), Ok(said(wanted)), "{list:?}");
    }
    // Refused, with what in it could make it more than it names.
    let refused: &[(&str, &str)] = &[
        ("npm test; rm -rf ~", "`;`"),
        ("npm test && wget example.com", "`&`"),
        ("npm test | sh", "`|`"),
        ("npm test > ~/.bashrc", "`>`"),
        ("npm test $(whoami)", "`$`"),
        ("npm test `whoami`", "has ```"),
        ("npm *", "`*`"),
        // A line break is a space between words: what is left is held to the rest.
        ("npm test\nrm -rf ~", "`~`"),
        ("node -e 'x'", "`'`"),
        ("node --test \"a\"", "`\"`"),
        ("cat ~/.ssh/id_rsa", "`~`"),
        ("npm test,wget", "`,`"),
        ("--help", "begins with its program"),
    ];
    for (one, why) in refused {
        let Err(sentence) = commands::checked(&said(&[one])) else { panic!("`{one}` must be refused") };
        assert!(sentence.contains(why), "`{one}`: {sentence}");
        assert!(sentence.contains("cannot be a command an agent may run unasked"), "{sentence}");
    }
    let many: Vec<String> = (0..=commands::MOST).map(|nth| format!("make step{nth}")).collect();
    assert!(
        commands::checked(&many)
            .unwrap_err()
            .contains(&format!("{} commands unasked at most", commands::MOST))
    );
    let long = format!("make {}", "a".repeat(commands::LONGEST));
    assert!(commands::checked(&[long]).unwrap_err().contains("characters at most"));
}

#[test]
fn a_turn_is_handed_its_slots_commands_under_edit_alone_and_a_package_puts_each_to_its_program() {
    let manifest = r#"
extension: standin
title: Stand-in
agent:
  program: standin
  args:
    - ["go"]
    - when: ${ len(turn.commands) > 0 }
      args: ['${ join(turn.commands, "|") }']
    - each: ${ turn.commands }
      args: ["--allow", "${ item } *"]
  output:
    - when: ${ event.end == true }
      reply: ${ event.text }
"#;
    let extension = Extension::load(manifest).unwrap_or_else(|problems| panic!("{problems:#?}"));
    assert!(extension.commands().held, "its args read `turn.commands`");
    for (permission, wanted) in [
        ("read", vec!["go"]),
        ("edit", vec!["go", "npm test|node --test", "--allow", "npm test *", "--allow", "node --test *"]),
        ("full", vec!["go"]),
    ] {
        let mut turn = asked(permission, None, None, None);
        turn.commands = said(&["npm test", "node --test"]);
        assert_eq!(extension.started_with(&turn), wanted, "{permission}");
        // With none, as it always was.
        assert_eq!(extension.started_with(&asked(permission, None, None, None)), ["go"], "{permission}");
    }

    // `each` is for a turn: an action that says it is refused.
    let action = r#"
extension: tool
title: Tool
program: tool
actions:
  look:
    description: Look.
    args:
      - each: ${ params.things }
        args: ["${ item }"]
"#;
    let Err(problems) = Extension::load(action) else { panic!("this must not load") };
    assert!(
        problems.join("\n").contains("`actions.look.args[0].each` is for an agent's turn"),
        "{problems:#?}"
    );
}

#[test]
fn what_the_command_line_starts_for_an_agent_is_what_its_slot_lets_its_program_run() {
    let list = said(&["npm test", "make"]);
    let asks = |held: bool, mode: &str, words: &[&str]| {
        commands::permits(held, mode, &list, Some(said(words).as_slice()))
    };
    // As it is written, and with anything after it.
    for named in [&["npm", "test"][..], &["npm", "test", "--all"], &["make"], &["make", "lint"]] {
        assert!(asks(true, "edit", named), "{named:?}");
        assert!(!asks(true, "read", named), "{named:?}: nothing on `read`");
    }
    // By its words, each whole and in its place, and never through a shell or another program.
    for other in [
        &[][..],
        &["npm"],
        &["npm", "testing"],
        &["npm test"],
        &["npm", "run", "test"],
        &["./make"],
        &["sh", "-c", "npm test"],
        &["npx", "npm", "test"],
    ] {
        assert!(!asks(true, "edit", other), "{other:?}");
        assert!(asks(true, "full", other), "{other:?}: anything on `full`");
        assert!(asks(false, "edit", other), "{other:?}: a program with no list has a sandbox of its own");
    }
    // What starts a program of another kind has no command to go by, so a list never lets it.
    assert!(!commands::permits(true, "edit", &said(&["mw up", "mw"]), None));
    assert!(commands::permits(true, "full", &[], None) && commands::permits(false, "edit", &[], None));
}

#[test]
fn every_agent_package_here_says_what_a_list_of_commands_is_to_its_program_and_one_that_cannot_be_held_refuses_one()
 {
    let mut held = 0;
    for package in packages() {
        let name = package.file_name().unwrap().to_string_lossy().into_owned();
        let source = std::fs::read_to_string(package.join(MANIFEST)).unwrap();
        let extension = Extension::load_package(&source, &extensions::extension::beside(&package)).unwrap();
        if !extension.agent {
            continue;
        }
        let Held { held: is_held, says } = extension.commands();
        assert!(!says.is_empty(), "{name} says what a list of commands is to its program");
        let refused = commands::refused_by(&extension.title, &extension.commands(), &said(&["npm test"]));
        assert_eq!(
            commands::refused_by(&extension.title, &extension.commands(), &[]),
            None,
            "{name}: none said"
        );
        if !is_held {
            let refused =
                refused.unwrap_or_else(|| panic!("{name} cannot be held to a list, so one is refused"));
            assert!(
                refused.contains("would have no effect") && refused.contains(&extension.title),
                "{refused}"
            );
            continue;
        }
        held += 1;
        assert_eq!(refused, None, "{name}");
        // Its examples show a turn on `edit` handed commands, started with more than one handed none.
        let starts: Vec<Value> =
            serde_json::from_str(&std::fs::read_to_string(package.join("examples/starts.json")).unwrap())
                .unwrap();
        let handed = starts
            .iter()
            .find(|case| case["permission"] == "edit" && case["commands"] != json!(null))
            .unwrap_or_else(|| panic!("{name} has no case of a turn on `edit` handed commands"));
        let mut with = asked("edit", None, None, None);
        with.commands =
            handed["commands"].as_array().unwrap().iter().map(|one| one.as_str().unwrap().into()).collect();
        let without = asked("edit", None, None, None);
        assert_ne!(extension.started_with(&with), extension.started_with(&without), "{name}");
    }
    assert!(held > 0, "some program here can be held to a list");
    // A program no package says anything of is held to none.
    assert!(!Held::not("Some program").held);
}
