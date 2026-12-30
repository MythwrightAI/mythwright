//! A repository come to by a link: what the daemon's git may write there is
//! nothing, wherever it is asked, with a wall and with the look alone; and what
//! is said of it is followed to the end by a person's own git.

use hosting::written::has_its_index;

use super::*;

const COMMIT: &[&str] = &["commit", "--quiet", "--allow-empty", "-m", "Work"];

/// How git is held as these are played.
fn ways() -> Vec<Walls> {
    [Some(Walls::Open), system()].into_iter().flatten().collect()
}

/// Why git is not asked what is `asked` in `dir` of `project`. Where it is, it
/// does it, so that what it writes shows in what is compared after.
fn unasked(walls: &Walls, project: &Path, dir: &Path, asked: &[&str]) -> Option<String> {
    match ready(walls, project, dir, told(dir, asked), asked, false) {
        Ok(mut ready) => {
            ready.git.output().unwrap();
            None
        }
        Err(why) => Some(why),
    }
}

/// Every file in `folder` is as it `stood`; which are not, by their names.
fn as_it_stood(folder: &Path, stood: &[(PathBuf, Vec<u8>)], what: &str) {
    let now = stands(folder);
    let changed: Vec<_> = now.iter().filter(|file| !stood.contains(file)).map(|(at, _)| at).collect();
    let gone: Vec<_> =
        stood.iter().map(|(at, _)| at).filter(|was| !now.iter().any(|(at, _)| at == *was)).collect();
    assert!(changed.is_empty() && gone.is_empty(), "{what}: written {changed:#?}, taken away {gone:#?}");
}

/// Git does what is `asked` in `dir` of `project`, held as `walls` say.
fn goes(walls: &Walls, project: &Path, dir: &Path, asked: &[&str]) {
    let mut ready = ready(walls, project, dir, told(dir, asked), asked, false).unwrap();
    assert_eq!(ready.held, *walls != Walls::Open, "{:?}", ready.unheld);
    let said = ready.git.output().unwrap();
    assert!(said.status.success(), "{asked:?} in {}: {said:?}", dir.display());
}

/// What a person asks of their own git, which is not told where the repository is.
fn by_hand(dir: &Path, asked: &[&str]) {
    let said = told(dir, asked).env_remove("GIT_COMMON_DIR").output().unwrap();
    assert!(said.status.success(), "{asked:?} in {}: {said:?}", dir.display());
}

/// Moves `at` to `to` and leaves a link to it in its place.
fn led(at: &Path, to: &Path) {
    std::fs::rename(at, to).unwrap();
    symlink(to, at).unwrap();
}

fn put_back(at: &Path, from: &Path) {
    std::fs::remove_file(at).unwrap();
    std::fs::rename(from, at).unwrap();
}

#[test]
fn where_a_projects_git_is_a_link_nothing_is_written_there_wherever_git_is_asked_and_what_is_said_mends_it() {
    for (nth, walls) in ways().into_iter().enumerate() {
        let dir = scratch(&format!("written-linked-{nth}"));
        let shop = repository(&dir, "shop");
        let (own, disk) = (shop.join(".git"), dir.join("disk"));
        // One worktree's file names the project's `.git`, and the other's where the link leads.
        by_hand(&shop, &["worktree", "add", "--quiet", ".lanes/before"]);
        led(&own, &disk);
        by_hand(&shop, &["worktree", "add", "--quiet", ".lanes/after"]);
        let (before, after) = (shop.join(".lanes/before"), shop.join(".lanes/after"));
        for (lane, names) in [(&before, &own), (&after, &disk)] {
            let says = std::fs::read_to_string(lane.join(".git")).unwrap();
            assert!(says.starts_with(&format!("gitdir: {}/worktrees/", names.display())), "{says}");
        }
        let stood = stands(&disk);
        let add = &["worktree", "add", "--quiet", ".lanes/more"][..];
        for (at, asked) in [
            (&after, COMMIT),
            (&before, COMMIT),
            (&shop, COMMIT),
            (&after, &["add", "-A"]),
            (&shop, add),
            (&shop, &["worktree", "remove", "--force", ".lanes/after"]),
            (&shop, &["worktree", "prune"]),
            (&shop, &["maintenance", "run", "--auto", "--quiet"]),
        ] {
            std::fs::write(at.join("work.md"), "work\n").unwrap();
            let why = unasked(&walls, &shop, at, asked);
            as_it_stood(&disk, &stood, &format!("{walls:?} {asked:?} in {}", at.display()));
            let why = why.unwrap_or_else(|| panic!("{asked:?} in {} was asked", at.display()));
            assert!(why.starts_with(&format!("`{}` is a link", own.display())), "{why}");
            assert!(why.contains(&format!("`git worktree repair` in `{}`", shop.display())), "{why}");
        }
        // What reads goes on in each.
        for at in [&shop, &before, &after] {
            assert_eq!(has_its_index(&shop, at), Ok(()));
            assert_eq!(git(at, &["log", "-1", "--format=%s"]), "Begin");
            assert!(git(at, &["status", "--porcelain"]).contains("work.md"));
        }
        // The folder back in its place, and then what the sentence says.
        put_back(&own, &disk);
        let still = told(&after, &["status"]).output().unwrap();
        assert!(!still.status.success(), "it names the folder that was: {still:?}");
        by_hand(&shop, &["worktree", "repair"]);
        for at in [&shop, &before, &after] {
            goes(&walls, &shop, at, COMMIT);
        }
        goes(&walls, &shop, &shop, add);
    }
}

