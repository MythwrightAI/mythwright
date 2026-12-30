//! Every option the help writes is parsed as the help writes it: one written with a value keeps it after a space and
//! after `=`, and one written as a switch leaves alone whatever comes after it.

use std::collections::BTreeSet;

use manual::args::Args;
use manual::commands::{COMMANDS, TOPICS, commands};

/// The options that are a switch though the help writes a word after them: the word is the command's own.
const ITS_WORD_IS_THE_COMMANDS: &[(&str, &str)] = &[
    // `reactions --mine <emoji>` reads the emoji as its first word, as `reactions <message>` reads the message.
    ("reactions", "mine"),
    // `project outline <project> --put <thing>...` puts every word after the project, so that several are put at once.
    ("project", "put"),
];

/// The options `form` writes, each with whether a value is written after it. What is after a bare `--` is the
/// words of something else (`measure <name> -- <command>`), and is not read.
fn options(form: &str) -> Vec<(String, bool)> {
    let mut found = Vec::new();
    for (at, _) in form.match_indices("--") {
        if !form[..at].chars().next_back().is_none_or(|before| " [|(".contains(before)) {
            continue;
        }
        let after = &form[at + 2..];
        let ends = after.find(|letter: char| !letter.is_ascii_alphanumeric() && letter != '-');
        let (name, rest) = after.split_at(ends.unwrap_or(after.len()));
        if name.is_empty() {
            break;
        }
        // A value is what `=` gives, or a word next to it that opens no bracket, option or other choice.
        let valued = rest.starts_with('=')
            || rest
                .strip_prefix(' ')
                .is_some_and(|next| !next.trim_start().starts_with(['[', '-', '|', '(']));
        found.push((name.to_string(), valued));
    }
    found
}

/// The words `form` begins with, up to what it may be told: the first of each choice, `one` for what is to be named.
fn words(form: &str) -> Vec<String> {
    form.split_whitespace()
        .take_while(|word| !word.starts_with(['[', '-']) && !word.contains("...") && !word.contains('='))
        .map(|word| match word.starts_with('<') {
            true => "one".to_string(),
            false => word.split('|').next().unwrap().to_string(),
        })
        .collect()
}

/// Every way an option is written: the words before it, its command's first, its name and whether it has a value.
fn written() -> BTreeSet<(Vec<String>, String, bool)> {
    let mut found = BTreeSet::new();
    // The options a command's forms write with a value, by the command's name.
    let mut valued_in_a_form = BTreeSet::new();
    let is_valued = |command: &str, option: &str, valued: bool| {
        valued && !ITS_WORD_IS_THE_COMMANDS.contains(&(command, option))
    };
    for command in commands() {
        for form in &command.forms {
            let words = words(form);
            for (option, valued) in options(form) {
                let valued = is_valued(&command.name, &option, valued);
                if valued {
                    valued_in_a_form.insert((command.name.clone(), option.clone()));
                }
                for name in std::iter::once(&command.name).chain(&command.also) {
                    let named = std::iter::once(name.clone()).chain(words.iter().skip(1).cloned()).collect();
                    found.insert((named, option.clone(), valued));
                }
            }
        }
    }
    // The options a topic explains on lines of their own (`--first NAME   ...`), which `commands` keeps by name only.
    // One explained by its name alone (`--icon   the icon its head is drawn with`) is as the command's forms write it.
    for names in TOPICS {
        let about = COMMANDS
            .iter()
            .find(|(name, also)| names.iter().any(|topic| topic == name || also.contains(topic)));
        let (Some((command, _)), Some(text)) = (about, manual::topic(names[0])) else { continue };
        for line in text.lines().map(str::trim_start).filter(|line| line.starts_with("--")) {
            let Some((form, _)) = line.split_once("   ") else { continue };
            for (option, valued) in options(form) {
                let valued = is_valued(command, &option, valued);
                if valued || !valued_in_a_form.contains(&(command.to_string(), option.clone())) {
                    found.insert((vec![command.to_string()], option, valued));
                }
            }
        }
    }
    found
}

