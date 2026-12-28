//! A project's live pages, its site and its mockups, asked for by somebody who does not open the project (decision
//! 0012): each answers as for a project, or a mockup, that is not there, and nothing is made or written. Whoever opens
//! it is given what they always were.

use std::path::PathBuf;
use std::sync::Arc;

use design::topical::Drawer;
use journal::{Db, Journal};
use kernel::{Error, ErrorKind, ManualClock, Opens, Principal, PrincipalKind};
use serde_json::json;
use served::sites::Asked;
use served::ways::{Kind, LASTS_MS, Ways};
use served::{mockups, pages, sites};
use studio::{Store, Studio, collections::Spec};

const NOW: i64 = 1_000;

/// A site as one was written while pages were called topics: read on, its file is written again (`page`).
const SITE: &str =
    "{ \"title\": \"Site\", \"pages\": [{ \"route\": \"/about\", \"topic\": \"@-topics-1\" }] }\n";

/// `shop` and `yard`, each with a page, a site and a mockup, and `barn`, with none of them. Ada opens every project,
/// Grace `yard` alone; both hold the same.
pub(crate) struct Made {
    pub(crate) studio: Studio,
    dir: PathBuf,
    pub(crate) ways: Ways,
    pub(crate) ada: Principal,
    pub(crate) grace: Principal,
}

impl Drop for Made {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn person(id: &str, opens: Opens) -> Principal {
    let scopes = ["projects:read", "projects:write", "records:read"];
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

pub(crate) async fn made() -> Made {
    let journal = Journal::memory(Arc::new(ManualClock::new())).await.unwrap();
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(kernel::id::secret());
    let (projects, attachments) = (dir.join("projects"), dir.join("attachments"));
    let studio = Studio::open(journal, Db::memory().unwrap(), projects, attachments).await.unwrap();
    let by = Principal::system();
    for project in ["shop", "yard", "barn"] {
        studio.projects.create(project, None, &by).await.unwrap();
    }
    for project in ["shop", "yard"] {
        let root = studio.projects.dir_of(project).unwrap();
        for (path, text) in [
            ("web/index.html", format!("<p>of the {project}</p>")),
            (".kept/index.html", "<p>hidden</p>".to_string()),
            ("design/site.json", SITE.to_string()),
            ("mockups/pricing/index.html", format!("<p>prices of the {project}</p>")),
        ] {
            let file = root.join(path);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, text).unwrap();
        }
        let spec =
            Spec::read(&json!({ "title": { "type": "text" } }), &json!(null), Some(Store::Mockups.as_str()))
                .unwrap()
                .kept_at(Some("mockups"));
        studio.collections.ensure(project, "mockups", spec, None, &by).await.unwrap();
    }
    let (ada, grace) = (person("ada", Opens::Every), person("grace", Opens::project("yard")));
    Made { studio, dir, ways: Ways::default(), ada, grace }
}

impl Made {
    async fn page(&self, who: &Principal, at: (&str, &str)) -> kernel::Result<(String, i64)> {
        pages::open(&self.studio, &self.ways, who, at, None, NOW).await
    }

    pub(crate) async fn site(&self, who: &Principal, project: &str) -> kernel::Result<(String, i64)> {
        sites::open(&self.studio, &self.ways, who, project, NOW).await
    }

