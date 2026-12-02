//! Who a command is run with no wall for, and what a wall shows of a
//! project, said to hosting as the factory starts (`hosting::fenced`,
//! which knows no accounts and no projects).
//!
//! Everybody's command is walled, the owner's too: code that others wrote
//! into the project (a `build.rs`, a Makefile, a test) runs in it. What a
//! wall shows besides the project is the project's setting, the one row
//! of its table `command-wall` (`kernel::fenced`), given to each project
//! beside its board ([`follow_boards`]): the toolchains found as the
//! factory starts (`hosting::toolchains`), folders to read and to change,
//! and whether the owner's own commands run with no wall, which counts
//! only where the owner said it (the row's `wall_by`). The owner is the
//! owner in person: their session, and an instance they applied, which
//! holds their principal at rest. Not a key of theirs: a key is a bearer
//! token that leaves its maker's hands (a script, a log, another
//! machine), as `elevated:*` is never a key's. Nor a principal a hub sent
//! to this device, which names an account of the hub's.
//!
//! What a table of its project keeps private from whoever a command is
//! run for is hidden from it as it is from an agent: in the project and
//! in each card's worktree of it.
//!
//! It came out of `api` when that crate was at its ceiling.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use hosting::{Apart, Hosting, Ruled, Shows};
use journal::Journal;
use kernel::fenced::{self, Said, TABLE};
use kernel::{Principal, PrincipalKind};
use serde_json::Value;
use studio::Studio;

/// Tells `hosting` what no walled command is shown (the data folder, the
/// home of whoever runs the daemon, the settings home of the command line
/// there), the toolchains found there, and who is walled and how.
pub fn wall_commands(hosting: &Hosting, studio: &Studio, data: &Path, user_home: Option<&Path>) {
    // Where a system has no `HOME`, it says the same another way.
    let said = || std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(PathBuf::from);
    let home = user_home.map(Path::to_path_buf).or_else(said).filter(|home| home.is_absolute());
    // A home that was said for a factory that is its own test has the
    // settings home in it, as the command line would find it there.
    let settings = match user_home {
        Some(home) => home.join(".config").join(brand::ID),
        None => brand::config_dir(),
    };
    let path = std::env::var("PATH").unwrap_or_default();
    // A factory given a home of its own is its own test: what the process
    // was told of toolchains is whoever runs the test's, not that home's.
    let said = |name: &str| std::env::var(name).ok().filter(|_| user_home.is_none());
    let toolchains = hosting::toolchains::found(home.as_deref(), said, &path);
    hosting.keeps_apart(Apart { data: data.to_path_buf(), home: home.clone(), settings, toolchains });
    let studio = studio.clone();
    hosting.judged_by(Arc::new(move |by: Principal, project: Option<String>| {
        let (studio, home) = (studio.clone(), home.clone());
        Box::pin(async move { ruled(&studio, &by, project.as_deref(), home.as_deref()).await })
    }));
}

async fn ruled(studio: &Studio, by: &Principal, project: Option<&str>, home: Option<&Path>) -> Ruled {
    let in_person = by.kind == PrincipalKind::User && by.key.is_none();
    let owner = in_person && is_owner(studio, &by.id).await;
    let said = match project {
        Some(project) => setting(studio, project).await,
        None => Said::default(),
    };
    // `off` counts only where the owner said it; said by anybody else, the
    // owner's step says so in its log, walled.
    let mut not_counted = None;
    if owner && !said.wall {
        let by_owner = match said.wall_by.as_deref().and_then(|actor| actor.strip_prefix("user:")) {
            Some(account) => is_owner(studio, account).await,
            None => false,
        };
        if by_owner {
            return Ruled::Open(format!(
                "the project's setting {:?} says its owner's commands run with none",
                fenced::ROW
            ));
        }
        not_counted = Some(format!(
            "the project's setting {:?} says `wall: off`, which counts only where the factory's owner said it, and \
             {} did: say it again as the owner (`on`, then `off`) for it to count",
            fenced::ROW,
            said.wall_by.as_deref().unwrap_or("somebody else")
        ));
    }
    let placed = |written: &Vec<String>| -> Vec<PathBuf> {
        written.iter().filter_map(|one| place(one, home)).collect()
    };
    let shows = Shows {
        hidden: hidden(studio, by, project),
        reads: placed(&said.reads),
        changes: placed(&said.changes),
        toolchains: said.toolchains,
        said: not_counted,
    };
    Ruled::Walled { owner, shows }
}

