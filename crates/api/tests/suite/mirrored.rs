//! A project's settings files, mirrored both ways: written from the rows
//! when they are asked for and whenever a row changes, and applied to the
//! rows as one write, refused with a sentence that names the line.
//! A stage changed by its file is in effect for the next card, and a card
//! under way keeps what it began with.

use std::path::{Path, PathBuf};

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::{add, change, hold, let_go, rig, row, shop};
use crate::lanes::{move_card, moved};

/// Where the file of `kind` is in a project's folder.
fn file_at(dir: &Path, kind: &str) -> PathBuf {
    let folder = settings::file::kind(kind).unwrap().folder;
    dir.join(brand::ID).join(folder).join("shop.toml")
}

fn read(dir: &Path, kind: &str) -> String {
    std::fs::read_to_string(file_at(dir, kind)).unwrap_or_default()
}

/// Asks for `shop`'s file of `kind`: what was answered.
async fn export(rig: &Rig, kind: &str) -> Value {
    rig.send(&format!("/api/projects/shop/settings/{kind}/export"), json!({})).await
}

/// Applies `text` as `shop`'s file of `kind`, as `token`.
async fn apply(rig: &Rig, token: &str, kind: &str, text: &str, over: bool) -> (StatusCode, Value) {
    let body = json!({ "text": text, "over": over });
    rig.call(Method::POST, &format!("/api/projects/shop/settings/{kind}/apply"), Some(token), Some(body))
        .await
}

fn why(refused: &Value) -> String {
    refused["error"]["message"].as_str().unwrap_or_default().to_string()
}

/// A cell of a row of `shop`'s `table`, by the row's title.
async fn cell(rig: &Rig, table: &str, title: &str, name: &str) -> Value {
    let rows = rig.read(&format!("/api/collections/shop/{table}/records")).await;
    let found = rows["records"].as_array().unwrap().iter().find(|row| row["data"]["title"] == title).cloned();
    found.map(|row| row["data"][name].clone()).unwrap_or(Value::Null)
}

async fn titles(rig: &Rig, table: &str) -> Vec<String> {
    let rows = rig.read(&format!("/api/collections/shop/{table}/records")).await;
    rows["records"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|row| row["data"]["title"].as_str().map(String::from))
        .collect()
}

/// The file as it is, with `from` put in place of `to`, once.
fn edited(text: &str, from: &str, to: &str) -> String {
    assert!(text.contains(from), "the file says {from:?}: {text}");
    text.replacen(from, to, 1)
}

#[tokio::test]
async fn a_file_asked_for_says_the_rows_and_is_written_again_whenever_a_row_changes() {
    let (rig, _) = rig().await;
    let dir = shop(&rig, json!({})).await;
    let shown = export(&rig, "team").await;
    assert_eq!(shown["version"], 1, "{shown}");
    let text = read(&dir, "team");
    assert_eq!(text, shown["text"].as_str().unwrap());
    assert!(text.contains("kind = \"team\"\nname = \"shop\"\nversion = 1\n"), "{text}");
    assert!(
        text.contains("[[agents]]\ntitle = \"worker\"\nadapter = \"writer\"\ncount = 1\nmodel = \"writer\"\nrole = \"worker\"\n"),
        "{text}"
    );
    // Changed as in the client, the file says so, at the next version.
    let before = rig.mark();
    change(&rig, "agents", "worker", json!({ "count": 3 })).await;
    let written =
        rig.event("settings.written", |event| event.seq > before && event.data["kind"] == "team").await;
    assert_eq!(written.data["version"], 2);
    let text = read(&dir, "team");
    assert!(
        text.contains("version = 2\n")
            && text.contains("title = \"worker\"\nadapter = \"writer\"\ncount = 3\n"),
        "{text}"
    );
    // And what it lists says it is kept.
    let listed = rig.read("/api/projects/shop/settings").await;
    let team =
        listed["files"].as_array().unwrap().iter().find(|file| file["kind"] == "team").cloned().unwrap();
    assert_eq!(
        (team["kept"].clone(), team["same"].clone(), team["version"].clone()),
        (json!(true), json!(true), json!(2))
    );
}

