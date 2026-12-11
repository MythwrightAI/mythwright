//! A page's sub-pages as blocks of its body (card 905, B1), over HTTP: a page made under a page is given a block at
//! the end of its body, a move takes its block along and a reorder among siblings moves it, a block taken out marks
//! the page `unplaced` with who took it out and the note's × clears it, a block typed back clears it too, a page
//! given back from the Trash is its block again, and the keeper's own writes make no revision. Every change is the
//! keeper's after the write that made it, under every turn it needs, and nothing a save or a move says is lost.

use std::future::Future;

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::{PATIENCE, Rig};

fn id(page: &Value) -> String {
    page["id"].as_str().unwrap().to_string()
}

fn block(title: &str, page: &str) -> String {
    format!("[{title}](topic:{page})")
}

/// Waits until `check` finds what it looks for, read again each time the keeper or anybody writes a page.
async fn until<T, F: Future<Output = Option<T>>>(rig: &Rig, what: &str, check: impl Fn() -> F) -> T {
    let mut heard = rig
        .follow("record.updated,record.created,topic.moved,topic.unplaced,topic.blocks.kept,trash.restored");
    let waited = tokio::time::timeout(PATIENCE, async {
        loop {
            if let Some(found) = check().await {
                return found;
            }
            heard.next().await.unwrap();
        }
    });
    match waited.await {
        Ok(found) => found,
        Err(_) => panic!("timed out waiting for: {what}; lately {}", rig.lately().await),
    }
}

async fn page(rig: &Rig, id: &str) -> Value {
    rig.read(&format!("/api/pages/{id}")).await["page"].clone()
}

async fn body(rig: &Rig, id: &str) -> String {
    page(rig, id).await["data"]["body"].as_str().unwrap_or_default().to_string()
}

/// Waits until the body of `id` is `wanted`.
async fn body_is(rig: &Rig, id: &str, wanted: &str) {
    let what = format!("the body of {id} to be {wanted:?}");
    until(rig, &what, || async { (body(rig, id).await == wanted).then_some(()) }).await;
}

/// Waits until the keeper has nothing left to do.
async fn kept(rig: &Rig) {
    let journal = rig.node().app.journal.clone();
    until(rig, "the keeper of places to have done everything", || {
        let journal = journal.clone();
        async move { journal.kv_list(kernel::topics::PLACING).await.unwrap().is_empty().then_some(()) }
    })
    .await;
}

/// The titles of the pages under `parent`, in the order they stand.
async fn under(rig: &Rig, parent: &str) -> Vec<String> {
    let listed = rig.read("/api/pages").await;
    let mut pages: Vec<&Value> = listed["pages"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|page| page["data"]["parent"] == json!(parent))
        .collect();
    pages.sort_by(|one, other| {
        one["position"].as_f64().unwrap().total_cmp(&other["position"].as_f64().unwrap())
    });
    pages.iter().map(|page| page["data"]["title"].as_str().unwrap().to_string()).collect()
}

