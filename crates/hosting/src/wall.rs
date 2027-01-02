//! A wall: what a program started here sees of the device.
//!
//! Everything the daemon starts runs as whoever runs the daemon, and with
//! no wall sees what they see: their home and the keys in it, the
//! factory's own data, every other project. Behind a wall a program is
//! shown the system's programs, the folder it works in, a home of its own
//! and what its owner added, and inherits nothing: what is not shown is
//! not there to read, and nothing but what it may change can be written.
//!
//! The wall is held by a program of the system's (bubblewrap's `bwrap`, on
//! Linux), which starts the command in a view of the files made for it.
//! Nothing here is a sandbox of its own making: this says what to show and
//! the system does the showing. A wall that cannot be held is a failure,
//! and never the open device instead.
//!
//! What to show is planned here as one holder would be told it
//! ([`Walls::behind`]). It is never started so: while a holder lays one thing
//! on another a program at work could lead it to a file of the person's. The
//! wall is made of that plan by three of them, one inside another
//! ([`Walls::held`], [`apart`]).
//!
//! It is a wall for files and for what would have been inherited. It does
//! not hold the network unless it is told to ([`Shown::offline`]): what is
//! behind an agent's reaches the daemon, which is how an agent acts on the
//! factory, and whatever else the device reaches. A page's block of code
//! is run behind one that reaches nothing, the daemon included.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub mod apart;
pub mod asitis;
pub mod device;
pub mod laid;
pub mod led;
pub mod opens;
pub mod refused;
mod tried;

/// Where a system keeps the program that holds a wall. By where it is kept
/// and not by looking along the daemon's path: what holds a wall must not
/// be whatever was put first on somebody's path.
const HOLDER: &str = "/usr/bin/bwrap";

/// What of the system every program is shown, to read: its programs and
/// libraries and how it is set up. Each only where the system has it.
const SYSTEM: &[&str] =
    &["/usr", "/bin", "/sbin", "/lib", "/lib32", "/lib64", "/libx32", "/etc", "/opt", "/nix", "/snap"];

/// Folders on a path that are another system's, mounted into this one: a
/// path there is given nothing behind a wall, where none of it would run.
const FOREIGN: &[&str] = &["/mnt", "/media", "/run", "/proc", "/sys", "/dev", "/tmp"];

/// What a file is called when it holds a credential, by the custom of the
/// programs that keep one. In a folder that was added for a program
/// behind a wall, a file called one of these is not shown: a folder of a
/// toolchain is added so that it builds, not so that it publishes.
const CREDENTIALS: &[&str] = &[
    "credentials",
    "credentials.toml",
    "credentials.json",
    ".credentials.json",
    ".netrc",
    ".npmrc",
    ".pypirc",
    ".git-credentials",
    "auth.json",
    "id_rsa",
    "id_ed25519",
    "id_ecdsa",
];

/// What the environment of a program behind a wall keeps of the daemon's:
/// where things are, how text is written, and how the network is reached.
/// Nothing else is inherited: a key that whoever started the daemon had in
/// their environment is not a program's behind a wall.
pub const INHERITED: &[&str] = &[
    "PATH",
    "HOME",
    "USER",
    "LOGNAME",
    "SHELL",
    "LANG",
    "LANGUAGE",
    "LC_ALL",
    "LC_CTYPE",
    "TERM",
    "COLORTERM",
    "TZ",
    "HTTP_PROXY",
    "HTTPS_PROXY",
    "ALL_PROXY",
    "NO_PROXY",
    "http_proxy",
    "https_proxy",
    "all_proxy",
    "no_proxy",
    "SSL_CERT_FILE",
    "SSL_CERT_DIR",
];

/// How walls are held on this device.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Walls {
    /// By this program, which is asked to start each command.
    Held(PathBuf),
    /// By nothing: this is started with the plan of the wall as it is
    /// ([`Walls::behind`]), in the place of all that makes one of it. For a
    /// factory that is its own test, which reads there what would be shown;
    /// nothing that is run says it.
    Told(PathBuf),
    /// Not at all, because whoever started the factory said so: every
    /// program sees the device as they do, whatever its own row says.
    Open,
}