async fn is_owner(studio: &Studio, account: &str) -> bool {
    studio.identity.account(account).await.is_ok_and(|account| account.role == "owner")
}

/// Where a folder the setting says is: from the top, or from `~`.
fn place(written: &str, home: Option<&Path>) -> Option<PathBuf> {
    match written.strip_prefix('~') {
        Some(rest) => Some(home?.join(rest.trim_start_matches('/'))),
        None => Some(PathBuf::from(written)),
    }
}

/// What a table of the project keeps from `by`, in the project and in each
/// card's worktree of it.
fn hidden(studio: &Studio, by: &Principal, project: Option<&str>) -> Vec<PathBuf> {
    let Some((id, dir)) = project.and_then(|id| Some((id, studio.projects.dir_of(id)?))) else {
        return Vec::new();
    };
    let lanes = std::fs::read_dir(dir.join(".lanes")).into_iter().flatten().flatten();
    let places: Vec<PathBuf> = std::iter::once(dir.clone()).chain(lanes.map(|lane| lane.path())).collect();
    let kept = studio.projects.kept_from(id, by);
    kept.iter()
        .flat_map(|folder| places.iter().map(move |place| place.join(folder)))
        .filter(|hidden| hidden.exists())
        .collect()
}

/// The project's setting as its row says it, and as it is unsaid where it has none.
pub async fn setting(studio: &Studio, project: &str) -> Said {
    if !matches!(studio.collections.find(project, TABLE).await, Ok(Some(_))) {
        return Said::default();
    }
    let Ok(rows) = studio.records.list(project, TABLE, &Principal::system()).await else {
        return Said::default();
    };
    let row = rows
        .iter()
        .find(|row| row.data.get("title").and_then(Value::as_str) == Some(fenced::ROW))
        .or(rows.first());
    row.map(|row| fenced::of_row(&row.data)).unwrap_or_default()
}

/// Gives the project the table of the setting and its row, where it has neither.
async fn given(studio: &Studio, project: &str) -> kernel::Result<()> {
    let system = Principal::system();
    if studio.collections.find(project, TABLE).await?.is_none() {
        let table = fenced::table();
        let declared =
            table.as_object().ok_or_else(|| kernel::Error::internal("the wall's table is no object"))?;
        let spec = studio::declared(declared, "hosting")?;
        studio.collections.ensure(project, TABLE, spec, None, &system).await?;
    }
    if !studio.records.list(project, TABLE, &system).await?.is_empty() {
        return Ok(());
    }
    // Kept as its first row: two at once give it once.
    studio.records.keep((project, TABLE, 1), fenced::first_row(), &system, None).await.map(|_| ())
}

/// Gives a project with a board the table of what its commands are shown,
/// beside the board: each as its board is made, and every one there is as
/// the node starts.
pub async fn follow_boards(journal: Journal, studio: Studio) {
    let mut heard = journal.follow_every(journal.now(), "collection.ensured");
    for project in studio.projects.list().await.unwrap_or_default() {
        if matches!(studio.collections.find(&project.id, studio::board::BOARD).await, Ok(Some(_))) {
            let _ = given(&studio, &project.id).await;
        }
    }
    while let Ok(event) = heard.next().await {
        if event.data.get("name").and_then(Value::as_str) != Some(studio::board::BOARD) {
            continue;
        }
        if let Some(project) = event.data.get("project").and_then(Value::as_str) {
            let _ = given(&studio, project).await;
        }
    }
}