    fn site_file(&self, project: &str) -> String {
        let root = self.studio.projects.dir_of(project).unwrap();
        std::fs::read_to_string(root.join("design/site.json")).unwrap()
    }
}

/// How a refusal is said, whatever it refused.
fn said<T>(answer: kernel::Result<T>) -> (ErrorKind, String) {
    match answer {
        Ok(_) => panic!("it was not refused"),
        Err(Error { kind, message, .. }) => (kind, message),
    }
}

fn nowhere(project: &str) -> (ErrorKind, String) {
    (ErrorKind::NotFound, format!("there is no project `{project}`"))
}

#[tokio::test]
async fn a_page_of_a_project_not_opened_is_answered_as_one_of_no_project_whatever_its_path_is() {
    let made = made().await;
    for project in ["shop", "barn", "nowhere"] {
        for path in ["web/index.html", "web/gone.html", "web/main.js", ".kept/index.html", "../out.html", ""]
        {
            assert_eq!(said(made.page(&made.grace, (project, path)).await), nowhere(project), "{path}");
        }
    }
    assert_eq!(made.ways.paged(NOW), Vec::<String>::new(), "no way in is made");

    for (who, project) in [(&made.grace, "yard"), (&made.ada, "yard"), (&made.ada, "shop")] {
        made.page(who, (project, "web/index.html")).await.unwrap();
        // What is wrong with a path is said to whoever opens the project, as it was.
        assert_eq!(said(made.page(who, (project, "web/main.js")).await).0, ErrorKind::Invalid);
        assert_eq!(said(made.page(who, (project, ".kept/index.html")).await).0, ErrorKind::Denied);
        assert_eq!(said(made.page(who, (project, "web/gone.html")).await).0, ErrorKind::NotFound);
    }
    assert_eq!(said(made.page(&made.ada, ("nowhere", "web/main.js")).await), nowhere("nowhere"));
}

#[tokio::test]
async fn a_way_in_is_not_kept_on_for_somebody_who_no_longer_opens_its_project() {
    let made = made().await;
    let page = ("yard", "web/index.html");
    let (name, until) = made.page(&made.grace, page).await.unwrap();
    let holds = pages::under(&name, page.1);
    let later = NOW + LASTS_MS / 4;
    let kept = pages::open(&made.studio, &made.ways, &made.grace, page, Some(&holds), later).await.unwrap();
    assert_eq!(kept, (name.clone(), later + LASTS_MS), "kept on while she opens it");
    assert!(kept.1 > until);

    let taken_out = person("grace", Opens::nothing());
    let asked =
        pages::open(&made.studio, &made.ways, &taken_out, page, Some(&holds), later + LASTS_MS / 4).await;
    assert_eq!(said(asked), nowhere("yard"));
    assert_eq!(made.ways.way(&name, later).unwrap().until, kept.1, "it lasts out what it had, and no longer");
}

#[tokio::test]
async fn the_site_of_a_project_not_opened_is_answered_as_that_of_no_project_and_its_file_is_left() {
    let made = made().await;
    for project in ["shop", "barn", "nowhere"] {
        assert_eq!(said(made.site(&made.grace, project).await), nowhere(project));
        assert_eq!(said(sites::design_of(&made.studio, project, &made.grace).await), nowhere(project));
    }
    assert_eq!(made.site_file("shop"), SITE, "it is not written again under its new words");

    // Whoever opens it is given it, and its file says its new words from then on.
    for (who, project) in [(&made.grace, "yard"), (&made.ada, "shop")] {
        made.site(who, project).await.unwrap();
        assert_eq!(made.site_file(project), SITE.replace("\"topic\"", "\"page\""), "{project}");
    }
    let none = said(made.site(&made.ada, "barn").await);
    assert!(none.0 == ErrorKind::NotFound && none.1.contains("`barn` has no site"), "{none:?}");
    assert_eq!(said(made.site(&made.ada, "nowhere").await), nowhere("nowhere"));
}

#[tokio::test]
async fn a_site_hands_out_no_file_of_a_project_its_reader_does_not_open() {
    let made = made().await;
    let drawer: Drawer = Arc::new(|_| Ok(json!({})));
    let asked = async |who: &Principal, path: &str| {
        let (name, _) = made.site(who, "yard").await.unwrap();
        let wanted = Asked { name: &name, path, query: "" };
        sites::serve(&made.studio, &made.ways, NOW, None, wanted, &drawer).await
    };
    for under in ["_frames/", design::publish::MODELS] {
        for path in ["web/index.html", "web/gone.html"] {
            let hidden = said(asked(&made.grace, &format!("{under}shop/{path}")).await);
            let missing = said(asked(&made.grace, &format!("{under}nowhere/{path}")).await);
            assert_eq!(hidden.0, ErrorKind::NotFound, "{under}{path}: {hidden:?}");
            assert_eq!((hidden.0, hidden.1.replace("`shop`", "`nowhere`")), missing, "{under}{path}");
        }
        for (who, project) in [(&made.grace, "yard"), (&made.ada, "yard"), (&made.ada, "shop")] {
            asked(who, &format!("{under}{project}/web/index.html")).await.unwrap();
        }
    }
    let (name, _) = made.site(&made.grace, "yard").await.unwrap();
    assert_eq!(made.ways.way(&name, NOW).unwrap().kind, Kind::Site);
    // Whoever reads what is published reads it of every project, as before.
    let read = served::sitetopics::framed(&made.studio, "shop", "web/index.html", &Principal::public()).await;
    assert_eq!(read.unwrap(), b"<p>of the shop</p>");
}

#[tokio::test]
async fn a_mockup_of_a_project_not_opened_is_answered_as_one_that_is_not_there() {
    let made = made().await;
    for id in ["shop-mockups:pricing", "shop-mockups:gone", "nowhere-mockups:pricing", "shop-mockups-1"] {
        let answer = said(mockups::mockup(&made.studio, &made.grace, id).await);
        assert_eq!(answer, (ErrorKind::NotFound, format!("there is no record `{id}`")));
    }
    for (who, project) in [(&made.grace, "yard"), (&made.ada, "yard"), (&made.ada, "shop")] {
        let id = format!("{project}-mockups:pricing");
        let (table, folder) = mockups::mockup(&made.studio, who, &id).await.unwrap();
        assert_eq!((table.project.as_str(), folder.as_str()), (project, "mockups/pricing"));
    }
}