impl Walls {
    /// Held by the program the system keeps for it.
    pub fn system() -> Walls {
        Walls::Held(PathBuf::from(HOLDER))
    }

    /// Whether a wall can be held here, and in a sentence why not. It is
    /// tried ([`tried`]), since a program that is there may still be refused
    /// by the system; and tried once, since the answer does not change while
    /// the daemon runs. It is asked first as the daemon starts, before any
    /// program behind a wall is at work: one that is could use up what the
    /// system allows, and the answer would be wrong until the next start.
    pub fn can(&self) -> Result<(), String> {
        let holder = match self {
            Walls::Held(holder) => holder,
            Walls::Told(_) => return Ok(()),
            Walls::Open => return Err("this factory was started holding no walls".into()),
        };
        static TRIED: Mutex<BTreeMap<PathBuf, Result<(), String>>> = Mutex::new(BTreeMap::new());
        let mut tried = TRIED.lock().expect("walls lock");
        if let Some(known) = tried.get(holder) {
            return known.clone();
        }
        let found = tried::holds(holder);
        tried.insert(holder.clone(), found.clone());
        found
    }
}

/// How one thing is shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Access {
    /// A device, given whole: what is written to it reaches the hardware.
    Device,
    /// It may be changed.
    Change,
    /// Writable Git metadata for a commit in a linked worktree.
    LaneGit,
    /// It may be read.
    Read,
    /// An empty folder of this command's own, populated by nearer binds.
    Private,
    /// It is not there: in its place is nothing, which cannot be written.
    Hidden,
}

#[derive(Clone, Debug)]
struct Given {
    /// Where it is, behind the wall.
    at: PathBuf,
    /// What is shown there, when it is not what is at the same place on
    /// the device.
    from: Option<PathBuf>,
    access: Access,
}

/// An entry of a home that another home is shown in place of
/// ([`Shown::share_in`]).
#[derive(Clone, Debug)]
struct Shared {
    /// The home it is an entry of.
    home: PathBuf,
    /// The name it has there, and behind the wall.
    at: PathBuf,
    /// Where that led when it was said, every link followed ([`led`]).
    from: PathBuf,
    /// Whether it is shown to be changed or to be read.
    access: Access,
}

/// What a program behind a wall is shown, besides the system.
///
/// What is said of a folder holds for everything in it that nothing
/// nearer speaks of: a folder that may be changed can hold one that may
/// only be read, and that one a file that is hidden.
#[derive(Clone, Debug, Default)]
pub struct Shown {
    /// The folder it is started in.
    work: PathBuf,
    given: Vec<Given>,
    /// Required read-only mounts must survive filtering of optional paths.
    required: Vec<(PathBuf, PathBuf)>,
    /// Those of them that are entries of a home, each held to where it leads.
    shared: Vec<Shared>,
    /// Where those of them are that are read and never changed, whatever
    /// the folder they are in may be ([`Shown::ways_to_what_is_read`]).
    only_read: Vec<PathBuf>,
    /// Whether those are held in a home of the program's own too
    /// ([`Shown::holds_in_its_own`]).
    held_in_its_own: bool,
    /// Where a home or a folder of the program's own is shown in place of
    /// another's ([`Shown::put`], [`Shown::put_in_place_of`]): what is in it
    /// is that program's to do with.
    own: Vec<PathBuf>,
    /// Those of them that are a home ([`Shown::put`]).
    homes: Vec<PathBuf>,
    /// Folders that are never shown whole: the home of whoever runs the
    /// daemon, the factory's own data.
    never: Vec<PathBuf>,
    /// Whether it reaches no network: none of the device's, and not the
    /// daemon's own address.
    offline: bool,
    /// Where it leaves a mark once it is whole, for whoever is to know
    /// whether a program that ended had begun ([`Shown::marks`]).
    mark: Option<PathBuf>,
}