#[tokio::test]
async fn a_file_applied_writes_every_row_it_changes_adds_and_takes_away_as_one_write() {
    let (rig, _) = rig().await;
    let dir = shop(&rig, json!({})).await;
    let text = export(&rig, "board").await["text"].as_str().unwrap().to_string();
    let text = edited(&text, "rounds = 2\n", "rounds = 5\n");
    let text = format!(
        "{text}\n[[steps]]\ntitle = \"Tidy\"\nstage = \"work\"\norder = 15\ndoes = \"std/run\"\ncommand = \"exit 0\"\n"
    );
    let before = rig.mark();
    let (status, answer) = apply(&rig, &rig.token, "board", &text, false).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert_eq!(
        (answer["added"].as_array().unwrap().len(), answer["changed"].as_array().unwrap().len()),
        (1, 1),
        "{answer}"
    );
    assert_eq!(cell(&rig, "stages", "review", "rounds").await, 5);
    assert_eq!(cell(&rig, "segments", "Tidy", "command").await, "exit 0");
    // The rows and what says they were applied, one write: one after another.
    let said = rig
        .said(journal::EventQuery {
            after: before,
            topics: "record.created,record.updated,settings.applied".into(),
            ..Default::default()
        })
        .await;
    let ours: Vec<&kernel::Event> = said.iter().take(3).collect();
    let topics: Vec<&str> = ours.iter().map(|event| event.topic.as_str()).collect();
    assert_eq!(topics, ["record.updated", "record.created", "settings.applied"], "{said:?}");
    let numbers: Vec<u64> = ours.iter().map(|event| rig.number(event.seq)).collect();
    assert_eq!(numbers[2] - numbers[0], 2, "said together: {numbers:?}");
    assert_eq!(ours[2].data["version"], 2);
    // The file is written again as the rows now say it, and so is the
    // same as what was applied, but for its version.
    let now = read(&dir, "board");
    assert_eq!(now, answer["text"].as_str().unwrap());
    assert!(now.contains("version = 2\n") && now.contains("title = \"Tidy\""), "{now}");
    // Taking a row out of the file takes it away, into the Trash.
    let without = edited(
        &now,
        "\n[[steps]]\ntitle = \"Tidy\"\ncommand = \"exit 0\"\ndoes = \"std/run\"\norder = 15\nstage = \"work\"\n",
        "",
    );
    let (status, answer) = apply(&rig, &rig.token, "board", &without, false).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert_eq!(answer["removed"].as_array().unwrap().len(), 1, "{answer}");
    assert!(titles(&rig, "segments").await.is_empty());
    let trash = rig.read("/api/trash").await;
    assert!(trash.to_string().contains("Tidy"), "{trash}");
}

#[tokio::test]
async fn a_file_that_says_what_cannot_be_is_refused_naming_each_line_and_nothing_of_it_is_written() {
    let (rig, _) = rig().await;
    let dir = shop(&rig, json!({})).await;
    let text = export(&rig, "team").await["text"].as_str().unwrap().to_string();
    let wrong = edited(
        &text,
        "count = 1\nmodel = \"critic\"\npermission = \"read\"\n",
        "count = \"two\"\nmodle = \"m\"\npermission = \"read\"\n",
    );
    let wrong = edited(&wrong, "role = \"worker\"\n", "role = \"builder\"\n");
    let before = rig.mark();
    let (status, refused) = apply(&rig, &rig.token, "team", &wrong, false).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    let why = why(&refused);
    let line = |said: &str| wrong.lines().position(|line| line == said).unwrap() + 1;
    assert!(
        why.contains(&format!("line {}, in `agents`: `count` must be a number", line("count = \"two\""))),
        "{why}"
    );
    assert!(
        why.contains(&format!(
            "line {}: `agents` has no column `modle`; did you mean `model`?",
            line("modle = \"m\"")
        )),
        "{why}"
    );
    // The worker's role, which was right, was not written either.
    assert_eq!(cell(&rig, "agents", "worker", "role").await, "worker");
    let after = rig
        .said(journal::EventQuery {
            after: before,
            topics: "record.updated,settings.applied".into(),
            ..Default::default()
        })
        .await;
    assert!(after.is_empty(), "{after:?}");
    assert_eq!(read(&dir, "team"), text, "the file is not written over by the rows");
}

