//! A file that a filter of the person's was to change and did not is not kept
//! as it is (`kernel::git::filtered`), whoever put it forward.
//!
//! **What git takes in here** stops at such a file: git is told to, and what is
//! to be done is said after its own words. So is what joins two histories,
//! where the person has it run each side through its filters again
//! (`merge.renormalize`), and nowhere else: a filter that is required also
//! stops git where it fails on the way out, which no merge did before.
//!
//! **What another git took in** is asked about before a card's work is kept
//! ([`Place::all_went_through`]). An agent's own git may have gone on without
//! the filter, and this one then takes the file for unchanged. So git is asked
//! what each file the card changed comes to, and that is held against what is
//! put forward. One that is there as it is and in no commit yet is put forward
//! afresh, since its filter just worked. One that a commit of the branch has is
//! a person's to take out of there. So the branch's last commit is held against
//! it too: this git may have put forward by itself what the filter makes of a
//! file that was committed as it is, as it looks again into one written in the
//! same moment as its index.
//!
//! All of it is the person's to do, so a step that meets it fails, and does not
//! answer with what was in the way for whoever did the work to put right.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::path::Path;
use std::process::Command;

use kernel::git;
use kernel::git::filtered::{self, CHANGED, FILTERS, Filters, Held, NAMES, Put, Unfiltered};
use runner::ActionError;

use super::{Place, Said};

/// How many files git is handed at once where each is an argument.
const AT_ONCE: usize = 100;

/// How git is to work out what a file comes to.
#[derive(Clone, Copy)]
enum Through {
    /// The filter it names, which has to do its work, and whatever else changes it on its way in.
    Filters,
    /// Everything but that filter.
    AllBut,
    /// Nothing: byte for byte.
    Nothing,
}

/// Where git has a file.
#[derive(Clone, Copy)]
enum At {
    /// Put forward.
    Index,
    /// In the last commit of the branch.
    Tip,
}

impl At {
    /// What git is asked for the files that are not there as `since` says.
    fn changed<'a>(self, since: &[&'a str]) -> Vec<&'a str> {
        match self {
            At::Index => [CHANGED, &["--cached"], since].concat(),
            At::Tip => [CHANGED, since, &["HEAD"]].concat(),
        }
    }
}

/// A file the card changed that is to come out of a filter, and what git has of it.
struct Asked {
    file: String,
    filter: String,
    /// As it is put forward, where that is not as the project has it.
    put: Option<String>,
    /// In the branch's last commit, where that is as neither the project nor the index has it.
    tip: Option<String>,
    /// Whether what is put forward is in no commit yet.
    forward: bool,
}

impl Asked {
    fn unfiltered(&self) -> Unfiltered {
        Unfiltered { file: self.file.clone(), filter: self.filter.clone() }
    }
}

/// What a file comes to with the filter it names, without that one alone, and
/// byte for byte.
struct Comes {
    filtered: String,
    without: String,
    bare: String,
}

impl Comes {
    /// Whether what git has as `id` is the file as it is, which its filter
    /// changes. A line's end may be there as git would not put it now, so it is
    /// held against the bare file too.
    fn is_as_it_is(&self, id: &str) -> bool {
        self.filtered != self.without && id != self.filtered && (id == self.without || id == self.bare)
    }
}

/// `file`, by its own name and from the worktree's top, for what takes a pattern.
fn alone(file: &str) -> String {
    format!(":(top,literal){file}")
}

impl Place {
    /// Tells `git`, which is to take in files of `dir`, that each filter there
    /// has to do its work, but for one of which the settings say whether it has.
    pub(super) async fn all_filtered(&self, dir: &Path, git: &mut Command) -> Result<(), ActionError> {
        let said = self.read(dir, FILTERS).await?;
        let filters = filtered::to_require(said.code, &said.out, &said.err).map_err(ActionError::new)?;
        filtered::require(git, &filters);
        Ok(())
    }

    /// Whether the person's settings have git run each side of two histories it
    /// joins in `dir` through its filters.
    pub(super) async fn joins_through_filters(&self, dir: &Path) -> Result<bool, ActionError> {
        let on = self.read(dir, &["config", "--type=bool", "--get", "merge.renormalize"]).await?;
        Ok(on.out.trim() == "true")
    }