/// What is wrong with how `--option` is parsed after `words`, where anything is.
fn misread(words: &[String], option: &str, valued: bool) -> Option<String> {
    let flag = format!("--{option}");
    let parsed =
        |after: &[&str]| Args::parse(words.iter().cloned().chain(after.iter().map(|word| word.to_string())));
    let with_next = [words, &["next".to_string()]].concat();
    if valued {
        let equals = format!("{flag}=value");
        for after in [&[flag.as_str(), "value", "next"][..], &[equals.as_str(), "next"]] {
            match parsed(after) {
                Err(refused) => return Some(refused),
                Ok(args) if args.value(option) != Some("value") => {
                    return Some(format!("`{}` leaves its value out", after.join(" ")));
                }
                Ok(args) if args.words_from(0) != with_next => {
                    return Some(format!("`{}` takes the word after its value", after.join(" ")));
                }
                Ok(_) => {}
            }
        }
        return None;
    }
    match parsed(&[&flag]) {
        Err(refused) => return Some(refused),
        Ok(args) if !args.has(option) => return Some("it is not read".into()),
        Ok(_) => {}
    }
    match parsed(&[&flag, "next"]) {
        Ok(args) if args.has(option) && args.words_from(0) == with_next => {}
        _ => return Some("it swallows the word after it".into()),
    }
    match parsed(&[&flag, "--another-switch"]) {
        Ok(args) if args.has(option) && args.has("another-switch") => None,
        _ => Some("it swallows the switch after it".into()),
    }
}

#[test]
fn every_option_the_help_writes_is_parsed_as_it_is_written() {
    let written = written();
    assert!(
        written.len() > 500,
        "the help writes {} options: they are read here as it writes them",
        written.len()
    );
    let mut wrong = BTreeSet::new();
    for (words, option, valued) in &written {
        if let Some(why) = misread(words, option, *valued) {
            let kind = if *valued { "written with a value" } else { "written as a switch" };
            wrong.insert(format!("{} --{option}, {kind}: {why}", words.join(" ")));
        }
    }
    assert!(
        wrong.is_empty(),
        "options that are not parsed as the help writes them (say how in `TAKES_VALUE` or `BY_COMMAND` of \
         crates/manual/src/args.rs):\n{}",
        wrong.into_iter().collect::<Vec<_>>().join("\n")
    );
}

#[test]
fn the_step_that_lets_a_system_hold_a_wall_is_the_same_in_the_help_and_in_the_guide() {
    let guide =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/install.md")).unwrap();
    let section = guide.split("\n## The wall, on Linux\n").nth(1).expect("the guide has the section");
    let section = section.split("\n## ").next().unwrap();
    let steps: Vec<&str> =
        section.split("```sh\n").skip(1).map(|block| block.split("```").next().unwrap().trim_end()).collect();
    assert_eq!(steps.len(), 2, "the profile written and loaded, and Ubuntu's own put away: {steps:?}");
    let help = manual::topic("wall").unwrap();
    for step in steps {
        // At the margin and whole, a line of its own at each end, so that it can be copied from either.
        assert!(
            help.contains(&format!("\n\n{step}\n\n")),
            "`help wall` does not say, as the guide does:\n{step}"
        );
    }
}

#[test]
fn an_option_two_commands_take_differently_is_read_by_the_command_it_follows() {
    let parsed = |said: &[&str]| Args::parse(said.iter().map(|word| word.to_string())).unwrap();
    // The commands beside those whose switch it is keep their values.
    let removed = parsed(&["project", "outline", "shop", "--remove", "Insights"]);
    assert_eq!((removed.value("remove"), removed.word(3)), (Some("Insights"), None));
    let on = parsed(&["record", "comment", "shop:guides:install", "--on", "the second step", "Which?"]);
    assert_eq!((on.value("on"), on.word(3)), (Some("the second step"), Some("Which?")));
    // What every command takes may stand before the command's own word.
    let hub = parsed(&["--url", "http://127.0.0.1:1", "device", "hub", "--link", "1"]);
    assert_eq!((hub.value("link"), hub.word(2)), (Some("1"), None));
    let printed = parsed(&["open", "site", "--link", "shop"]);
    assert_eq!((printed.value("link"), printed.word(2)), (None, Some("shop")));
}

#[test]
fn an_option_is_read_from_a_form_with_its_value_or_as_a_switch() {
    let read = |form: &str| {
        options(form)
            .into_iter()
            .map(|(name, valued)| if valued { name + "=" } else { name })
            .collect::<Vec<_>>()
    };
    assert_eq!(read("a <b> --at <step> --expires 3d --why=W"), ["at=", "expires=", "why="]);
    assert_eq!(read("a [--force] --on|--off | --none"), ["force", "on", "off", "none"]);
    // A `|` between two options ends the first, whether that one has a value or not.
    assert_eq!(read("a [--idle|--queue W] [--waiting|--wait S]"), ["idle", "queue=", "waiting", "wait="]);
    assert_eq!(read("a [--under P|--group G|--top]"), ["under=", "group=", "top"]);
    assert_eq!(read("a [--on-stop fail|keep] [--kinds [topic]]"), ["on-stop=", "kinds"]);
    // A bare `--` ends the options.
    assert_eq!(read("measure <name> [--kind build|test] -- <command> --release"), ["kind="]);
}
