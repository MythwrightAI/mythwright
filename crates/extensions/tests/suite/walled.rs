//! What a package says its program is shown behind a wall of what the
//! person keeps, and which of that it may change. And what is said of a
//! failed turn whose program ran behind one: that the wall may be why, only
//! where what the program said leaves that open.

use std::path::Path;

use extensions::walled::{hint, may_be_the_walls};
use extensions::{Extension, MANIFEST};

use crate::manifests::packages;

/// A package whose `agent.wall` says `wall`.
fn said(wall: &str) -> Result<Extension, String> {
    let manifest = format!(
        "extension: sample\ntitle: Sample\ndescription: Not a real agent.\nagent:\n  program: sample\n  \
         input: ${{ turn.prompt }}\n  output:\n    - reply: ${{ event.text }}\n  wall:\n{wall}"
    );
    Extension::load(&manifest).map_err(|problems| problems.join("; "))
}

#[test]
fn what_is_only_read_is_said_apart_from_the_sign_in_and_held_to_what_the_program_keeps() {
    let told = said(
        "    keeps: [\".sample\", \".config/sample\"]\n    signin: [\".sample/auth\"]\n    \
         reads: [\".sample/settings\", \".config/sample/deep/hooks\", \".config/sample\"]\n",
    )
    .unwrap();
    assert_eq!(told.wall.signin, [".sample/auth"]);
    assert_eq!(told.wall.reads, [".sample/settings", ".config/sample/deep/hooks", ".config/sample"]);
    // From a folder the program is pointed at in place of its usual one.
    let within: Vec<&Path> = told.wall.reads_within().collect();
    assert_eq!(within, [Path::new("settings"), Path::new("deep/hooks")]);
    assert_eq!(told.wall.signin_within().collect::<Vec<_>>(), [Path::new("auth")]);
    assert_eq!(told.wall.folder(), Some(Path::new(".sample")));
    // The usual one is the one its sign-in is in, and is none where that is
    // the whole of it, or nothing is said to be.
    for (signin, folder) in [
        ("\".sample.json\", \".config/sample/auth\"", Some(".config/sample")),
        ("\".sample\"", None),
        ("\".sample/auth\", \".sample\"", None),
        ("", None),
    ] {
        let keeps = "keeps: [\".sample.json\", \".sample\", \".config/sample\"]";
        let told = said(&format!("    {keeps}\n    signin: [{signin}]\n")).unwrap();
        assert_eq!(told.wall.folder(), folder.map(Path::new), "{signin}");
    }
    // Whoever looks at a package is shown it, and so at what an update changes.
    assert_eq!(told.reach()["wall"]["reads"], serde_json::json!(told.wall.reads));
    assert!(said("    keeps: [\".sample\"]\n").unwrap().wall.reads.is_empty(), "one that says none has none");

    let keeps = "    keeps: [\".sample\"]\n    signin: [\".sample/auth\"]\n";
    for (reads, why) in [
        ("[\".elsewhere/settings\"]", "`.elsewhere/settings` is not one of `keeps`, nor within one"),
        ("[\".sample-two\"]", "`.sample-two` is not one of `keeps`, nor within one"),
        ("[\"/etc/passwd\"]", "`/etc/passwd` is not a folder or file written from the home"),
        ("[\".sample/../.ssh\"]", "`.sample/../.ssh` is not a folder or file written from the home"),
        (".sample/settings", "must be a list"),
        ("[\".sample/auth\"]", "`.sample/auth` is under `signin` too"),
    ] {
        let refused = said(&format!("{keeps}    reads: {reads}\n")).err().expect(reads);
        assert!(refused.contains("agent.wall.reads") && refused.contains(why), "{reads}: {refused}");
    }
    // Nor in a sign-in that is a folder, which is shown whole.
    for reads in [".sample/auth/settings", ".sample/auth/deep/settings"] {
        let refused = said(&format!("{keeps}    reads: [\"{reads}\"]\n")).err().expect(reads);
        let why = format!("`{reads}` is in `.sample/auth`, which is under `signin` and is shown whole");
        assert!(refused.contains("agent.wall.reads") && refused.contains(&why), "{refused}");
    }
    assert!(
        said(&format!("{keeps}    reads: [\".sample/auth-settings\"]\n")).is_ok(),
        "one called alike is not"
    );
    // With no sign-in said the folder is shown whole, where nothing can be
    // held to being read: it is asked for.
    let refused = said("    keeps: [\".sample\"]\n    reads: [\".sample/settings\"]\n").err().unwrap();
    assert!(
        refused.contains("agent.wall.reads") && refused.contains("needs `signin` beside it"),
        "{refused}"
    );
    // Nor is what the factory writes for each turn something it only reads.
    let refused =
        said(&format!("{keeps}    reads: [\".sample/own\"]\n    instructions: \".sample/own/told.md\"\n"));
    let refused = refused.err().unwrap();
    assert!(refused.contains("agent.wall.instructions") && refused.contains("(`reads`)"), "{refused}");
}