    /// Asks whether every file the card changed is put forward in the worktree
    /// at `top` as the filter it names makes it, and is in the branch's last
    /// commit so; and puts it forward so where it is not and no commit has it
    /// yet. Anything else is why the work is not kept. `merging` says that a
    /// merge is under way there.
    ///
    /// A filter may come out different each time, as one that encrypts does. So
    /// a file is as it is only where it is what git makes of it with that
    /// filter switched off.
    pub(super) async fn all_went_through(&self, top: &Path, merging: bool) -> Result<(), ActionError> {
        let mut asked = self.asked_of_filters(top, merging).await?;
        let filtered = self.comes_to(top, &asked, Through::Filters).await?;
        let mut comes = filtered.iter();
        asked.retain(|one| {
            let filtered = comes.next();
            one.tip.is_some() || one.put.as_ref().is_some_and(|put| Some(put) != filtered.map(|(_, id)| id))
        });
        let filtered: BTreeMap<String, String> = filtered.into_iter().collect();
        let without = self.comes_to(top, &asked, Through::AllBut).await?;
        let bare = self.comes_to(top, &asked, Through::Nothing).await?;
        let mut raw = Vec::new();
        for ((one, (_, without)), (_, bare)) in asked.iter().zip(without).zip(bare) {
            let comes = Comes { filtered: filtered[&one.file].clone(), without, bare };
            let is_as_it_is = |id: &Option<String>| id.as_ref().is_some_and(|id| comes.is_as_it_is(id));
            let put = is_as_it_is(&one.put);
            if is_as_it_is(&one.tip) || (put && !one.forward) {
                let which = ["rev-list", "--max-count=1", "--abbrev-commit", "HEAD", "--", &alone(&one.file)];
                let commit = self.does(top, &which).await?;
                return Err(ActionError::new(one.unfiltered().says_committed(commit.out.trim())));
            }
            if put {
                raw.push(one.file.as_str());
            }
        }
        for some in raw.chunks(AT_ONCE) {
            let files: Vec<String> = some.iter().map(|file| alone(file)).collect();
            let files: Vec<&str> = files.iter().map(String::as_str).collect();
            self.does(top, &[&["add", "--renormalize", "--"][..], &files].concat()).await?;
        }
        if !raw.is_empty() {
            self.note(&format!("put forward again, as its filter had not changed it: {}", raw.join(", ")));
        }
        Ok(())
    }

    /// The files the card changed that have to come out of a filter; or why the
    /// work is not kept, where one put forward names a filter the settings say
    /// nothing of.
    async fn asked_of_filters(&self, top: &Path, merging: bool) -> Result<Vec<Asked>, ActionError> {
        let ids = |all: Vec<Put>| all.into_iter().map(|put| (put.file, put.id)).collect::<BTreeMap<_, _>>();
        let mut put = ids(self.since_the_cut(top, At::Index).await?);
        // Put forward and in no commit: of these the last one, which git takes by itself, may have something else.
        let forward = ids(self.since(top, At::Index, &[]).await?);
        let files: BTreeSet<&str> = put.keys().chain(forward.keys()).map(String::as_str).collect();
        if files.is_empty() {
            return Ok(Vec::new());
        }
        let files = files.into_iter().fold(String::new(), |all, file| all + file + "\0");
        let named = filtered::named(&self.read_handed(top, NAMES, files).await?);
        if named.is_empty() {
            return Ok(Vec::new());
        }
        if merging {
            // What the merge brought from the project's branch is not the card's.
            let beside = ids(self.since_parted(top, At::Index, "MERGE_HEAD").await?);
            put.retain(|file, _| beside.contains_key(file));
        }
        let mut tip = match named.keys().any(|file| forward.contains_key(file)) {
            true => ids(self.since_the_cut(top, At::Tip).await?),
            false => BTreeMap::new(),
        };
        let said = self.read(top, FILTERS).await?;
        let filters = Filters::read(said.code, &said.out, &said.err).map_err(ActionError::new)?;
        let mut asked = Vec::new();
        for (file, filter) in named {
            let forward = forward.contains_key(&file);
            let (put, tip) = (put.remove(&file), tip.remove(&file).filter(|_| forward));
            let is_put = put.is_some();
            if !is_put && tip.is_none() {
                continue;
            }
            let one = Asked { file, filter, put, tip, forward };
            match filters.of(&one.filter) {
                Held::Alone => {}
                Held::Unset if is_put => return Err(ActionError::new(one.unfiltered().says_unset())),
                Held::Unset => {}
                Held::Asked if top.join(&one.file).is_file() => asked.push(one),
                Held::Asked if is_put && one.file.contains(char::REPLACEMENT_CHARACTER) => {
                    return Err(ActionError::new(format!(
                        "`{}` is to be changed by the filter `{}` first, and git cannot be asked whether it was: \
                         its name is not all text (UTF-8). Give it another name",
                        one.file, one.filter
                    )));
                }
                // Left out of the worktree (a sparse checkout), there is nothing to ask of.
                Held::Asked => {}
            }
        }
        Ok(asked)
    }

