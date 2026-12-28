//! What an agent is told about itself and the fleet: written as its
//! standing instructions, where its package names the file its program
//! reads them from and that file is its home's own, and otherwise ahead
//! of everything it is asked; and, asked in a channel that keeps
//! documents to hand, those it may read (`crate::docs`).

use std::path::Path;

use crate::{Agents, Slot, prompts};

/// Where a turn's brief goes, as [`Agents::briefed`] is handed it.
pub(crate) struct Briefing<'a> {
    /// The home of the agent's own for the turn, the ordinary one or a
    /// kept channel's, whether or not its program is shown it.
    pub home: &'a Path,
    /// The file its package says its program reads as its standing
    /// instructions, written from the home, where it says one.
    pub named: Option<String>,
    /// That file in `home`, where it is the home's own for this turn and
    /// the brief is written there (`Behind::instructions`).
    pub at: Option<&'a Path>,
}

/// How a brief the factory wrote begins, whoever's it is: what tells it
/// from a file of the same name that somebody else wrote, which is never
/// taken away.
fn written_by_the_factory() -> String {
    format!("<!-- Written by {} before each turn of `", brand::DISPLAY)
}

/// Where a turn works, as git has it: the branch checked out there, or
/// none, and the commit it is at.
pub(crate) struct Head {
    pub branch: Option<String>,
    pub tip: String,
}

/// Where `dir` is, as git has it; nothing where it is not the top of a
/// repository with a commit (a folder inside another's repository is not
/// its own), or git cannot say; nor where a card's place leads git to
/// another repository. Asked once a turn, as the daemon asks git
/// everywhere (`kernel::git`), and never of the agent.
pub(crate) async fn head(dir: &Path) -> Option<Head> {
    let dir = dir.to_path_buf();
    tokio::task::spawn_blocking(move || {
        hosting::repository::may_be_asked(&dir).ok()?;
        let said = |args: &[&str]| {
            let out = kernel::git::git(&dir).args(args).stderr(std::process::Stdio::null()).output().ok()?;
            out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
        };
        let found = said(&["rev-parse", "--show-toplevel", "--symbolic-full-name", "HEAD"])?;
        let (top, checked_out) = found.split_once('\n')?;
        let whole = |path: &Path| kernel::whole::whole(path).unwrap_or_else(|_| path.to_path_buf());
        if whole(Path::new(top.trim())) != whole(&dir) {
            return None;
        }
        let tip = said(&["rev-parse", "--short", "HEAD"]).filter(|tip| !tip.is_empty())?;
        let branch = checked_out.trim().strip_prefix("refs/heads/").map(str::to_string);
        Some(Head { branch, tip })
    })
    .await
    .ok()
    .flatten()
}

/// The file beside a home that says where in it the factory last wrote a
/// brief, written from the home.
const WRITTEN_AT: &str = "briefed";

