//! A wall of the daemon's git that the system held as the factory started, and
//! that is refused later (`hosting::written::never_asked`): for a disk mounted
//! since, which is found out once and kept; and for what a program at work can
//! bring about, which is never a reason to go on without that wall.
//!
//! No disk is mounted here, which takes rights that nobody has who runs this. The
//! holder of a wall is stood in for by one that refuses as it is told
//! ([`Holder`]), and is otherwise the system's own.

use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::sync::Barrier;

use hosting::Walls;
use hosting::written::{can, never_asked, ready};

use crate::walls::{program, scratch};
use crate::written::{asks, git, readied, repository, system};

/// The system's holder, until it is told to refuse every wall that shows the
/// whole device, or only those that give a repository to be changed.
struct Holder(PathBuf);

/// A device that is put together is laid from a private place to the top. The
/// holders inside the first are this one too, which nothing is written beside.
const REFUSES: &str = r#"#!/bin/sh
case " $* " in *'--bind /put/'*' / '*)
  { printf '%s\n' "$*" >> "$0.asked"; } 2>/dev/null
  if [ -e "$0.every" ]; then cat "$0.every" >&2; exit 1; fi
  case " $* " in *'/.git '*)
    if [ -e "$0.repositories" ]; then cat "$0.repositories" >&2; exit 1; fi ;;
  esac ;;
esac
exec /usr/bin/bwrap "$@"
"#;

impl Holder {
    /// One that holds every wall, as is found out as a factory starts.
    fn at(dir: &Path) -> (Holder, Walls) {
        let at = dir.join("holder");
        program(&at, REFUSES);
        let walls = Walls::Held(at.clone());
        assert_eq!(can(&walls), Ok(()), "it holds this wall as the factory starts");
        let holder = Holder(at);
        assert_eq!(holder.asked(), 1, "one trial asks for one wall");
        holder.last_was_the_trial();
        (holder, walls)
    }

    /// The last wall asked of it was the trial's, which begins at the top of the
    /// device and not in the folder this program was started in.
    fn last_was_the_trial(&self) {
        let asked = std::fs::read_to_string(self.beside("asked")).unwrap();
        let last = asked.lines().last().unwrap();
        assert!(last.ends_with(" --chdir / -- git --version"), "{last}");
    }

    fn beside(&self, what: &str) -> PathBuf {
        self.0.with_file_name(format!("holder.{what}"))
    }

    fn refuses(&self, which: &str, says: &str) {
        std::fs::write(self.beside(which), format!("bwrap: {says}\n")).unwrap();
    }

    fn holds_again(&self) {
        for which in ["every", "repositories"] {
            let _ = std::fs::remove_file(self.beside(which));
        }
    }

    /// How many walls of this kind were asked of it.
    fn asked(&self) -> usize {
        std::fs::read_to_string(self.beside("asked")).unwrap().lines().count()
    }
}

const COMMIT: &[&str] = &["commit", "--quiet", "--allow-empty", "-m", "Work"];

fn commits(shop: &Path) -> usize {
    git(shop, &["rev-list", "--count", "HEAD"]).parse().unwrap()
}

/// A commit asked for in `shop` that is refused its wall: what is said of it.
fn refused(walls: &Walls, shop: &Path) -> String {
    let (ran, stood) = (asks(walls, shop, COMMIT), commits(shop));
    let why = never_asked(walls, shop, &ran).expect("git was asked");
    assert_eq!(commits(shop), stood);
    assert!(why.starts_with("git was not asked, and nothing was changed: "), "{why}");
    why
}

const RACED: &str = "another program at work was changing something in the repository";

