//! A project's file posted in a channel of no project (`served::attachments`): read through the message by whoever
//! opens the project and by nobody else, who is handed the file's own name and no more of it; and a copy, read by
//! everybody who reads the channel (decision 0012).

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::Arc;

use journal::{Db, Journal};
use kernel::{ErrorKind, ManualClock, Opens, Principal, PrincipalKind};
use serde_json::{Value, json};
use served::attachments::{bytes_of, file_of, recognised, seen_all, to_project, view};
use studio::{Belongs, Channel, Message, Studio};
use talk::Place;

/// Projects `shop` and `yard`, and `digging`, a channel of the workspace both are read from: Ada opens everything,
/// Grace `yard` and the workspace.
struct Dug {
    studio: Studio,
    dir: PathBuf,
    digging: Channel,
    ada: Principal,
    grace: Principal,
}

impl Drop for Dug {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn person(id: &str, opens: Opens) -> Principal {
    let scopes = ["channels:read", "channels:write", "projects:read", "projects:write"];
    Principal {
        kind: PrincipalKind::User,
        id: id.into(),
        name: id.into(),
        scopes: scopes.iter().map(|scope| scope.to_string()).collect(),
        key: None,
        held_back: Vec::new(),
        opens,
    }
}

async fn dug() -> Dug {
    let journal = Journal::memory(Arc::new(ManualClock::new())).await.unwrap();
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(kernel::id::secret());
    let (projects, attachments) = (dir.join("projects"), dir.join("attachments"));
    let studio = Studio::open(journal, Db::memory().unwrap(), projects, attachments).await.unwrap();
    let by = Principal::system();
    for project in ["shop", "yard"] {
        studio.projects.create(project, None, &by).await.unwrap();
        for name in ["plan.md", "plan.html"] {
            write(&studio, project, name, &format!("the {project} opens at nine"));
        }
    }
    let lab = studio.workspaces.create("lab", &by).await.unwrap();
    let digging = studio.channels.create("digging", None, "", &by).await.unwrap();
    let digging = studio.workspaces.place_channel(&digging.id, Belongs::Workspace("lab"), &by).await.unwrap();
    let opens =
        Opens::Only { projects: BTreeSet::from(["yard".to_string()]), workspaces: BTreeSet::from([lab.id]) };
    Dug { studio, dir, digging, ada: person("ada", Opens::Every), grace: person("grace", opens) }
}

fn write(studio: &Studio, project: &str, name: &str, text: &str) {
    std::fs::write(at(studio, project, name), text).unwrap();
}

fn at(studio: &Studio, project: &str, name: &str) -> PathBuf {
    studio.projects.dir_of(project).unwrap().join(name)
}

impl Dug {
    /// `name` of `project` posted by `by`, as the route posts what is attached: the project's file where it is
    /// recognised as one, unless a copy is asked for.
    async fn posts(&self, by: &Principal, project: &str, name: &str, copy: bool) -> Message {
        let channels = &self.studio.channels;
        let from = at(&self.studio, project, name);
        let bytes = std::fs::read(&from).unwrap();
        let reader = channels.may_write(&self.digging.id, by).await.unwrap();
        let file = match copy {
            true => None,
            false => recognised(&self.studio, by, &self.digging, from.to_str().unwrap(), &bytes).await,
        };
        let files = &channels.attachments;
        let kept = match file {
            Some((project, path)) => {
                files.add_file(&reader, &self.digging.id, &by.actor(), &project, &path).await
            }
            None => files.add(&reader, &self.digging.id, by, name, None, bytes).await,
        };
        let with = [kept.unwrap().id];
        let place = Place { attachments: &with, ..Place::default() };
        channels.post_at(&self.digging.id, by, "the plan", place).await.unwrap()
    }