/// The path as the system has it, links followed. Where nothing is there yet,
/// as it will be: the links of what is there followed, and the rest behind
/// that as it is written.
fn real(path: &Path) -> PathBuf {
    let around = path.ancestors().filter(|part| !part.as_os_str().is_empty());
    let mut there = around.filter_map(|part| {
        let rest = path.strip_prefix(part).ok()?;
        let whole = kernel::whole::whole(part).ok()?;
        Some(if rest.as_os_str().is_empty() { whole } else { whole.join(rest) })
    });
    there.next().unwrap_or_else(|| path.to_path_buf())
}

/// Where `path` leads, said with no link in it, and each link on the way there
/// that somebody of this device's may have made. An error where it leads to
/// nothing.
pub fn links_to(path: &Path) -> std::io::Result<(PathBuf, Vec<PathBuf>)> {
    led::led(path).map(|led| (led.to, led.links))
}

impl Shown {
    /// A view for a program started in `work`, which is given nothing yet.
    pub fn starting_in(work: &Path) -> Shown {
        Shown { work: real(work), ..Shown::default() }
    }

    /// A folder that no entry may show whole: one that is it, or holds
    /// it, is refused when the wall is made.
    pub fn never(&mut self, folder: &Path) {
        self.never.push(real(folder));
    }

    /// It reaches no network at all: a view of its own with nothing in it
    /// but a loopback of its own.
    pub fn offline(&mut self) {
        self.offline = true;
    }

    /// The device at `path` is given whole, as it is (a GPU's). One that
    /// is not there is left out; nothing but a device under `/dev` is given.
    pub fn device(&mut self, path: &Path) {
        if path.starts_with("/dev") && path.exists() {
            self.given.push(Given { at: path.to_path_buf(), from: None, access: Access::Device });
        }
    }

    /// Show a required file read-only at a fixed path inside the wall. It is
    /// kept by where it is, as the rest is: what lays it follows no link.
    pub fn read_at(&mut self, from: &Path, at: &Path) {
        self.required.push((real(from), at.into()));
    }

    /// Where a folder that may be changed holds the file at `from`, which a
    /// program is only to read ([`Shown::read_at`]): by that folder it would
    /// have a second name there, to write to. Nothing nearer is looked for:
    /// what is laid over it there does not keep a folder on the way to it
    /// from being renamed, and another made in its place for the next start.
    fn changes_what_holds(&self, from: &Path) -> Option<&Path> {
        let from = real(from);
        let changed = |given: &&Given| matches!(given.access, Access::Change | Access::LaneGit);
        let holds = |given: &&Given| from.starts_with(real(given.from.as_ref().unwrap_or(&given.at)));
        self.given.iter().filter(changed).find(holds).map(|given| given.at.as_path())
    }

    /// It may read this folder or file. One that is not there is left out.
    pub fn read(&mut self, path: &Path) {
        self.give(path, Access::Read);
    }

    /// It may change this folder or file.
    pub fn change(&mut self, path: &Path) {
        self.give(path, Access::Change);
    }

    /// It may change `within` in the folder `own`: by that very name, whatever it
    /// is now, as [`Shown::read_within`] shows what is only read. For what was
    /// found to be the folder's own: a link put there since is not looked behind,
    /// and nothing is started then.
    pub(crate) fn change_within(&mut self, own: &Path, within: &Path) {
        self.give_within(own, within, Access::Change);
    }

    /// The same of what a commit in a card's worktree writes in the repository.
    pub(crate) fn change_lane_git(&mut self, own: &Path, within: &Path) {
        self.give_within(own, within, Access::LaneGit);
    }

    /// A program that restricts writes to its workspace also needs these
    /// folders outside the worktree to commit there.
    pub fn lane_git(&self) -> Vec<&str> {
        self.given
            .iter()
            .filter(|given| given.access == Access::LaneGit)
            .filter_map(|given| given.at.to_str())
            .collect()
    }

    /// In the place of the folder `within` in `own`, by that very name, is an
    /// empty one of this command's own.
    pub(crate) fn private(&mut self, own: &Path, within: &Path) {
        self.give_within(own, within, Access::Private);
    }

