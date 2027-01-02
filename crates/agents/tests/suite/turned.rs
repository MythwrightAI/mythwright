//! A second start in a home while a program of the agent is at work there and
//! changes it under the daemon's hands (`hosting::opened`, `agents::laid`):
//! what the daemon takes away, makes or changes there is in the home and never
//! where a link leads, and what may not be done under that program is refused
//! with a sentence until it has ended.
//!
//! What the program would do in the moment between a look of the daemon's and
//! what is done by it is done by the test right then, after each look there is in
//! turn (`hosting::opened::moment`), and not left to luck.
//!
//! Asked behind the system's own wall, as `cleared.rs` is, with stand-ins for
//! the program and for everything of the person's.
#![cfg(unix)]

use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use hosting::opened::moment;

use crate::cleared::{NOW, own, starts_by_writing, tries};
use crate::laid::{AtWork, inside};
use crate::onlyread::said;

fn mode(path: &Path) -> u32 {
    path.symlink_metadata().unwrap().permissions().mode() & 0o7777
}

/// A folder in an agent's home, and a link to the person's of the same name,
/// which a program of the agent puts in its place and takes away again.
#[derive(Clone)]
pub(crate) struct Turned {
    folder: PathBuf,
    /// Where the folder is while the link is there.
    aside: PathBuf,
    to: PathBuf,
}

impl Turned {
    pub(crate) fn new(folder: &Path, to: &Path) -> Turned {
        let aside = folder.with_file_name("turned-aside");
        Turned { folder: folder.to_path_buf(), aside, to: to.to_path_buf() }
    }

    /// The folder is there and new, with a link of each of these names in it that
    /// leads to nothing.
    pub(crate) fn anew(&self, links: &[&str]) {
        for at in [&self.folder, &self.aside] {
            let _ = std::fs::remove_file(at).or_else(|_| std::fs::remove_dir_all(at));
        }
        std::fs::create_dir(&self.folder).unwrap();
        for name in links {
            symlink(Path::new("nowhere").join(name), self.folder.join(name)).unwrap();
        }
    }

    /// The link is there, whatever the daemon did there meanwhile.
    pub(crate) fn led(&self) {
        if self.folder.is_symlink() {
            return;
        }
        // One the daemon made, where the program's own is aside already.
        if self.folder.is_dir() && std::fs::rename(&self.folder, &self.aside).is_err() {
            std::fs::remove_dir_all(&self.folder).unwrap();
        }
        symlink(&self.to, &self.folder).unwrap();
    }

    /// The folder is there again, where the daemon made none meanwhile.
    pub(crate) fn back(&self) {
        if self.folder.is_symlink() {
            std::fs::remove_file(&self.folder).unwrap();
        }
        if !self.folder.exists() {
            std::fs::rename(&self.aside, &self.folder).unwrap();
        }
    }

    /// Waits for `start` with `does` done right after each look the daemon has at
    /// anything in `home` meanwhile, told which look that is, from 1. What came of
    /// it, and how many looks there were.
    pub(crate) async fn as_it_looks<T>(
        &self,
        home: &Path,
        does: impl Fn(&Turned, usize) + Send + Sync + 'static,
        start: impl Future<Output = T>,
    ) -> (T, usize) {
        let looks = Arc::new(AtomicUsize::new(0));
        let (count, turned) = (looks.clone(), self.clone());
        let held = moment::after_each_look(home, move |_| {
            does(&turned, count.fetch_add(1, Ordering::SeqCst) + 1);
        });
        let came = start.await;
        drop(held);
        (came, looks.load(Ordering::SeqCst))
    }
}

/// What has the link be there from look `nth` on, or until the next alone.
pub(crate) fn from_look(nth: usize, stays: bool) -> impl Fn(&Turned, usize) + Send + Sync + 'static {
    move |turned: &Turned, look: usize| {
        if look == nth {
            turned.led();
        } else if look == nth + 1 && !stays {
            turned.back();
        }
    }
}

/// What the program's sign-in is, each laid in the folder that is turned about:
/// each is looked at, and a link of its name taken away.
const ENTRIES: [&str; 2] = ["entry-1", "entry-2"];