    /// The message as `who` is handed it.
    async fn read(&self, who: &Principal, id: &str) -> Value {
        let reader = self.studio.channels.may_read(&self.digging.id, who).await.unwrap();
        let mut one = [self.studio.channels.message(&reader, id).await.unwrap()];
        seen_all(&self.studio, who, &mut one).await;
        json!(one[0])
    }
}

/// Nothing of where the file is, nor of what it holds.
fn says_nothing(said: &str, name: &str) {
    for word in ["shop", "nine", "ten"] {
        assert!(!said.replace(name, "…").contains(word), "`{word}` of {name}: {said}");
    }
}

#[tokio::test]
async fn a_projects_file_is_read_through_a_message_only_by_whoever_opens_the_project() {
    let dug = dug().await;
    for name in ["plan.md", "plan.html"] {
        let said = dug.posts(&dug.ada, "shop", name, false).await;
        let id = said.attachments[0].id.clone();
        let hers = dug.read(&dug.ada, &said.id).await;
        assert_eq!(
            hers["attachments"][0]["file"],
            json!({ "project": "shop", "path": name, "state": "there" }),
            "{hers}"
        );
        assert_eq!(hers["attachments"][0]["size"], json!("the shop opens at nine".len()));

        for now in ["the shop opens at nine", "the shop opens at ten, by the back door"] {
            write(&dug.studio, "shop", name, now);
            let read = dug.read(&dug.grace, &said.id).await;
            assert_eq!(read["body"], json!("the plan"), "the message itself is whole");
            let attached = &read["attachments"][0];
            assert_eq!((&attached["name"], &attached["size"]), (&json!(name), &json!(0)), "{read}");
            assert_eq!(attached["file"], json!({ "state": "kept" }), "{read}");
            says_nothing(&read.to_string(), name);
        }
        let (found, _) = dug.studio.channels.attached(&id, &dug.grace).await.unwrap();
        let mut refused = vec![
            bytes_of(&dug.studio, &dug.grace, &found).await.unwrap_err(),
            file_of(&dug.studio, &dug.grace, &id, None).await.unwrap_err(),
            to_project(&dug.studio, &dug.grace, &id, "yard", "taken.md").await.unwrap_err(),
        ];
        if name == "plan.html" {
            refused.push(view(&dug.studio, &dug.grace, &id, false).await.unwrap_err());
        }
        // As much where the file is there no longer: that it went is not said either.
        std::fs::remove_file(at(&dug.studio, "shop", name)).unwrap();
        let gone = bytes_of(&dug.studio, &dug.grace, &found).await.unwrap_err();
        assert_eq!((gone.kind, &gone.message), (refused[0].kind, &refused[0].message));
        assert_eq!(refused[0].kind, ErrorKind::Denied);
        assert_eq!(
            dug.read(&dug.grace, &said.id).await["attachments"][0]["file"],
            json!({ "state": "kept" })
        );
        for why in refused {
            says_nothing(&why.message, name);
        }
    }
}

#[tokio::test]
async fn a_copy_is_read_as_it_was_by_everybody_who_reads_the_channel() {
    let dug = dug().await;
    let said = dug.posts(&dug.ada, "shop", "plan.md", true).await;
    write(&dug.studio, "shop", "plan.md", "the shop opens at ten");
    let read = dug.read(&dug.grace, &said.id).await;
    let attached = &read["attachments"][0];
    assert_eq!(attached["size"], json!("the shop opens at nine".len()), "{read}");
    assert!(attached["file"].is_null(), "{read}");
    let kept = dug.studio.channels.attached(&said.attachments[0].id, &dug.grace).await.unwrap().1;
    assert_eq!(std::fs::read(kept).unwrap(), b"the shop opens at nine");
    file_of(&dug.studio, &dug.grace, &said.attachments[0].id, None).await.unwrap();
}

#[tokio::test]
async fn whoever_posts_names_a_file_only_of_a_project_they_open_and_posts_a_copy_of_any_other() {
    let dug = dug().await;
    // She holds the right bytes and knows where they are, and does not open the project.
    let said = dug.posts(&dug.grace, "shop", "plan.md", false).await;
    assert_eq!(said.attachments[0].file, None, "{said:?}");
    write(&dug.studio, "shop", "plan.md", "the shop opens at ten");
    let kept = dug.studio.channels.attached(&said.attachments[0].id, &dug.grace).await.unwrap().1;
    assert_eq!(std::fs::read(kept).unwrap(), b"the shop opens at nine");
    // One of a project she opens is posted as that file, as it was.
    let said = dug.posts(&dug.grace, "yard", "plan.md", false).await;
    let file = dug.read(&dug.grace, &said.id).await["attachments"][0]["file"].clone();
    assert_eq!(file, json!({ "project": "yard", "path": "plan.md", "state": "there" }));
}