    /// This is not shown, though it is in something that is. A folder
    /// that is not there is hidden all the same, so that none can be made
    /// in its place.
    pub fn hide(&mut self, path: &Path) {
        self.given.push(Given { at: real(path), from: None, access: Access::Hidden });
    }

    /// The same of `within` in the folder `own`, which is the program's to
    /// change: by that very name, whatever it is now. A link the program left
    /// there is not looked behind, and is taken away before the start.
    pub fn hide_within(&mut self, own: &Path, within: &Path) {
        self.given.push(Given { at: real(own).join(within), from: None, access: Access::Hidden });
    }

    /// The file at `path` reads as nothing and cannot be written, whether
    /// or not there is one: for a file that something outside the wall
    /// would act on if it were made (a repository's settings for one of
    /// its worktrees), in a folder that may otherwise be changed.
    pub fn shut(&mut self, path: &Path) {
        if !path.is_dir() {
            self.given.push(Given {
                at: real(path),
                from: Some(PathBuf::from("/dev/null")),
                access: Access::Read,
            });
        }
    }

    /// The same of the file `within` in the folder `own`, by that very name: for one
    /// that was found not to be there, or to be a file. A link put there since is
    /// not looked behind, and nothing is started then ([`opens`]).
    pub(crate) fn shut_within(&mut self, own: &Path, within: &Path) {
        let nothing = Some(PathBuf::from("/dev/null"));
        self.given.push(Given { at: real(own).join(within), from: nothing, access: Access::Read });
    }

    /// The folder `own` is shown at `at`, to change: a home of the
    /// program's own, where the home of whoever runs the daemon is.
    pub fn put(&mut self, own: &Path, at: &Path) {
        self.given.push(Given { at: real(at), from: Some(real(own)), access: Access::Change });
        self.own.push(real(at));
        self.homes.push(real(at));
    }

    /// The same for a folder besides the home that a program is pointed at:
    /// `own` is shown there, and of what is really there only what is then
    /// shared in ([`Shown::share_in`]). A folder that is, or holds, one that
    /// is never shown whole is refused as it is anywhere, when the wall is
    /// made: covered, it would take the home's own place.
    ///
    /// `own` is a folder of the program's home, and is taken as it is said:
    /// what is there is the program's to change, and a link it left would be
    /// shown for what it leads to. Whoever keeps the home makes the folder
    /// right before the start ([`Shown::put_from`]).
    pub fn put_in_place_of(&mut self, own: &Path, folder: &Path) {
        if self.holds_what_is_never(&real(folder)) {
            return self.change(folder);
        }
        let at = real(folder);
        self.own.push(at.clone());
        self.given.push(Given { at, from: Some(own.to_path_buf()), access: Access::Change });
    }

    /// Share one entry under a home replaced by `put`. Follow links on
    /// the device for the source only. The replacement home need not
    /// have those links and may have an old file at the original name.
    /// Where it leads is not said by whoever named the entry, so one that
    /// leads to what is never shown is refused when the wall is made, and so
    /// is one that an agent may have led there ([`led`]).
    pub fn share_in(&mut self, home: &Path, relative: &Path) {
        self.share(home, relative, Access::Change);
    }

    /// The same, to be read and never changed: the settings of a program
    /// that whoever runs the daemon starts themselves, with no wall, and
    /// that goes by them there. Also where a folder it is in is shown to
    /// be changed.
    pub fn share_in_to_read(&mut self, home: &Path, relative: &Path) {
        if self.share(home, relative, Access::Read) {
            self.only_read.push(real(home).join(relative));
        }
    }

    fn share(&mut self, home: &Path, relative: &Path, access: Access) -> bool {
        let home = real(home);
        let at = home.join(relative);
        let Ok(led::Led { to: from, .. }) = led::led(&at) else { return false };
        self.given.push(Given { at: at.clone(), from: Some(from.clone()), access });
        self.shared.push(Shared { home, at, from, access });
        true
    }

