//! A filter of the person's that was to change a file of a card, and failed:
//! the card's work is not kept with that file as it is, at the first try or a
//! later one, and what is said names both and the three ways on. With git behind
//! a wall of its own, and with the look alone. The filters here are the tests'
//! own, set in the tests' own repositories. What another git took in is
//! `wentthrough`'s.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::Rig;
use crate::exact::{commit, shop, worked};
use crate::gitted::git;
use crate::linked::tried;
use crate::through::ways_to_hold;

/// What takes a secret out of a file, as a person would have it.
pub(crate) const TAKES_OUT: &str = "sed s/hunter2/gone/";

/// Fails, having read all it was handed, and says nothing.
pub(crate) const FAILS: &str = "cat > /dev/null; exit 1";

/// What the worker of these cards is kept by: as the fleet asks for it, which
/// goes back to the agent with whatever is answered as `unkept`.
pub(crate) fn keep() -> Value {
    json!({ "item": "shop-1", "dir": ".lanes/shop-1", "by": "worker", "unkept_ok": true })
}

/// A card at work in a shop with the filter `name`, which is for every `.env`.
pub(crate) async fn begun(rig: &Rig, name: &str) -> (PathBuf, PathBuf) {
    let dir = shop(rig).await;
    commit(&dir, ".gitattributes", &format!("*.env filter={name}\n"), "What is filtered");
    let (at, _) = worked(rig, &dir, "shop-1").await;
    (dir, at)
}

pub(crate) fn set(dir: &Path, name: &str, what: &str, value: &str) {
    git(dir, &["config", &format!("filter.{name}.{what}"), value]);
}

/// The work at `at` is not kept, however often that is asked, and nothing of
/// it is put forward: why, as the last try said it.
pub(crate) async fn stopped(rig: &Rig, at: &Path, file: &str, filter: &str) -> String {
    let (tip, forward) = (git(at, &["rev-parse", "HEAD"]), git(at, &["ls-files", "--stage"]));
    let mut last = String::new();
    for nth in ["first", "second", "third"] {
        let step = tried(rig, "place.keep", keep(), async |_| {}).await;
        // An error, and not `unkept`: that is given to the agent again to put right.
        last = step.error.unwrap_or_else(|| panic!("the {nth} try: {}", step.output));
        let ways = [
            "Nothing was committed",
            "There are three ways on",
            "Mend the filter",
            "take it out of `.gitattributes`",
            "`git config filter.",
        ];
        let named = [format!("`{file}`"), format!("`{filter}`"), format!("filter.{filter}.required false`")];
        assert!(
            ways.iter().all(|way| last.contains(way)) && named.iter().all(|name| last.contains(name)),
            "{last}"
        );
        assert_eq!(git(at, &["rev-parse", "HEAD"]), tip, "the {nth} try committed");
        assert_eq!(git(at, &["ls-files", "--stage"]), forward, "the {nth} try put something forward");
    }
    last
}

pub(crate) async fn kept(rig: &Rig) {
    let step = tried(rig, "place.keep", keep(), async |_| {}).await;
    let output = json!(step.output);
    assert_eq!((step.error, &output["committed"], &output["unkept"]), (None, &json!(true), &json!("")));
}

#[tokio::test]
async fn a_file_its_filter_fails_for_is_kept_at_no_try_and_is_kept_changed_once_the_filter_is_mended() {
    for walls in ways_to_hold() {
        let rig = Rig::holding(walls).await;
        let (dir, at) = begun(&rig, "secrets").await;
        // One that was kept changed before is changed again, and one is new; and there is other work beside them.
        set(&dir, "secrets", "clean", TAKES_OUT);
        std::fs::write(at.join("old.env"), "password=hunter2\n").unwrap();
        kept(&rig).await;
        set(&dir, "secrets", "clean", FAILS);
        std::fs::write(at.join("old.env"), "password=hunter2, still\n").unwrap();
        std::fs::write(at.join("notes.md"), "beside them\n").unwrap();
        let why = stopped(&rig, &at, "old.env", "secrets").await;
        // The filter said nothing, and nor did a wall.
        assert!(why.contains("clean filter 'secrets' failed") && !why.contains("may write only"), "{why}");

        set(&dir, "secrets", "clean", TAKES_OUT);
        std::fs::write(at.join("new.env"), "key=hunter2\n").unwrap();
        kept(&rig).await;
        assert_eq!(git(&at, &["show", "HEAD:old.env"]), "password=gone, still");
        assert_eq!(git(&at, &["show", "HEAD:new.env"]), "key=gone");
        assert_eq!(git(&at, &["show", "HEAD:notes.md"]), "beside them");
        // No commit has what was to be taken out.
        assert_eq!(git(&at, &["log", "--all", "--format=%s", "-S", "hunter2"]), "");
    }
}

#[tokio::test]
async fn with_its_line_taken_out_of_the_attributes_the_file_is_kept_as_it_is() {
    for walls in ways_to_hold() {
        let rig = Rig::holding(walls).await;
        let (dir, at) = begun(&rig, "secrets").await;
        set(&dir, "secrets", "clean", FAILS);
        std::fs::write(at.join("one.env"), "as it is\n").unwrap();
        stopped(&rig, &at, "one.env", "secrets").await;
        std::fs::write(at.join(".gitattributes"), "").unwrap();
        kept(&rig).await;
        assert_eq!(git(&at, &["show", "HEAD:one.env"]), "as it is");
    }
}

