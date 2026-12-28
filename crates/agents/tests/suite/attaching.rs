//! `record.attach` as somebody who does not open every project (decision 0012): a record they are not shown is refused
//! as one that is not there, before anything is said of the file they name.

use kernel::{Opens, Principal};
use serde_json::json;

use crate::plan::{plan, step};
use crate::{Rig, ada, soon};

/// Grace, who opens `yard` alone and may do there what `scopes` say, beside applying a blueprint.
fn grace(scopes: &[&str]) -> Principal {
    let scopes = ["blueprints:run", "projects:read"].iter().chain(scopes).map(|scope| scope.to_string());
    Principal {
        id: "grace".into(),
        name: "Grace".into(),
        scopes: scopes.collect(),
        opens: Opens::project("yard"),
        ..ada()
    }
}

/// Attaches the file `path` to the record `id` as `who`, by a blueprint applied in `yard`: what it is called, or why not.
async fn attaches(rig: &Rig, who: &Principal, id: &str, path: &str) -> Result<String, String> {
    let made = plan(
        "attaches",
        &[],
        vec![step("it", "record.attach", json!({ "id": id, "path": path }))],
        json!({}),
    );
    let name = made.named();
    rig.planned.add(made);
    let request = runner::Apply { project: Some("yard".into()), ..runner::Apply::new(name, who.clone()) };
    let applied = rig.engine.apply(request).await.unwrap();
    let run = soon("the run to finish", rig.engine.wait_run(applied.run.as_ref().unwrap())).await.unwrap();
    let step = run.steps.iter().find(|step| step.step == "it").unwrap();
    match run.status {
        runner::RunStatus::Ok => Ok(step.output["name"].as_str().unwrap().to_string()),
        _ => Err(step.error.clone().unwrap_or_default()),
    }
}

/// The files each project has: one that is there, one that is not, one in a private folder, and one too large.
const PATHS: [&str; 4] = ["beds.md", "sold.md", "ledger/till.md", "huge.bin"];

/// `shop` and `yard`, each with a card, a private library `ledger` and the files of [`PATHS`]: each project's card.
async fn projects(rig: &Rig) -> [String; 2] {
    rig.agent("builder", "fake").await;
    rig.studio.projects.create("Yard", None, &ada()).await.unwrap();
    let columns = studio::board::DEFAULT_COLUMNS.iter().map(|column| column.to_string()).collect();
    rig.studio.board.make("yard", columns, studio::Store::Local, None, &ada()).await.unwrap();
    let ledger = |project: &str| {
        let fields = json!({ "title": { "type": "text", "required": true }, "path": { "type": "text" } });
        json!({
            "project": project, "name": "ledger", "store": "documents", "at": "ledger", "reads": "private:ledger",
            "fields": fields,
        })
    };
    let steps = ["shop", "yard"].map(|project| step(project, "collection.ensure", ledger(project)));
    let ran = rig.run(plan("ledgers", &[], steps.into(), json!({})), json!({})).await;
    assert_eq!(ran.status, runner::RunStatus::Ok, "{ran:?}");
    let mut cards = Vec::new();
    for project in ["shop", "yard"] {
        let dir = rig.studio.projects.dir_of(project).unwrap();
        std::fs::create_dir_all(dir.join("ledger")).unwrap();
        std::fs::write(dir.join("beds.md"), "the medlars").unwrap();
        std::fs::write(dir.join("ledger/till.md"), "# The till\n").unwrap();
        let huge = std::fs::File::create(dir.join("huge.bin")).unwrap();
        huge.set_len(studio::attachments::MAX_ATTACHMENT_BYTES as u64 + 1).unwrap();
        cards.push(rig.studio.board.add(project, "The beds", "", None, vec![], &ada()).await.unwrap().id);
    }
    cards.try_into().unwrap()
}

#[tokio::test]
async fn a_file_attached_to_a_record_somebody_is_not_shown_is_refused_as_to_one_that_is_not_there() {
    let rig = Rig::new().await;
    let [hidden, _] = projects(&rig).await;
    let grace = grace(&["board:read", "board:write", "records:read", "records:write"]);
    for path in PATHS {
        let refused = attaches(&rig, &grace, &hidden, path).await.unwrap_err();
        let missing = attaches(&rig, &grace, "shop-99", path).await.unwrap_err();
        assert_eq!(refused.replace(&hidden, "shop-99"), missing, "{path}");
        assert!(missing.contains("there is no record `shop-99`"), "{path}: {missing}");
    }
    assert!(rig.studio.records.attachments(&hidden, &ada()).await.unwrap().is_empty());
}

#[tokio::test]
async fn a_file_is_attached_to_a_record_somebody_opens_as_before_and_refused_by_what_is_wrong_with_it() {
    let rig = Rig::new().await;
    let [_, card] = projects(&rig).await;
    let changes = grace(&["board:read", "board:write", "records:read", "records:write"]);
    assert_eq!(attaches(&rig, &changes, &card, "beds.md").await.as_deref(), Ok("beds.md"));
    let attached = rig.studio.records.attachments(&card, &ada()).await.unwrap();
    assert_eq!(
        attached.iter().map(|one| (one.name.as_str(), one.size)).collect::<Vec<_>>(),
        [("beds.md", 11)]
    );
    let words = ["there is no file `sold.md`", "`ledger/till.md` is kept private in `yard`", "too large"];
    for (path, words) in PATHS[1..].iter().zip(words) {
        let why = attaches(&rig, &changes, &card, path).await.unwrap_err();
        assert!(why.contains(words), "{path}: {why}");
    }
    // Whoever may not change the record is told that, and nothing of the file.
    let reads = grace(&["board:read", "records:read"]);
    let mut told = Vec::new();
    for path in PATHS {
        told.push(attaches(&rig, &reads, &card, path).await.unwrap_err());
    }
    assert!(told.iter().all(|why| *why == told[0] && why.contains("board:write")), "{told:?}");
}
