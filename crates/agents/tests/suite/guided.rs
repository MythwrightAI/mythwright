//! What a project keeps for whoever works in it, told as text to an agent held
//! to `read` or `edit` (`agents::guides`): each guide its package names, from
//! the top of the place it works in down, with what those bring in, and never
//! anything from outside the project.
//!
//! The program and its package are stand-ins (`goesby.rs`).
#![cfg(unix)]

use std::os::unix::fs::symlink;
use std::path::Path;

use crate::goesby::{does_in, may, on_that_program};
use crate::onlyread::read;
use crate::walls::{Walled, stand_in};

async fn guided() -> Walled {
    on_that_program(stand_in().0).await
}

fn write(top: &Path, files: &[(&str, &str)]) {
    for (name, says) in files {
        let at = top.join(name);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, says).unwrap();
    }
}

/// What `builder` is told ahead of a turn in `folder` of its project, which
/// starts whatever is there.
async fn told(walled: &Walled, folder: &str) -> String {
    let turn = does_in(walled, folder, "echo done").await;
    assert_eq!((turn.status.as_str(), turn.reply.as_str()), ("done", "done"), "{:?}", turn.error);
    read(&walled.here.join("system"))
}

/// Holds that each of `parts` is in `text`, one after another.
fn in_order(text: &str, parts: &[&str]) {
    let mut rest = text;
    for part in parts {
        let at = rest.find(part).unwrap_or_else(|| panic!("`{part}`, after the ones before it, in:\n{text}"));
        rest = &rest[at + part.len()..];
    }
}

/// The sentence that names what was left out.
fn left(text: &str) -> &str {
    text.lines().find(|line| line.contains("was left out and not told to you")).unwrap_or_default()
}

#[tokio::test]
async fn a_held_agent_is_told_its_projects_guides_after_its_brief_and_what_they_bring_in() {
    let walled = guided().await;
    let project = walled.project();
    write(
        &project,
        &[
            ("GUIDE.md", "The guide.\n\n@AGENTS.md\n"),
            ("AGENTS.md", "What every agent is told. See `@not/this.md`.\n"),
            (".standin/GUIDE.md", "The other guide, with @../docs/how.md.\n"),
            ("docs/how.md", "How it is done.\n```\n@../in/code.md\n```\n"),
            ("in/code.md", "never told"),
            ("not/this.md", "never told"),
        ],
    );
    for mode in ["edit", "read"] {
        may(&walled, mode).await;
        let text = told(&walled, "").await;
        in_order(
            &text,
            &[
                "You act on the factory with the",
                "`GUIDE.md`",
                "The guide.",
                "`AGENTS.md`",
                "What every agent is told.",
                "`.standin/GUIDE.md`",
                "The other guide",
                "`docs/how.md`",
                "How it is done.",
            ],
        );
        assert!(!text.contains("never told") && left(&text).is_empty(), "{text}");
    }
    // One on `full` has its program read them itself.
    may(&walled, "full").await;
    assert!(!told(&walled, "").await.contains("What every agent is told."));
}

#[tokio::test]
async fn in_a_cards_place_the_guides_are_that_places_from_its_top_down_to_the_folder_worked_in() {
    let walled = guided().await;
    let project = walled.project();
    write(
        &project,
        &[
            ("GUIDE.md", "the project's own copy"),
            (".lanes/shop-1/GUIDE.md", "The top of the lane."),
            (".lanes/shop-1/web/GUIDE.md", "The folder on the way: @AGENTS.md"),
            (".lanes/shop-1/web/AGENTS.md", "And what it brings in."),
            (".lanes/shop-1/web/shop/GUIDE.md", "The folder worked in."),
            (".lanes/shop-1/web/shop/below/GUIDE.md", "a folder below"),
            (".lanes/shop-2/GUIDE.md", "another card's"),
        ],
    );
    let text = told(&walled, ".lanes/shop-1/web/shop").await;
    in_order(
        &text,
        &[
            "`GUIDE.md`",
            "The top of the lane.",
            "`web/GUIDE.md`",
            "The folder on the way",
            "`web/AGENTS.md`",
            "And what it brings in.",
            "`web/shop/GUIDE.md`",
            "The folder worked in.",
        ],
    );
    for not in ["the project's own copy", "a folder below", "another card's"] {
        assert!(!text.contains(not), "`{not}` in:\n{text}");
    }
}