#[test]
fn a_git_file_that_names_a_link_is_said_with_the_line_it_is_to_say_and_goes_once_it_says_that() {
    for (nth, walls) in ways().into_iter().enumerate() {
        let dir = scratch(&format!("written-names-{nth}"));
        std::fs::create_dir_all(dir.join("kept")).unwrap();
        by_hand(&dir, &["init", "--quiet", "-b", "main", "--separate-git-dir", "kept/real", "parted"]);
        let (parted, real) = (dir.join("parted"), dir.join("kept/real"));
        by_hand(&parted, COMMIT);
        by_hand(&parted, &["worktree", "add", "--quiet", ".lanes/one"]);
        let (lane, link) = (parted.join(".lanes/one"), dir.join("kept/link"));
        symlink("real", &link).unwrap();
        // A worktree of a repository whose own `.git` is a link, and which it names by that.
        let whole = repository(&dir, "whole");
        by_hand(&whole, &["worktree", "add", "--quiet", "../beside"]);
        led(&whole.join(".git"), &dir.join("disk"));
        let beside = dir.join("beside");
        // Whose file it is, what that says, where git is asked, the link, and the repository.
        for (of, says, at, link, real) in [
            (&parted, link.clone(), &parted, &link, &real),
            (&parted, link.clone(), &lane, &link, &real),
            (&parted, "../kept/link".into(), &parted, &link, &real),
            (&lane, link.join("worktrees/one"), &lane, &link, &real),
            (&beside, whole.join(".git/worktrees/beside"), &beside, &whole.join(".git"), &dir.join("disk")),
        ] {
            let file = of.join(".git");
            std::fs::write(&file, format!("gitdir: {}\n", says.display())).unwrap();
            let stood = stands(real);
            let why = unasked(&walls, project(at), at, COMMIT);
            as_it_stood(real, &stood, &format!("{walls:?} {} in {}", says.display(), at.display()));
            let why = why.unwrap_or_else(|| panic!("{} in {} was asked", says.display(), at.display()));
            assert!(why.starts_with(&format!("`{}` is a link", link.display())), "{why}");
            assert!(why.contains(&format!("`{}`", file.display())) && !why.contains("ask again"), "{why}");
            assert_eq!(git(at, &["rev-parse", "--is-inside-work-tree"]), "true", "it is read as ever");
            let (_, line) = why.split_once(", say `").unwrap();
            std::fs::write(&file, format!("{}\n", line.trim_end_matches('`'))).unwrap();
            goes(&walls, project(at), at, COMMIT);
        }
    }
}

#[test]
fn the_list_of_worktrees_or_a_part_in_it_that_is_a_link_is_left_and_nothing_is_written_or_emptied_there() {
    for (nth, walls) in ways().into_iter().enumerate() {
        for which in ["worktrees", "worktrees/one"] {
            let dir = scratch(&format!("written-parts-{nth}"));
            let shop = repository(&dir, "shop");
            for lane in [".lanes/one", ".lanes/two"] {
                by_hand(&shop, &["worktree", "add", "--quiet", lane]);
                // Said whole, so that git goes by it from wherever the part is.
                let part = shop.join(".git/worktrees").join(Path::new(lane).file_name().unwrap());
                std::fs::write(part.join("commondir"), format!("{}\n", shop.join(".git").display())).unwrap();
            }
            let (one, two) = (shop.join(".lanes/one"), shop.join(".lanes/two"));
            let (at, disk) = (shop.join(".git").join(which), dir.join("disk"));
            led(&at, &disk);
            let stood = stands(&disk);
            let refused = |at: &Path, asked: &[&str]| {
                let why = unasked(&walls, &shop, at, asked);
                as_it_stood(&disk, &stood, &format!("{walls:?} {which}: {asked:?}"));
                assert!(shop.join(".git").join(which).is_symlink(), "{which}: {asked:?} took it away");
                let why = why.unwrap_or_else(|| panic!("{which}: {asked:?} was asked"));
                assert!(why.starts_with(&format!("`.git/{which}` is a link")), "{why}");
                assert_eq!(why.contains("mount --bind"), which == "worktrees", "{why}");
            };
            refused(&one, COMMIT);
            for asked in [
                &["worktree", "lock", ".lanes/one"][..],
                &["worktree", "prune"],
                &["maintenance", "run", "--auto", "--quiet"],
                &["worktree", "remove", "--force", ".lanes/one"],
            ] {
                refused(&shop, asked);
            }
            // What has nothing to do with that part goes on, and leaves it.
            let add = &["worktree", "add", "--quiet", ".lanes/three"][..];
            if which == "worktrees" {
                refused(&shop, add);
                refused(&two, COMMIT);
            } else {
                goes(&walls, &shop, &shop, add);
                goes(&walls, &shop, &shop, &["worktree", "remove", "--force", ".lanes/three"]);
                goes(&walls, &shop, &two, COMMIT);
                goes(&walls, &shop, &shop, COMMIT);
                as_it_stood(&disk, &stood, "what goes on beside it");
            }
            // With its files gone, git would empty the part to make the worktree again.
            std::fs::rename(&one, dir.join("aside")).unwrap();
            refused(&shop, &["worktree", "add", "--force", "--detach", ".lanes/one", "HEAD"]);
            refused(&shop, &["worktree", "prune"]);
            std::fs::rename(dir.join("aside"), &one).unwrap();
            // The folder itself in its place, all of it goes.
            put_back(&at, &disk);
            goes(&walls, &shop, &one, COMMIT);
            goes(&walls, &shop, &shop, &["worktree", "remove", "--force", ".lanes/one"]);
            goes(&walls, &shop, &shop, &["worktree", "prune"]);
        }
    }
}