#[test]
fn a_disk_mounted_since_the_start_fails_the_git_that_meets_it_and_the_next_has_the_look_alone() {
    if system().is_none() {
        return;
    }
    // As a holder says it of one that is among all it lays, and of one it is told of by itself.
    for (says, mount) in [
        (
            "Can't bind mount /proc/self/fd/9 on /newroot/given/0123456789abcdefghijklmnopqrstuvwxyz0123456789abcdef: \
             Unable to apply mount flags: remount \
             \"/newroot/given/0123456789abcdefghijklmnopqrstuvwxyz0123456789abcdef/mnt/a stick\": \
             Operation not permitted",
            "/mnt/a stick",
        ),
        ("Can't remount readonly on /newroot/mnt/far: Operation not permitted", "/mnt/far"),
        ("Can't remount readonly on /newroot/mnt/gone: Transport endpoint is not connected", "/mnt/gone"),
    ] {
        let dir = scratch("mounted-since");
        let shop = repository(&dir, "shop");
        let (holder, walls) = Holder::at(&dir);
        assert!(asks(&walls, &shop, COMMIT).status.success(), "it is behind its wall until then");

        holder.refuses("every", says);
        let before = holder.asked();
        let why = refused(&walls, &shop);
        assert_eq!(holder.asked(), before + 2, "the git's own wall, and one trial");
        holder.last_was_the_trial();
        assert!(why.contains("no longer holds the wall") && why.contains("less to hold it"), "{why}");
        assert!(why.contains(&format!("what is mounted at `{mount}`")), "{why}");
        assert!(!why.contains(RACED) && !why.contains("/given/01234"), "{why}");

        let kept = can(&walls).unwrap_err();
        assert!(kept.contains(&format!("what is mounted at `{mount}`")) && why.contains(&kept), "{kept}");
        // What is asked after it is not refused, tries nothing more and says why it has no wall.
        let (stood, asked) = (commits(&shop), holder.asked());
        for _ in 0..2 {
            let mut next = readied(&walls, &shop, COMMIT);
            assert_eq!((next.held, next.unheld.as_deref()), (false, Some(&*kept)));
            assert!(next.git.output().unwrap().status.success());
        }
        assert_eq!((commits(&shop), holder.asked()), (stood + 2, asked));
    }
}

#[test]
fn two_that_meet_it_at_once_are_told_the_same_and_so_is_one_that_was_begun_before() {
    if system().is_none() {
        return;
    }
    let dir = scratch("mounted-two");
    let shop = repository(&dir, "shop");
    let (holder, walls) = Holder::at(&dir);
    holder.refuses("every", "Can't remount readonly on /newroot/mnt/far: Operation not permitted");
    let ran = asks(&walls, &shop, COMMIT);
    let asked = holder.asked();
    let both = Barrier::new(2);
    let asks_why = || {
        both.wait();
        never_asked(&walls, &shop, &ran).unwrap()
    };
    let (one, two) = std::thread::scope(|scope| {
        let (one, two) = (scope.spawn(asks_why), scope.spawn(asks_why));
        (one.join().unwrap(), two.join().unwrap())
    });
    assert_eq!(one, two);
    assert!(one.contains("no longer holds the wall") && one.contains(&can(&walls).unwrap_err()), "{one}");
    let tried = holder.asked() - asked;
    assert!((1..=2).contains(&tried), "it was tried {tried} times");
    // One that was started before that was known is told what is known.
    assert_eq!(never_asked(&walls, &shop, &ran).unwrap(), one);
    assert_eq!(holder.asked(), asked + tried);
}

#[test]
fn what_a_program_at_work_can_bring_about_never_has_git_go_on_without_its_wall() {
    if system().is_none() {
        return;
    }
    let dir = scratch("mounted-not");
    let shop = repository(&dir, "shop");
    let (holder, walls) = Holder::at(&dir);
    let stands = |what: &str| {
        assert_eq!(can(&walls), Ok(()), "{what}");
        assert!(readied(&walls, &shop, COMMIT).held, "{what}: the next is not behind its wall");
    };
    // The repository's wall alone is refused, whatever the words: the trial holds.
    holder.refuses("repositories", "Can't remount readonly on /newroot/mnt/far: Operation not permitted");
    let why = refused(&walls, &shop);
    assert!(why.contains(RACED) && why.contains("ask again once that has ended"), "{why}");
    stands("the repository's alone");
    holder.holds_again();

    // Every one is, for want of what others used up; for a mount that moved just then, or is there no
    // more; for one in a folder that a program may have closed; and for one in the project itself, where a
    // program may change what is around it, whatever is said of it.
    let inside =
        format!("Can't remount readonly on /newroot{}/disk: Operation not permitted", shop.display());
    for says in [
        "Creating new namespace failed: Resource temporarily unavailable",
        "Creating new namespace failed: No space left on device",
        "Can't fork for pid 1: Resource temporarily unavailable",
        "Can't remount readonly on /newroot/mnt/far: No such file or directory",
        "Can't remount readonly on /newroot/mnt/far: Invalid argument",
        "Can't remount readonly on /newroot/mnt/far: Cannot allocate memory",
        "Can't bind mount /oldroot/a on /newroot/a: Unable to apply mount flags: remount \"/newroot/a\": Not a directory",
        "Can't remount readonly on /newroot/mnt/far: Permission denied",
        // No mount is named.
        "Can't open the remount list: Operation not permitted",
        &inside,
    ] {
        holder.refuses("every", says);
        let why = refused(&walls, &shop);
        assert!(!why.contains("no longer holds") && !why.contains(RACED), "{why}");
        assert!(why.contains(says) && why.contains("start the factory again"), "{why}");
        stands(says);
        holder.holds_again();
        assert!(asks(&walls, &shop, COMMIT).status.success(), "{says}: it is behind its wall again");
    }
}

