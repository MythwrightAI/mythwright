//! A file of a card that its filter should have changed and did not, though the
//! daemon's own git never met it: an agent's git put it forward or committed it
//! without the filter, which was not to be reached behind the agent's wall; or
//! nobody set up here the filter `.gitattributes` names. It goes into no commit
//! of the factory's as it is, and what is in one already waits for a person. A
//! file that is as its filter makes it, or that the settings say may go
//! without, stops nothing. The filters are the tests' own, set in the tests'
//! own repositories.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime};

use serde_json::{Value, json};

use crate::Rig;
use crate::exact::{ask, commit, shop, worked};
use crate::filtered::{FAILS, TAKES_OUT, begun, keep, kept, set, stopped};
use crate::gitted::git;
use crate::linked::tried;
use crate::through::ways_to_hold;

const SECRET: &str = "password=hunter2\n";

/// Writes `file` of `at` as it would have been a while ago: git looks into one
/// written in the same moment as its list of files, whatever it knows of it.
/// No two are of the same moment, by which it tells that one was written again.
fn write(at: &Path, file: &str, text: &str) {
    static WRITTEN: AtomicU64 = AtomicU64::new(60);
    std::fs::create_dir_all(at.join(file).parent().unwrap()).unwrap();
    std::fs::write(at.join(file), text).unwrap();
    let ago = SystemTime::now() - Duration::from_secs(2 * WRITTEN.fetch_add(1, Ordering::Relaxed));
    std::fs::File::options().write(true).open(at.join(file)).unwrap().set_modified(ago).unwrap();
}

/// `file` put forward at `at` by an agent's git, for which the filter fails:
/// it goes on without. Then the filter is set to `clean`, as the daemon has it.
fn put_as_it_is(dir: &Path, at: &Path, file: &str, clean: &str) {
    set(dir, "secrets", "clean", FAILS);
    write(at, file, SECRET);
    git(at, &["add", "--", file]);
    assert_eq!(git(at, &["show", &format!(":{file}")]), SECRET.trim());
    set(dir, "secrets", "clean", clean);
}

/// Of the files put forward at `at`, what git has of `file`.
fn id_of(at: &Path, file: &str) -> String {
    git(at, &["rev-parse", &format!(":{file}")])
}

/// No commit there is has a secret in it.
fn in_no_commit(at: &Path) {
    assert_eq!(git(at, &["log", "--all", "--format=%s", "-S", "hunter2"]), "");
}

/// The work is not kept at any try, and no try commits anything: why, which has
/// each of `says` in it.
async fn waits(rig: &Rig, at: &Path, says: &[&str]) -> String {
    let tip = git(at, &["rev-parse", "HEAD"]);
    let mut last = String::new();
    for nth in ["first", "second", "third"] {
        let step = tried(rig, "place.keep", keep(), async |_| {}).await;
        // An error, and not `unkept`: that is given to the agent again to put right.
        last = step.error.unwrap_or_else(|| panic!("the {nth} try: {}", step.output));
        assert!(says.iter().all(|says| last.contains(says)), "the {nth} try: {last}");
        assert_eq!(git(at, &["rev-parse", "HEAD"]), tip, "the {nth} try committed");
    }
    last
}

/// What is said of a name nobody set up.
const UNSET: &[&str] = &[
    "the filter `secrets`",
    "have no command for it",
    "Set the filter up here",
    "take it out of `.gitattributes`",
    "`git config filter.secrets.required false`",
];

/// The work is kept with nothing left to commit: whoever worked it did.
async fn as_committed(rig: &Rig, at: &Path) {
    let tip = git(at, &["rev-parse", "HEAD"]);
    let step = tried(rig, "place.keep", keep(), async |_| {}).await;
    let output = json!(step.output);
    assert_eq!((step.error, &output["committed"], &output["unkept"]), (None, &json!(false), &json!("")));
    assert_eq!(git(at, &["rev-parse", "HEAD"]), tip);
}

