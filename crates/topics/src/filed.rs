//! A library's document's revisions (card 735): its file's history in its
//! project's git repository, read as it is asked for and kept nowhere.
//!
//! A document is the Markdown file it is, which agents and other programs
//! write and commit as they always did, so what it said before is what git
//! kept of it: each commit that changed the file is a revision, what the
//! file said then read as the document it was (its heading its title, the
//! rest its body), by whoever git says wrote it. A file changed since its
//! last commit has one more, what it says now, which is not committed yet.
//! A project that is no repository, or a file git does not know, has none
//! but that. Its summary is the factory's and no part of the file, so every
//! revision says the one it has now: a revision is of what the file said.

use kernel::{Principal, Result};
use serde_json::{Value, json};
use studio::documents::{file_of, path_of};
use studio::{Collection, Record};

use crate::Topics;

/// The most revisions read of a file: the newest, as git lists them.
const MOST: usize = 200;

/// What git is asked for each commit: its id, its author, when it was made and its first line, then (`--name-only`)
/// where the file was in it, which a file renamed since says otherwise.
const FORMAT: &str = "--format=%H%x00%an%x00%ae%x00%at%x00%P%x00%s";

impl Topics {
    /// Each revision of a library's document, oldest first, as a page's are handed out.
    pub(crate) async fn filed(
        &self,
        library: &Collection,
        record: &Record,
        _by: &Principal,
    ) -> Result<Vec<Value>> {
        let Some(path) = path_of(library, &record.id) else { return Ok(Vec::new()) };
        let file = file_of(library, &path);
        let summary = record.data.get("summary").cloned().unwrap_or(Value::Null);
        let now = self.studio.projects.read(&library.project, &file).await.ok();
        let mut revisions = Vec::new();
        let mut last: Option<String> = None;
        if let Some(dir) = self.studio.projects.dir_of(&library.project) {
            for (commit, at_root) in commits_of(&dir, &file).await.into_iter().rev() {
                let Some(text) = said_then(&dir, &commit.commit, &at_root).await else { continue };
                let read = typed::documents::read(library, &path, &text, (0, 0), 0);
                revisions.push(json!({
                    "nth": revisions.len() + 1,
                    "title": read.data.get("title").cloned().unwrap_or(Value::Null),
                    "body": read.data.get("body").cloned().unwrap_or(Value::Null),
                    "summary": summary,
                    "by": Value::Null,
                    "through": Value::Null,
                    "who": commit.author,
                    "at": commit.at,
                    "commit": commit.commit,
                    "subject": commit.subject,
                }));
                last = Some(text);
            }
        }
        if let Some(text) = now.filter(|now| last.as_deref() != Some(now.as_str())) {
            let read = typed::documents::read(library, &path, &text, (0, 0), 0);
            revisions.push(json!({
                "nth": revisions.len() + 1,
                "title": read.data.get("title").cloned().unwrap_or(Value::Null),
                "body": read.data.get("body").cloned().unwrap_or(Value::Null),
                "summary": summary,
                "by": Value::Null,
                "through": Value::Null,
                "who": Value::Null,
                "at": record.updated,
                "commit": Value::Null,
                "subject": Value::Null,
            }));
        }
        Ok(revisions)
    }
}

/// The commits that changed `file` (from the top of the project in `dir`), newest first, each with where the file was
/// in it from the top of the repository: nothing where `dir` is no repository or git cannot be asked.
async fn commits_of(dir: &std::path::Path, file: &str) -> Vec<(kernel::git::Commit, String)> {
    let max = format!("--max-count={MOST}");
    let asked = ["log", "--follow", "--name-only", &max, FORMAT, "--end-of-options", "HEAD", "--", file];
    let Some(said) = git_said(dir, &asked).await else { return Vec::new() };
    let mut found: Vec<(kernel::git::Commit, String)> = Vec::new();
    for line in said.lines() {
        if line.contains('\0') {
            found.extend(kernel::git::commits(line).into_iter().map(|commit| (commit, String::new())));
        } else if let Some((_, at)) =
            found.last_mut().filter(|(_, at)| at.is_empty() && !line.trim().is_empty())
        {
            *at = line.trim().to_string();
        }
    }
    found.retain(|(_, at)| !at.is_empty());
    found
}

/// What the file at `at` (from the top of the repository) said in `commit`.
async fn said_then(dir: &std::path::Path, commit: &str, at: &str) -> Option<String> {
    git_said(dir, &["show", &format!("{commit}:{at}")]).await
}

/// What git says to `asked` in `dir`, where it answers.
async fn git_said(dir: &std::path::Path, asked: &[&str]) -> Option<String> {
    let mut git = tokio::process::Command::from(kernel::git::git(dir));
    git.args(asked).kill_on_drop(true);
    let out = git.output().await.ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}