    /// `from`, a file or a folder of the factory's, is shown under the name
    /// `relative` in `home`, to be read and never changed, whatever is there on
    /// this device: what stands there in place of something a program goes by
    /// and is not to have written itself. `home` is a home or a folder that the
    /// program has one of its own in the place of, or one that is its own.
    pub fn lay_to_read(&mut self, from: &Path, home: &Path, relative: &Path) {
        let at = real(home).join(relative);
        self.only_read.push(at.clone());
        self.given.push(Given { at, from: Some(real(from)), access: Access::Read });
    }

    /// What is only read is held in a home of the program's own as it is
    /// anywhere else: for a program that would go by what it put there.
    pub fn holds_in_its_own(&mut self) {
        self.held_in_its_own = true;
    }

    /// What holds an entry that is only read where the folder it is in is
    /// shown to be changed as it is on the device, one that was added for
    /// the program: each folder on the way to it, shown over itself. The
    /// system refuses to rename or take away what something is bound over,
    /// and not a folder that only holds such a thing: with that renamed,
    /// another could be made in its place with other settings in it. A
    /// link on the way cannot be held at all, since what is bound is what
    /// it leads to and the link itself could be replaced: that is refused,
    /// in a sentence. In a home of the program's own none of it is needed,
    /// where what it puts in the entry's place is nobody's harm; it is done
    /// there too for one that is itself held to what it is given
    /// ([`Shown::holds_in_its_own`]).
    fn ways_to_what_is_read(&self) -> Result<Vec<Given>, String> {
        let mut ways: Vec<Given> = Vec::new();
        for (at, steps) in self.steps_to_what_is_read() {
            for (there, here) in steps {
                if here.is_symlink() {
                    return Err(format!(
                        "`{}` cannot be kept from being changed behind a wall: `{}` is a link, in a folder that \
                         is shown to be changed, where another could be put in its place. Put the file or the \
                         folder itself there, and no link to it",
                        at.display(),
                        here.display()
                    ));
                }
                if there != *at && !ways.iter().any(|way| way.at == there) {
                    ways.push(Given { at: there, from: Some(here), access: Access::Change });
                }
            }
        }
        // For one held to it, also what no folder of this device is in the way of ([`Shown::above`]).
        for at in self.only_read.iter().filter(|_| self.held_in_its_own) {
            for above in self.above(at) {
                if !ways.iter().any(|way| way.at == above) {
                    ways.push(Given { at: above, from: None, access: Access::Private });
                }
            }
        }
        Ok(ways)
    }

    /// Each entry that is only read in a folder shown to be changed, with every
    /// name on the way to it from there, its own the last: where it is behind
    /// the wall, and where on this device.
    fn steps_to_what_is_read(&self) -> Vec<(&PathBuf, Vec<(PathBuf, PathBuf)>)> {
        self.only_read.iter().filter_map(|at| Some((at, self.steps_to(at)?))).collect()
    }

    /// The same for the one entry `at`; nothing where none of it can be put out
    /// of the way, or nobody minds.
    fn steps_to(&self, at: &Path) -> Option<Vec<(PathBuf, PathBuf)>> {
        let holds = |given: &&Given| given.at != at && at.starts_with(&given.at);
        // The nearest, and of several there the stricter: what holds.
        let nearest = self.given.iter().filter(holds);
        let nearest = nearest.max_by_key(|given| (given.at.components().count(), given.access))?;
        let changed = matches!(nearest.access, Access::Change | Access::LaneGit);
        // What was added at the very place of one of its own is over it.
        let its_own = nearest.from.is_some() && self.own.contains(&nearest.at);
        if !changed || (its_own && !self.held_in_its_own) {
            return None;
        }
        let mut there = nearest.at.clone();
        let mut here = nearest.from.clone().unwrap_or_else(|| nearest.at.clone());
        let parts = at.strip_prefix(&nearest.at).unwrap_or(at).components();
        let step = parts.map(|part| {
            there.push(part);
            here.push(part);
            (there.clone(), here.clone())
        });
        Some(step.collect())
    }