/// What the person's settings say of whether one is required holds.
#[tokio::test]
async fn one_the_settings_say_may_fail_is_gone_on_without_and_one_they_say_may_not_stops_as_before() {
    for walls in ways_to_hold() {
        let rig = Rig::holding(walls).await;
        let (dir, at) = begun(&rig, "secrets").await;
        set(&dir, "secrets", "clean", FAILS);
        set(&dir, "secrets", "required", "true");
        std::fs::write(at.join("one.env"), "as it is\n").unwrap();
        stopped(&rig, &at, "one.env", "secrets").await;
        set(&dir, "secrets", "required", "false");
        kept(&rig).await;
        assert_eq!(git(&at, &["show", "HEAD:one.env"]), "as it is");
    }
}

#[tokio::test]
async fn one_with_any_name_a_filter_may_have_stops_it_too() {
    for name in ["My.Secrets", "a=b", "a=b.required=false"] {
        let rig = Rig::new().await;
        let (dir, at) = begun(&rig, name).await;
        // Of another by nearly that name the settings say that it may fail.
        set(&dir, &name.to_uppercase(), "clean", FAILS);
        set(&dir, &name.to_uppercase(), "required", "false");
        set(&dir, name, "clean", FAILS);
        std::fs::write(at.join("one.env"), "hunter2\n").unwrap();
        stopped(&rig, &at, "one.env", name).await;
        set(&dir, name, "clean", TAKES_OUT);
        kept(&rig).await;
        assert_eq!(git(&at, &["show", "HEAD:one.env"]), "gone");
    }
}

/// A filter that git starts once for all the files, and talks to: it says
/// that it cleans, and then of the first file that it could not.
const COULD_NOT: &str = r#"#!/bin/sh
printf '0016git-filter-server\n000eversion=2\n0000'
printf '0015capability=clean\n0000'
printf '0011status=error\n0000'
cat > /dev/null
"#;

#[tokio::test]
async fn one_that_goes_on_as_a_process_stops_it_too_whether_it_says_that_it_failed_or_ends() {
    for walls in ways_to_hold() {
        for name in ["secrets", "a=b"] {
            let rig = Rig::holding(walls.clone()).await;
            let (dir, at) = begun(&rig, name).await;
            let process = rig.dir.join("process");
            crate::program(&process, COULD_NOT);
            set(&dir, name, "process", process.to_str().unwrap());
            std::fs::write(at.join("one.env"), "as it is\n").unwrap();
            stopped(&rig, &at, "one.env", name).await;
            // Of one that is gone before it said a word git says neither its name nor the file, and stops by itself.
            set(&dir, name, "process", "exit 1");
            let step = tried(&rig, "place.keep", keep(), async |_| {}).await;
            assert!(step.error.is_some(), "{}", step.output);
            assert_eq!(git(&at, &["ls-files", "one.env"]), "");
        }
    }
}

#[tokio::test]
async fn one_that_changes_only_what_goes_out_goes_as_before() {
    for walls in ways_to_hold() {
        let rig = Rig::holding(walls).await;
        let (dir, at) = begun(&rig, "secrets").await;
        set(&dir, "secrets", "smudge", "cat");
        // Nothing is set for the way in, and then nothing in so many words.
        for (nth, said) in [false, true].into_iter().enumerate() {
            if said {
                set(&dir, "secrets", "clean", "");
            }
            std::fs::write(at.join("one.env"), format!("as it is {nth}\n")).unwrap();
            kept(&rig).await;
            assert_eq!(git(&at, &["show", "HEAD:one.env"]), format!("as it is {nth}"));
        }
    }
}

/// A submodule the project has, in whose place a card put a file: that one is
/// not put forward with the rest, and its filter is asked all the same.
#[tokio::test]
async fn a_file_in_the_place_of_a_submodule_is_held_to_its_filter_too() {
    let rig = Rig::new().await;
    let dir = shop(&rig).await;
    let parts = dir.join("parts.env");
    std::fs::create_dir_all(&parts).unwrap();
    git(&parts, &["init", "--quiet", "-b", "main"]);
    commit(&parts, "cog.md", "a cog\n", "A cog");
    std::fs::write(dir.join(".gitattributes"), "*.env filter=secrets\n").unwrap();
    git(&dir, &["-c", "advice.addEmbeddedRepo=false", "add", "-A"]);
    git(&dir, &["commit", "--quiet", "-m", "Parts"]);
    let (at, _) = worked(&rig, &dir, "shop-1").await;
    std::fs::remove_dir(at.join("parts.env")).unwrap();
    std::fs::write(at.join("parts.env"), "password=hunter2\n").unwrap();
    set(&dir, "secrets", "clean", FAILS);
    stopped(&rig, &at, "parts.env", "secrets").await;
    set(&dir, "secrets", "clean", TAKES_OUT);
    kept(&rig).await;
    assert_eq!(git(&at, &["show", "HEAD:parts.env"]), "password=gone");
}