/// What each package here has shown to be changed as its sign-in, and what
/// only to be read, is listed beside it (`examples/shown.json`), so that a
/// new package is looked at. Before a line is added or moved, look at the
/// file: a sign-in is what the program writes to renew it, and never its
/// settings. Those can name commands to run, and the person's own starts of
/// the program go by them with no wall. A package that says no sign-in has
/// all it keeps shown to be changed, and its list says why.
#[test]
fn no_package_here_has_its_programs_settings_shown_to_be_changed_as_its_sign_in() {
    let mut held = 0;
    for dir in packages() {
        let source = std::fs::read_to_string(dir.join(MANIFEST)).unwrap();
        let package = Extension::load_package(&source, &extensions::extension::beside(&dir)).unwrap();
        if !package.agent {
            continue;
        }
        let name = &package.name;
        let listed = std::fs::read_to_string(dir.join("examples/shown.json")).unwrap_or_else(|_| {
            panic!("{name} has no `examples/shown.json`: look at each file it shows, and list it there")
        });
        let listed: serde_json::Value = serde_json::from_str(&listed).unwrap();
        assert_eq!(serde_json::json!(package.wall.signin), listed["signin"], "what {name} may change");
        assert_eq!(serde_json::json!(package.wall.reads), listed["reads"], "what {name} may only read");
        // And what is always empty for one held to its commands, a folder with a slash after it.
        let empties = package.wall.empties.iter();
        let empties: Vec<String> =
            empties.map(|one| format!("{}{}", one.path, if one.folder { "/" } else { "" })).collect();
        let listed_empties = listed.get("empties").cloned().unwrap_or(serde_json::json!([]));
        assert_eq!(serde_json::json!(empties), listed_empties, "what is always empty for {name}");
        for shown in &package.wall.signin {
            let file = shown.rsplit('/').next().unwrap();
            assert!(
                !["settings", "config", "hooks", "mcp"].iter().any(|word| file.contains(word)),
                "{name} has `{shown}` shown to be changed, which by its name is settings: say it under `reads`"
            );
        }
        held += 1;
    }
    assert!(held > 0, "there are packages to hold to their lists");
}

#[test]
fn a_wall_may_be_why_a_program_failed_unless_it_said_a_reason_no_wall_is() {
    for (said, may) in [
        ("cannot find my settings", true),
        ("open /home/ada/.cache/thing: permission denied", true),
        ("`agent` ended (exit status: 3) without a result", true),
        ("You have hit your spend limit. It resets at 5pm.", false),
        ("Rate limit reached for requests", false),
        ("You exceeded your current quota, please check your plan and billing details.", false),
        ("Credit balance is too low", false),
        ("Not logged in · Please run /login", false),
        ("Invalid API key · Fix external API key", false),
        ("401 Unauthorized: authentication failed", false),
        ("Please sign in again.", false),
    ] {
        assert_eq!(may_be_the_walls(said), may, "{said}");
    }
}

#[test]
fn the_wall_is_named_beside_a_failure_only_where_it_may_be_why_and_the_program_ended_by_itself() {
    let named = |said: &str, walled: bool, code: Option<i32>| {
        hint(said.to_string(), walled, code).contains("help wall")
    };
    assert!(named("cannot find my settings", true, Some(3)));
    assert!(!named("You have hit your spend limit.", true, Some(1)), "a reason no wall is, said alone");
    assert!(!named("cannot find my settings", false, Some(3)), "no wall");
    assert!(!named("cannot find my settings", true, None), "stopped, not ended by itself");
    assert_eq!(hint("Please sign in again.".into(), true, Some(1)), "Please sign in again.");
}