    /// Why an entry of a home, or of a folder a program is pointed at, cannot
    /// be shown, where one leads to what is never shown: to a folder that is
    /// never shown whole or to one that holds it, as with any other; to the
    /// home itself, whoever said that it is never shown whole; and to
    /// anything in the factory's own data or in the settings of whoever runs
    /// the daemon. Being in the home is no reason, whichever of these the
    /// entry is of, since that is where a sign-in ordinarily is. As
    /// everywhere here the nearer holds: a home that is itself kept in the
    /// data (a factory that is its own test) is a home, and not the data.
    fn leads_to_what_is_never(&self) -> Option<String> {
        let settings = real(&brand::config_dir());
        let shared = self.shared.iter().find(|Shared { home, from, .. }| {
            // Where this program has its own in place of what is there: the
            // home, and each folder it is pointed at.
            let replaced = || self.own.iter().chain([home]);
            let within = |never: &PathBuf| {
                from.starts_with(never)
                    && !replaced().any(|place| place.starts_with(never) && from.starts_with(place))
            };
            self.holds_what_is_never(from)
                || home.starts_with(from)
                || settings.starts_with(from)
                || self
                    .never
                    .iter()
                    .chain([&settings])
                    .filter(|never| !never.as_os_str().is_empty())
                    .any(within)
        })?;
        Some(format!(
            "`{}` cannot be shown behind a wall: it leads to `{}`, which is, holds or is in a folder that is never \
             shown (the factory's own data, the settings of whoever runs the daemon, the whole of their home). Have \
             it lead to a file or folder of its own, kept anywhere else",
            shared.at.display(),
            shared.from.display()
        ))
    }

    /// What is laid after all that has nothing to do with it: the homes, and
    /// what of the person's in them may be written. A link in a folder that
    /// others may change too then has nothing of it to lead to ([`apart`]). Not
    /// a folder of the program's own in the place of another: that may itself be
    /// laid in one others may change.
    fn laid_last(&self) -> Vec<PathBuf> {
        let written = self.shared.iter().filter(|shared| shared.access == Access::Change);
        let mut last = self.homes.clone();
        last.extend(written.map(|shared| shared.at.clone()));
        last
    }

    /// It may read the file `within` in `own`, a folder that an agent may
    /// change: by that very name, whatever it is now. A link there is not looked
    /// behind, and is not opened as the wall is made: nothing is started then.
    /// Links on the way to `own` are followed, which no agent may change.
    pub fn read_within(&mut self, own: &Path, within: &Path) {
        self.give_within(own, within, Access::Read);
    }

    /// Whether anything is there is all that is asked, and never what: that was
    /// decided by whoever says it, and is held to as the wall is made.
    fn give_within(&mut self, own: &Path, within: &Path, access: Access) {
        let at = real(own).join(within);
        let there = at.symlink_metadata().is_ok();
        crate::opened::moment::looked(|| at.clone());
        if there {
            self.given.push(Given { at, from: None, access });
        }
    }

    fn give(&mut self, path: &Path, access: Access) {
        if path.exists() {
            self.given.push(Given { at: real(path), from: None, access });
        }
    }

    /// The folders of a path, to read: the programs somebody installed
    /// are there behind a wall as they are in front of it. One that would
    /// show a folder that is never shown whole is left out, as is one that
    /// is another system's.
    pub fn path(&mut self, path: &str) {
        for folder in std::env::split_paths(path) {
            let folder = real(&folder);
            let foreign = FOREIGN.iter().any(|foreign| folder.starts_with(foreign));
            if folder.is_dir() && folder.is_absolute() && !foreign && !self.holds_what_is_never(&folder) {
                self.given.push(Given { at: folder, from: None, access: Access::Read });
            }
        }
    }

    /// The program that is run, to read: the file found for `program`
    /// along `path`, and what a link there leads to. `beside` are folders
    /// of the program's own, written from where the file itself is
    /// (`../..`), for a program that is one file among several.
    pub fn program(&mut self, program: &str, path: &str, beside: &[String]) {
        let named = Path::new(program);
        let found = if named.components().count() > 1 {
            Some(if named.is_absolute() { named.to_path_buf() } else { self.work.join(named) })
        } else {
            std::env::split_paths(path).map(|folder| folder.join(named)).find(|file| file.is_file())
        };
        let Some(found) = found else { return };
        let file = real(&found);
        for folder in beside {
            let folder = real(&file.parent().unwrap_or(Path::new("/")).join(folder));
            if folder.is_dir() && !self.holds_what_is_never(&folder) {
                self.given.push(Given { at: folder, from: None, access: Access::Read });
            }
        }
        if file.is_file() {
            self.given.push(Given { at: file, from: None, access: Access::Read });
        }
    }

