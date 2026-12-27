//! Where a channel is to be made or moved, as whoever asks may say it (`channelled::opened`): a project they do not
//! open and a workspace they are not shown are answered as one nobody has, status and words.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::Arc;

use journal::{Db, Journal};
use kernel::{ErrorKind, ManualClock, Opens, Principal, PrincipalKind};
use serde_json::json;
use studio::{Belongs, Studio};

/// The workspaces `front`, with the project `yard`, and `back-office` (called `Back Office`), with the project `shop`.
struct Rig {
    studio: Studio,
    journal: Journal,
    dir: PathBuf,
}

impl Drop for Rig {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

impl Rig {
    async fn new() -> Rig {
        let journal = Journal::memory(Arc::new(ManualClock::new())).await.unwrap();
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("channelled-{}", &kernel::id::secret()[..12]));
        std::fs::create_dir_all(&dir).unwrap();
        let (projects, attachments) = (dir.join("projects"), dir.join("attachments"));
        let studio =
            Studio::open(journal.clone(), Db::memory().unwrap(), projects, attachments).await.unwrap();
        for (workspace, project) in [("Front", "Yard"), ("Back Office", "Shop")] {
            let made = studio.workspaces.create(workspace, &ada()).await.unwrap();
            studio.projects.create(project, None, &ada()).await.unwrap();
            let project = project.to_lowercase();
            studio.workspaces.place_project(&project, Some(&made.id), &ada()).await.unwrap();
        }
        Rig { studio, journal, dir }
    }

    /// What `who` is answered: the id of the place, or how it is refused and in which words.
    async fn asked(
        &self,
        belongs: Belongs<'_>,
        who: &Principal,
    ) -> Result<Option<String>, (ErrorKind, String)> {
        channelled::opened(&self.studio, belongs, who)
            .await
            .map_err(|refused| (refused.kind, refused.message))
    }
}

fn person(name: &str, opens: Opens) -> Principal {
    Principal {
        kind: PrincipalKind::User,
        id: name.to_lowercase(),
        name: name.into(),
        scopes: vec!["*".into()],
        key: None,
        held_back: Vec::new(),
        opens,
    }
}

/// Who opens everything.
fn ada() -> Principal {
    person("Ada", Opens::Every)
}

/// Who opens these projects, and is a member of these workspaces.
fn grace(projects: &[&str], workspaces: &[&str]) -> Principal {
    let set = |of: &[&str]| of.iter().map(|one| one.to_string()).collect::<BTreeSet<_>>();
    person("Grace", Opens::Only { projects: set(projects), workspaces: set(workspaces) })
}

fn nowhere(kind: &str, said: &str) -> Result<Option<String>, (ErrorKind, String)> {
    Err((ErrorKind::NotFound, format!("there is no {kind} `{said}`")))
}

#[tokio::test]
async fn a_place_that_is_opened_is_answered_by_its_id_and_nothing_said_by_nothing() {
    let rig = Rig::new().await;
    let grace = grace(&["yard"], &["front"]);
    for who in [&ada(), &grace] {
        assert_eq!(rig.asked(Belongs::Nothing, who).await, Ok(None));
        assert_eq!(rig.asked(Belongs::Project("yard"), who).await, Ok(Some("yard".into())));
        for said in ["front", "Front"] {
            assert_eq!(rig.asked(Belongs::Workspace(said), who).await, Ok(Some("front".into())), "{said}");
        }
    }
    assert_eq!(rig.asked(Belongs::Project("shop"), &ada()).await, Ok(Some("shop".into())));
    assert_eq!(rig.asked(Belongs::Workspace("Back Office"), &ada()).await, Ok(Some("back-office".into())));
}

#[tokio::test]
async fn a_place_that_is_not_opened_is_answered_as_one_nobody_has_in_the_words_it_was_asked_by() {
    let rig = Rig::new().await;
    let grace = grace(&["yard"], &["front"]);
    for said in ["shop", "attic"] {
        assert_eq!(rig.asked(Belongs::Project(said), &grace).await, nowhere("project", said));
    }
    // By its name too, which is never answered with its id.
    for said in ["back-office", "Back Office", "attic", "The Attic"] {
        assert_eq!(rig.asked(Belongs::Workspace(said), &grace).await, nowhere("workspace", said));
    }
    // Who opens everything is told the same of what is not there.
    assert_eq!(rig.asked(Belongs::Project("attic"), &ada()).await, nowhere("project", "attic"));
    assert_eq!(rig.asked(Belongs::Workspace("attic"), &ada()).await, nowhere("workspace", "attic"));
}

#[tokio::test]
async fn a_workspace_is_shown_to_whoever_opens_a_project_of_it_as_the_list_of_workspaces_shows_it() {
    let rig = Rig::new().await;
    let grace = grace(&["yard"], &[]);
    assert_eq!(rig.asked(Belongs::Workspace("front"), &grace).await, Ok(Some("front".into())));
    assert_eq!(
        rig.asked(Belongs::Workspace("back-office"), &grace).await,
        nowhere("workspace", "back-office")
    );
}

#[tokio::test]
async fn an_id_a_project_had_says_the_one_it_has_now_only_to_whoever_opens_everything() {
    let rig = Rig::new().await;
    // `barn` became `shop`, as a start leaves it once it has carried the files.
    let note = json!({ "to": "shop", "by": "user:ada", "carried": {} });
    rig.journal.kv_set("project.renaming", "barn", &note).await.unwrap();
    assert_eq!(rig.studio.projects.finish_new_ids().await.len(), 1);
    let (kind, words) = rig.asked(Belongs::Project("barn"), &ada()).await.unwrap_err();
    assert_eq!(kind, ErrorKind::NotFound);
    assert!(words.contains("it is `shop` now"), "{words}");
    let grace = grace(&["yard"], &["front"]);
    assert_eq!(rig.asked(Belongs::Project("barn"), &grace).await, nowhere("project", "barn"));
}
