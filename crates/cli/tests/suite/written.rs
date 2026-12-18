//! The experiment of the first run, run as its two texts write it: each
//! command read out of `docs/first-run.md` and `docs/first-ten-minutes.md`
//! (the README's own walk until it was cut short) and run as it stands
//! there, by a copy of the program in a folder of its own. And the README's
//! own route to a first card, the lines people paste before any other:
//! each command of the program's in it, run the same way, to what the
//! line's remark says shows it worked.
//!
//! A command written in a text and run nowhere goes stale without anyone
//! hearing; one a test writes out again by hand is held only to what the
//! test says. And what a new person has is a package: a program with no
//! checkout beside it, which reads nothing of the repository. So the
//! commands are taken from the texts, and what runs them is a copy.
//!
//! Unix's alone: the copy of the program is started and stopped as a
//! process, by a signal, and its stand-in agents are lines of a Unix
//! shell.
#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use crate::compared::line;
use crate::places::{Started, copied};
use crate::soon;

/// A line of a block of commands as its words, as a shell takes them
/// apart where these texts are concerned: words stand apart by spaces,
/// what is in quotes of either kind is one word with the quotes off, and
/// `#` where a word would begin is a remark to the end of the line.
fn words(line: &str) -> Vec<String> {
    let (mut words, mut word, mut quote) = (Vec::new(), None::<String>, None::<char>);
    for letter in line.chars() {
        match (quote, letter) {
            (Some(open), shut) if shut == open => quote = None,
            (Some(_), inside) => word.get_or_insert_with(String::new).push(inside),
            (None, '\'' | '"') => {
                quote = Some(letter);
                word.get_or_insert_with(String::new);
            }
            (None, '#') if word.is_none() => break,
            (None, space) if space.is_whitespace() => words.extend(word.take()),
            (None, other) => word.get_or_insert_with(String::new).push(other),
        }
    }
    assert!(quote.is_none(), "a quote that is not shut in: {line}");
    words.extend(word);
    words
}

/// The commands of the first block of them that follows `after` in a
/// text, each as what the command line is handed: a line that ends in `\`
/// goes on in the next, and each begins with the program's own name,
/// which is left off.
fn commands(text: &str, after: &str) -> Vec<Vec<String>> {
    let from = text.find(after).unwrap_or_else(|| panic!("the text no longer says `{after}`"));
    let block = text[from..].split("```sh\n").nth(1).expect("a block of commands follows");
    let block = block.split("```").next().unwrap().replace("\\\n", " ");
    let mut found = Vec::new();
    for mut command in block.lines().map(words).filter(|words| !words.is_empty()) {
        assert_eq!(command.remove(0), brand::CLI, "each line of the block is a command of this program's");
        found.push(command);
    }
    found
}

/// The commands of this program's among the first block that follows
/// `after`, where the block has other programs' lines too (the README's
/// route builds with cargo first): each as the command line is handed it,
/// with the `&` a shell takes for itself left off.
fn commands_among(text: &str, after: &str) -> Vec<Vec<String>> {
    let from = text.find(after).unwrap_or_else(|| panic!("the text no longer says `{after}`"));
    let block = text[from..].split("```sh\n").nth(1).expect("a block of commands follows");
    let block = block.split("```").next().unwrap();
    let ours =
        block.lines().map(words).filter(|words| words.first().is_some_and(|first| first == brand::CLI));
    ours.map(|words| words.into_iter().skip(1).filter(|word| word != "&").collect()).collect()
}

fn text_of(file: &str) -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(file)).unwrap()
}

/// Runs each command as it is written, and gives what each said, by its
/// first two words. What sets the two ways side by side is asked until it
/// has a line that begins with each of `counted`: what came of a question
/// is counted a moment after its answer.
async fn run_all(copy: &Started, commands: &[Vec<String>], counted: &[&str]) -> Vec<(String, String)> {
    let mut said = Vec::new();
    for command in commands {
        let args: Vec<&str> = command.iter().map(String::as_str).collect();
        let out = match args[..2] == ["compare", "show"] {
            false => copy.run(&args).await,
            true => {
                soon("what came of each question to be counted", async {
                    loop {
                        let shown = copy.run(&args).await;
                        if counted.iter().all(|start| !line(&shown, start).is_empty()) {
                            return shown;
                        }
                        tokio::task::yield_now().await;
                    }
                })
                .await
            }
        };
        said.push((args[..2].join(" "), out));
    }
    said
}