impl Agents {
    /// What `slot`'s program is handed ahead of what it was asked, for a
    /// turn whose brief is `brief`: where the file its program reads as
    /// its standing instructions is the home's own (`briefing.at`), the
    /// brief is written there and what is handed is one line, which tells
    /// what the factory asked from what somebody said; otherwise the
    /// brief itself, as it always was. Nothing of a key is in either: what
    /// it is handed is said by the variables it is under, and whatever it
    /// was handed that the words came to hold is taken out (`unsaid`).
    ///
    /// A brief the factory wrote that is not this turn's (its package no
    /// longer names that file, or names it and it could not be written
    /// for this turn) is taken away, so that the program does not read
    /// it beside what it is told; only a file that begins as the factory
    /// writes one.
    pub(crate) fn briefed(
        &self,
        slot: &Slot,
        brief: String,
        briefing: Briefing<'_>,
        unsaid: impl Fn(&str) -> String,
    ) -> String {
        let home = briefing.home;
        let record = home.with_file_name(WRITTEN_AT);
        let last = std::fs::read_to_string(&record).ok().map(|last| last.trim().to_string());
        let written = briefing.at.and_then(|at| {
            // What it begins with is fixed, since that is how the factory
            // knows a file it wrote; what follows is the file's words.
            let text = format!(
                "{began}{name}`, {written} -->\n\n{brief}\n",
                began = written_by_the_factory(),
                name = slot.name,
                written = self.told(&prompts::WRITTEN, slot.project.as_deref(), &[]),
                brief = unsaid(&brief),
            );
            let within = at.strip_prefix(home).ok()?.to_string_lossy().into_owned();
            write_when_other(at, &text).ok()?;
            if last.as_deref() != Some(within.as_str()) {
                let _ = std::fs::write(&record, &within);
            }
            Some(within)
        });
        // What was written before and is not this turn's.
        let stale = last.iter().chain(&briefing.named).filter(|was| Some(*was) != written.as_ref());
        for was in stale {
            take_away_written(home, was);
        }
        if written.is_none() && last.is_some() {
            let _ = std::fs::remove_file(&record);
        }
        match written {
            Some(_) => {
                let with = [("name", slot.name.as_str()), ("product", brand::DISPLAY)];
                self.told(&prompts::HANDED, slot.project.as_deref(), &with)
            }
            // Not written, it is said as it always was: an agent is never
            // left without it.
            None => brief,
        }
    }
}

/// Takes away the file at `within` in `home` where it is a brief the
/// factory wrote, and nothing else: not one that leads out of the home,
/// and not one somebody else wrote there.
fn take_away_written(home: &Path, within: &str) {
    let down = Path::new(within).components().all(|part| matches!(part, std::path::Component::Normal(_)));
    let file = home.join(within);
    let ours = || {
        let mut began = vec![0; written_by_the_factory().len()];
        let read =
            std::fs::File::open(&file).and_then(|mut file| std::io::Read::read_exact(&mut file, &mut began));
        read.is_ok() && began == written_by_the_factory().as_bytes()
    };
    if down && !within.is_empty() && file.symlink_metadata().is_ok_and(|meta| meta.is_file()) && ours() {
        let _ = std::fs::remove_file(&file);
    }
}

/// Writes `text` at `at` unless that is what is there already, making
/// the folders it is in; by a file beside it that is put in its place,
/// so that nothing reads it half written.
fn write_when_other(at: &Path, text: &str) -> std::io::Result<()> {
    if std::fs::read_to_string(at).is_ok_and(|there| there == text) {
        return Ok(());
    }
    if let Some(folder) = at.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let name = at.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
    let beside = at.with_file_name(format!(".{name}.{}", kernel::id::secret().get(..8).unwrap_or("new")));
    std::fs::write(&beside, text)?;
    std::fs::rename(&beside, at).inspect_err(|_| {
        let _ = std::fs::remove_file(&beside);
    })
}

impl Agents {
    /// The words an agent asked to list its steps before it starts is
    /// told beside its brief (`Slot::steps`; `steps.md`, one sentence as it
    /// ships), read as each turn begins, so that words changed while the
    /// daemon runs are told from the next turn: its project's own
    /// (`prompts/steps.md` of the project's place) where it has them, else
    /// the factory's, which are those that ship unless the factory made
    /// them its own (`prompts/steps.md` of its application project,
    /// `shaped`). Words emptied add nothing. Whatever list its program
    /// keeps is what the factory reads and shows as it goes
    /// (`extensions::planned`).
    fn steps_told(&self, slot: &Slot) -> String {
        match self.told(&prompts::STEPS, slot.project.as_deref(), &[]) {
            words if !words.trim().is_empty() => format!("\n\n{}", words.trim()),
            _ => String::new(),
        }
    }

