//! A place of its own for a piece of work, in a project's repository.
//!
//! Something an agent works on apart from everything else has a place: a
//! worktree of the project at `.lanes/<item>`, on a branch `lane/<item>`,
//! called after whatever names the work (`item`: a card's id, where it is a
//! card). Making that place, keeping what was left in it, sending the
//! branch to a remote, merging it and clearing it away are each several
//! things asked of git, where what is asked next rests on what git
//! answered. That is worked out here, one action for each, and a behaviour
//! says only when it is done and what becomes of the answer.
//!
//! Nothing here knows what the work is, who asked for it or what becomes
//! of it: that is the behaviour's (`std/lane-round`, `std/work`,
//! `std/review`).
//!
//! Git is asked the one way there is (`kernel::git`): nothing of the
//! repository's is run for it, and nobody is prompted. What speaks to a
//! remote is asked as the key the step was handed, where it was handed one
//! (`env: { FACTORY_REMOTE_KEY: { secret: <name> } }`), and the key goes
//! to that one command: nothing else asked of git here is given it.
//!
//! Each action looks at what is there before it changes anything, so one
//! that a restart interrupted is done again from its start.
//!
//! Git is not stopped in the middle of what it is doing where that can be
//! helped: a daemon that is asked to stop asks git nothing more and lets
//! what is being asked come to its end first, for a while
//! ([`Places::settle`]). Where git was cut off all the same (killed with
//! the daemon, or the machine went), what it left half done is put right
//! by the action that next comes to it, and only where it is this
//! factory's own: a worktree of the item's that git was still making is
//! taken away and made again (`place.make`), a lock left on the index of
//! the item's own place is cleared (`place.keep`), and a merge of the
//! item's own branch that was never committed is called off and made
//! again (`place.merge`). A lock in the project's own folder is not
//! touched: a person works there, and it may be theirs.
//!
//! Two gits in one repository do not wait for each other: the second to
//! want a lock is refused. So among the daemon's own, what writes in an
//! item's place takes the item's turn, what writes in the project's own
//! folder takes the repository's (`turns`), and the few gits that write
//! what every worktree shares (the list of worktrees) are asked one at a
//! time (`Place::listed`); a lock that somebody else's git
//! holds is waited for and what was refused asked again (`ask`), and a
//! merge that fails for any reason is called off, so that the project's
//! files and index are as they were (`merge`). What that rests on, and the
//! trials that found it, are in [`asking`] and `kernel::git`.
//!
//! Nothing asked of git here writes the repository's settings
//! (`.git/config`): no branch is made to follow another, deleted with
//! `branch -D` or renamed with `branch -M`, and no name is kept there
//! (`branched`). Git puts a new file in their place each time, which a
//! program that is already running behind a wall could then change, and the
//! next git here, which has none, goes by them (`hosting::repository`).
//!
//! Nothing is made, found or cleared through a link. Where `.lanes`, or the
//! folder that what is built is checked out in, is not a folder of the
//! project's own, a program that works in the project could say where it
//! leads, and so what git asked there would run. So an item whose place
//! would be behind one is refused before anything else (`Place::of`), and
//! so is every git asked in a worktree (`Place::git_in`): with a sentence
//! that says what is there, and nothing taken away. The same goes for a
//! worktree whose `.git` file leads to a repository that is not the one the
//! project belongs to: git would go by the settings of that one.
//!
//! Nor does git write through one: each that writes is held to the repository
//! and the folder it works in, and a link where git keeps a file is taken away
//! before, and said of the item ([`written`], `hosting::written`).
//!
//! Nor is a repository inside a place looked into: what it is set to do is
//! whoever made it's to say ([`inside`]). One the project has none of keeps
//! the work from being kept until somebody decided what it is to be.
//!
//! What a project's Git page shows of its repository as it stands, and
//! being told that it may have changed, is here too ([`seen`]): it only
//! reads, and takes no turn.
//!
//! Only these make and remove such a worktree. Agents work inside one and
//! never touch the others: a repository's worktree list is shared state,
//! and one agent tidying it once unregistered every one.