/// What a command said, the first time it was run.
fn said<'a>(all: &'a [(String, String)], command: &str) -> &'a str {
    let found = all.iter().find(|(name, _)| name == command);
    &found.unwrap_or_else(|| panic!("the text no longer has `{command}`")).1
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_copy_of_the_program_runs_the_first_runs_experiment_as_its_commands_are_written() {
    let (made, app) = copied("written");
    // Whoever is asked answers as it is told to: briefly, and sure of it;
    // or, told to say first what it would check, at more length and unsure.
    let scholar = made.0.join("scholar.sh");
    let answers = "#!/bin/sh\nasked=$(cat)\ncase \"$asked\" in\n  *'what you would need to check'*)\n    \
                   echo 'I would need to check what the till keeps. Sales by day (unsure). Next: the till.'\n    \
                   echo 'DECISION: unsure';;\n  *) echo 'Sales by day.'; echo 'DECISION: answered';;\nesac\n";
    std::fs::write(&scholar, answers).unwrap();
    std::fs::set_permissions(&scholar, std::fs::Permissions::from_mode(0o755)).unwrap();
    let runs = format!("scholar={}", scholar.display());
    let agents = ["--adapter", "scholar", "--command", runs.as_str(), "--walls", "off"];
    let copy = Started::told(&app.join(crate::places::PROGRAM), &agents).await;
    assert_eq!(copy.runs_from().await, "installed", "it has no checkout to read an example from");
    copy.register().await;
    // "With a project called Shop that has its fleet and its library (step 3)".
    copy.run(&["project", "create", "Shop"]).await;

    let commands = commands(&text_of("docs/first-run.md"), "## 9. An experiment");
    let all = run_all(&copy, &commands, &["question answered", "question unsure"]).await;
    let put = said(&all, "example add");
    assert!(put.contains("The example `research` is loaded"), "{put}");
    assert!(said(&all, "compare start").contains("It counts what comes of each thing: question."));
    assert!(said(&all, "apply research").contains(" ok in "), "{}", said(&all, "apply research"));
    // Side by side: the questions each way was given, what came of them
    // and what its agent chose.
    let shown = said(&all, "compare show");
    assert_eq!(line(shown, "things given")[1..], ["2", "2"], "{shown}");
    assert_eq!(line(shown, "question answered")[1], "2", "{shown}");
    assert_eq!(line(shown, "question unsure")[1..3], ["-", "2"], "{shown}");
    assert_eq!(line(shown, "agent.turn answered")[1], "2", "{shown}");
    assert_eq!(line(shown, "agent.turn unsure")[1..3], ["-", "2"], "{shown}");
    // The answers, and where each was kept.
    assert!(said(&all, "read shop").contains("] Sales by day.\n"), "{}", said(&all, "read shop"));
    let kept = said(&all, "record list");
    assert_eq!(kept.lines().filter(|line| line.contains("tags research")).count(), 4, "{kept}");
    // Ended saying which way goes on, and then as the setting says again.
    let ended: Vec<&str> =
        all.iter().filter(|(name, _)| name == "compare end").map(|(_, out)| &**out).collect();
    assert_eq!(ended.len(), 2, "{commands:?}");
    assert!(ended[0].contains("everything goes `careful`"), "{}", ended[0]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_copy_with_only_the_assistant_that_is_built_in_runs_the_readmes_experiment_as_written() {
    let (_made, app) = copied("written-readme");
    let copy = Started::from(&app.join(crate::places::PROGRAM)).await;
    copy.register().await;
    copy.run(&["project", "create", "Shop"]).await;
    let commands = commands(&text_of("docs/first-ten-minutes.md"), "Next, try something two ways.");
    let all = run_all(&copy, &commands, &["question unanswered"]).await;
    assert_eq!(all.len(), 5, "the first ten minutes' experiment is five commands: {commands:?}");
    assert!(said(&all, "example add").contains("The example `research` is loaded"));
    // Each way was given its questions; none was answered, and that is what is counted.
    let shown = said(&all, "compare show");
    assert_eq!(line(shown, "things given")[1..], ["2", "2"], "{shown}");
    let unanswered = line(shown, "question unanswered");
    assert_eq!((unanswered[1], unanswered[3]), ("2", "2"), "{shown}");
    assert!(line(shown, "question answered").is_empty(), "{shown}");
    assert!(said(&all, "compare end").contains("everything goes `careful`"));
}

/// The README's route to a first card is the lines people paste first, and
/// nothing of the longer walks holds them. Its build is cargo's, and not
/// this test's; `up` is a factory of this test's own, started and waited
/// for until it has said where it runs, with nobody registered. Every
/// command after it is run as written, to what its remark says shows it
/// worked: the board and the channel asked until they show it, since the
/// worker takes the card, and answers, a moment after it is made ready.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_copy_with_only_the_assistant_that_is_built_in_runs_the_readmes_route_to_a_first_card_as_written() {
    let (_made, app) = copied("written-route");
    let route = commands_among(&text_of("README.md"), "## Build, check, run");
    let named: Vec<String> = route.iter().map(|command| command[..command.len().min(2)].join(" ")).collect();
    assert_eq!(
        named,
        ["up", "status", "project create", "board add", "board move", "board shop", "read shop", "down"],
        "the README's route is these commands of the program's, in this order"
    );
    let copy = Started::from(&app.join(crate::places::PROGRAM)).await;
    for (name, command) in named.iter().zip(&route).skip(1) {
        let args: Vec<&str> = command.iter().map(String::as_str).collect();
        let shows: fn(&str) -> bool = match name.as_str() {
            "status" => |said: &str| said.contains(manual::VERSION),
            "project create" => |said: &str| said.starts_with("project `shop` created at "),
            "board add" => |said: &str| said.starts_with("added shop-1 to backlog"),
            "board move" => |said: &str| said.starts_with("shop-1 is now in ready"),
            "board shop" => |said: &str| said.contains("doing (1)") && said.contains("agent:shop-worker-1"),
            "read shop" => |said: &str| said.contains("the built-in assistant cannot do this work"),
            "down" => |said: &str| said.starts_with("the daemon is stopping") && said.contains("has stopped"),
            other => {
                panic!("the README's route has `{other}`, and this test does not say what shows it worked")
            }
        };
        let said = match matches!(name.as_str(), "board shop" | "read shop") {
            true => until(&copy, &args, shows).await,
            false => copy.run(&args).await,
        };
        assert!(shows(&said), "`{} {}` said: {said}", brand::CLI, command.join(" "));
    }
}

/// What a command says, asked again until it says what the text says it will.
async fn until(copy: &Started, args: &[&str], wanted: fn(&str) -> bool) -> String {
    soon("what the text says is shown to be there", async {
        loop {
            let shown = copy.run(args).await;
            if wanted(&shown) {
                return shown;
            }
            tokio::task::yield_now().await;
        }
    })
    .await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_copy_of_the_program_compares_two_ways_of_working_cards_as_the_first_runs_commands_are_written() {
    let (made, app) = copied("written-cards");
    // Somebody who can do the work, for when the rows are told of it: it says that it did.
    let hand = made.0.join("hand.sh");
    std::fs::write(&hand, "#!/bin/sh\ncat >/dev/null\necho 'Done, and looked over once more.'\n").unwrap();
    std::fs::set_permissions(&hand, std::fs::Permissions::from_mode(0o755)).unwrap();
    let runs = format!("hand={}", hand.display());
    // It is there to be named by a row, and nothing runs on it unasked:
    // the fleet comes up on the assistant that is built in, as a new person's does.
    let copy =
        Started::told(&app.join(crate::places::PROGRAM), &["--command", runs.as_str(), "--walls", "off"])
            .await;
    copy.register().await;
    copy.run(&["project", "create", "Shop"]).await;

    let commands = commands(&text_of("docs/first-run.md"), "### Two ways of working a card");
    assert_eq!(commands.len(), 7, "{commands:?}");
    let both = |shown: &str, row: &str| {
        let cells = line(shown, row);
        cells.len() > 3 && cells[1] == "1" && cells[3] == "1"
    };
    let mut said = Vec::new();
    for command in &commands {
        let args: Vec<&str> = command.iter().map(String::as_str).collect();
        let out = match args[..2] {
            // "The fleet brings its agent up at once: `agent list` shows shop-careful-1."
            ["record", "add"] => {
                let added = copy.run(&args).await;
                let up = |listed: &str| {
                    listed.lines().any(|one| one.starts_with("shop-careful-1") && one.contains("active"))
                };
                until(&copy, &["agent", "list"], up).await;
                added
            }
            // On the assistant that is built in: each card given its way and taken, and no more.
            ["compare", "show"] => {
                until(&copy, &args, |shown| {
                    // Each way's card taken, and its agent's one turn counted as what it came to.
                    let cells = line(shown, "moved ready>doing");
                    let turns = line(shown, "agent.turn");
                    cells.len() > 3 && cells[1] == "1" && cells[3] == "1" && turns.len() == 5
                })
                .await
            }
            // Before it is ended: "give the rows their `adapter`, put the cards
            // back in ready, and they are worked under the ways they were given".
            ["compare", "end"] => {
                for row in ["shop-agents-2", "shop-agents-4"] {
                    copy.run(&["record", "set", row, "adapter=hand"]).await;
                }
                let on_it = |listed: &str| {
                    ["shop-worker-1", "shop-careful-1"]
                        .iter()
                        .all(|name| listed.lines().any(|one| one.starts_with(name) && one.contains("hand")))
                };
                until(&copy, &["agent", "list"], on_it).await;
                for card in ["shop-1", "shop-2"] {
                    copy.run(&["board", "move", card, "ready"]).await;
                }
                let worked = until(&copy, &["compare", "show", "workers"], |shown| {
                    let cells = line(shown, "moved doing>review");
                    cells.len() > 3 && cells[1] == "1" && cells[3] == "1"
                })
                .await;
                said.push(("worked".to_string(), worked));
                copy.run(&args).await
            }
            _ => copy.run(&args).await,
        };
        said.push((args[..2].join(" "), out));
    }
    let of =
        |name: &str| &said.iter().find(|(said, _)| said == name).unwrap_or_else(|| panic!("no `{name}`")).1;
    assert!(of("record add").contains("added shop-agents-4 to agents"), "{}", of("record add"));
    assert!(
        of("compare start")
            .contains("It counts what comes of each thing: moved, verdict, asked, left, after.")
    );
    // Side by side on the built-in assistant: a card each, taken, a turn each that failed, and both in doing.
    let shown = of("compare show");
    assert_eq!(line(shown, "things given")[1..], ["1", "1"], "{shown}");
    assert!(both(shown, "moved ready>doing"), "{shown}");
    assert!(line(shown, "moved doing>review").is_empty(), "{shown}");
    let turns = line(shown, "agent.turn");
    assert_eq!((turns[1], turns[3]), ("1 (1 failed)", "1 (1 failed)"), "{shown}");
    assert!(of("board shop").contains("doing (2)"), "{}", of("board shop"));
    // The rows told what to run on and the cards put back, each is worked under the way it was given.
    let worked = of("worked");
    assert_eq!(line(worked, "things given")[1..], ["1", "1"], "no card was given another way: {worked}");
    assert!(both(worked, "moved doing>review"), "{worked}");
    assert!(of("compare end").contains("everything goes `careful`"), "{}", of("compare end"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_copy_of_the_program_puts_cards_under_a_card_as_the_first_runs_commands_are_written() {
    let (_made, app) = copied("written-parts");
    let copy = Started::told(&app.join(crate::places::PROGRAM), &["--walls", "off"]).await;
    copy.register().await;
    copy.run(&["project", "create", "Shop"]).await;

    let commands = commands(&text_of("docs/first-run.md"), "## 10. Cards that are part of another");
    assert_eq!(commands.len(), 6, "{commands:?}");
    let mut said = Vec::new();
    for command in &commands {
        let args: Vec<&str> = command.iter().map(String::as_str).collect();
        said.push((args[..2].join(" "), copy.run(&args).await));
    }
    // The first is of kind Feature, given by the kind's name, and the
    // three after it are its parts, none done yet, the last waiting on the
    // other two.
    let shown = copy.run(&["record", "show", "shop-1"]).await;
    assert!(shown.contains("kind: shop-kinds-1"), "{shown}");
    let parts = &said.iter().find(|(name, _)| name == "board parts").unwrap().1;
    assert!(parts.starts_with("part of nothing\n0 of 3 done"), "{parts}");
    for (card, title) in [("shop-2", "The till"), ("shop-3", "The shelves"), ("shop-4", "The opening day")] {
        assert!(parts.contains(&format!("{card}  backlog  {title}")), "{parts}");
    }
    let last = copy.run(&["record", "show", "shop-4"]).await;
    assert!(last.contains("after: shop-2, shop-3") && last.contains("part_of: shop-1"), "{last}");
    let kinds = &said.iter().find(|(name, _)| name == "board kinds").unwrap().1;
    assert!(["Feature", "Task", "Bug", "Issue"].iter().all(|kind| kinds.contains(kind)), "{kinds}");
    // Each says what it is for, and one is added with what it is for.
    assert!(kinds.contains("Bug  red  Something isn't working"), "{kinds}");
    let added =
        copy.run(&["board", "kinds", "add", "shop", "Epic", "--description", "A large body of work"]).await;
    assert!(added.contains("Epic  A large body of work"), "{added}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_agent_asked_on_a_card_to_plan_it_adds_cards_that_are_part_of_it_and_wait_on_one_another() {
    let (made, app) = copied("written-planned");
    // An architect that does as the words it is asked on a card in say:
    // asked to plan the card into cards, it adds two that are part of it,
    // the second waiting on the first, with the factory's own command and
    // as itself.
    let architect = made.0.join("architect.sh");
    let does = format!(
        "#!/bin/sh\nasked=$(cat)\ncase \"$asked\" in\n  *'plan this into cards'*)\n    \
         card=$(printf '%s\\n' \"$asked\" | sed -n 's/.*asked on the card \\([a-z]*-[0-9]*\\) .*/\\1/p' | head -n 1)\n    \
         first=$(\"$FACTORY_CLI\" board add \"{project}\" 'The model' --field part_of=$card --json | sed -n 's/.*\"id\": *\"\\([^\"]*\\)\".*/\\1/p' | head -n 1)\n    \
         \"$FACTORY_CLI\" board add \"{project}\" 'The page' --field part_of=$card --field after=$first >/dev/null\n    \
         echo 'I have added two cards that are part of this one.';;\n  \
         *) echo 'There is nothing here for me.';;\nesac\n",
        project = format_args!("${}", brand::env_var("PROJECT")),
    );
    std::fs::write(&architect, does).unwrap();
    std::fs::set_permissions(&architect, std::fs::Permissions::from_mode(0o755)).unwrap();
    let runs = format!("architect={}", architect.display());
    let agents = ["--adapter", "architect", "--command", runs.as_str(), "--walls", "off"];
    let copy = Started::told(&app.join(crate::places::PROGRAM), &agents).await;
    copy.register().await;
    copy.run(&["project", "create", "Shop"]).await;
    copy.run(&["board", "add", "shop", "A cart", "--field", "kind=Feature"]).await;
    copy.run(&["record", "comment", "shop-1", "@shop-architect-1", "plan", "this", "into", "cards"]).await;
    let parts = soon("the architect's cards to be part of the cart", async {
        loop {
            let parts = copy.run(&["board", "parts", "shop-1"]).await;
            if parts.contains("0 of 2 done") {
                return parts;
            }
            tokio::task::yield_now().await;
        }
    })
    .await;
    assert!(
        parts.contains("shop-2  backlog  The model") && parts.contains("shop-3  backlog  The page"),
        "{parts}"
    );
    let page = copy.run(&["record", "show", "shop-3"]).await;
    assert!(page.contains("after: shop-2"), "{page}");
    let history = copy.run(&["board", "history", "shop-2"]).await;
    assert!(history.contains("shop-architect-1 added it"), "{history}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_copy_of_the_program_puts_cards_in_a_release_as_the_first_runs_commands_are_written() {
    let (_made, app) = copied("written-releases");
    let copy = Started::told(&app.join(crate::places::PROGRAM), &["--walls", "off"]).await;
    copy.register().await;
    copy.run(&["project", "create", "Shop"]).await;
    // The cards of the step before it, which go out in the release.
    for title in ["Open the shop", "The till", "The shelves"] {
        copy.run(&["board", "add", "shop", title, "--body", "For the opening day."]).await;
    }
    // A board starts with no release.
    assert!(!copy.run(&["record", "list", "shop", "releases"]).await.contains("0.3.0"));

    let commands = commands(&text_of("docs/first-run.md"), "## 11. Releases");
    assert_eq!(commands.len(), 6, "{commands:?}");
    let mut said = Vec::new();
    for command in &commands {
        let args: Vec<&str> = command.iter().map(String::as_str).collect();
        said.push((args[..2].join(" "), copy.run(&args).await));
    }
    let listed = &said.iter().find(|(name, _)| name == "record list").unwrap().1;
    assert!(listed.contains("0.3.0"), "{listed}");
    // Each card goes out in the release, given by its name; the release went out on its day, as its tag.
    for card in ["shop-2", "shop-3"] {
        let shown = copy.run(&["record", "show", card]).await;
        assert!(shown.contains("release: shop-releases-1"), "{shown}");
    }
    let release = copy.run(&["record", "show", "shop-releases-1"]).await;
    for line in ["state: released", "released: 2026-12-19", "tag: v0.3.0", "target: 2026-12-20"] {
        assert!(release.contains(line), "{release}");
    }
}