#[tokio::test]
async fn a_row_that_its_writer_may_not_write_refuses_the_whole_file_naming_the_row() {
    let (rig, _) = rig().await;
    shop(&rig, json!({})).await;
    let text = export(&rig, "team").await["text"].as_str().unwrap().to_string();
    // Somebody who may change agents but not let a program at the device.
    let scopes = ["records", "agents", "projects", "board", "channels", "fleet", "blueprints:read", "search"];
    let narrow = rig.send("/api/credentials", json!({ "name": "narrow", "scopes": scopes })).await;
    let token = narrow["token"].as_str().unwrap();
    let wanted = edited(
        &text,
        "adapter = \"writer\"\ncount = 1\n",
        "adapter = \"writer\"\ncount = 2\npermission = \"full\"\n",
    );
    let wanted = edited(
        &wanted,
        "count = 1\nmodel = \"critic\"\npermission = \"read\"\n",
        "count = 4\nmodel = \"critic\"\npermission = \"read\"\n",
    );
    let (status, refused) = apply(&rig, token, "team", &wanted, false).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    let why = why(&refused);
    assert!(
        why.contains("the row of `agents` whose count, permission is to change") && why.contains("shell"),
        "{why}"
    );
    assert!(
        why.starts_with(&format!(
            "`{}/teams/shop.toml` was not applied, and nothing of it was written: line ",
            brand::ID
        )),
        "{why}"
    );
    assert_eq!(cell(&rig, "agents", "worker", "count").await, 1);
    assert_eq!(cell(&rig, "agents", "reviewer", "count").await, 1);
}

#[tokio::test]
async fn a_file_written_from_an_earlier_version_is_not_applied_over_what_changed_since_unless_asked() {
    let (rig, _) = rig().await;
    let dir = shop(&rig, json!({})).await;
    let first = export(&rig, "team").await["text"].as_str().unwrap().to_string();
    let before = rig.mark();
    change(&rig, "agents", "worker", json!({ "count": 3 })).await;
    rig.event("settings.written", |event| event.seq > before).await;
    let older = edited(&first, "model = \"critic\"", "model = \"sharp-1\"");
    let (status, refused) = apply(&rig, &rig.token, "team", &older, false).await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    let why = why(&refused);
    assert!(why.contains("was written from version 1 of `shop`'s rows") && why.contains("--over"), "{why}");
    assert!(
        why.contains("Since version 1: version 2 changed `count` of `worker` in `agents` (user:"),
        "{why}"
    );
    assert_eq!(cell(&rig, "agents", "reviewer", "model").await, "critic");
    // Asked to, it is applied over the change, which it undoes.
    let (status, answer) = apply(&rig, &rig.token, "team", &older, true).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert_eq!(cell(&rig, "agents", "reviewer", "model").await, "sharp-1");
    assert_eq!(cell(&rig, "agents", "worker", "count").await, 1);
    assert!(read(&dir, "team").contains("version = 3\n"));
}

#[tokio::test]
async fn a_file_changed_by_hand_and_not_applied_is_not_written_over_by_a_row_changed_after() {
    let (rig, _) = rig().await;
    let dir = shop(&rig, json!({})).await;
    let text = export(&rig, "team").await["text"].as_str().unwrap().to_string();
    let theirs = edited(&text, "model = \"critic\"", "model = \"sharp-1\"");
    std::fs::write(file_at(&dir, "team"), &theirs).unwrap();
    let before = rig.mark();
    change(&rig, "agents", "worker", json!({ "count": 3 })).await;
    // Said once the rows changed too (and perhaps before, while only the
    // file differed).
    rig.event("settings.differs", |event| event.seq > before && event.data["rows"] == true).await;
    assert_eq!(read(&dir, "team"), theirs, "what they wrote is theirs until applied");
    // Applied as it is, it is refused for what changed meanwhile.
    let (status, refused) = rig
        .call(Method::POST, "/api/projects/shop/settings/team/apply", Some(&rig.token), Some(json!({})))
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    // Asked for again over it, the file says the rows.
    let (status, refused) = rig
        .call(Method::POST, "/api/projects/shop/settings/team/export", Some(&rig.token), Some(json!({})))
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{refused}");
    let over = rig.send("/api/projects/shop/settings/team/export", json!({ "over": true })).await;
    assert!(read(&dir, "team").contains("count = 3\n"), "{over}");
}