#[tokio::test]
async fn a_file_an_agents_git_put_forward_as_it_is_is_kept_as_its_filter_makes_it() {
    for walls in ways_to_hold() {
        let rig = Rig::holding(walls).await;
        let (dir, at) = begun(&rig, "secrets").await;
        for file in ["one.env", "in a folder/:two.env"] {
            put_as_it_is(&dir, &at, file, TAKES_OUT);
        }
        write(&at, "notes.md", "beside them\n");
        kept(&rig).await;
        for file in ["one.env", "in a folder/:two.env"] {
            assert_eq!(git(&at, &["show", &format!("HEAD:{file}")]), "password=gone");
        }
        assert_eq!(git(&at, &["show", "HEAD:notes.md"]), "beside them");
        in_no_commit(&at);
        // And with nothing else to commit than what that comes to, which is what there was.
        put_as_it_is(&dir, &at, "one.env", TAKES_OUT);
        as_committed(&rig, &at).await;
        assert_eq!(git(&at, &["diff", "--cached", "--name-only"]), "");
        in_no_commit(&at);
    }
}

#[tokio::test]
async fn one_whose_filter_fails_for_the_factory_too_is_kept_at_no_try_and_changed_once_that_is_mended() {
    for walls in ways_to_hold() {
        let rig = Rig::holding(walls).await;
        let (dir, at) = begun(&rig, "secrets").await;
        put_as_it_is(&dir, &at, "one.env", FAILS);
        let why = stopped(&rig, &at, "one.env", "secrets").await;
        assert!(why.contains("clean filter 'secrets' failed"), "{why}");
        set(&dir, "secrets", "clean", TAKES_OUT);
        kept(&rig).await;
        assert_eq!(git(&at, &["show", "HEAD:one.env"]), "password=gone");
        in_no_commit(&at);
    }
}

#[tokio::test]
async fn one_the_agent_committed_as_it_is_waits_until_that_commit_was_written_again() {
    for walls in ways_to_hold() {
        let rig = Rig::holding(walls).await;
        let (dir, at) = begun(&rig, "secrets").await;
        // One it committed as the filter makes it is no part of this.
        set(&dir, "secrets", "clean", TAKES_OUT);
        write(&at, "right.env", SECRET);
        commit(&at, "right.md", "right\n", "One that went through it");
        as_committed(&rig, &at).await;

        put_as_it_is(&dir, &at, "one.env", TAKES_OUT);
        git(&at, &["commit", "--quiet", "-m", "With a secret"]);
        let short = git(&at, &["rev-parse", "--short", "HEAD"]);
        commit(&at, "after.md", "after\n", "Another after it");
        let named = format!("The commit `{short}` has `one.env` as it is");
        let says = [&named[..], "`secrets`", "history", "`git add --renormalize .`", "begin the branch anew"];
        // Nothing is left to commit, and then something is.
        let why = waits(&rig, &at, &says).await;
        assert!(!why.contains("Nothing was committed") && !why.contains("ways on"), "{why}");
        write(&at, "notes.md", "left\n");
        waits(&rig, &at, &says).await;
        assert_eq!(id_of(&at, "one.env"), git(&at, &["rev-parse", "HEAD:one.env"]), "it is as it was");

        // Written again as that says, by a git the filter does its work for.
        git(&at, &["reset", "--quiet", "--soft", &format!("{short}^")]);
        git(&at, &["add", "--renormalize", "."]);
        git(&at, &["commit", "--quiet", "-m", "With none"]);
        as_committed(&rig, &at).await;
        assert_eq!(git(&at, &["show", "HEAD:one.env"]), "password=gone");
        assert_eq!(git(&at, &["log", "lane/shop-1", "--format=%s", "-S", "hunter2"]), "");
    }
}

/// Git looks again into a file whose time is another than it knows, or that was written in the same moment as its
/// index, and so may put forward by itself what the filter makes of it. The commit still has it as it was.
#[tokio::test]
async fn one_the_agent_committed_as_it_is_waits_too_where_git_has_since_put_it_forward_filtered() {
    for walls in ways_to_hold() {
        // The second comes out as the project has it already: nothing is put forward that the project has not.
        for file in ["one.env", "theirs.env"] {
            let rig = Rig::holding(walls.clone()).await;
            let dir = shop(&rig).await;
            write(&dir, "theirs.env", "password=gone\n");
            commit(&dir, ".gitattributes", "*.env filter=secrets\n", "What is filtered");
            let (at, _) = worked(&rig, &dir, "shop-1").await;
            put_as_it_is(&dir, &at, file, TAKES_OUT);
            git(&at, &["commit", "--quiet", "-m", "With a secret"]);
            let short = git(&at, &["rev-parse", "--short", "HEAD"]);
            write(&at, file, SECRET);
            waits(&rig, &at, &[&format!("The commit `{short}` has `{file}` as it is"), "`secrets`"]).await;
            assert_eq!(git(&at, &["show", &format!(":{file}")]), "password=gone", "git put it forward so");

            git(&at, &["commit", "--quiet", "--amend", "--allow-empty", "-m", "With none"]);
            as_committed(&rig, &at).await;
            assert_eq!(git(&at, &["log", "lane/shop-1", "--format=%s", "-S", "hunter2"]), "", "{file}");
        }
    }
}