async fn save(rig: &Rig, id: &str, base: &str, body: &str) -> Value {
    let (status, saved) = rig
        .call(
            Method::PATCH,
            &format!("/api/pages/{id}"),
            Some(&rig.token),
            Some(json!({ "fields": { "body": body }, "base": { "body": base } })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    saved
}

async fn revisions(rig: &Rig, id: &str) -> usize {
    rig.read(&format!("/api/pages/{id}/revisions")).await["revisions"].as_array().map_or(0, Vec::len)
}

/// A wiki with words of its own and three pages under it, each given its block: their ids.
async fn handbook(rig: &Rig) -> (String, [String; 3]) {
    let top = id(&rig.send("/api/pages", json!({ "title": "Handbook", "body": "Intro.\n" })).await);
    let mut pages = Vec::new();
    for title in ["Deploying", "Testing", "Roadmap"] {
        pages.push(id(&rig.send("/api/pages", json!({ "title": title, "under": top })).await));
    }
    let wanted = format!(
        "Intro.\n\n{}\n\n{}\n\n{}\n",
        block("Deploying", &pages[0]),
        block("Testing", &pages[1]),
        block("Roadmap", &pages[2])
    );
    body_is(rig, &top, &wanted).await;
    kept(rig).await;
    (top, pages.try_into().unwrap())
}

#[tokio::test]
async fn a_page_made_under_a_page_is_given_a_block_at_the_end_of_its_body_and_no_revision() {
    let rig = Rig::new().await;
    let (top, pages) = handbook(&rig).await;
    assert_eq!(under(&rig, &top).await, ["Deploying", "Testing", "Roadmap"]);
    assert_eq!(revisions(&rig, &top).await, 1, "the keeper's writes of blocks alone make no revision");
    // Renamed, a page's block is drawn by its title: no body is written.
    let (status, renamed) = rig
        .call(
            Method::PATCH,
            &format!("/api/records/{}", pages[0]),
            Some(&rig.token),
            Some(json!({ "fields": { "title": "Shipping" } })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{renamed}");
    kept(&rig).await;
    assert!(body(&rig, &top).await.contains(&block("Deploying", &pages[0])));
    assert_eq!(revisions(&rig, &top).await, 1);
}

#[tokio::test]
async fn a_reorder_among_siblings_moves_the_block_and_a_later_save_of_the_body_keeps_it() {
    let rig = Rig::new().await;
    let (top, [deploying, testing, roadmap]) = handbook(&rig).await;
    rig.send(&format!("/api/pages/{roadmap}/move"), json!({ "under": top, "before": deploying })).await;
    let wanted = format!(
        "Intro.\n\n{}\n\n{}\n\n{}\n",
        block("Roadmap", &roadmap),
        block("Deploying", &deploying),
        block("Testing", &testing)
    );
    body_is(&rig, &top, &wanted).await;
    kept(&rig).await;
    assert_eq!(under(&rig, &top).await, ["Roadmap", "Deploying", "Testing"]);
    // A save of words of the body after it keeps the order the drag made.
    let said = wanted.replace("Intro.", "Intro, longer.");
    save(&rig, &top, &wanted, &said).await;
    kept(&rig).await;
    assert_eq!(under(&rig, &top).await, ["Roadmap", "Deploying", "Testing"]);
    // Moved to the end of its sub-pages, a block goes to the end of the body.
    rig.send(&format!("/api/pages/{roadmap}/move"), json!({ "under": top })).await;
    let ended = format!(
        "Intro, longer.\n\n{}\n\n{}\n\n{}\n",
        block("Deploying", &deploying),
        block("Testing", &testing),
        block("Roadmap", &roadmap)
    );
    body_is(&rig, &top, &ended).await;
}

#[tokio::test]
async fn a_block_taken_out_marks_the_page_by_whoever_took_it_out_and_the_note_clears_it() {
    let rig = Rig::new().await;
    let (top, [deploying, testing, _]) = handbook(&rig).await;
    let was = body(&rig, &top).await;
    let mark = rig.mark();
    let out = was.replace(&format!("{}\n\n", block("Testing", &testing)), "");
    save(&rig, &top, &was, &out).await;
    let said = rig.event("topic.unplaced", |event| event.seq > mark).await;
    assert_eq!(said.data["record"], json!(testing));
    assert_eq!(said.data["cleared"], json!(false));
    assert_eq!(said.data["parent"], json!(top));
    kept(&rig).await;
    let marked = page(&rig, &testing).await;
    let by = marked["data"]["unplaced"].as_str().unwrap().to_string();
    assert!(by.starts_with("user:"), "whoever saved a whole text with no room took it out: {marked}");
    // Listed after the body: blocks first, then the pages with none.
    assert_eq!(under(&rig, &top).await, ["Deploying", "Roadmap", "Testing"]);
    // Still a page of its own: only its block went.
    assert_eq!(marked["data"]["parent"], json!(top));
    // The note's × takes arranging; a key that only reads may not.
    let reader = rig.send("/api/credentials", json!({ "name": "reader", "scopes": ["records:read"] })).await;
    let path = format!("/api/pages/{testing}/unplaced");
    let (status, refused) = rig.call(Method::DELETE, &path, reader["token"].as_str(), None).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    let mark = rig.mark();
    let (status, cleared) = rig.call(Method::DELETE, &path, Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{cleared}");
    assert_eq!(cleared["page"]["data"]["unplaced"], Value::Null, "{cleared}");
    let said = rig.event("topic.unplaced", |event| event.seq > mark).await;
    assert_eq!(said.data["cleared"], json!(true));
    // A block typed back clears the mark too.
    let was = body(&rig, &top).await;
    save(&rig, &top, &was, &was.replace(&format!("{}\n\n", block("Deploying", &deploying)), "")).await;
    until(&rig, "Deploying marked", || async {
        page(&rig, &deploying).await["data"]["unplaced"].as_str().map(|_| ())
    })
    .await;
    let back = body(&rig, &top).await;
    save(&rig, &top, &back, &format!("{back}\n{}\n", block("Deploying", &deploying))).await;
    until(&rig, "Deploying's mark cleared", || async {
        page(&rig, &deploying).await["data"]["unplaced"].is_null().then_some(())
    })
    .await;
}

#[tokio::test]
async fn a_page_moved_elsewhere_takes_its_block_along_and_before_a_page_with_none_it_has_none() {
    let rig = Rig::new().await;
    let (top, [deploying, testing, roadmap]) = handbook(&rig).await;
    let other = id(&rig.send("/api/pages", json!({ "title": "Plans", "body": "Words.\n" })).await);
    rig.send(&format!("/api/pages/{roadmap}/move"), json!({ "under": other })).await;
    body_is(&rig, &other, &format!("Words.\n\n{}\n", block("Roadmap", &roadmap))).await;
    let left = format!("Intro.\n\n{}\n\n{}\n", block("Deploying", &deploying), block("Testing", &testing));
    body_is(&rig, &top, &left).await;
    kept(&rig).await;
    assert!(page(&rig, &roadmap).await["data"]["unplaced"].is_null(), "a move is no taking out");
    // Testing taken out, then Roadmap moved back before it: among the pages with none, with no block, unmarked.
    let was = body(&rig, &top).await;
    save(&rig, &top, &was, &was.replace(&format!("\n\n{}", block("Testing", &testing)), "")).await;
    until(&rig, "Testing marked", || async {
        page(&rig, &testing).await["data"]["unplaced"].as_str().map(|_| ())
    })
    .await;
    rig.send(&format!("/api/pages/{roadmap}/move"), json!({ "under": top, "before": testing })).await;
    body_is(&rig, &other, "Words.\n").await;
    kept(&rig).await;
    assert_eq!(body(&rig, &top).await, format!("Intro.\n\n{}\n", block("Deploying", &deploying)));
    assert_eq!(under(&rig, &top).await, ["Deploying", "Roadmap", "Testing"]);
    assert!(page(&rig, &roadmap).await["data"]["unplaced"].is_null(), "a move is no taking out");
}

#[tokio::test]
async fn a_page_given_back_from_the_trash_is_its_block_again_where_its_block_still_is() {
    let rig = Rig::new().await;
    let (top, [deploying, testing, roadmap]) = handbook(&rig).await;
    let whole = body(&rig, &top).await;
    let (status, _) =
        rig.call(Method::DELETE, &format!("/api/records/{testing}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK);
    kept(&rig).await;
    assert_eq!(
        body(&rig, &top).await,
        whole,
        "a page to the Trash takes nothing out: its block reads as a link"
    );
    let trash = rig.read("/api/trash").await;
    let entry = trash["trash"].as_array().unwrap().iter().find(|one| one["thing"] == json!(testing)).unwrap()
        ["id"]
        .as_str()
        .unwrap()
        .to_string();
    rig.send(&format!("/api/trash/{entry}/restore"), json!({})).await;
    kept(&rig).await;
    assert_eq!(body(&rig, &top).await, whole);
    assert_eq!(under(&rig, &top).await, ["Deploying", "Testing", "Roadmap"]);
    assert!(page(&rig, &testing).await["data"]["unplaced"].is_null());
    let _ = (deploying, roadmap);
}

#[tokio::test]
async fn a_save_from_before_the_keeper_put_a_block_in_is_put_together_with_it_and_never_conflicts() {
    let rig = Rig::new().await;
    let top = id(&rig.send("/api/pages", json!({ "title": "Handbook", "body": "Intro.\n" })).await);
    let made = id(&rig.send("/api/pages", json!({ "title": "Deploying", "under": top })).await);
    body_is(&rig, &top, &format!("Intro.\n\n{}\n", block("Deploying", &made))).await;
    // Typed at the end from the body as it was before the keeper's block came.
    let saved = save(&rig, &top, "Intro.\n", "Intro.\n\nTyped.\n").await;
    assert!(saved.get("conflicts").is_none(), "{saved}");
    assert_eq!(body(&rig, &top).await, format!("Intro.\n\nTyped.\n\n{}\n", block("Deploying", &made)));
}

#[tokio::test]
async fn a_block_taken_out_in_a_room_names_whoever_took_it_out_with_the_steps() {
    let rig = Rig::new().await;
    let (top, [_, testing, _]) = handbook(&rig).await;
    let joined =
        rig.send(&format!("/api/pages/{top}/live"), json!({ "field": "body", "client": "page-1" })).await;
    let sent = rig
        .send(
            &format!("/api/pages/{top}/live/steps"),
            json!({
                "field": "body", "client": "page-1", "room": joined["room"], "version": joined["version"],
                "steps": [{ "stepType": "replace", "from": 1, "to": 2 }], "took_out": [testing],
            }),
        )
        .await;
    assert_eq!(sent["taken"], json!(true), "{sent}");
    let was = body(&rig, &top).await;
    let (status, saved) = rig
        .call(
            Method::PATCH,
            &format!("/api/pages/{top}"),
            Some(&rig.token),
            Some(json!({
                "fields": { "body": was.replace(&format!("{}\n\n", block("Testing", &testing)), "") },
                "base": { "body": was }, "sitting": "sitting-1",
            })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    let marked = until(&rig, "Testing marked", || async {
        page(&rig, &testing).await["data"]["unplaced"].as_str().map(str::to_string)
    })
    .await;
    assert!(marked.starts_with("user:"), "{marked}");
    let (status, refused) = rig
        .post(
            &format!("/api/pages/{top}/live/steps"),
            json!({ "field": "body", "client": "page-1", "room": joined["room"], "version": 1, "steps": [{}], "took_out": "x" }),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
}

/// Crowded (`cargo xtask crowd api pageblocks::saves_beside_one_another_and_the_keeper_lose_nothing`): two saves
/// that each take out a block before the keeper runs, a sub-page's own save, a page made under it and words typed
/// from before any of them, all at once.
#[tokio::test]
async fn saves_beside_one_another_and_the_keeper_lose_nothing() {
    let rig = Rig::new().await;
    let (top, [deploying, testing, roadmap]) = handbook(&rig).await;
    let whole = body(&rig, &top).await;
    let without = |page: &str, title: &str| whole.replace(&format!("{}\n\n", block(title, page)), "");
    let typed = whole.replace("Intro.", "Intro, typed.");
    let (no_deploying, no_testing) = (without(&deploying, "Deploying"), without(&testing, "Testing"));
    let (_, _, _, _, made) = tokio::join!(
        save(&rig, &top, &whole, &no_deploying),
        save(&rig, &top, &whole, &no_testing),
        save(&rig, &deploying, "", "Deploying's own words.\n"),
        save(&rig, &top, &whole, &typed),
        rig.send("/api/pages", json!({ "title": "Release", "under": top })),
    );
    let release = id(&made);
    kept(&rig).await;
    let now = body(&rig, &top).await;
    assert_eq!(
        now,
        format!("Intro, typed.\n\n{}\n\n{}\n", block("Roadmap", &roadmap), block("Release", &release)),
        "every save and the keeper's block are kept"
    );
    assert_eq!(body(&rig, &deploying).await, "Deploying's own words.\n", "a sub-page's own save is kept");
    for page_taken in [&deploying, &testing] {
        let marked = page(&rig, page_taken).await;
        assert!(marked["data"]["unplaced"].as_str().is_some_and(|by| by.starts_with("user:")), "{marked}");
    }
    // Blocks first, in the body's order; then the two with none, as they stood, which is as the saves came.
    let order = under(&rig, &top).await;
    assert_eq!(order[..2], ["Roadmap", "Release"], "{order:?}");
    let mut after: Vec<&str> = order[2..].iter().map(String::as_str).collect();
    after.sort_unstable();
    assert_eq!(after, ["Deploying", "Testing"], "{order:?}");
}

#[tokio::test]
async fn every_page_is_given_its_blocks_once_as_they_come_and_never_one_somebody_took_out() {
    let mut rig = Rig::new().await;
    let (top, [deploying, testing, roadmap]) = handbook(&rig).await;
    let was = body(&rig, &top).await;
    save(&rig, &top, &was, &was.replace(&format!("{}\n\n", block("Testing", &testing)), "")).await;
    until(&rig, "Testing marked", || async {
        page(&rig, &testing).await["data"]["unplaced"].as_str().map(|_| ())
    })
    .await;
    // Roadmap moved away and back before Testing, which has none: it has none either, and is not marked.
    let other = id(&rig.send("/api/pages", json!({ "title": "Plans" })).await);
    rig.send(&format!("/api/pages/{roadmap}/move"), json!({ "under": other })).await;
    body_is(&rig, &other, &format!("{}\n", block("Roadmap", &roadmap))).await;
    rig.send(&format!("/api/pages/{roadmap}/move"), json!({ "under": top, "before": testing })).await;
    body_is(&rig, &top, &format!("Intro.\n\n{}\n", block("Deploying", &deploying))).await;
    kept(&rig).await;
    // As a factory from before the blocks came left it: never given them.
    let journal = rig.node().app.journal.clone();
    journal.write(|writing| writing.forget(kernel::topics::BLOCKED, "done")).await.unwrap();
    rig.restart().await;
    body_is(
        &rig,
        &top,
        &format!("Intro.\n\n{}\n\n{}\n", block("Deploying", &deploying), block("Roadmap", &roadmap)),
    )
    .await;
    kept(&rig).await;
    assert_eq!(under(&rig, &top).await, ["Deploying", "Roadmap", "Testing"]);
    let done = rig.node().app.journal.kv_get(kernel::topics::BLOCKED, "done").await.unwrap();
    assert!(done.is_some(), "kept, so that it is never done again");
}

#[tokio::test]
async fn a_save_from_before_a_page_was_made_under_it_that_takes_out_a_block_leaves_the_new_block_last() {
    // Card 1129: put together with words typed meanwhile, the block after the one taken out was counted as moved, since
    // what stood before it had changed, and was put again before what follows it in the save, which is nothing: after
    // the block of a page made meanwhile. Crowded, `saves_beside_one_another_and_the_keeper_lose_nothing` met this order
    // now and then; here it is the order.
    let rig = Rig::new().await;
    let (top, [deploying, testing, roadmap]) = handbook(&rig).await;
    let whole = body(&rig, &top).await;
    // Words typed and saved by one page; a page made under it, its block at the end.
    let typed = whole.replace("Intro.", "Intro, typed.");
    save(&rig, &top, &whole, &typed).await;
    let release = id(&rig.send("/api/pages", json!({ "title": "Release", "under": top })).await);
    body_is(&rig, &top, &format!("{typed}\n{}\n", block("Release", &release))).await;
    kept(&rig).await;
    // Another page's save, from before both, takes out Testing: Roadmap stays where it stood, Release after it.
    save(&rig, &top, &whole, &whole.replace(&format!("{}\n\n", block("Testing", &testing)), "")).await;
    kept(&rig).await;
    assert_eq!(
        body(&rig, &top).await,
        format!(
            "Intro, typed.\n\n{}\n\n{}\n\n{}\n",
            block("Deploying", &deploying),
            block("Roadmap", &roadmap),
            block("Release", &release)
        ),
        "the new page's block where the keeper put it, at the end"
    );
    assert_eq!(under(&rig, &top).await, ["Deploying", "Roadmap", "Release", "Testing"]);
}