    /// What an agent is told about itself and the fleet: its brief. Each
    /// part is words of `prompts/` (`crate::prompts`), filled with what is
    /// so of it this turn.
    pub(crate) async fn preamble(
        &self,
        slot: &Slot,
        cwd: Option<&str>,
        git: Option<(crate::repository::Git, Option<&crate::repository::Unheld>)>,
        head: Option<&Head>,
        keys: &[String],
        docs: &str,
    ) -> String {
        let project = slot.project.as_deref();
        let tell = |prompt: &blocks::told::Prompt, with: &[(&str, &str)]| self.told(prompt, project, with);
        let place = match (project, cwd) {
            (Some(project), Some(cwd)) => {
                format!(" {}", tell(&prompts::PLACE, &[("cwd", cwd), ("project", project)]))
            }
            (Some(project), None) => format!(" {}", tell(&prompts::PLACE_PROJECT, &[("project", project)])),
            (None, _) => String::new(),
        };
        let standing =
            if slot.instructions.is_empty() { String::new() } else { format!("\n\n{}", slot.instructions) };
        // One that is handed keys is told which, by the variables they are
        // under, so that it uses them and does not go looking for others.
        let handed = match keys {
            [] => String::new(),
            keys => {
                let under: Vec<String> = keys.iter().map(|variable| format!("`{variable}`")).collect();
                format!("\n\n{}", tell(&prompts::KEYS, &[("keys", &under.join(", "))]))
            }
        };
        // And how much memory what it starts may use, where that is held.
        let memory = match self.inner.hosting.memory().most() {
            Some(most) => format!("\n\n{}", tell(&prompts::MEMORY, &[("most", &most)])),
            None => String::new(),
        };
        // One behind a wall is told what it will find, so that it does not
        // take a folder that is not there, or a commit that is refused,
        // for something gone wrong: what it may do with git is its slot's
        // word, and the words for each are the file's.
        // And, shown the repository, where it works as git has it: a branch or none, and the commit.
        let wall = match git {
            Some((git, unheld)) => {
                let mut said = tell(prompts::git(git), &[]);
                // What it may only read all the same, and why: it would otherwise meet the system's words for it.
                if let Some(unheld) = unheld {
                    let with = [("what", unheld.only.words()), ("why", unheld.why.as_str())];
                    said = format!("{} {}", said.trim_end(), tell(&prompts::GIT_UNHELD, &with).trim());
                }
                let at = match head {
                    Some(Head { branch: Some(branch), tip }) => {
                        tell(&prompts::GIT_ON, &[("branch", branch.as_str()), ("tip", tip.as_str())])
                    }
                    Some(Head { branch: None, tip }) => {
                        tell(&prompts::GIT_UNBRANCHED, &[("tip", tip.as_str())])
                    }
                    None => String::new(),
                };
                if !at.trim().is_empty() {
                    said = format!("{} {}", said.trim_end(), at.trim());
                }
                format!("\n\n{}", tell(&prompts::WALL, &[("git", &said)]))
            }
            None => String::new(),
        };
        // Only where whoever set it up asked for it: what an agent is
        // told beside its work is theirs to say, and its program's own
        // way of working is otherwise left as it is.
        let steps = if slot.steps { self.steps_told(slot) } else { String::new() };
        let grouped = self.inner.studio.identity.grouped().held_by(&format!("agent:{}", slot.name));
        let allowed = crate::allowed::told(self, slot, git.is_some(), &grouped);
        let after = kernel::duration::format(self.working_after().await.unwrap_or(crate::plans::USUAL));
        let with = [
            ("working_after", after.as_str()),
            ("name", slot.name.as_str()),
            ("product", brand::DISPLAY),
            ("cli", brand::CLI),
            ("place", &place),
            ("wall", &wall),
            ("keys", &handed),
            ("memory", &memory),
            ("docs", docs),
            ("allowed", &allowed),
            ("steps", &steps),
            ("standing", &standing),
        ];
        tell(&prompts::BRIEF, &with)
    }
}
