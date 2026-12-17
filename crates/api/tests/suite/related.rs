//! A person's notes by period, as `examples/period-notes/period-notes.js`
//! lays them out: five tables, each naming the one it is in, which the
//! client draws as one tree (the classic client's `src/related.ts`) from the tables it is
//! given and the rows it reads of each. The days are kept private, so
//! whoever does not hold what they are kept under is given no table of
//! days to draw, no day by any way the tree, a relation or the search reads
//! one, and nothing of a day through the week it names. (What an agent's
//! wall hides of the same folder is the agents suite's `walls.rs`.)

use std::path::{Path, PathBuf};

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::held::{key, said};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The project `life` with the example applied, and a note of each period
/// down to a day, written by its owner as the client writes one under
/// another: each naming the one it is in.
async fn life(rig: &Rig) {
    rig.send("/api/projects", json!({ "name": "Life", "bare": true, "set_up": false })).await;
    let source = std::fs::read_to_string(repo().join("examples/period-notes/period-notes.js")).unwrap();
    rig.send("/api/blueprints", json!({ "source": source, "file": "period-notes.js" })).await;
    let applied =
        rig.send("/api/apply", json!({ "blueprint": "period-notes", "project": "life", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    for (table, fields) in [
        ("years", json!({ "title": "2026", "path": "2026" })),
        ("quarters", json!({ "title": "2026 Q4", "path": "2026-q4", "year": "life-years:2026" })),
        (
            "months",
            json!({ "title": "November 2026", "path": "2026-11", "quarter": "life-quarters:2026-q4" }),
        ),
        ("weeks", json!({ "title": "Week 48", "path": "2026-w48", "month": "life-months:2026-11" })),
        ("weeks", json!({ "title": "Week 47", "path": "2026-w47", "month": "life-months:2026-11" })),
        (
            "days",
            json!({ "title": "Sunday", "path": "2026-11-29", "day": "2026-11-29", "week": "life-weeks:2026-w48",
                    "body": "The quince jam is behind the flour." }),
        ),
    ] {
        rig.send(&format!("/api/collections/life/{table}/records"), json!({ "fields": fields })).await;
    }
}

fn names(listed: &Value) -> Vec<String> {
    let mut names: Vec<String> = listed["collections"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["name"].as_str().unwrap().into())
        .collect();
    names.sort();
    names
}

#[tokio::test]
async fn the_days_of_a_persons_notes_are_kept_from_whoever_does_not_hold_the_journal_by_every_way_the_tree_reads_them()
 {
    let rig = Rig::new().await;
    life(&rig).await;
    let helper = key(&rig, kernel::principal::AGENT_SCOPES).await;
    let ask = |method: Method, path: String, body: Option<Value>| {
        let (rig, helper) = (&rig, helper.clone());
        async move { rig.call(method, &path, Some(&helper), body).await }
    };
    let refused = |status: StatusCode, body: &Value, what: &str| {
        assert_eq!(status, StatusCode::FORBIDDEN, "{what}: {body}");
        assert!(said(body).contains("`private:journal`"), "{what}: {body}");
    };

    // The tree is drawn from the tables a reader is given: the owner's has the days at its foot, the helper's ends at the weeks.
    let owner = rig.read("/api/collections?project=life").await;
    assert_eq!(names(&owner), ["days", "months", "quarters", "weeks", "years"]);
    let (_, listed) = ask(Method::GET, "/api/collections?project=life".into(), None).await;
    assert_eq!(names(&listed), ["months", "quarters", "weeks", "years"]);
    assert!(!listed.to_string().contains("private:journal"), "{listed}");

    // A week is opened into the days that name it by reading the days: refused.
    let (status, body) = ask(Method::GET, "/api/collections/life/days/records".into(), None).await;
    refused(status, &body, "the days");
    // A window of a table kept from them is answered as one that is not there, which says nothing of what is in it.
    for window in ["/api/collections/life/days/rows?limit=50", "/api/collections/life/days/rows/counted"] {
        let (status, body) = ask(Method::GET, window.into(), None).await;
        assert!(matches!(status, StatusCode::FORBIDDEN | StatusCode::NOT_FOUND), "{window}: {status} {body}");
        assert!(
            !body.to_string().contains("Sunday") && !body.to_string().contains("2026-11-29"),
            "{window}: {body}"
        );
    }
    // A day is opened from its line, from a relation, or from where a search found it: as a record, and as its file.
    let (status, body) = ask(Method::GET, "/api/records/life-days:2026-11-29".into(), None).await;
    refused(status, &body, "the day");
    let (status, body) = ask(Method::GET, "/api/records/life-days:2026-11-29/history".into(), None).await;
    refused(status, &body, "the day's history");
    let (status, body) =
        ask(Method::GET, "/api/projects/life/file?path=notes/days/2026-11-29.md".into(), None).await;
    refused(status, &body, "the day's file");
    let (_, tree) = ask(Method::GET, "/api/projects/life/tree".into(), None).await;
    let paths: Vec<&str> =
        tree["entries"].as_array().unwrap().iter().map(|entry| entry["path"].as_str().unwrap()).collect();
    assert!(paths.contains(&"notes/weeks/2026-w48.md"), "{paths:?}");
    assert!(!paths.iter().any(|path| path.starts_with("notes/days")), "{paths:?}");
    let (status, _) = ask(Method::GET, "/library/life/days/".into(), None).await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // Nor is a day written under a week by somebody who may write the weeks: the `+` under a week is not theirs.
    let under = json!({ "fields": { "title": "Monday", "week": "life-weeks:2026-w48" } });
    let (status, body) = ask(Method::POST, "/api/collections/life/days/records".into(), Some(under)).await;
    refused(status, &body, "a day written under a week");
    // And a day is not moved to another week by them.
    let moved = json!({ "fields": { "week": "life-weeks:2026-w47" } });
    let (status, body) = ask(Method::PATCH, "/api/records/life-days:2026-11-29".into(), Some(moved)).await;
    refused(status, &body, "a day moved to another week");

    // The week a day names is read as it was, and says nothing of the day: not in its record, its history or its rows.
    let (status, week) = ask(Method::GET, "/api/records/life-weeks:2026-w48".into(), None).await;
    assert_eq!(status, StatusCode::OK, "{week}");
    let (status, history) = ask(Method::GET, "/api/records/life-weeks:2026-w48/history".into(), None).await;
    assert_eq!(status, StatusCode::OK, "{history}");
    let (status, weeks) = ask(Method::GET, "/api/collections/life/weeks/rows?limit=50".into(), None).await;
    assert_eq!(status, StatusCode::OK, "{weeks}");
    for read in [&week, &history, &weeks] {
        let text = read.to_string();
        assert!(
            !text.contains("2026-11-29") && !text.contains("Sunday") && !text.contains("quince"),
            "{text}"
        );
    }

    // Found by searching: the owner finds the day by its words, as a row and as a file; the helper finds nothing.
    rig.node().app.studio.search.catch_up().await.unwrap();
    let found = |hits: &Value| hits["hits"].as_array().unwrap().len();
    assert!(found(&rig.read("/api/search?q=quince").await) > 0);
    let (_, hits) = ask(Method::GET, "/api/search?q=quince".into(), None).await;
    assert_eq!(found(&hits), 0, "{hits}");
    let (_, hits) = ask(Method::GET, "/api/search?q=Sunday".into(), None).await;
    assert_eq!(found(&hits), 0, "{hits}");

    // What happened to the day is not heard by them as it happens.
    let topics = "/api/events/recent?topics=record.**,project.file.changed&limit=100";
    let (_, events) = ask(Method::GET, topics.into(), None).await;
    assert!(
        !events.to_string().contains("life-days") && !events.to_string().contains("notes/days"),
        "{events}"
    );
    assert!(events.to_string().contains("life-weeks:2026-w48"), "{events}");

    // Given what the days are kept under, a key reads them as the owner does, and the tree goes down to them.
    let holds: Vec<&str> =
        kernel::principal::AGENT_SCOPES.iter().copied().chain(["private:journal"]).collect();
    let trusted = key(&rig, &holds).await;
    let (_, listed) = rig.call(Method::GET, "/api/collections?project=life", Some(&trusted), None).await;
    assert_eq!(names(&listed), ["days", "months", "quarters", "weeks", "years"]);
    let (status, days) =
        rig.call(Method::GET, "/api/collections/life/days/records", Some(&trusted), None).await;
    assert_eq!(status, StatusCode::OK, "{days}");
    assert_eq!(days["records"][0]["data"]["week"], "life-weeks:2026-w48", "{days}");
}

#[tokio::test]
async fn a_day_moved_to_another_week_by_choosing_it_says_so_in_its_file_and_is_read_back_under_that_week() {
    let rig = Rig::new().await;
    life(&rig).await;
    // As the client's picker sends it: the week's id, chosen by what the week is called.
    let moved = json!({ "fields": { "week": "life-weeks:2026-w47" } });
    let (status, day) =
        rig.call(Method::PATCH, "/api/records/life-days:2026-11-29", Some(&rig.token), Some(moved)).await;
    assert_eq!(status, StatusCode::OK, "{day}");
    assert_eq!(day["data"]["week"], "life-weeks:2026-w47", "{day}");
    let file = rig.read("/api/projects/life/file?path=notes/days/2026-11-29.md").await;
    let text = file["content"].as_str().unwrap();
    assert!(text.starts_with("---\n") && text.contains("week: \"life-weeks:2026-w47\""), "{text}");
    assert!(text.contains("# Sunday") && text.contains("The quince jam is behind the flour."), "{text}");
    // Read back as the table view and the tree read it: under the week it now names.
    let days = rig.read("/api/collections/life/days/records").await;
    assert_eq!(days["records"][0]["data"]["week"], "life-weeks:2026-w47", "{days}");
    // A relation names only what is there: a week that is not is refused, and the day names what it did.
    let nowhere = json!({ "fields": { "week": "life-weeks:2026-w99" } });
    let (status, body) =
        rig.call(Method::PATCH, "/api/records/life-days:2026-11-29", Some(&rig.token), Some(nowhere)).await;
    assert!(status.is_client_error(), "{status} {body}");
    let day = rig.read("/api/records/life-days:2026-11-29").await;
    assert_eq!(day["data"]["week"], "life-weeks:2026-w47", "{day}");
}