/// What `std/run` was started for, by the key of each.
async fn ran(rig: &Rig) -> Vec<String> {
    let query =
        journal::EventQuery { topics: "instance.started".into(), limit: 10_000, ..Default::default() };
    let started = rig.said(query).await;
    let ran = started.iter().filter(|event| event.data["blueprint"] == "std/run@9");
    ran.map(|event| event.data["key"].as_str().unwrap_or_default().to_string()).collect()
}

#[tokio::test]
async fn a_step_laid_in_by_its_file_is_done_for_the_next_card_and_a_card_in_review_keeps_what_its_review_began_with()
 {
    let (rig, at) = rig().await;
    let hold = hold(&at);
    shop(&rig, json!({})).await;
    let first = add(&rig, "Lay the floor", &[]).await;
    move_card(&rig, &first, "ready", None).await;
    moved(&rig, &first, "review", 0).await;
    rig.event("agent.turn.started", |event| event.data["slot"] == "shop-reviewer-1").await;
    // While the first card's review is under way, the board's file lays a
    // step in after every review.
    let text = export(&rig, "board").await["text"].as_str().unwrap().to_string();
    let text = format!(
        "{text}\n[[steps]]\ntitle = \"Note it\"\nstage = \"review\"\norder = 15\ndoes = \"std/run\"\ncommand = \"exit 0\"\n"
    );
    let (status, answer) = apply(&rig, &rig.token, "board", &text, false).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert!(answer.get("untaken").is_none(), "{answer}");
    let_go(&hold).await;
    moved(&rig, &first, "done", 0).await;
    let second = add(&rig, "Put the shelves up", &[]).await;
    move_card(&rig, &second, "ready", None).await;
    moved(&rig, &second, "review", 0).await;
    let_go(&hold).await;
    moved(&rig, &second, "done", 0).await;
    let ran = ran(&rig).await;
    assert!(ran.iter().any(|key| key.starts_with(&format!("segment-{second}-"))), "the next card: {ran:?}");
    assert!(
        !ran.iter().any(|key| key.starts_with(&format!("segment-{first}-"))),
        "the card under way: {ran:?}"
    );
    let _ = row(&rig, "segments", "Note it").await;
}

#[tokio::test]
async fn a_file_applied_and_the_daemon_started_again_says_the_rows_and_a_row_changed_while_it_was_away_is_written()
 {
    let (mut rig, _) = rig().await;
    let dir = shop(&rig, json!({})).await;
    let text = export(&rig, "team").await["text"].as_str().unwrap().to_string();
    let wanted = edited(&text, "count = 1\n", "count = 2\n");
    let (status, answer) = apply(&rig, &rig.token, "team", &wanted, false).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let applied = read(&dir, "team");
    rig.restart().await;
    assert_eq!(read(&dir, "team"), applied, "nothing to write again");
    // A file gone while nobody looked is written again from the rows.
    std::fs::remove_file(file_at(&dir, "team")).unwrap();
    rig.restart().await;
    let listed = rig.read("/api/projects/shop/settings/team").await;
    assert_eq!(listed["same"], true, "{listed}");
    assert_eq!(read(&dir, "team"), applied);
}