/// What the project itself has as it is, from before the filter was named, is not of the card's making.
#[tokio::test]
async fn a_file_the_project_had_as_it_was_is_kept_as_its_filter_makes_it_once_a_card_changes_it() {
    for walls in ways_to_hold() {
        let rig = Rig::holding(walls).await;
        let dir = shop(&rig).await;
        commit(&dir, "one.env", SECRET, "As it was written");
        commit(&dir, ".gitattributes", "*.env filter=secrets\n", "What is filtered");
        set(&dir, "secrets", "clean", TAKES_OUT);
        let (at, _) = worked(&rig, &dir, "shop-1").await;
        write(&at, "one.env", &format!("{SECRET}more\n"));
        kept(&rig).await;
        assert_eq!(git(&at, &["show", "HEAD:one.env"]), "password=gone\nmore");
    }
}

/// As one that encrypts does.
#[tokio::test]
async fn a_filter_that_comes_out_different_each_time_stops_nothing_that_went_through_it() {
    const DIFFERS: &str = "sed s/hunter2/gone/; od -An -N8 -tx1 /dev/urandom";
    for walls in ways_to_hold() {
        let rig = Rig::holding(walls).await;
        let (dir, at) = begun(&rig, "secrets").await;
        set(&dir, "secrets", "clean", DIFFERS);
        for file in ["put.env", "committed.env"] {
            write(&at, file, SECRET);
        }
        git(&at, &["add", "committed.env"]);
        git(&at, &["commit", "--quiet", "-m", "Committed by the agent"]);
        git(&at, &["add", "put.env"]);
        let were = [id_of(&at, "put.env"), id_of(&at, "committed.env")];
        kept(&rig).await;
        as_committed(&rig, &at).await;
        assert_eq!(
            [id_of(&at, "put.env"), id_of(&at, "committed.env")],
            were,
            "each is as it was put forward"
        );
        in_no_commit(&at);

        // One that did not is found all the same.
        put_as_it_is(&dir, &at, "three.env", DIFFERS);
        kept(&rig).await;
        assert!(git(&at, &["show", "HEAD:three.env"]).starts_with("password=gone\n"));
        in_no_commit(&at);
    }
}

#[tokio::test]
async fn a_name_nobody_set_up_here_stops_the_card_at_each_try_and_each_of_the_three_ways_lets_it_go_on() {
    for walls in ways_to_hold() {
        for way in ["set up", "taken out", "may fail"] {
            for committed in [false, true] {
                let rig = Rig::holding(walls.clone()).await;
                let dir = shop(&rig).await;
                write(&dir, ".gitattributes", "*.env filter=secrets\n");
                commit(&dir, "theirs.env", "the project's own\n", "What is filtered");
                let (at, _) = worked(&rig, &dir, "shop-1").await;
                // The project has one, and the card changed another file: that is nothing to it.
                write(&at, "notes.md", "a note\n");
                kept(&rig).await;

                write(&at, "one.env", SECRET);
                if committed {
                    commit(&at, "more.md", "more\n", "By the agent");
                }
                let why = waits(&rig, &at, UNSET).await;
                assert!(why.contains("`one.env`") && !why.contains("theirs.env"), "{why}");
                match way {
                    "set up" => set(&dir, "secrets", "clean", TAKES_OUT),
                    "taken out" => write(&at, ".gitattributes", ""),
                    _ => set(&dir, "secrets", "required", "false"),
                }
                match (way, committed) {
                    // The filter is there now, and the commit still has it as it was.
                    ("set up", true) => drop(waits(&rig, &at, &["history", "`one.env`"]).await),
                    ("may fail", true) => as_committed(&rig, &at).await,
                    _ => kept(&rig).await,
                }
                let wanted = if way == "set up" && !committed { "password=gone" } else { SECRET.trim() };
                assert_eq!(git(&at, &["show", "HEAD:one.env"]), wanted, "{way}, {committed}");
            }
        }
    }
}