    /// In a folder that was added, the files that are a credential by
    /// what they are called are not shown: in it, and in the folders in it.
    pub fn without_credentials(&mut self, folder: &Path) {
        let folder = real(folder);
        let within = std::fs::read_dir(&folder).into_iter().flatten().flatten().map(|entry| entry.path());
        for inside in std::iter::once(folder.clone()).chain(within.filter(|inside| inside.is_dir())) {
            for name in CREDENTIALS {
                let file = inside.join(name);
                // A link is left: what it leads to is shown or not by where
                // that is. So is one that was itself named.
                let named = self.given.iter().any(|given| given.at == file);
                if crate::repository::is_file(&file) && !named {
                    self.given.push(Given { at: file, from: None, access: Access::Hidden });
                }
            }
        }
    }

    fn holds_what_is_never(&self, folder: &Path) -> bool {
        folder == Path::new("/") || self.never.iter().any(|never| never.starts_with(folder))
    }

    /// The folder the program is started in.
    pub fn work(&self) -> &Path {
        &self.work
    }
}

impl Walls {
    /// What to start in place of a command so that it runs behind a wall
    /// showing `shown`, after which the command and its arguments follow as
    /// they are: the one way anything here is started behind one. This program
    /// ([`opens`]), which opens all of it, becomes what holds the wall and has
    /// three holders make it ([`apart`]). The sentence says why there can be no
    /// such wall.
    pub fn held(&self, shown: &Shown) -> Result<Vec<OsString>, String> {
        self.made_of(self.behind(shown)?, shown.laid_last())
    }

    /// The same for a wall of another kind than [`Shown`] says, of the words a
    /// single holder would be told: one that shows the whole device to read, and
    /// a few folders to change. `last` is laid as late as can be. Only words that
    /// [`apart`] knows how to take apart are taken: what may not be there is left
    /// out by whoever asks, and the environment is the command's own to say.
    /// Whether the system holds that kind is theirs to try.
    pub fn held_as(&self, lays: Vec<OsString>, last: Vec<PathBuf>) -> Result<Vec<OsString>, String> {
        self.can()?;
        let (Walls::Held(holder) | Walls::Told(holder)) = self else {
            return Err("this factory was started holding no walls".into());
        };
        let mut plan: Vec<OsString> = vec![holder.into()];
        plan.extend(lays);
        plan.push("--".into());
        apart::Plan::read(&plan)?;
        self.made_of(plan, last)
    }

    fn made_of(&self, plan: Vec<OsString>, last: Vec<PathBuf>) -> Result<Vec<OsString>, String> {
        match self {
            Walls::Told(_) => Ok(plan),
            _ => opens::words(plan, last),
        }
    }

    /// The plan of that wall: what holds it, and what one holder would be told
    /// to show the whole of it. To be read, and never to be started.
    pub fn behind(&self, shown: &Shown) -> Result<Vec<OsString>, String> {
        self.can()?;
        self.planned(shown)
    }