use std::path::{Component, Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;

use hosting::repository::{LANES, is_a_worktree, is_apart, is_folder, lanes_of};
use kernel::git::BUILDS;
use kernel::{Fields, git};
use runner::{ActionCx, ActionError, ActionResult};
use serde_json::{Value, json};

mod asking;
mod branched;
pub mod branches;
mod checkout;
mod clashed;
pub mod commit;
mod exact;
pub mod fetched;
mod filtered;
mod follows;
mod forwarded;
mod gathered;
mod gone;
mod inside;
mod kept;
mod merged;
pub mod noted;
mod registered;
mod reverted;
pub mod seen;
mod styled;
mod taken;
mod turns;
mod unbranched;
pub mod worked;
mod written;

use asking::Asking;
pub use registered::register;

/// What the actions here are handed: where programs are started, and what
/// is being asked of git for places just now. One for a factory, held by
/// whoever registers the actions (`agents`).
#[derive(Clone)]
pub struct Places {
    hosting: hosting::Hosting,
    git: Arc<Asking>,
    /// Whose repository somebody has looked at ([`seen::Looked`]).
    looked: Arc<seen::Looked>,
    /// Whose branches something asked to follow (`branches`).
    branches: Arc<branches::Followed>,
}

impl Places {
    pub fn new(hosting: hosting::Hosting) -> Places {
        Places { hosting, git: Arc::default(), looked: Arc::default(), branches: Arc::default() }
    }

    /// How walls are held here, for another git that writes in a project.
    pub fn walls(&self) -> hosting::Walls {
        self.hosting.walls()
    }

    /// Whose repository somebody has looked at, which is followed whole.
    pub fn looked(&self) -> Arc<seen::Looked> {
        self.looked.clone()
    }

    /// Whose branches something asked to follow, for whoever follows them.
    pub fn branches(&self) -> Arc<branches::Followed> {
        self.branches.clone()
    }
}

/// The folder of a project its places are under, and what their branches
/// are called before the item's name. Kept as they have always been, so
/// that work begun before goes on where it is.
const UNDER: &str = LANES;
const BRANCHES: &str = "lane";

/// Lines of what git said that an answer keeps; all of it is in the step's log.
const KEEP_LINES: usize = 40;

/// What git answered: how it ended, and the last of what it said.
struct Said {
    /// Nothing, where it could not be started or was ended from outside.
    code: Option<i32>,
    out: String,
    err: String,
}

impl Said {
    fn is(&self, code: i32) -> bool {
        self.code == Some(code)
    }

    fn ok(&self) -> bool {
        self.is(0)
    }

    /// Why it did not do what was asked: how it ended, and the last thing
    /// it said.
    fn why(&self) -> String {
        let last = self.err.lines().last().or_else(|| self.out.lines().last()).unwrap_or_default();
        match self.code {
            Some(code) if last.is_empty() => format!("git exited with code {code}"),
            Some(code) => format!("git exited with code {code}: {last}"),
            None if last.is_empty() => "git ended without saying how".to_string(),
            None => last.to_string(),
        }
    }

    /// What it said of why, in its own words where it said anything.
    fn words(&self) -> String {
        if self.err.is_empty() { self.why() } else { self.err.clone() }
    }
}

/// What a remote has, as far as it was asked.
#[derive(Default)]
struct Theirs {
    /// Whether it has a branch for the item already.
    has: bool,
    /// Its branch that new work is cut from, where that has everything the
    /// project's folder has.
    from: Option<String>,
}

/// One item's place, for the step that asked.
struct Place {
    cx: ActionCx,
    hosting: hosting::Hosting,
    git: Arc<Asking>,
    /// The project's folder, which is its repository.
    project: PathBuf,
    item: String,
    /// Its branch (`branched`): as always, `lane/<item>`, unless its place
    /// was made under another name.
    branch: String,
    /// The folder the repository's worktrees share, where it is one, once
    /// asked (`turns`).
    common: tokio::sync::OnceCell<Option<PathBuf>>,
    /// Whether the project was cloned in part, once asked (`inside`).
    in_part: tokio::sync::OnceCell<bool>,
    /// How git may write here, as far as it was found out (`written`).
    writing: written::Writing,
    /// A use of the project's folder, held while git is asked there: it
    /// is not moved from under the action.
    _use: runner::WorkdirUse,
}

impl Place {
    async fn of(places: &Places, cx: ActionCx, args: &Fields, action: &str) -> Result<Place, ActionError> {
        let Some(item) = named(args, "item")? else {
            return Err(ActionError::new(
                "`item` is what the work is known by, such as a card's id, `shop-1`, and is said: its folder and \
                 its branch are called after it",
            ));
        };
        let (hosting, git) = (places.hosting.clone(), places.git.clone());
        let (project, held) = cx.workdir_briefly(action).await;
        led(&project, format!("{UNDER}/{item}"))?;
        let branch = branched::usual(&item);
        let (common, in_part) = (tokio::sync::OnceCell::new(), tokio::sync::OnceCell::new());
        let writing = written::Writing::default();
        let mut place =
            Place { hosting, git, project, cx, item, branch, common, in_part, writing, _use: held };
        place.branch = place.branch_said(args).await?;
        Ok(place)
    }

    /// Where the item is worked, from the top of the project.
    fn place(&self) -> String {
        format!("{UNDER}/{}", self.item)
    }

    fn branch(&self) -> String {
        self.branch.clone()
    }

    /// The branch of another item, `other`, where the repository has one.
    async fn branch_of(&self, other: &str) -> Result<Option<String>, ActionError> {
        let branch = self.named_branch(other).await?;
        let head = format!("refs/heads/{branch}");
        Ok(self
            .ask(&self.project, &["rev-parse", "--verify", "--quiet", &head])
            .await?
            .ok()
            .then_some(branch))
    }

    /// The secret the step was handed for the remote, by its name.
    fn key(&self) -> Option<&str> {
        self.cx.secrets().get(git::KEY).map(String::as_str)
    }

    /// A folder said from the top of the project, which it must be within.
    fn within(&self, dir: &str) -> Result<PathBuf, ActionError> {
        let inside =
            Path::new(dir).components().all(|part| matches!(part, Component::Normal(_) | Component::CurDir));
        if !inside {
            return Err(ActionError::new(format!(
                "`dir` is a folder within the project, written from its top, such as `{}`; `{dir}` would be \
                 outside it",
                self.place()
            )));
        }
        Ok(self.project.join(dir))
    }

    fn note(&self, words: &str) {
        self.cx.log('s', words);
    }

    /// Asks git one thing of the repository in `dir`. Whatever git answers
    /// is an answer, one that could not be started included; only being
    /// told to stop is not.
    ///
    /// Refused a lock that another git holds, it had done nothing, and is
    /// asked again until the lock is free: a git at work holds one for a
    /// moment. Past the time such a lock is waited for, what git said is
    /// the answer, with whose the lock may be and what to do.
    async fn ask(&self, dir: &Path, asked: &[&str]) -> Result<Said, ActionError> {
        self.patiently(dir, None, asked).await
    }

    /// Git in `dir`, as the key for `address` where one is said. The one
    /// place it is made here, so that none is asked in a worktree a link
    /// leads to, or in one whose `.git` is not the file git wrote.
    fn git_in(&self, dir: &Path, address: Option<&str>) -> Result<std::process::Command, ActionError> {
        if let Ok(within) = dir.strip_prefix(&self.project) {
            led(&self.project, within)?;
        }
        hosting::written::has_its_index(&self.project, dir).map_err(ActionError::new)?;
        Ok(address.map_or_else(|| git::git(dir), |address| git::git_as_key(dir, address)))
    }

    /// The same for what is `asked`, kept out of the repositories inside
    /// where it joins two histories (`inside`), and told that every filter has
    /// to do its work where it asks them on the way in (`filtered`).
    async fn git_for(
        &self,
        dir: &Path,
        address: Option<&str>,
        asked: &[&str],
    ) -> Result<std::process::Command, ActionError> {
        let mut git = self.git_in(dir, address)?;
        // Moving a branch on (`--ff-only`) joins nothing.
        let (joins, only_on) = (git::joins(asked), asked.contains(&"--ff-only"));
        if joins {
            self.kept_out(dir, &mut git, only_on).await?;
        }
        if git::filtered::takes_in(asked) || (joins && !only_on && self.joins_through_filters(dir).await?) {
            self.all_filtered(dir, &mut git).await?;
        }
        Ok(git)
    }

    /// Asks once, whatever is in the way: for what has itself to put
    /// something right before it is asked again.
    async fn ask_once(&self, dir: &Path, asked: &[&str]) -> Result<Said, ActionError> {
        let said = self.run(dir, self.git_for(dir, None, asked).await?, asked, false).await?;
        self.kept_up(asked, said).await
    }

    /// What was said, once the repository is kept up where git would have
    /// done that by itself after what was asked (`turns::kept_up_after`).
    async fn kept_up(&self, asked: &[&str], said: Said) -> Result<Said, ActionError> {
        if said.ok() && turns::kept_up_after(asked) {
            self.upkeep().await?;
        }
        Ok(said)
    }

    /// Asks once and keeps all that git wrote, for what is handed on whole
    /// (a patch): its lines are not each written in the step's log.
    async fn read(&self, dir: &Path, asked: &[&str]) -> Result<Said, ActionError> {
        self.run_with(dir, self.git_in(dir, None)?, asked, false, true).await
    }

    async fn patiently(
        &self,
        dir: &Path,
        address: Option<&str>,
        asked: &[&str],
    ) -> Result<Said, ActionError> {
        let mut waited = git::Waited::default();
        loop {
            let git = self.git_for(dir, address, asked).await?;
            let mut said = self.run(dir, git, asked, address.is_some()).await?;
            // Done, it is done, whatever was said of a lock on the side (`asking`).
            let Some(lock) = git::lock_met(&said.err).filter(|_| !said.ok()) else {
                return self.kept_up(asked, said).await;
            };
            if waited.spent() {
                said.err = format!("{}\n{}", said.err, git::lock_kept(&lock));
                return Ok(said);
            }
            self.waits_for(&lock, &mut waited).await?;
        }
    }

    /// A moment for the git that holds `lock` to be done, said the first
    /// time: in the world's time, as that git keeps it (`git::Waited`).
    async fn waits_for(&self, lock: &str, waited: &mut git::Waited) -> Result<(), ActionError> {
        if waited.first() {
            self.note(&format!("another git has {lock}: this waits for it and asks again"));
        }
        tokio::select! {
            () = waited.moment() => Ok(()),
            () = self.cx.cancel().cancelled() => Err(ActionError::cancelled()),
        }
    }

    /// The same of what speaks to a remote: asked as the key the step was
    /// handed, where `address` is said, and otherwise as whoever runs the
    /// daemon. This is the one command the key is in the environment of.
    async fn ask_remote(
        &self,
        dir: &Path,
        address: Option<&str>,
        asked: &[&str],
    ) -> Result<Said, ActionError> {
        self.patiently(dir, address, asked).await
    }

    /// Asks, and takes anything but success as why the action fails.
    async fn does(&self, dir: &Path, asked: &[&str]) -> Result<Said, ActionError> {
        let said = self.ask(dir, asked).await?;
        if said.ok() { Ok(said) } else { Err(ActionError::new(said.why())) }
    }

    async fn run(
        &self,
        dir: &Path,
        git: std::process::Command,
        asked: &[&str],
        handed: bool,
    ) -> Result<Said, ActionError> {
        self.run_with(dir, git, asked, handed, false).await
    }

    /// Starts what is `asked` in `dir`: what writes, held to where it may
    /// (`written`).
    async fn run_with(
        &self,
        dir: &Path,
        mut git: std::process::Command,
        asked: &[&str],
        handed: bool,
        whole: bool,
    ) -> Result<Said, ActionError> {
        let asked = &git::outside(asked)[..];
        git.args(asked);
        self.note(&format!("git {}", asked.join(" ")));
        let unasked = |why: String| Said { code: None, out: String::new(), err: why };
        let (git, held) = match self.readied(dir, git, asked).await? {
            Ok(ready) => ready,
            Err(why) => return Ok(unasked(why)),
        };
        let mut git = tokio::process::Command::from(git);
        git.stdout(Stdio::piped()).stderr(Stdio::piped()).kill_on_drop(true);
        // What git says of a remote it was refused at may hold what it was
        // refused with: the key is taken out of every line before it is
        // written down or given back.
        let unsaid = if handed {
            // A key that is not kept is why this is not asked at all.
            match self.hosting.dress_handed(&mut git, self.cx.env(), self.cx.secrets()) {
                Ok(unsaid) => unsaid,
                Err(err) => return Ok(unasked(err.message)),
            }
        } else {
            self.hosting.dress(&mut git, self.cx.env());
            hosting::unsaid::Unsaid::default()
        };
        // A daemon that is stopping asks git nothing more: what would be
        // begun now would be cut off. This waits, and goes with the rest.
        let Some(_in_flight) = self.git.begin() else { return std::future::pending().await };
        // Dropped unanswered, the command is ended: a step that is stopped
        // leaves no git running.
        let answered = tokio::select! {
            answered = written::answered(git, held) => answered,
            () = self.cx.cancel().cancelled() => return Err(ActionError::cancelled()),
        };
        let answered = match answered {
            Ok(answered) => answered,
            Err(err) => return Ok(unasked(format!("git could not be started: {err}"))),
        };
        if held && let Some(why) = self.never_asked(&answered).await {
            return Ok(unasked(why));
        }
        let kept = |stream: char, bytes: &[u8]| {
            let text = unsaid.from(&String::from_utf8_lossy(bytes));
            if whole {
                self.cx.log(stream, &format!("{} bytes", text.len()));
                return text;
            }
            let lines: Vec<&str> = text.lines().collect();
            for line in &lines {
                self.cx.log(stream, line);
            }
            lines[lines.len().saturating_sub(KEEP_LINES)..].join("\n")
        };
        let (out, err) = (kept('o', &answered.stdout), kept('e', &answered.stderr));
        let said = Said { code: answered.status.code(), out, err };
        let said = if held { self.kept_within(&answered, said) } else { said };
        Ok(filtered::with_what_to_do(said))
    }

    /// Where git keeps what it knows of the worktree at `place`, if git
    /// was cut off while it was still making it. Git locks a worktree it
    /// is making, in a word of its own, until it is whole: so one that is
    /// locked so has had nobody at work in it, and whatever is there is
    /// part of a checkout. One that somebody locked for a reason of their
    /// own is theirs.
    async fn half_made(&self, place: &str) -> Result<Option<PathBuf>, ActionError> {
        let Some(common) = self.common().await? else { return Ok(None) };
        let kept = common.join("worktrees");
        // Git writes down where each worktree's own `.git` is: this one's.
        let here = [Some(self.project.clone()), kernel::whole::whole(&self.project).ok()];
        let ours = |written: &str| {
            here.iter().flatten().any(|project| Path::new(written.trim()) == project.join(place).join(".git"))
        };
        let Ok(mut entries) = tokio::fs::read_dir(&kept).await else { return Ok(None) };
        while let Ok(Some(entry)) = entries.next_entry().await {
            let of = entry.path();
            // Git makes no link there, and what one leads to is not this repository's to take away.
            if !is_folder(&of) {
                continue;
            }
            let (at, locked) = (
                tokio::fs::read_to_string(of.join("gitdir")).await,
                tokio::fs::read_to_string(of.join("locked")).await,
            );
            if at.is_ok_and(|at| ours(&at)) && locked.is_ok_and(|why| why.trim() == turns::MAKING) {
                return Ok(Some(of));
            }
        }
        Ok(None)
    }

    /// Takes away a worktree of the item's own that git never finished
    /// making, so that it is made again: by git where git will, and
    /// otherwise its folder and what git kept of it.
    async fn retake(&self, place: &str, kept: &Path) -> Result<(), ActionError> {
        self.note(&format!("{place} was being made when git was cut off; it is taken away and made again"));
        self.listed(&["worktree", "unlock", place]).await?;
        if !self.listed(&["worktree", "remove", "--force", place]).await?.ok() {
            let _ = tokio::fs::remove_dir_all(self.project.join(place)).await;
            let _ = tokio::fs::remove_dir_all(kept).await;
        }
        Ok(())
    }

    /// Clears a lock left on the index of the item's own place. Only what
    /// is asked of git here works in that place, one thing at a time, and
    /// its agent has finished: a lock that is there now was left by a git
    /// that was cut off, and nothing would ever take it away.
    async fn unlocked(&self, at: &Path) -> Result<(), ActionError> {
        let dir = self.ask(at, &["rev-parse", "--git-dir"]).await?;
        if !dir.ok() {
            return Ok(());
        }
        let lock = at.join(dir.out.trim()).join("index.lock");
        if tokio::fs::try_exists(&lock).await.unwrap_or(false) && tokio::fs::remove_file(&lock).await.is_ok()
        {
            self.note("a lock was left on its index by a git that was cut off; it is cleared");
        }
        Ok(())
    }

    /// The repository is told that the lanes are not the project's files,
    /// in a list that is the lanes' own and is never committed, since it
    /// leaves itself out too.
    fn ignored(&self) -> Result<(), ActionError> {
        lanes_of(&self.project).map(drop).map_err(ActionError::new)
    }

    /// What the remote has, asked now; or why it could not be asked.
    async fn theirs(
        &self,
        remote: &str,
        base: Option<String>,
    ) -> Result<Result<Theirs, String>, ActionError> {
        let project = &self.project;
        // Where the remote is, when it is asked with a key, which is given
        // there and nowhere else.
        let address = match self.key() {
            Some(key) => {
                let said = self.ask(project, &["remote", "get-url", remote]).await?;
                if !said.ok() {
                    return Ok(Err(said.why()));
                }
                let address = said.out.trim().to_string();
                if !git::takes_a_key(&address) {
                    return Ok(Err(format!(
                        "{remote} is not reached over https, and the key {key} is only given to a remote that \
                         is. Give it an https address (git remote set-url {remote} https://...), or take `key` \
                         away and it is asked as whoever runs the daemon"
                    )));
                }
                Some(address)
            }
            None => None,
        };
        let mut fetch = vec!["fetch", "--quiet"];
        // What the repository has inside it from somewhere else is not
        // asked for with the key.
        if address.is_some() {
            fetch.push("--no-recurse-submodules");
        }
        fetch.push(remote);
        let fetch = git::leaving_no_fetch_head(&fetch, self.git.version().await.as_ref());
        let fetched = self.ask_remote(project, address.as_deref(), &fetch).await?;
        if !fetched.ok() {
            return Ok(Err(fetched.why()));
        }
        // The branch new work is cut from: the one the project's folder has
        // checked out, when none was said.
        let base = match base {
            Some(base) => base,
            None => {
                let here = self.ask(project, &["rev-parse", "--abbrev-ref", "HEAD"]).await?;
                if !here.ok() {
                    return Ok(Err(here.why()));
                }
                here.out.trim().to_string()
            }
        };
        let of_theirs = |name: &str| format!("refs/remotes/{remote}/{name}");
        let known = |said: &Said| said.is(0) || said.is(1);
        let has =
            self.ask(project, &["rev-parse", "--verify", "--quiet", &of_theirs(&self.branch())]).await?;
        let based = self.ask(project, &["rev-parse", "--verify", "--quiet", &of_theirs(&base)]).await?;
        for said in [&has, &based] {
            if !known(said) {
                return Ok(Err(said.why()));
            }
        }
        // Whether that branch has everything the project's folder has.
        // Where the folder has work the remote has not (an item merged here
        // and not sent), new work is cut from the folder, or it would
        // begin without it.
        let mut from = None;
        if based.ok() {
            let ahead =
                self.ask(project, &["merge-base", "--is-ancestor", "HEAD", &of_theirs(&base)]).await?;
            if !known(&ahead) {
                return Ok(Err(ahead.why()));
            }
            from = ahead.ok().then(|| format!("{remote}/{base}"));
        }
        Ok(Ok(Theirs { has: has.ok(), from }))
    }
}

/// Refuses `within`, a folder said from the top of `project`, where it is in
/// a folder worktrees are made in and that, or the worktree, is not what git
/// and the daemon made there (`hosting::repository`).
fn led(project: &Path, within: impl AsRef<Path>) -> Result<(), ActionError> {
    let mut parts = within.as_ref().components().filter_map(|part| match part {
        Component::Normal(name) => name.to_str(),
        _ => None,
    });
    let Some(all) = parts.next().filter(|name| [UNDER, BUILDS].contains(name)) else { return Ok(()) };
    is_apart(project, all)
        .and_then(|()| parts.next().map_or(Ok(()), |one| is_a_worktree(project, &format!("{all}/{one}"))))
        .map_err(ActionError::new)
}

/// The item's place to work in, made or found: a worktree on a branch of
/// its own, cut from the project as it is now, so that an item which waited
/// on others begins from what they left.
async fn make(it: &Place, args: &Fields) -> ActionResult {
    let came =
        |dir: &str, how: &str, unasked: &str| Ok(json!({ "dir": dir, "came": how, "unasked": unasked }));
    // A place the item already has, said by whoever made it, is used.
    if let Some(dir) = text(args, "dir") {
        return came(&dir, "given", "");
    }
    let project = &it.project;
    // Where there is no repository, or none with history to branch from,
    // the item is worked in the project itself.
    if !flag(args, "worktree", true)
        || !it.ask(project, &["rev-parse", "--verify", "--quiet", "HEAD"]).await?.ok()
    {
        return came("", "none", "");
    }
    it.ignored()?;
    let (place, branch) = (it.place(), it.branch());
    let remote = text(args, "remote").unwrap_or_else(|| "origin".to_string());
    // Another item whose branch new work is cut from, where it has one: a
    // piece of work done several ways at once begins each from what the
    // item had so far.
    let from = match named(args, "from")? {
        Some(from) if from == it.item => {
            return Err(ActionError::new(format!(
                "`from` names {from} itself: a place is cut from another's"
            )));
        }
        Some(from) => it.branch_of(&from).await?,
        None => None,
    };
    // Where that was asked for, the remote is asked what it has, before
    // the item's place is made. A remote that cannot be asked is said, and
    // the item is begun from what is here.
    let (theirs, unasked) = match flag(args, "fetch", false) {
        true => match it.theirs(&remote, text(args, "base")).await? {
            Ok(theirs) => (theirs, String::new()),
            Err(why) => (Theirs::default(), why),
        },
        false => (Theirs::default(), String::new()),
    };
    // A place git was cut off in the middle of making is not yet one.
    // From here it writes in the item's place, and has the item's turn. The
    // remote was asked before: nothing waits on a remote for another item.
    let _turn = it.own_turn().await?;
    if let Some(kept) = it.half_made(&place).await? {
        it.retake(&place, &kept).await?;
    }
    // Every round after an item's first finds its place where the last left it.
    let there = it.ask(&project.join(&place), &["rev-parse", "--show-prefix"]).await?;
    let how = if there.ok() {
        "there"
    } else {
        // It is not there (no such directory), or what is there cannot be
        // asked at all, as a file in its way cannot: it is made, and what
        // is in the way is what git says of that.
        let head = format!("refs/heads/{branch}");
        let known = it.ask(project, &["rev-parse", "--verify", "--quiet", &head]).await?;
        let (how, made) = match known.code {
            // A worktree on the branch the item already has.
            Some(0) => ("rejoined", it.add_worktree(&place, turns::Onto::Branch(&branch)).await?),
            // A branch the remote already has for the item is pulled down,
            // and the item is taken up where that branch is.
            Some(1) if theirs.has => {
                let from = format!("{remote}/{branch}");
                (
                    "pulled",
                    it.add_worktree(&place, turns::Onto::New { branch: &branch, from: Some(&from) }).await?,
                )
            }
            // A worktree on a branch of its own, both new. Cut from the
            // project as it is here, or from the remote's branch where
            // that was asked and has everything here and more.
            Some(1) => {
                let from = from.as_deref().or(theirs.from.as_deref());
                ("fresh", it.add_worktree(&place, turns::Onto::New { branch: &branch, from }).await?)
            }
            _ => ("none", known),
        };
        // A place that could not be made is not made up for by the
        // project's own folder: what was left there would lie among the
        // project's files with nothing to say whose it was.
        if !made.ok() {
            return Err(ActionError::new(format!("its place {place} could not be made ({})", made.words())));
        }
        it.keep_name().await?;
        how
    };
    // A place that was there already takes in what the remote has had
    // added to the item's branch since, where that follows on from what is
    // here. Where it does not, both are left as they are.
    if matches!(how, "there" | "rejoined") && theirs.has {
        let from = format!("{remote}/{branch}");
        it.ask(&project.join(&place), &["merge", "--quiet", "--ff-only", &from]).await?;
    }
    came(if how == "none" { "" } else { &place }, how, &unasked)
}

/// Its branch is sent to the remote: as the key the step was
/// handed, and never as whoever runs the daemon where a key was to be used.
async fn send(it: &Place, args: &Fields) -> ActionResult {
    // What goes wrong here is said in words of our own.
    let nowhere = || Err(ActionError::new("no worktree of its own, so no branch to send"));
    let Some(dir) = text(args, "dir") else { return nowhere() };
    let at = it.within(&dir)?;
    if !it.ask(&at, &["rev-parse", "--show-prefix"]).await?.ok() {
        return nowhere();
    }
    let remote = text(args, "remote").unwrap_or_else(|| "origin".to_string());
    // Whether the repository knows a remote by that name, and where what
    // is sent to it goes.
    let known = it.ask(&at, &["remote", "get-url", "--push", &remote]).await?;
    if !known.ok() {
        return Err(ActionError::new(format!("the repository has no remote called {remote}")));
    }
    let address = known.out.trim();
    let key = it.key();
    if let Some(key) = key
        && !git::takes_a_key(address)
    {
        return Err(ActionError::new(format!(
            "{remote} is not reached over https, and the key {key} is only given to a remote that is. Give it an \
             https address (git remote set-url {remote} https://...), or take `key` away and the branch is sent \
             as whoever runs the daemon"
        )));
    }
    let branch = it.branch();
    // Not told to follow it (`-u`): that is written in the repository's settings (`branched`).
    let sent = it.ask_remote(&at, key.map(|_| address), &["push", "--quiet", &remote, &branch]).await?;
    if !sent.ok() {
        return Err(ActionError::new(sent.why()));
    }
    let with = key.map(|key| format!(", sent with the key {key}")).unwrap_or_default();
    it.note(&format!("{branch} is on {remote}{with}"));
    Ok(json!({ "branch": branch, "remote": remote, "key": key.unwrap_or_default() }))
}

/// Its worktree is removed, and its branch with it when nothing
/// would be lost.
async fn clear(it: &Place, args: &Fields) -> ActionResult {
    let (project, place, branch) = (&it.project, it.place(), it.branch());
    let came = |how: &str, why: &str| Ok(json!({ "came": how, "why": why, "branch": it.branch() }));
    let remote = text(args, "remote").unwrap_or_else(|| "origin".to_string());
    // 128 is no such directory. Where git cannot be asked at all there was
    // nothing of its making to tidy.
    let there = it.ask(&project.join(&place), &["rev-parse", "--show-prefix"]).await?;
    if !there.ok() && !there.is(128) {
        return came("nothing", "");
    }
    // Said to be thrown away, what it holds goes, its branch with it.
    let discard = flag(args, "discard", false);
    let _turn = it.own_turn().await?;
    if there.ok() {
        // Not on the item's own branch at its tip, what was committed there
        // may have no other name, and git would take it away without a word.
        if !discard && let Some(why) = it.unbranched(&place).await? {
            return came("place_kept", &why);
        }
        // Nor is a repository somebody made in it, whose files no branch here has.
        if !discard && let Some(why) = inside::held(&it.inside(&project.join(&place), "").await?) {
            return came("place_kept", &why);
        }
        // Not forced: a worktree holding changes that were never committed
        // is the only place they are, unless they are to be thrown away.
        let mut remove = vec!["worktree", "remove", &place];
        if discard {
            remove.push("--force");
        }
        let removed = it.listed(&remove).await?;
        if !removed.ok() {
            return came("place_kept", &removed.words());
        }
    }
    let cleared = if there.ok() { "cleared" } else { "nothing" };
    // 1 is no such branch, 128 no repository: there is nothing to remove.
    let known = |said: &Said| said.is(0) || said.is(1) || said.is(128);
    let head =
        it.ask(project, &["rev-parse", "--verify", "--quiet", &format!("refs/heads/{branch}")]).await?;
    if !known(&head) {
        return came("untidied", &head.why());
    }
    if !head.ok() {
        return came(cleared, "");
    }
    // What is asked from here is of the branch as it is at this commit, and it is deleted only there.
    let tip = head.out.trim();
    if discard {
        let dropped = it.drop_branch(&branch, tip).await?;
        if dropped.ok() {
            it.forget_name(&it.item).await?;
        }
        return if dropped.ok() { came("cleared", "") } else { came("untidied", &dropped.why()) };
    }
    // Whether everything on the branch is in the project's own branch; or
    // is on the remote, as far as this repository knows. Nothing is asked
    // of the remote, and nothing is done to it: the branch there is the
    // hosting service's business.
    let merged = it.ask(project, &["merge-base", "--is-ancestor", &branch, "HEAD"]).await?;
    if !known(&merged) {
        return came("untidied", &merged.why());
    }
    // Or is the one commit a squash of it made there (`styled`), or went in
    // replayed beside its place: looked for only where it is not merged,
    // through the branch's history.
    let put_in = match if merged.ok() { None } else { follows::merge_of(it).await? } {
        Some(merge) if !(merge.squashed.is_empty() && merge.rebased.is_empty()) => {
            let tip = it.ask(project, &["rev-parse", &branch]).await?;
            [&merge.squashed, &merge.rebased].into_iter().any(|put| put == tip.out.trim())
        }
        _ => false,
    };
    if !merged.ok() && !put_in {
        let theirs = format!("refs/remotes/{remote}/{branch}");
        let sent = it.ask(project, &["merge-base", "--is-ancestor", &branch, &theirs]).await?;
        if !known(&sent) {
            return came("untidied", &sent.why());
        }
        if !sent.ok() {
            return came("branch_kept", "");
        }
    }
    // The branch is removed, its work being somewhere else.
    let dropped = it.drop_branch(&branch, tip).await?;
    if !dropped.ok() {
        return came("untidied", &dropped.why());
    }
    it.forget_name(&it.item).await?;
    came("cleared", "")
}

/// Where the item was worked and what was changed there, as git has it
/// against the project's own branch, for those who look at it to be shown.
/// One held to reading may not be able to ask git itself.
async fn changed(it: &Place, args: &Fields) -> ActionResult {
    let (project, place) = (&it.project, it.place());
    // No such directory, or no repository: it was worked in the project
    // itself; or, in a repository with history to branch from, it has no
    // place yet or no longer, and that is said.
    if !it.ask(&project.join(&place), &["rev-parse", "--show-prefix"]).await?.ok() {
        let could = it.ask(project, &["rev-parse", "--verify", "--quiet", "HEAD"]).await?.ok();
        return Ok(json!({ "dir": "", "changed": "", "there": !could, "patch": "", "cut": false }));
    }
    // Against another item's branch where one is said and it has one: what
    // one of several pieces of work on an item did beside what the item had.
    let base = match named(args, "against")? {
        Some(other) => it.branch_of(&other).await?.unwrap_or_else(|| "HEAD".to_string()),
        None => "HEAD".to_string(),
    };
    let against = format!("{base}...{}", it.branch());
    // Counted only for whoever shows it: a step that wants only where the
    // place is says so, and git is not asked (card 509).
    let changed = match flag(args, "stat", true) {
        true => {
            Some(it.ask(project, &["diff", "--stat", &against]).await?).filter(Said::ok).map(|said| said.out)
        }
        false => None,
    };
    let most = args.get("patch").and_then(Value::as_u64).unwrap_or(0).min(PATCH as u64) as usize;
    let (patch, cut) = match most {
        0 => (String::new(), false),
        most => {
            let read = it.read(project, &["diff", &against]).await?;
            if read.ok() { bounded(read.out, most) } else { (String::new(), false) }
        }
    };
    let changed = changed.unwrap_or_default();
    Ok(json!({ "dir": place, "changed": changed, "there": true, "patch": patch, "cut": cut }))
}

/// The most of a patch that is handed on, whatever is asked: what somebody
/// is shown to read, and not a copy of the work, which is the branch's.
const PATCH: usize = 1024 * 1024;

/// `text` up to `most` bytes, cut at the end of a line, and whether it was cut.
fn bounded(text: String, most: usize) -> (String, bool) {
    if text.len() <= most {
        return (text, false);
    }
    let mut end = most;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    let end = text[..end].rfind('\n').map_or(end, |at| at + 1);
    (text[..end].to_string(), true)
}

/// An argument that names an item, where it is said: one name of a folder
/// and of a branch, never a way out of the project and never something
/// git reads as an option.
fn named(args: &Fields, key: &str) -> Result<Option<String>, ActionError> {
    let Some(item) = text(args, key) else { return Ok(None) };
    if !is_a_name(&item) {
        let what = match key {
            "item" => "`item` is what the work is known by".to_string(),
            other => format!("`{other}` names another piece of work by what it is known by"),
        };
        return Err(ActionError::new(format!(
            "{what}, such as a card's id, `shop-1`: its folder and its branch are called after it, and `{item}` \
             cannot be the name of either"
        )));
    }
    Ok(Some(item))
}

/// Whether `item` can name a piece of work: one name of a folder and of a
/// branch, never a way out of the project and never something git reads
/// as an option.
fn is_a_name(item: &str) -> bool {
    let one = matches!(Path::new(item).components().collect::<Vec<_>>().as_slice(), [Component::Normal(_)]);
    one && !item.starts_with('-')
}

/// The commit a folder of the project is at, where it is in a repository
/// with history: nothing where it is in none, or nothing is committed.
async fn head(it: &Place, args: &Fields) -> ActionResult {
    let at = it.within(&text(args, "dir").unwrap_or_default())?;
    let head = it.ask(&at, &["rev-parse", "--verify", "--quiet", "HEAD"]).await?;
    Ok(json!({ "commit": if head.ok() { head.out.trim() } else { "" } }))
}

fn text(args: &Fields, key: &str) -> Option<String> {
    args.get(key).and_then(Value::as_str).map(str::to_string).filter(|text| !text.is_empty())
}

/// Whether something was said to be so; a param handed on as text counts.
fn flag(args: &Fields, key: &str, otherwise: bool) -> bool {
    match args.get(key) {
        Some(Value::Bool(said)) => *said,
        Some(Value::String(said)) if said == "true" => true,
        Some(Value::String(said)) if said == "false" => false,
        _ => otherwise,
    }
}