#[tokio::test]
async fn nothing_from_outside_the_project_is_told_and_what_was_left_out_is_named() {
    const SECRET: &str = "what is in the person's own file";
    let walled = guided().await;
    let project = walled.project();
    let outside = walled.home.join("notes.md");
    std::fs::write(&outside, SECRET).unwrap();
    let up = "../".repeat(30);
    let whole = outside.display().to_string();
    let climbs = format!("{up}{}", whole.trim_start_matches('/'));
    write(
        &project,
        &[
            (
                "GUIDE.md",
                &format!("The guide. @~/notes.md\n@{whole}\n@{climbs}\n@linked.md\n@in/a.md @kept/x.md"),
            ),
            ("in/a.md", "One. @b.md"),
            ("in/b.md", "Two. @a.md and @../in/a.md, and somebody is @mentioned."),
        ],
    );
    symlink(&outside, project.join("linked.md")).unwrap();
    symlink(&walled.home, project.join("kept")).unwrap();
    let text = told(&walled, "").await;
    assert!(!text.contains(SECRET), "{text}");
    in_order(&text, &["The guide.", "One.", "Two."]);
    assert_eq!(text.matches("One. @b.md").count(), 1, "each file once: {text}");
    let left = left(&text);
    for named in ["`~/notes.md` (outside the project)", "`linked.md` (a link", "`kept/x.md` (a link"] {
        assert!(left.contains(named), "`{named}` in: {left}");
    }
    assert_eq!(left.matches("(outside the project)").count(), 3, "{left}");
    assert!(!left.contains("mentioned") && !left.contains("in/a.md"), "{left}");

    // The guide itself a link, and one of the folders on the way to it.
    std::fs::remove_file(project.join("GUIDE.md")).unwrap();
    symlink(&outside, project.join("GUIDE.md")).unwrap();
    std::fs::rename(walled.home.join("notes.md"), walled.home.join("GUIDE.md")).unwrap();
    symlink(&walled.home, project.join(".standin")).unwrap();
    let text = told(&walled, "").await;
    assert!(!text.contains(SECRET), "{text}");
    assert!(text.contains("You act on the factory with the"), "{text}");
    assert!(text.contains("`GUIDE.md` (a link") && text.contains("`.standin/GUIDE.md` (a link"), "{text}");
}

#[tokio::test]
async fn a_pipe_and_a_guide_past_the_bound_are_left_out_and_the_turn_starts_with_its_whole_brief() {
    let walled = guided().await;
    let project = walled.project();
    let long = "A line of a guide that is far too long.\n".repeat(3000);
    write(&project, &[("GUIDE.md", &long), (".standin/GUIDE.md", "A short one. @pipe @../long.md")]);
    write(&project, &[("long.md", &long)]);
    let pipe = project.join(".standin/pipe");
    assert!(std::process::Command::new("mkfifo").arg(&pipe).status().unwrap().success());
    let text = told(&walled, "").await;
    assert!(text.len() < 100 * 1024, "{}", text.len());
    in_order(&text, &["You act on the factory with the", "A short one."]);
    assert!(!text.contains("far too long"));
    let left = left(&text);
    for named in ["`GUIDE.md` (too long", "`.standin/pipe` (not a plain file)", "`long.md` (too long"] {
        assert!(left.contains(named), "`{named}` in: {left}");
    }
    // Many that fit one by one, and not together.
    let some = "A line of a guide.\n".repeat(1500);
    let names: Vec<String> = (1..=6).map(|nth| format!("part-{nth}.md")).collect();
    for name in &names {
        write(&project, &[(name, &some)]);
    }
    let brings: Vec<String> = names.iter().map(|name| format!("@{name}")).collect();
    write(&project, &[("GUIDE.md", &brings.join("\n"))]);
    let text = told(&walled, "").await;
    assert!(text.len() < 100 * 1024 && text.contains("You act on the factory with the"), "{}", text.len());
    assert!(text.contains("`part-1.md`") && self::left(&text).contains("`part-6.md` (too long"), "{}", left);
}

#[tokio::test]
async fn a_guide_brings_in_another_four_deep_and_no_deeper() {
    let walled = guided().await;
    let project = walled.project();
    let deep: Vec<(String, String)> =
        (1..=5).map(|nth| (format!("deep-{nth}.md"), format!("Depth {nth}. @deep-{}.md", nth + 1))).collect();
    let deep: Vec<(&str, &str)> = deep.iter().map(|(name, says)| (name.as_str(), says.as_str())).collect();
    write(&project, &[("GUIDE.md", "@deep-1.md")]);
    write(&project, &deep);
    let text = told(&walled, "").await;
    in_order(&text, &["Depth 1.", "Depth 2.", "Depth 3.", "Depth 4."]);
    assert!(!text.contains("Depth 5."), "{text}");
    assert!(left(&text).contains("`deep-5.md` (brought in by too many files"), "{}", left(&text));
}