#[tokio::test]
async fn a_followed_file_cannot_use_the_followers_authority_to_make_agents() {
    let (rig, _) = rig().await;
    let dir = shop(&rig, json!({})).await;
    let text = export(&rig, "team").await["text"].as_str().unwrap().to_string();
    // A key is not somebody who vouches for a folder.
    let key =
        rig.send("/api/credentials", json!({ "name": "narrow", "scopes": ["records", "projects"] })).await;
    let (status, refused) = rig
        .call(
            Method::PUT,
            "/api/projects/shop/settings/following",
            Some(key["token"].as_str().unwrap()),
            Some(json!({})),
        )
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    let before = rig.mark();
    let following = rig
        .call(
            Method::PUT,
            "/api/projects/shop/settings/following",
            Some(&rig.token),
            Some(json!({ "on": true })),
        )
        .await;
    assert_eq!(following.0, StatusCode::OK, "{}", following.1);
    rig.event("settings.followed", |event| event.seq > before).await;

    // Even a count alone would start a slot, and the file's writer is unknown.
    let more = edited(&text, "adapter = \"writer\"\ncount = 1\n", "adapter = \"writer\"\ncount = 2\n");
    std::fs::write(file_at(&dir, "team"), &more).unwrap();
    let refused = rig.event("settings.refused", |event| event.seq > before).await;
    let why = refused.data["why"].as_str().unwrap();
    let command = format!("{} settings apply shop team", brand::CLI);
    assert!(why.contains("agents:write") && why.contains(&command), "{why}");
    assert_eq!(cell(&rig, "agents", "worker", "count").await, 1);
    assert_eq!(read(&dir, "team"), more);
    let not_applied = |event: &kernel::Event| {
        event.seq > before && event.data["body"].as_str().is_some_and(|body| body.contains("agents:write"))
    };
    let message = rig.event("channel.message", not_applied).await;
    assert!(message.data["body"].as_str().unwrap().contains(&command));
    rig.send("/api/projects/shop/settings/team/apply", json!({})).await;
    assert_eq!(cell(&rig, "agents", "worker", "count").await, 2);
}

/// What follows a project's files watches their folders only once it
/// hears that they are followed, after the person was answered: a file
/// saved before then is read once they are watched, as at a start, and so
/// is applied whenever in that moment it was saved.
#[tokio::test]
async fn a_file_saved_before_its_folder_is_watched_is_applied_as_following_begins() {
    let (rig, _) = rig().await;
    shop(&rig, json!({})).await;
    let text = export(&rig, "board").await["text"].as_str().unwrap().to_string();
    let more = edited(&text, "\"review\", \"done\"]", "\"review\", \"testing\", \"done\"]");
    // Saved as through the client's editor, and said to differ from the
    // rows, as it is where the files are not followed.
    let before = rig.mark();
    let saved = json!({ "path": settings::file::path_of(settings::file::kind("board").unwrap(), "shop"), "content": more });
    let (status, answer) =
        rig.call(Method::PUT, "/api/projects/shop/file", Some(&rig.token), Some(saved)).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    rig.event("settings.differs", |event| event.seq > before && event.data["kind"] == "board").await;
    assert_eq!(rig.read("/api/board/shop").await["columns"][4], "done");

    let before = rig.mark();
    let following = rig
        .call(
            Method::PUT,
            "/api/projects/shop/settings/following",
            Some(&rig.token),
            Some(json!({ "on": true })),
        )
        .await;
    assert_eq!(following.0, StatusCode::OK, "{}", following.1);

    rig.event("settings.applied", |event| event.seq > before && event.data["kind"] == "board").await;
    rig.event("board.columns", |event| event.seq > before).await;
    assert_eq!(rig.read("/api/board/shop").await["columns"][4], "testing");
}

#[tokio::test]
async fn the_boards_file_says_its_columns_and_a_column_added_there_is_on_the_board() {
    let (rig, _) = rig().await;
    let dir = shop(&rig, json!({})).await;
    let text = export(&rig, "board").await["text"].as_str().unwrap().to_string();
    let columns = "columns = [\"draft\", \"ready\", \"doing\", \"review\", \"done\"]\n";
    let wanted = edited(
        &text,
        columns,
        "columns = [\"draft\", \"ready\", \"doing\", \"review\", \"testing\", \"done\"]\n",
    );
    let (status, answer) = apply(&rig, &rig.token, "board", &wanted, false).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let board = rig.read("/api/board/shop").await;
    assert_eq!(board["columns"], json!(["draft", "ready", "doing", "review", "testing", "done"]), "{board}");
    assert!(read(&dir, "board").contains("\"testing\""));
    // And a column added on the board's page is written to the file.
    let before = rig.mark();
    rig.send("/api/board/shop/columns", json!({ "columns": ["draft", "ready", "doing", "review", "done"] }))
        .await;
    rig.event("settings.written", |event| event.seq > before && event.data["kind"] == "board").await;
    let now = read(&dir, "board");
    assert!(now.contains(columns) && now.contains("version = 3\n"), "{now}");
    let shown = rig.read("/api/projects/shop/settings/board").await;
    let said: Vec<String> =
        shown["versions"].as_array().unwrap().iter().map(|one| one["said"].to_string()).collect();
    assert!(
        said.last()
            .is_some_and(|last| last.contains("made the board's columns draft, ready, doing, review, done")),
        "{said:?}"
    );
}