/// What is in the way is said while it is there: asking again would come to the same.
#[test]
fn where_a_link_is_still_in_the_place_that_was_to_be_shown_it_is_named_and_nobody_is_told_to_ask_again() {
    let Some(walls) = system() else { return };
    let dir = scratch("mounted-led");
    // A repository's folder kept elsewhere, and what the `.git` file names becomes a link to it once the wall is
    // planned. Asked again, that is said with no wall planned (`written::linked`), to the same end.
    std::fs::create_dir_all(dir.join("kept")).unwrap();
    let shop = dir.join("parted");
    git(&dir, &["init", "--quiet", "-b", "main", "--separate-git-dir", "kept/led", "parted"]);
    git(&shop, &["commit", "--quiet", "--allow-empty", "-m", "Begin"]);
    let (real, link) = (dir.join("kept/real"), dir.join("kept/led"));
    let mut planned = readied(&walls, &shop, COMMIT);
    std::fs::rename(&link, &real).unwrap();
    symlink(&real, &link).unwrap();
    let met = never_asked(&walls, &shop, &planned.git.output().unwrap()).unwrap();
    assert!(met.starts_with("git was not asked, and nothing was changed: "), "{met}");
    let again = ready(&walls, &shop, &shop, kernel::git::git(&shop), COMMIT, false).err().unwrap();
    for (nth, why) in [("first", met), ("second", again)] {
        assert!(why.contains(&format!("`{}` is a link", link.display())), "the {nth}: {why}");
        assert!(why.contains("has to be the folder itself") && why.contains("`.git` file"), "{why}");
        assert!(!why.to_lowercase().contains("ask again") && !why.contains(RACED), "the {nth}: {why}");
    }
    std::fs::write(shop.join(".git"), format!("gitdir: {}\n", real.display())).unwrap();
    assert!(asks(&walls, &shop, COMMIT).status.success(), "what is said to be done is enough");

    // One that a program put in the project once the wall was planned, and left there.
    let shop = repository(&dir, "shop");
    let hooks = shop.join(".git/hooks");
    std::fs::create_dir_all(&hooks).unwrap();
    let mut planned = readied(&walls, &shop, COMMIT);
    std::fs::rename(&hooks, dir.join("aside")).unwrap();
    symlink(dir.join("aside"), &hooks).unwrap();
    let why = never_asked(&walls, &shop, &planned.git.output().unwrap()).unwrap();
    assert!(why.contains(&format!("`{}` is a link", hooks.display())), "{why}");
    assert!(!why.to_lowercase().contains("ask again") && !why.contains("`.git` file"), "{why}");
    assert_eq!(can(&walls), Ok(()));
    std::fs::remove_file(&hooks).unwrap();

    // Gone just then, with nothing in its place: it may be there the next time.
    std::fs::rename(dir.join("aside"), &hooks).unwrap();
    let mut planned = readied(&walls, &shop, COMMIT);
    std::fs::rename(&hooks, dir.join("aside")).unwrap();
    let why = never_asked(&walls, &shop, &planned.git.output().unwrap()).unwrap();
    assert!(why.contains("is not there") && why.contains("ask again once that has ended"), "{why}");
}

/// Git's own answers are never taken for a wall's.
#[test]
fn what_git_itself_answers_is_no_wall_refused_and_has_nothing_tried() {
    if system().is_none() {
        return;
    }
    let dir = scratch("mounted-answers");
    let shop = repository(&dir, "shop");
    let (holder, walls) = Holder::at(&dir);
    let nothing = &["commit", "--quiet", "-m", "Nothing"][..];
    let ran = asks(&walls, &shop, nothing);
    let asked = holder.asked();
    assert!(!ran.status.success() && never_asked(&walls, &shop, &ran).is_none(), "{ran:?}");
    assert_eq!(holder.asked(), asked);
    assert!(ready(&Walls::Open, &shop, &shop, kernel::git::git(&shop), nothing, false).is_ok());
}