    /// The files `at` that place of the worktree at `top` that are not as
    /// `since` says.
    async fn since(&self, top: &Path, at: At, since: &[&str]) -> Result<Vec<Put>, ActionError> {
        let said = self.read(top, &at.changed(since)).await?;
        if said.ok() { Ok(filtered::changed(&said.out)) } else { Err(ActionError::new(said.why())) }
    }

    /// The same since the commit the card's branch was cut at.
    async fn since_the_cut(&self, top: &Path, at: At) -> Result<Vec<Put>, ActionError> {
        // Git finds it by itself, where the project's folder is the repository's own and not a worktree. It does not
        // where there is none, or more than one, and one from before 2.30 does not know the question.
        if git::own(&self.project).is_some() {
            let said = self.read(top, &at.changed(&["--merge-base", "main-worktree/HEAD"])).await?;
            if said.ok() {
                return Ok(filtered::changed(&said.out));
            }
        }
        self.since_parted(top, at, "HEAD").await
    }

    /// The files `at` that place that are not as the project's branch had them
    /// where `what` left it. Merged into each other, the two may have left each
    /// other at more than one commit: a file is the project's own where it is
    /// as in any of them.
    async fn since_parted(&self, top: &Path, at: At, what: &str) -> Result<Vec<Put>, ActionError> {
        let head = self.ask(&self.project, &["rev-parse", "--verify", "--quiet", "HEAD"]).await?;
        if !head.ok() {
            // With no commit there, no branch was cut from one, and everything put forward is new.
            return match at {
                At::Index => self.since(top, at, &[]).await,
                At::Tip => Ok(Vec::new()),
            };
        }
        let head = head.out.trim();
        let cuts = self.ask(top, &["merge-base", "--all", what, head]).await?;
        let mut cuts = cuts.out.lines().filter(|_| cuts.ok());
        let mut found = self.since(top, at, &[cuts.next().unwrap_or(head)]).await?;
        for cut in cuts {
            let since = self.since(top, at, &[cut]).await?;
            found.retain(|one| since.contains(one));
        }
        Ok(found)
    }

    /// Each file of `asked`, in their order, with what git makes of it
    /// `through` that, by its id. The filters write where they like, so this is
    /// held as what takes files in is (`written`).
    async fn comes_to(
        &self,
        top: &Path,
        asked: &[Asked],
        through: Through,
    ) -> Result<Vec<(String, String)>, ActionError> {
        let mut ids = Vec::new();
        for some in asked.chunks(AT_ONCE) {
            let filters: BTreeSet<&String> = some.iter().map(|one| &one.filter).collect();
            let filters: Vec<String> = filters.into_iter().cloned().collect();
            let mut git = self.git_in(top, None)?;
            let mut which = vec!["hash-object"];
            match through {
                Through::Filters => filtered::require(&mut git, &filters),
                Through::AllBut => filtered::switch_off(&mut git, &filters).map_err(ActionError::new)?,
                Through::Nothing => which.push("--no-filters"),
            }
            which.push("--");
            which.extend(some.iter().map(|one| one.file.as_str()));
            // Read whole: an id for each, in their order.
            let said = self.run_with(top, git, &which, false, true).await?;
            if !said.ok() {
                return Err(ActionError::new(said.why()));
            }
            ids.extend(said.out.lines().map(str::to_string));
        }
        if ids.len() != asked.len() {
            return Err(ActionError::new("git did not say what each file that names a filter comes to"));
        }
        Ok(asked.iter().map(|one| one.file.clone()).zip(ids).collect())
    }

    /// What git answers `asked`, handed `lines` to read: all of it.
    async fn read_handed(&self, dir: &Path, asked: &[&str], lines: String) -> Result<String, ActionError> {
        let handed = |err: std::io::Error| ActionError::new(format!("git could not be handed files: {err}"));
        let (theirs, mut ours) = std::io::pipe().map_err(handed)?;
        let mut git = self.git_in(dir, None)?;
        git.stdin(theirs);
        // Beside it, as a pipe holds only so much. Where git ends sooner nobody reads it any more, and this ends too.
        tokio::task::spawn_blocking(move || ours.write_all(lines.as_bytes()));
        let said = self.run_with(dir, git, asked, false, true).await?;
        if said.ok() { Ok(said.out) } else { Err(ActionError::new(said.why())) }
    }
}

/// What git `said`, with what to do where it stopped at a file that a filter
/// did not change.
pub(super) fn with_what_to_do(mut said: Said) -> Said {
    if let Some(unfiltered) = unfiltered(&said) {
        said.err = format!("{}. {}", said.err.trim_end().trim_end_matches('.'), unfiltered.says());
    }
    said
}

/// The file it stopped at so, where that is why it did not do what was asked.
pub(super) fn unfiltered(said: &Said) -> Option<Unfiltered> {
    if said.ok() { None } else { filtered::unfiltered(&said.err) }
}
