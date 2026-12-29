//! A name that is a project's already, refused (`projects::created`, `projects::renamed`): who opens that project is
//! told which it is and who made it, and anybody else that the name is taken and nothing more, in one sentence
//! whatever of the hidden project the name is (its name, its id, an id it had, a folder held for it).
//!
//! Grace opens `yard` alone. Hidden from her are `shop`, `front`, which is called something else than its id, and
//! `store`, which was `depot` before. Ada opens them all.

use std::path::PathBuf;
use std::sync::Arc;

use journal::Journal;
use kernel::{Error, ErrorKind, ManualClock, Opens, Principal, PrincipalKind};
use projects::Projects;
use serde_json::json;

struct Rig {
    projects: Projects,
    root: PathBuf,
}

/// Somebody who may do anything to the projects they open, and opens these.
fn somebody(name: &str, opens: Opens) -> Principal {
    let (id, name) = (name.to_lowercase(), name.to_string());
    Principal { kind: PrincipalKind::User, id, name, opens, ..Principal::system() }
}

fn ada() -> Principal {
    somebody("Ada", Opens::Every)
}

fn grace() -> Principal {
    somebody("Grace", Opens::project("yard"))
}

async fn rig() -> Rig {
    let journal = Journal::memory(Arc::new(ManualClock::new())).await.unwrap();
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("projects-taken").join(kernel::id::secret());
    let projects = Projects::open(journal.clone(), &root).await.unwrap();
    for name in ["Yard", "Shop", "Front", "Store"] {
        projects.create(name, None, &ada()).await.unwrap();
    }
    projects.rename("front", "Corner Window", &ada()).await.unwrap();
    // As a start leaves an id once its files were carried (`folders::renamed`): `store` was `depot`.
    let carried = json!({ "to": "store", "by": "user:ada", "carried": {} });
    journal.kv_set(projects::newid::RENAMING, "depot", &carried).await.unwrap();
    assert_eq!(projects.finish_new_ids().await.len(), 1);
    assert_eq!(projects.former("depot").as_deref(), Some("store"));
    Rig { projects, root }
}

impl Rig {
    /// Why `who` makes no project called `name`: and nothing was made, neither a row nor a folder.
    async fn made(&self, name: &str, who: &Principal) -> Error {
        let before = self.there().await;
        let why = self.projects.create(name, None, who).await.unwrap_err();
        assert_eq!(self.there().await, before, "`{name}` made something");
        why
    }

    /// Why `who` does not call `yard` `name`: and it is called what it was.
    async fn called(&self, name: &str, who: &Principal) -> Error {
        let before = self.there().await;
        let why = self.projects.rename("yard", name, who).await.unwrap_err();
        assert_eq!(self.there().await, before, "`{name}` changed something");
        why
    }

    /// Every project by its id and name, and every folder where they are made.
    async fn there(&self) -> (Vec<(String, String)>, Vec<String>) {
        let listed = self.projects.list().await.unwrap();
        let mut folders: Vec<String> = std::fs::read_dir(&self.root)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        folders.sort();
        (listed.into_iter().map(|one| (one.id, one.name)).collect(), folders)
    }
}

/// All that whoever does not open the project is told, `name` as they said it.
fn only_taken(why: &Error, name: &str) {
    assert_eq!(why.message, format!("`{}` is taken: call this one something else", name.trim()));
    assert_eq!(why.kind, ErrorKind::Conflict);
}

/// Each way a hidden project has a name: its name and its id, each in other letters, a name that is not its id,
/// the id that is not its name, and the id it had.
const HIDDEN: [&str; 7] = ["Shop", "shop", "  SHOP ", "corner window", "Front", "Depot", "depot"];

#[tokio::test]
async fn whoever_does_not_open_the_project_that_has_a_name_is_told_that_it_is_taken_and_nothing_more() {
    let rig = rig().await;
    for name in HIDDEN {
        only_taken(&rig.made(name, &grace()).await, name);
    }
    for name in ["Shop", " shop ", "SHOP", "Corner Window", "store"] {
        only_taken(&rig.called(name, &grace()).await, name);
    }
}

#[tokio::test]
async fn a_key_held_to_one_project_is_told_no_more_though_its_person_opens_the_others() {
    let rig = rig().await;
    let held = Principal { key: Some("held".into()), opens: Opens::project("yard"), ..ada() };
    for name in HIDDEN {
        only_taken(&rig.made(name, &held).await, name);
    }
    only_taken(&rig.called("Shop", &held).await, "Shop");
}

#[tokio::test]
async fn whoever_opens_the_project_that_has_a_name_is_told_which_it_is_and_who_made_it() {
    let rig = rig().await;
    // Ada, who opens them all, and a member of `shop` alone, who is told of `shop` and of no other.
    let member = somebody("Mary", Opens::project("shop"));
    for who in [&ada(), &member] {
        for name in ["Shop", "shop", "  SHOP "] {
            let why = rig.made(name, who).await;
            assert_eq!(
                why.message,
                format!(
                    "`{}` is taken: there is already a project Shop (`shop`, made by user:ada). Call this one \
                     something else, or open that one",
                    name.trim()
                )
            );
            assert_eq!(why.kind, ErrorKind::Conflict);
        }
        let why = rig.called("SHOP", who).await;
        assert_eq!(why.message, "another project is called SHOP (`shop`): call this one something else");
        assert_eq!(why.kind, ErrorKind::Conflict);
    }
    for name in ["corner window", "Front"] {
        let why = rig.made(name, &ada()).await.message;
        assert!(why.contains("already a project Corner Window (`front`, made by user:ada)"), "{why}");
        only_taken(&rig.made(name, &member).await, name);
    }
    let why = rig.made("Depot", &ada()).await;
    assert_eq!(why.message, projects::newid::taken_before("depot", "store"));
    assert_eq!(why.kind, ErrorKind::Conflict);
    only_taken(&rig.made("Depot", &member).await, "Depot");
}

/// A project whose folder is held and whose row is not there: one that is just being made, say.
#[tokio::test]
async fn a_folder_held_with_no_row_is_a_taken_name_to_whoever_does_not_open_it() {
    let rig = rig().await;
    let db = rig.projects.journal().db();
    db.call(|connection| connection.execute("DELETE FROM projects WHERE id = 'shop'", [])).await.unwrap();
    only_taken(&rig.made("Shop", &grace()).await, "Shop");
    let why = rig.made("Shop", &ada()).await;
    assert_eq!(why.message, "there is already a project `shop`: call this one something else");
    assert_eq!(why.kind, ErrorKind::Conflict);
}