    fn planned(&self, shown: &Shown) -> Result<Vec<OsString>, String> {
        let (Walls::Held(holder) | Walls::Told(holder)) = self else {
            return Err("this factory was started holding no walls".into());
        };
        for given in &shown.given {
            if given.from.is_none() && given.access != Access::Hidden && shown.holds_what_is_never(&given.at)
            {
                return Err(format!(
                    "`{}` cannot be shown behind a wall: it is, or it holds, a folder that is never shown whole (the home of whoever runs the daemon, the factory's own data). Name the folder or file in it that is needed",
                    given.at.display()
                ));
            }
        }
        if let Some(why) = shown.leads_to_what_is_never().or_else(|| shown.led_astray()) {
            return Err(why);
        }
        let ways = shown.ways_to_what_is_read()?;
        let mut args: Vec<OsString> = vec![holder.into()];
        let mut say = |words: &[&str]| args.extend(words.iter().map(OsString::from));
        // A view of its own of processes and names, and of nothing else the
        // system shares: it cannot see or signal what runs beside it. The
        // network is the device's.
        say(&["--unshare-user", "--unshare-pid", "--unshare-ipc", "--unshare-uts", "--unshare-cgroup-try"]);
        if shown.offline {
            say(&["--unshare-net"]);
        }
        // Somewhere of its own to put what it does not keep, which is gone with it.
        say(&["--proc", "/proc", "--dev", "/dev", "--tmpfs", "/tmp", "--tmpfs", "/var/tmp"]);
        let mut all: Vec<Given> = SYSTEM
            .iter()
            .map(Path::new)
            .filter(|folder| folder.exists())
            .map(|folder| Given { at: folder.to_path_buf(), from: None, access: Access::Read })
            .collect();
        // How names are looked up is a file of the system's that may be
        // kept somewhere else, and is then a link out of what is shown.
        let lookup = real(Path::new("/etc/resolv.conf"));
        if lookup.is_file() && !lookup.starts_with("/etc") {
            all.push(Given { at: lookup, from: None, access: Access::Read });
        }
        all.extend(ways);
        all.extend(shown.given.iter().cloned());
        // A settings folder chosen by the caller can be anywhere, including
        // under a folder the agent may read. Omit binds from inside it and
        // cover it wherever a parent is shown, even under another name.
        if let Some(folder) = brand::config_override() {
            let settings = real(&folder);
            let mut hidden = Vec::new();
            all.retain(|given| {
                if matches!(given.access, Access::Hidden | Access::Private) {
                    return true;
                }
                let from = real(given.from.as_ref().unwrap_or(&given.at));
                if from.starts_with(&settings) {
                    return false;
                }
                if let Ok(rest) = settings.strip_prefix(&from) {
                    hidden.push(Given { at: given.at.join(rest), from: None, access: Access::Hidden });
                }
                true
            });
            all.extend(hidden);
        }
        // The nearer is said later, and so is what holds: within one
        // folder, the stricter.
        all.sort_by_key(|given| (given.at.components().count(), given.access));
        for given in all {
            let from = given.from.as_deref().unwrap_or(&given.at);
            match given.access {
                Access::Device => args.extend(["--dev-bind".into(), from.into(), given.at.into()]),
                Access::Change | Access::LaneGit => {
                    args.extend(["--bind".into(), from.into(), given.at.into()])
                }
                Access::Read => args.extend(["--ro-bind".into(), from.into(), given.at.into()]),
                Access::Private => args.extend(["--tmpfs".into(), given.at.into()]),
                Access::Hidden if given.at.is_file() => {
                    args.extend(["--ro-bind".into(), "/dev/null".into(), given.at.into()]);
                }
                Access::Hidden => {
                    args.extend(["--tmpfs".into(), given.at.clone().into()]);
                    args.extend(["--remount-ro".into(), given.at.into()]);
                }
            }
        }
        for (from, at) in &shown.required {
            if brand::config_override().is_some_and(|dir| real(from).starts_with(real(&dir))) {
                return Err("A file required by the wall is inside the private settings folder.".into());
            }
            if let Some(changed) = shown.changes_what_holds(from) {
                return Err(format!(
                    "`{}` cannot be shown to be changed behind a wall: the factory keeps `{}` in it, which says what \
                     the program may do and is only for it to read. Name a folder that does not hold it",
                    changed.display(),
                    from.display()
                ));
            }
            args.extend(["--ro-bind".into(), from.into(), at.into()]);
        }
        // Nothing is laid after the mark: it says that everything before it was.
        args.extend(shown.mark.iter().flat_map(|folder| refused::told(folder)));
        args.extend(["--chdir".into(), shown.work.clone().into(), "--".into()]);
        Ok(args)
    }
}