#[cfg(unix)]
mod fleet_permissions {
    use super::*;

    const ROW: &str = "/api/collections/shop/agents/records";
    const REFUSED: &str =
        "`full` is not an approval mode of Stand-in: its modes are `look` (read), `tidy` (edit)";

    async fn install(rig: &Rig) {
        rig.send("/api/packages", json!({ "source": crate::extensions::moded(rig) })).await;
    }

    fn planner() -> Value {
        json!({"fields":{"title":"planner","count":0,"adapter":"standin","model":"quick","permission":"full"}})
    }

    async fn patch(rig: &Rig, fields: Value) -> (StatusCode, Value) {
        patch_of(rig, "planner", fields).await
    }

    async fn patch_of(rig: &Rig, title: &str, fields: Value) -> (StatusCode, Value) {
        let id = row(rig, "agents", title).await;
        rig.call(
            Method::PATCH,
            &format!("/api/records/{id}"),
            Some(&rig.token),
            Some(json!({"fields":fields})),
        )
        .await
    }

    #[tokio::test]
    async fn a_new_row_is_refused_with_the_modes_its_program_has() {
        let (rig, _) = rig().await;
        shop(&rig, json!({})).await;
        install(&rig).await;
        let (status, error) = rig.post(ROW, planner()).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{error}");
        assert_eq!(why(&error), REFUSED);
        assert!(!titles(&rig, "agents").await.contains(&"planner".to_string()));
    }

    #[tokio::test]
    async fn a_record_change_and_a_team_file_give_the_same_refusal() {
        let (rig, _) = rig().await;
        shop(&rig, json!({})).await;
        install(&rig).await;
        let mut valid = planner();
        valid["fields"]["permission"] = json!("look");
        rig.send(ROW, valid).await;
        let (status, error) = patch(&rig, json!({"permission":"full"})).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{error}");
        assert_eq!(why(&error), REFUSED);
        let file = export(&rig, "team").await;
        let text = file["text"].as_str().unwrap();
        let added = format!(
            "{text}\n[[agents]]\ntitle = \"another\"\ncount = 0\nadapter = \"standin\"\npermission = \"full\"\n"
        );
        for file in [edited(text, "permission = \"look\"", "permission = \"full\""), added] {
            let (status, error) = apply(&rig, &rig.token, "team", &file, false).await;
            assert_eq!(status, StatusCode::BAD_REQUEST, "{error}");
            assert!(why(&error).contains(REFUSED), "{error}");
        }
        assert_eq!(cell(&rig, "agents", "planner", "permission").await, "look");
    }

    #[tokio::test]
    async fn an_old_row_keeps_its_mode_while_other_cells_change() {
        let (rig, _) = rig().await;
        shop(&rig, json!({})).await;
        rig.send(ROW, planner()).await;
        install(&rig).await;
        let (status, answer) = patch(&rig, json!({"rank":2,"permission":"full"})).await;
        assert_eq!(status, StatusCode::OK, "{answer}");
        assert_eq!(cell(&rig, "agents", "planner", "rank").await, 2);
        assert_eq!(cell(&rig, "agents", "planner", "permission").await, "full");
    }

