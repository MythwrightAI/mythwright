//! A document's blocks, asked for by somebody who does not open its project (decision 0012): its runs, a run of one, its
//! hidden tests read and changed all answer as for a project that is not there, and nothing is run or kept. Nothing is
//! run here for whoever opens it either: the runners these tests say are none, and what is asked past the door is told so.

use std::path::PathBuf;
use std::sync::Arc;

use extensions::runners::Runners;
use journal::{Db, Journal, Logs};
use kernel::{ErrorKind, ManualClock, Opens, Principal, PrincipalKind};
use ran::{Asked, Ran, Runs};
use serde_json::Value;
use studio::Studio;

const NOTE: &str = "# Rates\n\n```python tests=rate\nprint('of the shop')\n```\n";
const TESTS: &str = "assert rate(2) == 4\n";

/// `shop` and `yard`, each with a document that holds a block and its hidden tests, and `barn`, with none. Ada opens
/// every project, Grace `yard` alone; both hold the same.
struct Made {
    ran: Ran,
    dir: PathBuf,
    ada: Principal,
    grace: Principal,
}

impl Drop for Made {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn person(id: &str, opens: Opens) -> Principal {
    let scopes = ["projects:read", "projects:write", "extensions:runs"];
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

async fn made() -> Made {
    let journal = Journal::memory(Arc::new(ManualClock::new())).await.unwrap();
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(kernel::id::secret());
    let (projects, attachments) = (dir.join("projects"), dir.join("attachments"));
    let studio = Studio::open(journal.clone(), Db::memory().unwrap(), projects, attachments).await.unwrap();
    for project in ["shop", "yard", "barn"] {
        studio.projects.create(project, None, &Principal::system()).await.unwrap();
    }
    for project in ["shop", "yard"] {
        std::fs::write(studio.projects.dir_of(project).unwrap().join("rates.md"), NOTE).unwrap();
    }
    let logs = Logs::new(dir.join("logs"));
    let hosting = hosting::Hosting::new(journal.clone(), logs, dir.join("run")).await.unwrap();
    let finder: ran::Finder =
        Arc::new(|_| Ok(Some(Runs { package: "runs".into(), runners: Runners::default() })));
    let ran =
        Ran::open(journal, studio, hosting, finder, dir.join("scratch"), dir.join("data")).await.unwrap();
    let (ada, grace) = (person("ada", Opens::Every), person("grace", Opens::project("yard")));
    for project in ["shop", "yard"] {
        ran.set_tests(&page(project, "rates.md"), "rate", TESTS, &ada).await.unwrap();
    }
    Made { ran, dir, ada, grace }
}

fn page(project: &str, path: &str) -> String {
    format!("file:{project}:{path}")
}

fn block(page: &str) -> Asked {
    Asked { page: page.to_string(), allow: vec!["open".into(), "theirs".into()], ..Asked::default() }
}

/// How each door answers `who` of `page`.
async fn answers(ran: &Ran, page: &str, who: &Principal) -> Vec<kernel::Result<Value>> {
    vec![
        ran.runs(page, who).await,
        ran.run(block(page), who).await,
        ran.tests(page, who).await,
        ran.set_tests(page, "rate", "assert True\n", who).await,
        ran.set_tests(page, "mine", "assert True\n", who).await,
    ]
}

#[tokio::test]
async fn a_document_of_a_project_not_opened_answers_every_door_as_one_of_no_project() {
    let made = made().await;
    for project in ["shop", "barn", "nowhere"] {
        for path in ["rates.md", "gone.md", "../out.md"] {
            for (at, answer) in
                answers(&made.ran, &page(project, path), &made.grace).await.into_iter().enumerate()
            {
                let refused = answer.expect_err("she does not open it");
                assert_eq!(
                    (refused.kind, refused.message),
                    (ErrorKind::NotFound, format!("there is no project `{project}`")),
                    "{path}, door {at}"
                );
            }
        }
    }
    let kept = made.ran.tests(&page("shop", "rates.md"), &made.ada).await.unwrap();
    let kept: Vec<_> = kept["tests"].as_array().unwrap().iter().map(|one| one["tests"].clone()).collect();
    assert_eq!(kept, [TESTS], "the tests there are as they were");
}

#[tokio::test]
async fn whoever_opens_the_project_is_answered_as_before() {
    let made = made().await;
    for (who, project) in [(&made.grace, "yard"), (&made.ada, "yard"), (&made.ada, "shop")] {
        let page = page(project, "rates.md");
        assert_eq!(made.ran.runs(&page, who).await.unwrap()["runs"], serde_json::json!([]));
        let read = made.ran.tests(&page, who).await.unwrap();
        assert_eq!(read["tests"][0]["tests"], TESTS, "{read}");
        made.ran.set_tests(&page, "rate", TESTS, who).await.unwrap();
        // Past the door, a block is looked for a runner, which there is none of here.
        let run = made.ran.run(block(&page), who).await.unwrap_err();
        assert!(run.message.starts_with("No runner here runs `python`"), "{run}");
    }
    let missing = made.ran.runs(&page("nowhere", "rates.md"), &made.ada).await.unwrap_err();
    assert_eq!(missing.message, "there is no project `nowhere`");
    let gone = made.ran.runs(&page("yard", "gone.md"), &made.grace).await.unwrap_err();
    assert_eq!(gone.message, "there is no file `gone.md`");
}