#[tokio::test]
async fn one_that_may_fail_or_that_changes_only_what_goes_out_stops_nothing_whoever_put_it_forward() {
    for walls in ways_to_hold() {
        for (what, value) in [("required", "false"), ("smudge", "cat")] {
            let rig = Rig::holding(walls.clone()).await;
            let (dir, at) = begun(&rig, "secrets").await;
            if what == "required" {
                set(&dir, "secrets", "clean", FAILS);
            }
            set(&dir, "secrets", what, value);
            // Left, put forward, and committed.
            write(&at, "committed.env", SECRET);
            commit(&at, "one.md", "one\n", "By the agent");
            write(&at, "put.env", SECRET);
            git(&at, &["add", "put.env"]);
            write(&at, "left.env", SECRET);
            kept(&rig).await;
            for file in ["committed.env", "put.env", "left.env"] {
                assert_eq!(git(&at, &["show", &format!("HEAD:{file}")]), SECRET.trim(), "{what} {file}");
            }
        }
    }
}

/// What no filter is asked of goes as before, though nobody set up the one its
/// name has: a file taken away, a link, and a submodule.
#[tokio::test]
async fn a_file_taken_away_a_link_and_a_submodule_stop_nothing_and_one_renamed_is_kept_changed() {
    for walls in ways_to_hold() {
        let rig = Rig::holding(walls).await;
        let dir = shop(&rig).await;
        for file in ["gone.env", "gone too.env", "was.env"] {
            write(&dir, file, SECRET.replace("hunter2", "gone").as_str());
        }
        commit(&dir, ".gitattributes", "*.env filter=secrets\n", "What is filtered");
        let (at, _) = worked(&rig, &dir, "shop-1").await;
        std::fs::remove_file(at.join("gone.env")).unwrap();
        git(&at, &["rm", "--quiet", "gone too.env"]);
        std::os::unix::fs::symlink("nowhere", at.join("link.env")).unwrap();
        let parts = at.join("parts.env");
        std::fs::create_dir_all(&parts).unwrap();
        git(&parts, &["init", "--quiet", "-b", "main"]);
        commit(&parts, "cog.md", "a cog\n", "A cog");
        write(&at, ".gitmodules", "[submodule \"parts\"]\n\tpath = parts.env\n\turl = ../parts\n");
        kept(&rig).await;
        let files = git(&at, &["ls-tree", "--name-only", "HEAD"]);
        assert!(
            !files.contains("gone") && files.contains("link.env") && files.contains("parts.env"),
            "{files}"
        );

        set(&dir, "secrets", "clean", TAKES_OUT);
        for (from, to) in [("was.env", "is.env"), ("is.env", "is now.env")] {
            git(&at, &["mv", from, to]);
            kept(&rig).await;
            assert_eq!(git(&at, &["show", &format!("HEAD:{to}")]), "password=gone");
        }
    }
}

/// The project's branch being merged into a card's: what comes with it is not
/// the card's, whichever filter it names.
#[tokio::test]
async fn a_merge_under_way_is_ended_with_what_the_project_has_and_asks_of_the_cards_own_files_alone() {
    for walls in ways_to_hold() {
        for own in [false, true] {
            let rig = Rig::holding(walls.clone()).await;
            let (dir, at) = begun(&rig, "secrets").await;
            commit(&at, "LIST.md", "the card's\n", "The card's");
            write(&dir, "theirs.env", "the project's own\n");
            commit(&dir, "LIST.md", "the project's\n", "The project's");
            let came = ask(&rig, "place.merge", json!({ "item": "shop-1", "bring": true })).await;
            assert_eq!((&came["came"], &came["begun"]), (&json!("conflict"), &json!(true)), "{came}");
            write(&at, "LIST.md", "both\n");
            if own {
                write(&at, "one.env", SECRET);
                let why = waits(&rig, &at, UNSET).await;
                assert!(why.contains("`one.env`") && !why.contains("theirs.env"), "{why}");
                set(&dir, "secrets", "clean", TAKES_OUT);
            }
            kept(&rig).await;
            assert_eq!(git(&at, &["rev-parse", "HEAD^2"]), git(&dir, &["rev-parse", "HEAD"]));
            assert_eq!(git(&at, &["show", "HEAD:theirs.env"]), "the project's own");
            if own {
                assert_eq!(git(&at, &["show", "HEAD:one.env"]), "password=gone");
            }
        }
    }
}

