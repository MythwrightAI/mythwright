//! A workspace's tree, as whoever does not open the workspace reads and changes it (card 1872; decision 0012, D8 and
//! D9): of one they are not shown, nothing is read or done, and it is refused as one nobody has; of one they are only
//! shown, because they open a project of it, no folder is there in which they may see nothing, and they arrange nothing;
//! and for its own people and for whoever opens everything it is as it always was, but that they may unlink a link that
//! is gone for good.
//!
//! Grace is one of the people of `Front` (`front`), and opens `yard`, which is in `Back Office` (`back-office`); `till`
//! is beside it there, which she does not open. `The Vault` (`the-vault`), with `shop`, she is not shown. Over a journal
//! in memory, with an engine and agents that run nothing.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::Arc;

use journal::{Db, EventQuery, Journal, Logs};
use kernel::{ErrorKind, ManualClock, Opens, Principal, PrincipalKind};
use resources::Handles;
use resources::events::ARRANGED;
use serde_json::{Value, json};
use studio::workspaces::TREE;

struct Rig {
    handles: Handles,
    hosting: hosting::Hosting,
    dir: PathBuf,
}

impl Drop for Rig {
    fn drop(&mut self) {
        self.handles.engine.halt();
        self.handles.agents.halt();
        self.handles.studio.halt();
        self.hosting.halt();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn ada() -> Principal {
    Principal {
        kind: PrincipalKind::User,
        id: "ada".into(),
        name: "Ada".into(),
        scopes: vec!["*".into()],
        key: None,
        held_back: Vec::new(),
        opens: Opens::Every,
    }
}

/// Somebody who holds what arranging takes, opens these projects, and is one of the people of these workspaces.
fn opening(projects: &[&str], workspaces: &[&str]) -> Principal {
    let set = |of: &[&str]| of.iter().map(|one| one.to_string()).collect::<BTreeSet<_>>();
    Principal {
        id: "grace".into(),
        name: "Grace".into(),
        scopes: ["projects:read", "projects:write", "records:read", "channels:read"]
            .map(String::from)
            .to_vec(),
        opens: Opens::Only { projects: set(projects), workspaces: set(workspaces) },
        ..ada()
    }
}

fn grace() -> Principal {
    opening(&["yard"], &["front"])
}

async fn handles(journal: &Journal, dir: &std::path::Path) -> (Handles, hosting::Hosting) {
    let sealed = || link::own::Own::open(dir).unwrap().at_rest();
    let logs = Logs::new(dir.join("logs"));
    let studio = studio::Studio::open(
        journal.clone(),
        Db::memory().unwrap(),
        dir.join("projects"),
        dir.join("attached"),
    )
    .await
    .unwrap();
    let hosting = hosting::Hosting::new(journal.clone(), logs.clone(), dir.join("run")).await.unwrap();
    let config = agents::Config {
        api_url: "http://127.0.0.1:7700".into(),
        home: dir.join("slots"),
        bin: dir.join("bin"),
        program: None,
        default_adapter: None,
        extensions: dir.join("extensions"),
        offered: None,
        signins: dir.join("signins"),
        seal: sealed(),
        data: dir.to_path_buf(),
        // Never the home of whoever runs the tests.
        user_home: Some(dir.join("home")),
    };
    let agents =
        agents::Agents::open(journal.clone(), studio.clone(), hosting.clone(), config).await.unwrap();
    let engine = runner::Engine::new(journal.clone(), logs, runner::Registry::new()).await.unwrap();
    let kept = modules::Kept::open(journal.clone(), Arc::new(modules::Loader::new())).await.unwrap();
    let shaped = shaped::Shaped::open(shaped::Handed {
        journal: journal.clone(),
        studio: studio.clone(),
        engine: engine.clone(),
        agents: agents.clone(),
        kept: Arc::new(kept),
        packages: None,
        gives: false,
    })
    .await
    .unwrap();
    (Handles { journal: journal.clone(), studio, engine, agents, shaped, secrets: None }, hosting)
}

/// The three workspaces, the two Grace is not one of the people of arranged already.
async fn laid_out() -> Rig {
    let journal = Journal::memory(Arc::new(ManualClock::new())).await.unwrap();
    let dir =
        PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("resources-{}", &kernel::id::secret()[..12]));
    std::fs::create_dir_all(&dir).unwrap();
    let (handles, hosting) = handles(&journal, &dir).await;
    for (workspace, id, projects) in [
        ("Front", "front", vec!["Mill"]),
        ("Back Office", "back-office", vec!["Yard", "Till"]),
        ("The Vault", "the-vault", vec!["Shop"]),
    ] {
        assert_eq!(handles.studio.workspaces.create(workspace, &ada()).await.unwrap().id, id);
        for project in projects {
            handles.studio.projects.create_in(project, None, &ada(), true, Some(id)).await.unwrap();
        }
    }
    let back_office = json!({ "nth": 3, "next": 8, "items": [
        { "folder": "w1", "name": "Outside", "items": [
            { "folder": "w2", "name": "Racks", "items": [{ "thing": "project:yard" }] },
            { "folder": "w3", "name": "Layoffs", "items": [] },
        ] },
        { "folder": "w4", "name": "Takings", "items": [
            { "folder": "w5", "name": "Skimmed", "items": [{ "thing": "project:till" }] },
        ] },
        { "folder": "w6", "name": "Lawsuit", "items": [{ "thing": "link:project:shop" }] },
        // Of a project gone for good, and of one that was moved to another workspace.
        { "folder": "w7", "name": "Closed", "items": [{ "thing": "link:project:den" }, { "thing": "project:mill" }] },
    ] });
    let vault = json!({ "nth": 2, "next": 2, "items": [
        { "folder": "w1", "name": "Merger", "items": [{ "thing": "project:shop" }, { "thing": "link:project:den" }] },
    ] });
    for (id, tree) in [("back-office", back_office), ("the-vault", vault)] {
        journal.kv_set(TREE, id, &tree).await.unwrap();
    }
    Rig { handles, hosting, dir }
}

impl Rig {
    async fn arrange(&self, workspace: &str, op: Value, who: &Principal) -> kernel::Result<Value> {
        self.handles.arrange(workspace, &op, &[], who).await
    }