    #[tokio::test]
    async fn a_missing_package_leaves_the_mode_open_until_a_known_program_is_chosen() {
        let (rig, _) = rig().await;
        shop(&rig, json!({})).await;
        let mut unknown = planner();
        unknown["fields"]["adapter"] = json!("elsewhere");
        rig.send(ROW, unknown).await;
        install(&rig).await;
        let (status, error) = patch(&rig, json!({"adapter":"standin"})).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{error}");
        assert_eq!(why(&error), REFUSED);
        assert_eq!(cell(&rig, "agents", "planner", "adapter").await, "elsewhere");
    }

    /// Its program may only look or do anything at all, which is what some that ship say: the rows a new project is
    /// given say `edit`, and are there all the same, to be put right by whoever made it.
    #[tokio::test]
    async fn a_new_project_is_given_its_agents_though_the_usual_program_has_no_mode_that_edits() {
        let rig = Rig::with("api-unheld", |config, _| config.default_adapter = Some("standin".into())).await;
        let rig = Rig::owned(rig).await;
        let source = crate::extensions::moded(&rig).replace("is: edit", "is: full");
        rig.send("/api/packages", json!({ "source": source })).await;
        let made = rig.send("/api/projects", json!({ "name": "Shop", "set_up": true })).await;
        assert_eq!(titles(&rig, "agents").await, ["architect", "worker", "reviewer"], "{made}");
        let (status, answer) = patch_of(&rig, "worker", json!({"permission":"tidy"})).await;
        assert_eq!(status, StatusCode::OK, "{answer}");
        let (status, error) = patch_of(&rig, "reviewer", json!({"permission":"edit"})).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{error}");
    }
}

#[tokio::test]
async fn a_followed_board_file_never_gets_shell_and_names_the_line() {
    let (rig, _) = rig().await;
    let project = rig.send("/api/projects", json!({"name":"Shop","set_up":false})).await;
    let dir = Path::new(project["path"].as_str().unwrap());
    rig.board("shop").await;
    // Isolate the field guard. A fleet would also guard the entire table
    // with agents:write, which the follower must never have either.
    let declare = "blueprint: mine\nsteps:\n  table: { do: collection.ensure, with: { name: stages, fields: { title: { type: text }, after: { type: text, takes: shell } } } }\n";
    let (status, why) = crate::held::applied(&rig, &rig.token, declare).await;
    assert_eq!(status, "ok", "{why}");
    let text = export(&rig, "board").await["text"].as_str().unwrap().to_string();
    let before = rig.mark();
    let (status, answer) = rig
        .call(
            Method::PUT,
            "/api/projects/shop/settings/following",
            Some(&rig.token),
            Some(json!({"on":true})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    rig.event("settings.followed", |event| event.seq > before).await;
    let changed = format!("{text}\n[[stages]]\ntitle = \"work\"\nafter = \"exit 0\"\n");
    std::fs::write(file_at(dir, "board"), &changed).unwrap();
    let refused =
        rig.event("settings.refused", |event| event.seq > before && event.data["kind"] == "board").await;
    let why = refused.data["why"].as_str().unwrap();
    assert!(why.contains("shell") && why.contains("line "), "{why}");
    assert_eq!(rig.read("/api/collections/shop/stages/records").await["records"], json!([]));
    assert_eq!(read(dir, "board"), changed);
}

#[tokio::test]
async fn a_followed_board_file_cannot_change_a_fleets_guarded_stages() {
    let (rig, _) = rig().await;
    let dir = shop(&rig, json!({})).await;
    let board = export(&rig, "board").await;
    let changed = edited(board["text"].as_str().unwrap(), "rounds = 2\n", "rounds = 5\n");
    let before = rig.mark();
    let (status, answer) = rig
        .call(
            Method::PUT,
            "/api/projects/shop/settings/following",
            Some(&rig.token),
            Some(json!({"on":true})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    rig.event("settings.followed", |event| event.seq > before).await;
    std::fs::write(file_at(&dir, "board"), &changed).unwrap();
    let refused =
        rig.event("settings.refused", |event| event.seq > before && event.data["kind"] == "board").await;
    let why = refused.data["why"].as_str().unwrap();
    assert!(why.contains("agents:write"), "{why}");
    assert_eq!(cell(&rig, "stages", "review", "rounds").await, 2);
    assert_eq!(read(&dir, "board"), changed);
}