/// Merged into each other, the two branches left each other at two commits, and
/// git names neither by itself.
#[tokio::test]
async fn which_files_are_the_cards_is_known_where_its_branch_and_the_projects_were_merged_into_each_other() {
    let rig = Rig::new().await;
    let (dir, at) = begun(&rig, "secrets").await;
    write(&dir, "theirs.env", "the project's own\n");
    let theirs = commit(&dir, "theirs.md", "theirs\n", "The project's");
    git(&dir, &["merge", "--quiet", "--no-edit", "lane/shop-1"]);
    git(&at, &["merge", "--quiet", "--no-edit", &theirs]);
    assert_eq!(git(&at, &["merge-base", "--all", "HEAD", "main"]).lines().count(), 2);
    write(&at, "notes.md", "a note\n");
    kept(&rig).await;
    write(&at, "one.env", SECRET);
    let why = waits(&rig, &at, UNSET).await;
    assert!(why.contains("`one.env`") && !why.contains("theirs.env"), "{why}");
}

/// A line's end git would not put into the repository now, and leaves in a file that has it there.
#[tokio::test]
async fn one_that_is_in_the_repository_with_the_ends_of_its_lines_as_they_were_is_found_too() {
    let rig = Rig::new().await;
    let dir = shop(&rig).await;
    commit(&dir, "one.env", "a line\r\n", "As it was written");
    commit(&dir, ".gitattributes", "* text=auto\n*.env filter=secrets\n", "What is filtered");
    let (at, _) = worked(&rig, &dir, "shop-1").await;
    set(&dir, "secrets", "clean", FAILS);
    write(&at, "one.env", "password=hunter2\r\n");
    git(&at, &["add", "one.env"]);
    set(&dir, "secrets", "clean", TAKES_OUT);
    kept(&rig).await;
    assert_eq!(git(&at, &["show", "HEAD:one.env"]), "password=gone");
    in_no_commit(&at);
}

/// The filter has nothing to change in it, and only the ends of its lines are not as git would put them there now.
#[tokio::test]
async fn one_that_only_has_the_ends_of_its_lines_otherwise_stops_nothing() {
    let rig = Rig::new().await;
    let dir = shop(&rig).await;
    commit(&dir, "one.env", "a line\r\n", "As it was written");
    commit(&dir, ".gitattributes", "* text=auto\n*.env filter=secrets\n", "What is filtered");
    set(&dir, "secrets", "clean", TAKES_OUT);
    let (at, _) = worked(&rig, &dir, "shop-1").await;
    write(&at, "one.env", "a line\r\nanother\r\n");
    commit(&at, "notes.md", "a note\n", "By the agent");
    let has = git(&at, &["cat-file", "-s", "HEAD:one.env"]);
    assert_eq!(has, "17", "it is there with the ends of its lines as they were");
    as_committed(&rig, &at).await;
}

/// What the daemon asked git in a step that keeps a card's work, each as the
/// step's log says it.
async fn asked_as_kept(rig: &Rig) -> Vec<String> {
    let mut run = String::new();
    let step = tried(rig, "place.keep", keep(), async |id| run = id.to_string()).await;
    assert_eq!(step.error, None);
    let lines = rig.engine.step_log(&run, "it", 0, 1000).into_iter().map(|line| line.text);
    lines.filter(|line| line.starts_with("git ")).collect()
}

#[tokio::test]
async fn work_that_names_no_filter_costs_three_questions_and_work_with_nothing_changed_two() {
    let rig = Rig::new().await;
    let dir = shop(&rig).await;
    ask(&rig, "place.make", json!({ "item": "shop-1" })).await;
    let at = dir.join(".lanes/shop-1");
    let more = |asked: &[String]| -> Vec<String> {
        // Each kind of question this asks, and the settings, which putting forward asks for once by itself.
        let ours = ["--raw", "check-attr", "hash-object", "merge-base", "ls-tree", "rev-list", "^filter"];
        let ours = asked.iter().filter(|line| ours.iter().any(|one| line.contains(one)));
        ours.map(|line| line.split(' ').nth(1).unwrap().to_string()).collect()
    };
    assert_eq!(more(&asked_as_kept(&rig).await), ["config", "diff", "diff"]);
    for file in 0..300 {
        write(&at, &format!("{file:0>200}.md"), "one of many\n");
    }
    assert_eq!(more(&asked_as_kept(&rig).await), ["config", "diff", "diff", "check-attr"]);
    let many = git(&at, &["ls-tree", "--name-only", "HEAD"]);
    assert_eq!(many.lines().filter(|file| file.len() > 200).count(), 300);

    // Of as many that name one, each is asked about, and no more is asked at once than a system takes.
    set(&dir, "secrets", "clean", "cat");
    write(&at, ".gitattributes", "*.md filter=secrets\n");
    let asked = more(&asked_as_kept(&rig).await);
    let hashed = asked.iter().filter(|what| *what == "hash-object").count();
    assert_eq!((hashed, asked.len()), (3, 8), "{asked:?}");
}