    /// How `workspace` is arranged as it is kept, and how many times a workspace was said to be arranged.
    async fn stands(&self, workspace: &str) -> (Option<Value>, usize) {
        let query = EventQuery { topics: ARRANGED.into(), limit: 1_000, ..Default::default() };
        let said = self.handles.journal.read(query).await.unwrap().len();
        (self.handles.journal.kv_get(TREE, workspace).await.unwrap(), said)
    }
}

/// The folders by name and the things by key, depth first, each under how deep it is.
fn drawn(items: &Value) -> Vec<String> {
    let mut out = Vec::new();
    for item in items.as_array().unwrap() {
        match item["name"].as_str() {
            Some(name) => {
                out.push(name.to_string());
                out.extend(drawn(&item["items"]).into_iter().map(|one| format!("  {one}")));
            }
            None => out.push(item["thing"].as_str().unwrap().to_string()),
        }
    }
    out
}

const WHOLE: [&str; 9] = [
    "Outside",
    "  Racks",
    "    project:yard",
    "  Layoffs",
    "Takings",
    "  Skimmed",
    "    project:till",
    "Lawsuit",
    "  link:project:shop",
];

#[tokio::test]
async fn the_tree_of_a_workspace_somebody_is_not_shown_is_neither_read_nor_changed_and_is_as_one_nobody_has()
{
    let rig = laid_out().await;
    let was = rig.stands("the-vault").await;
    let ops = [
        json!({ "op": "folder", "name": "Mine" }),
        json!({ "op": "folder", "name": "Mine", "into": "w1" }),
        json!({ "op": "name", "folder": "w1", "name": "Known" }),
        json!({ "op": "move", "nodes": ["w1"] }),
        json!({ "op": "move", "nodes": ["project:shop"] }),
        json!({ "op": "link", "address": "project:yard" }),
        json!({ "op": "unlink", "link": "link:project:den" }),
        // Wrong in itself, which is not said before the workspace is asked.
        json!({ "op": "folder", "name": " " }),
        json!({ "op": "link", "address": "shop" }),
        json!({ "op": "spin" }),
    ];
    let mut told = Vec::new();
    for said in ["the-vault", "The Vault", "the-attic", "The Attic"] {
        let nowhere = (ErrorKind::NotFound, format!("there is no workspace `{said}`"));
        let mut answers = vec![("read".to_string(), rig.handles.tree(said, &grace()).await)];
        for op in &ops {
            answers.push((op.to_string(), rig.arrange(said, op.clone(), &grace()).await));
        }
        for (asked, answer) in answers {
            match answer {
                Err(refused) if (refused.kind, refused.message.clone()) == nowhere => {}
                other => told.push(format!("{said}, {asked}: {other:?}")),
            }
        }
    }
    assert!(told.is_empty(), "{told:#?}");
    assert_eq!(rig.stands("the-vault").await, was, "it is as it was, and nothing is said");
    assert_eq!(rig.stands("the-attic").await.0, None);
}

#[tokio::test]
async fn whoever_is_only_shown_a_workspace_is_handed_no_folder_in_which_they_may_see_nothing() {
    let rig = laid_out().await;
    let hers = ["Outside", "  Racks", "    project:yard"];
    for said in ["back-office", "Back Office"] {
        let tree = rig.handles.tree(said, &grace()).await.unwrap();
        assert_eq!(drawn(&tree["items"]), hers, "{tree}");
        // What its links that are gone for good named is its people's to know.
        assert_eq!((&tree["workspace"], &tree["gone"]), (&json!("back-office"), &json!([])), "{tree}");
    }
}

#[tokio::test]
async fn whoever_is_only_shown_a_workspace_arranges_nothing_of_it_and_a_folder_they_guess_answers_as_none() {
    let rig = laid_out().await;
    let was = rig.stands("back-office").await;
    let mut told = Vec::new();
    for said in ["back-office", "Back Office"] {
        let mut answers = Vec::new();
        for op in [
            json!({ "op": "folder", "name": "Mine" }),
            json!({ "op": "folder", "name": "Mine", "into": "w2" }),
            json!({ "op": "link", "address": "project:yard" }),
            json!({ "op": "move", "nodes": ["project:yard"] }),
            // Folders she is not shown, each beside one there is not.
            json!({ "op": "name", "folder": "w3", "name": "Known" }),
            json!({ "op": "name", "folder": "w99", "name": "Known" }),
            json!({ "op": "move", "nodes": ["w3"] }),
            json!({ "op": "move", "nodes": ["w99"] }),
            json!({ "op": "link", "address": "project:yard", "into": "w3" }),
            json!({ "op": "link", "address": "project:yard", "into": "w99" }),
            json!({ "op": "unlink", "link": "link:project:den" }),
            json!({ "op": "unlink", "link": "link:project:attic" }),
            // Wrong in itself, which is not said before she is asked.
            json!({ "op": "folder", "name": " " }),
            json!({ "op": "spin" }),
        ] {
            match rig.arrange(said, op.clone(), &grace()).await {
                Err(refused) if refused.kind == ErrorKind::Denied => answers.push(refused.message),
                other => told.push(format!("{said}, {op}: {other:?}")),
            }
        }
        answers.dedup();
        let shown = format!("you open a project of the workspace `{said}` and not the workspace itself");
        for answer in &answers {
            if answers.len() > 1 || !answer.starts_with(&shown) || !answer.contains("ask one of its people") {
                told.push(format!("{said}: {answer}"));
            }
        }
    }
    assert!(told.is_empty(), "{told:#?}");
    assert_eq!(rig.stands("back-office").await, was, "it is as it was, its `nth` too, and nothing is said");
}

#[tokio::test]
async fn a_link_gone_for_good_is_unlinked_by_whoever_opens_the_workspace_and_no_other_they_may_not_follow() {
    for who in [opening(&["yard"], &["back-office"]), ada()] {
        let rig = laid_out().await;
        let unlink = async |link: &str| {
            let op = json!({ "op": "unlink", "link": link });
            rig.arrange("Back Office", op, &who).await.map_err(|refused| (refused.kind, refused.message))
        };
        let nothing = |at: &str| Err((ErrorKind::NotFound, format!("there is nothing at `{at}`")));
        let was = rig.stands("back-office").await;
        // One the tree does not have, and what is no link of it.
        assert_eq!(unlink("link:project:attic").await, nothing("project:attic"));
        assert_eq!(unlink("project:den").await, nothing("project:den"));
        if who.opens != Opens::Every {
            // One that is there and hidden from them is no more told than one that is nowhere.
            assert_eq!(unlink("link:project:shop").await, nothing("project:shop"));
        }
        assert_eq!(rig.stands("back-office").await, was);

        let tree = unlink("link:project:den").await.unwrap();
        assert_eq!((&tree["nth"], &tree["gone"]), (&json!(4), &json!([])), "{tree}");
        let (kept, said) = rig.stands("back-office").await;
        let kept = kept.unwrap().to_string();
        assert!(!kept.contains("project:den") && kept.contains("link:project:shop"), "{kept}");
        assert_eq!(said, was.1 + 1);
        // Unlinked already, it is one the tree does not have.
        assert_eq!(unlink("link:project:den").await, nothing("project:den"));
    }
}

#[tokio::test]
async fn the_people_of_a_workspace_read_every_folder_of_it_and_change_it_as_they_always_did() {
    let rig = laid_out().await;
    let whole: Vec<String> = WHOLE.iter().map(|one| one.to_string()).chain(["Closed".into()]).collect();
    let but = |keys: &[&str]| -> Vec<String> {
        whole.iter().filter(|one| !keys.contains(&one.trim())).cloned().collect()
    };
    for (who, seen) in [
        (ada(), whole.clone()),
        (opening(&["yard", "till"], &["back-office"]), but(&["link:project:shop"])),
        (opening(&["yard"], &["back-office"]), but(&["link:project:shop", "project:till"])),
        (opening(&[], &["back-office"]), but(&["link:project:shop", "project:till", "project:yard"])),
    ] {
        let tree = rig.handles.tree("Back Office", &who).await.unwrap();
        assert_eq!(drawn(&tree["items"]), seen, "{:?}", who.opens);
        assert_eq!(tree["gone"], json!(["link:project:den"]), "{:?}", who.opens);
    }
    for (nth, who) in [(3, ada()), (4, opening(&[], &["the-vault"]))] {
        let (_, said) = rig.stands("the-vault").await;
        let folder = json!({ "op": "folder", "name": format!("Plans {nth}") });
        let made = rig.arrange("The Vault", folder, &who).await.unwrap();
        assert_eq!(made["nth"], nth, "{made}");
        assert!(drawn(&made["items"]).contains(&format!("Plans {nth}")), "{made}");
        assert_eq!(rig.stands("the-vault").await.1, said + 1);
    }
}