#[tokio::test]
async fn a_program_that_turns_a_folder_and_a_link_about_has_nothing_of_the_persons_changed_by_another_start()
{
    let signin = ENTRIES.map(|name| format!("\".standin/{name}\""));
    let wall = format!(
        "  wall:\n    beside: [\"..\"]\n    keeps: [\".standin\", \".standin.json\"]\n    signin: [{}]\n",
        signin.join(", ")
    );
    let Some(walled) = starts_by_writing(&wall).await else { return };
    let theirs = walled.home.join(".standin");
    let puts_back = || {
        for file in ENTRIES.map(|name| theirs.join(name)) {
            std::fs::write(&file, "the person's own").unwrap();
            std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o600)).unwrap();
        }
    };
    puts_back();
    let stands = || {
        let each = inside(&theirs).into_iter().map(|name| {
            let file = theirs.join(&name);
            (name, std::fs::read_to_string(&file).map_err(|err| err.to_string()), mode(&file))
        });
        (mode(&theirs), each.collect::<Vec<_>>())
    };
    let stood = stands();

    // The folder its sign-in is laid in, and the person's of the same name,
    // said as this device has it: the daemon would follow it, and what holds
    // the wall finds nothing there. So it is with the links in the folder.
    // What was laid for the program at work is in the folder it put out of the way.
    let first = "mv \"$HOME/.standin\" \"$HOME/first\"; mkdir \"$HOME/.standin\"";
    let at_work = AtWork::begun(&walled, first, "echo over").await;
    let home = own(&walled);
    let turned = Turned::new(&home.join(".standin"), &theirs);
    turned.anew(&ENTRIES);
    let now = tries(&walled).await;
    assert!(now.ok, "with nobody turning them about: {now:?}");

    let (mut harmed, mut tried, mut started) = (Vec::new(), 0, 0);
    let mut nth = 0;
    let looks = 'every: loop {
        nth += 1;
        for stays in [true, false] {
            turned.anew(&ENTRIES);
            let (came, looks) = turned.as_it_looks(&home, from_look(nth, stays), tries(&walled)).await;
            if looks < nth {
                break 'every nth - 1;
            }
            tried += 1;
            started += usize::from(came.ok);
            let why = came.error.unwrap_or_default();
            let now = stands();
            if now != stood {
                let was = stood.1.iter().filter(|one| !now.1.contains(one));
                let is = now.1.iter().filter(|one| !stood.1.contains(one));
                harmed.push(format!(
                    "after look {nth}, there from then on: {stays}, folder {:o}: was {:?}, is {:?}; {why}",
                    now.0,
                    was.collect::<Vec<_>>(),
                    is.collect::<Vec<_>>()
                ));
                puts_back();
            }
        }
    };
    println!("a link after each of {looks} looks: {started} of {tried} started, {} harmed", harmed.len());
    turned.anew(&[]);
    said(&at_work.goes_on(&walled).await, &["over"]);
    assert!(harmed.is_empty(), "the person's folder was changed by {}: {harmed:#?}", harmed.len());
    // The folder is looked at and gone into for each entry, and the entry looked at. Whoever comes to them by
    // a path, and not by `hosting::opened`, is not seen here, and the test may not pass for that.
    assert!(looks >= 3 * ENTRIES.len(), "only {looks} looks were made by `hosting::opened`");
    assert!(started > 0, "none of {tried} was started, so nothing is known of a start");
    // Nobody turning them about, it starts as ever.
    let now = tries(&walled).await;
    assert!(now.ok, "{now:?}");
}

#[tokio::test]
async fn a_home_shut_under_a_program_at_work_there_is_opened_for_another_start_only_once_that_one_has_ended()
{
    // With a link in the place of what is laid there, and with nothing there.
    for link in [true, false] {
        let Some(walled) = starts_by_writing(NOW).await else { return };
        walled.on_full("builder").await;
        let home = own(&walled);
        let shuts = match link {
            true => "ln -s /nowhere .standin; chmod 555 .; cd - > /dev/null",
            false => "chmod 555 .; cd - > /dev/null",
        };
        let first = format!("cd \"$HOME\" && mv .standin aside; {shuts}");
        let at_work = AtWork::begun(&walled, &first, "cat \"$HOME/aside/credentials\"").await;
        for _ in 0..2 {
            let refused = tries(&walled).await;
            let why = refused.error.unwrap_or_else(|| panic!("it started, with a link: {link}"));
            assert!(why.contains("Ask again once") && why.contains("shut against writing"), "{why}");
            assert!(why.contains(&format!("`{}`", home.canonicalize().unwrap().display())), "{why}");
            assert!(!why.contains("no-wall"), "{why}");
        }
        // Nothing was changed under it, and it keeps what it was shown.
        assert_eq!((mode(&home), home.join(".standin").is_symlink()), (0o555, link));
        said(&at_work.goes_on(&walled).await, &["the person's own sign-in"]);
        let now = tries(&walled).await;
        assert!(now.ok, "with a link: {link}, {now:?}");
    }
}