/// The card's branch and the project's each change the same file, which is
/// stored with nothing in it to hide and is checked out with a secret in it.
async fn both_change(rig: &Rig) -> (PathBuf, PathBuf) {
    let dir = shop(rig).await;
    let of = |first: &str, last: &str| format!("{first}\n2\n3\npassword=gone\n5\n6\n{last}\n");
    write(&dir, "one.env", &of("1", "7"));
    commit(&dir, ".gitattributes", "*.env filter=secrets\n", "What is filtered");
    let (at, _) = worked(rig, &dir, "shop-1").await;
    write(&at, "one.env", &of("the card's", "7"));
    commit(&at, "a.md", "a\n", "The card's");
    write(&dir, "one.env", &of("1", "the project's"));
    commit(&dir, "b.md", "b\n", "The project's");
    set(&dir, "secrets", "smudge", "sed s/gone/hunter2/");
    set(&dir, "secrets", "clean", FAILS);
    (dir, at)
}

fn merging(way: &str) -> Value {
    json!({ "item": "shop-1", "as": way, "bring": true, "message": "In" })
}

/// Git can be set to run each side of a merge through its filters again
/// (`merge.renormalize`), and goes on there with what it had checked out.
#[tokio::test]
async fn a_merge_that_filters_each_side_again_stops_where_that_fails_and_waits_for_a_person() {
    for walls in ways_to_hold() {
        for way in ["merge", "squash", "rebase"] {
            let rig = Rig::holding(walls.clone()).await;
            let (dir, at) = both_change(&rig).await;
            git(&dir, &["config", "merge.renormalize", "true"]);
            let tips = [git(&dir, &["rev-parse", "HEAD"]), git(&at, &["rev-parse", "HEAD"])];
            for nth in ["first", "second"] {
                let came = ask(&rig, "place.merge", merging(way)).await;
                // Not a conflict that is begun, which its agent would be given.
                assert_eq!(
                    (&came["came"], &came["begun"]),
                    (&json!("stuck"), &json!(false)),
                    "{way}: {came}"
                );
                let why = came["why"].as_str().unwrap();
                for says in ["`secrets`", "`one.env`", "Nothing was committed", "There are three ways on"] {
                    assert!(why.contains(says), "{way}, the {nth} time: {why}");
                }
                let now = [git(&dir, &["rev-parse", "HEAD"]), git(&at, &["rev-parse", "HEAD"])];
                assert_eq!(now, tips, "{way}, the {nth} time");
                // Neither folder is left in the middle of it, or with a file of it.
                assert_eq!(git(&at, &["rev-parse", "--abbrev-ref", "HEAD"]), "lane/shop-1", "{way}");
                for folder in [&dir, &at] {
                    let new = git(folder, &["ls-files", "--others", "--exclude-standard"]);
                    assert_eq!(
                        (new, git(folder, &["diff", "--cached", "--name-only"])),
                        <_>::default(),
                        "{way}"
                    );
                }
                assert!(!git(&dir, &["worktree", "list"]).contains("--seen"), "{way}");
            }
            set(&dir, "secrets", "clean", TAKES_OUT);
            assert_eq!(ask(&rig, "place.merge", merging(way)).await["came"], "merged", "{way}");
            let merged = git(&dir, &["show", "HEAD:one.env"]);
            assert!(merged.contains("password=gone") && merged.contains("the card's"), "{way}: {merged}");
            in_no_commit(&at);
        }
    }
}

/// A filter that has to do its work stops git on the way out too: nothing is
/// told so where no merge asks it on the way in.
#[tokio::test]
async fn a_merge_that_does_not_goes_on_as_before_where_a_filter_fails() {
    for walls in ways_to_hold() {
        for set_off in [false, true] {
            let rig = Rig::holding(walls.clone()).await;
            let (dir, _) = both_change(&rig).await;
            set(&dir, "secrets", "smudge", FAILS);
            if set_off {
                git(&dir, &["config", "merge.renormalize", "no"]);
            }
            let came = ask(&rig, "place.merge", merging("merge")).await;
            assert_eq!(came["came"], "merged", "{came}");
            assert!(git(&dir, &["show", "HEAD:one.env"]).contains("password=gone"));
        }
    }
}
